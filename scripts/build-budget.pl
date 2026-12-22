#!/usr/bin/perl
# Keeps a worktree's build folder under a size. Usage: build-budget.pl <build folder> <budget MB> <least free disk MB>. Rules: docs/decisions/build-dirs.md
use strict;
use warnings;
use Fcntl qw(:flock);
use File::Path qw(remove_tree);

my ($target, $budget, $least) = @ARGV;
my $debug = "$target/debug";
my $says = sub { open my $h, '-|', @_, $target or return ''; local $/; <$h> // '' };
my $kb = sub { $says->('du', '-sk') =~ /^(\d+)/ ? $1 : 0 };
my $free = $says->('df', '-Pk') =~ /(\d+)\s+\d+%/ ? $1 : undef;
my $limit = defined $free && $free < $least * 1024 ? 0 : $budget * 1024;
my $size = $kb->();
exit 0 if $limit && $size <= $limit + 1023;
if (open my $cargo, '<', "$debug/.cargo-lock") { flock $cargo, LOCK_EX | LOCK_NB or exit 0; our $held = $cargo }

my $was = $size;
if (-d "$debug/incremental") { remove_tree("$debug/incremental", { error => \my $ignored }); $size = $kb->() }

# One build of a crate is the files that share a name and a hash.
my %unit;
opendir my $dir, "$debug/deps" or exit 0;
for my $f (readdir $dir) {
  my ($name, $hash) = $f =~ /^(?:lib(?=.*\.(?:rlib|rmeta|dylib|so|a)$))?(.+?)-([0-9a-f]{16})(?:\.|$)/ or next;
  my ($mtime, $blocks) = (lstat "$debug/deps/$f")[9, 12] or next;
  my $u = $unit{$name}{$hash} //= { built => 0, used => 0, kb => 0, files => [] };
  $u->{built} = $mtime if $mtime > $u->{built};
  $_ > $u->{used} and $u->{used} = $_ for $mtime, (lstat "$target/.anvil-used/$f")[9] // 0; # written by test-tmp.pl
  $u->{kb} += $blocks / 2;
  push @{ $u->{files} }, "$debug/deps/$f";
}
my @replaced;
for my $builds (values %unit) {
  my (undef, @older) = sort { $b->{built} <=> $a->{built} } values %$builds;
  push @replaced, grep { $_->{used} < time - 3 * 3600 } @older;
}
for my $u (sort { $a->{used} <=> $b->{used} } @replaced) {
  last if $limit && $size <= $limit + 1023;
  unlink @{ $u->{files} };
  $size -= $u->{kb};
}
my $mb = sub { sprintf '%d MB', $_[0] / 1024 };
printf STDERR "$target: %s of replaced builds removed, %s left, budget $budget MB\n", $mb->($was - $size), $mb->($size) if $was > $size;
printf STDERR "$target: %s, over its budget of $budget MB, and every build in it is recent: `cargo clean` when the work allows it\n", $mb->($size) if $size > $budget * 1024 + 1023;
