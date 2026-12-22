#!/usr/bin/perl
# Runs a command with a temp folder of its own, removed when it ends. Why and limits: docs/decisions/test-temp.md
use strict;
use warnings;
use Fcntl qw(:flock);

if ($ARGV[0] eq '--cargo') { # cargo's runner: tests only, `cargo run` keeps everything
  shift;
  if ($ARGV[0] !~ m{/deps/[^/]+$}) { exec { $ARGV[0] } @ARGV or die "$ARGV[0]: $!\n" }
}
# macOS removes DYLD_* when it starts a system program such as perl; nextest keeps a copy
for (keys %ENV) { $ENV{$1} = $ENV{$_} if /^NEXTEST_(DYLD_\w+)$/ && !defined $ENV{$1} }

(my $root = ($ENV{TMPDIR} || '/tmp') . '/anvil-tests') =~ s{//+}{/}g;
mkdir $root, 0700;

# Removes a folder nobody holds; held, unreadable or not ours: kept. Silent; `tries`: a program such as Chrome may still be closing.
sub drop {
  my ($d, $tries) = @_;
  return if -l $d || !open my $h, '<', $d;
  return if !flock $h, LOCK_EX | LOCK_NB;
  return if rmdir $d;
  while (system('/bin/sh', '-c', '{ rm -rf "$1" || { chmod -R u+rwx "$1"; rm -rf "$1"; }; } 2>/dev/null', 'sh', $d) && --$tries > 0) {
    select undef, undef, undef, 0.1;
  }
}

# What killed runs left: when a run starts (nextest lists its tests first), never at each test.
if (($ENV{NEXTEST_TEST_PHASE} // '') ne 'run' && opendir my $all, $root) {
  drop("$root/$_", 1) for grep { /^\d+-\d+$/ } readdir $all;
}

$^F = 255; # the command inherits the lock: it ends with the last process that holds it
my ($dir, $lock, $n) = ('', undef, 0);
do {
  $dir = "$root/$$-" . $n++;
  mkdir $dir, 0700 or $!{EEXIST} or die "$dir: $!\n";
} until open($lock, '<', $dir) && flock($lock, LOCK_EX | LOCK_NB) && -d $dir;

my ($pid, $early);
for my $s (grep { ($SIG{$_} // '') ne 'IGNORE' } qw(TERM INT HUP)) {
  $SIG{$s} = sub { $pid ? kill $s, $pid : ($early = $s) };
}
$pid = fork // die "fork: $!\n";
if (!$pid) {
  $ENV{TMPDIR} = "$dir/";
  exec { $ARGV[0] } @ARGV or do { print STDERR "$ARGV[0]: $!\n"; exit 127 };
}
kill $early, $pid if $early;
1 while waitpid($pid, 0) != $pid;
my $st = $?;
close $lock;
drop($dir, 20);
if (my $s = $st & 127) { # end as the command did
  $SIG{$_} = 'DEFAULT' for qw(TERM INT HUP);
  kill $s, $$;
}
exit($st >> 8 || $st & 127);
