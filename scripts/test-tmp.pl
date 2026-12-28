#!/usr/bin/perl
# Runs a command with a temp folder of its own, removed when it ends. Why and limits: docs/decisions/test-temp.md
use strict;
use warnings;
use Cwd qw(abs_path);
use Fcntl qw(:flock);
use POSIX qw(:signal_h);

if ($ARGV[0] eq '--cargo') { # cargo's runner: a temp folder for tests only, `cargo run` keeps everything
  shift;
  my $test = $ARGV[0] =~ m{/deps/[^/]+$};
  # Only what this worktree built runs, from a build folder under its limit: docs/decisions/build-dirs.md. A doctest sits in a temp folder: CARGO_TARGET_DIR is judged, if absolute.
  if (my ($built) = $test ? $ARGV[0] : ($ENV{CARGO_TARGET_DIR} // '') =~ m{^(/.*)}) {
    my ($from, $own) = map { my $d = abs_path($_) // ''; $d =~ s{/[^/]*$}{} until $d eq '' || -e "$d/.git"; $d } $built, $ENV{CARGO_MANIFEST_DIR} // '.';
    $from eq $own or die "$built is outside $own: it may hold the code of another worktree. Unset CARGO_TARGET_DIR.\n";
  }
  if (($ENV{NEXTEST_TEST_PHASE} // '') eq 'list' && $ARGV[0] =~ m{^((.*)/debug)/deps/}) {
    my ($debug, $checked) = ($1, "$2/.anvil-size-checked"); # measured once an hour
    if ((!-e $checked || -M _ > 1 / 24) && open my $h, '>', $checked) {
      print $h "\n";
      close $h;
      my $read = open my $du, '-|', 'du', '-sk', $debug;
      my ($kb) = $read ? (<$du> // '') =~ /^(\d+)/ : ();
      if (!defined $kb || $kb > 10 << 20) {
        unlink $checked;
        die "the size of $debug cannot be read with du\n" if !defined $kb;
        die sprintf "$debug holds %.1f GB, over its limit of 10 GB. Remove `$debug/incremental` (nothing is built again), or run `cargo clean --profile dev`, then start again.\n", $kb / (1 << 20);
      }
    }
  }
  if (!$test) { exec { $ARGV[0] } @ARGV or die "$ARGV[0]: $!\n" }
}
# macOS removes DYLD_* when it starts a system program such as perl; nextest keeps a copy
for (keys %ENV) { $ENV{$1} = $ENV{$_} if /^NEXTEST_(DYLD_\w+)$/ && !defined $ENV{$1} }

(my $root = ($ENV{TMPDIR} || '/tmp') . '/anvil-tests') =~ s{//+}{/}g;
# The root is ours only if this script made it: a private folder with the sticky bit, set before it gets its name. Any other is left alone.
sub refuse { die "$root $_[0]. Nothing was removed. Move it away, or set another TMPDIR.\n" }
if (!lstat $root) {
  my $new = "$root.$$";
  mkdir $new, 0700 and chmod 01700, $new or refuse("cannot be made ($!)");
  rename $new, $root or rmdir $new; # another run was first
}
my @root = lstat $root or refuse("cannot be read ($!)");
-d _ && !-l _ or refuse('is not a folder');
$root[4] == $> && !($root[2] & 077) or refuse('is not private to this user');
$root[2] & 01000 or refuse('was not made by the test runner');

my $RM = '/bin/rm -rf ' . ($^O eq 'darwin' ? '-x' : '--one-file-system') . ' "$1"';
my $REMOVE = "{ $RM || { /usr/bin/find \"\$1\" -xdev -type d -exec /bin/chmod u+rwx {} \\; ; $RM; }; } 2>/dev/null";

# Locks a folder; undef if it is held, unreadable, or no longer the one of that name.
sub hold {
  my $d = shift;
  open my $h, '<', $d or return;
  flock $h, LOCK_EX | LOCK_NB or return;
  my ($held, $named) = (join('.', (stat $h)[0, 1]), join('.', (lstat $d)[0, 1]));
  return $held eq $named ? $h : undef;
}

# Removes a folder nobody holds; any other is kept. Silent; `tries`: a child, or a program such as Chrome, may still be closing.
sub drop {
  my ($d, $tries) = @_;
  while ($tries-- > 0) {
    if (my $h = hold($d)) {
      return if rmdir $d or !system '/bin/sh', '-c', $REMOVE, 'sh', $d;
    }
    return if !-e $d;
    select undef, undef, undef, 0.1 if $tries;
  }
}

# What killed runs left: when a run starts (nextest lists its tests first), never at each test.
if (($ENV{NEXTEST_TEST_PHASE} // '') ne 'run' && opendir my $all, $root) {
  drop("$root/$_", 1) for grep { /^\d+-\d+$/ } readdir $all;
}

# A signal waits until there is a command to pass it to.
my @signals = grep { ($SIG{$_} // '') ne 'IGNORE' } qw(TERM INT HUP);
my $before = POSIX::SigSet->new;
sigprocmask(SIG_BLOCK, POSIX::SigSet->new(SIGTERM, SIGINT, SIGHUP), $before);

$^F = 255; # the command inherits the lock: it ends with the last process that holds it
my ($dir, $lock);
for my $n (0 .. 99) { # a folder that exists is another run's
  $dir = "$root/$$-$n";
  mkdir $dir, 0700 or next;
  last if $lock = hold($dir);
  rmdir $dir;
}
$lock or die "no temp folder could be made in $root: $!\n";

my $pid = fork // die "fork: $!\n";
if (!$pid) {
  sigprocmask(SIG_SETMASK, $before);
  $ENV{TMPDIR} = "$dir/";
  $ENV{ANVIL_TEST_LOCK} = fileno $lock; # for a command that does not hand its open files to its children (Node)
  exec { $ARGV[0] } @ARGV or do { print STDERR "$ARGV[0]: $!\n"; exit 127 };
}
for my $s (@signals) { $SIG{$s} = sub { kill $s, $pid } }
sigprocmask(SIG_SETMASK, $before);
1 while waitpid($pid, 0) != $pid;
my $st = $?;
$SIG{$_} = sub { } for @signals; # no command any more, only its folder to remove
close $lock;
drop($dir, 20);
if (my $s = $st & 127) { # end as the command did
  $SIG{$_} = 'DEFAULT' for qw(TERM INT HUP);
  kill $s, $$;
}
exit($st >> 8 || $st & 127);
