#!/bin/sh
# Builds git 2.45.0 from a signature-verified tarball into <workdir> (RG-ST206-56). Fails closed.
set -eu

# Full 40-hex fingerprint of the git tarball-signing key; pinned by the pilot, empty in the repository.
PINNED_FINGERPRINT=""

VERIFY_ONLY=0
case "${1:-}" in
  --verify-only) VERIFY_ONLY=1; shift ;;
esac

if ! printf '%s' "$PINNED_FINGERPRINT" | grep -Eq '^[0-9A-Fa-f]{40}$'; then
  echo "error: PINNED_FINGERPRINT is empty or not a 40-hex fingerprint; the pilot must pin it first" >&2
  exit 1
fi
[ $# -eq 1 ] || { echo "usage: sh $0 [--verify-only] <workdir>" >&2; exit 2; }

GPG="${ANVIL_GIT245_GPG:-gpg}"
BASE_URL="${ANVIL_GIT245_BASE_URL:-https://mirrors.edge.kernel.org/pub/software/scm/git}"
command -v "$GPG" >/dev/null 2>&1 || { echo "error: gpg not found ($GPG)" >&2; exit 1; }
[ -d "$1" ] || { echo "error: workdir $1 is not a directory" >&2; exit 1; }
WORK=$(cd "$1" && pwd)
FPR_UP=$(printf '%s' "$PINNED_FINGERPRINT" | tr 'a-f' 'A-F')
DL="$WORK/dl"

mkdir -p "$DL"
curl -fsSL --proto '=https,file' -o "$DL/sha256sums.asc" "$BASE_URL/sha256sums.asc"
curl -fsSL --proto '=https,file' -o "$DL/git-2.45.0.tar.xz" "$BASE_URL/git-2.45.0.tar.xz"

# Throwaway keyring, private to this build.
export GNUPGHOME="$WORK/gnupg"
mkdir -p "$GNUPGHOME"
chmod 700 "$GNUPGHOME"
if [ -n "${ANVIL_GIT245_KEYFILE:-}" ]; then
  "$GPG" --batch --import "$ANVIL_GIT245_KEYFILE"
else
  "$GPG" --batch --keyserver hkps://keys.openpgp.org --recv-keys "$PINNED_FINGERPRINT"
fi

# The pinned key must be in the keyring under its exact fingerprint.
if ! "$GPG" --batch --list-keys --with-colons | awk -F: '$1=="fpr"{print toupper($10)}' | grep -qx "$FPR_UP"; then
  echo "error: pinned key $PINNED_FINGERPRINT is not in the keyring (unknown key)" >&2
  exit 1
fi

# Signature must be good and made by the pinned key (signing or primary fingerprint).
STATUS="$DL/verify.status"
"$GPG" --batch --status-fd 1 --verify "$DL/sha256sums.asc" >"$STATUS"
if grep -Eq '^\[GNUPG:\] (BADSIG|ERRSIG)' "$STATUS"; then
  echo "error: bad or unverifiable signature on sha256sums.asc" >&2
  exit 1
fi
SIG_FPR=$(awk -v p="$FPR_UP" '$1=="[GNUPG:]" && $2=="VALIDSIG" && (toupper($3)==p || toupper($NF)==p) {print toupper($3); exit}' "$STATUS")
if [ -z "$SIG_FPR" ]; then
  echo "error: sha256sums.asc is not signed by the pinned key" >&2
  exit 1
fi

# Signed body only; exactly one line must name the tarball.
SUMS="$DL/sha256sums"
"$GPG" --batch --output "$SUMS" --decrypt "$DL/sha256sums.asc"
MATCHES=$(grep -Ec '^[0-9a-fA-F]{64}  git-2\.45\.0\.tar\.xz$' "$SUMS" || true)
if [ "$MATCHES" != "1" ]; then
  echo "error: expected one checksum line for git-2.45.0.tar.xz, found $MATCHES" >&2
  exit 1
fi
EXPECTED=$(sed -n 's/^\([0-9a-fA-F]\{64\}\)  git-2\.45\.0\.tar\.xz$/\1/p' "$SUMS" | tr 'A-F' 'a-f')

if command -v sha256sum >/dev/null 2>&1; then
  ACTUAL=$(sha256sum "$DL/git-2.45.0.tar.xz" | awk '{print $1}')
else
  ACTUAL=$(shasum -a 256 "$DL/git-2.45.0.tar.xz" | awk '{print $1}')
fi
if [ -z "$ACTUAL" ] || [ "$ACTUAL" != "$EXPECTED" ]; then
  echo "error: sha256 mismatch for git-2.45.0.tar.xz (expected $EXPECTED, got $ACTUAL)" >&2
  exit 1
fi
echo "verified sha256: $ACTUAL"
echo "key fingerprint: $SIG_FPR"

[ "$VERIFY_ONLY" -eq 1 ] && exit 0

# Extraction and build happen only after every check above has passed.
mkdir -p "$WORK/src"
tar -xJf "$DL/git-2.45.0.tar.xz" -C "$WORK/src"
make -C "$WORK/src/git-2.45.0" prefix="$WORK/install" NO_GETTEXT=1 NO_TCLTK=1 NO_PERL=1 NO_PYTHON=1 NO_EXPAT=1 -j4 install

BIN="$WORK/install/bin/git"
echo "binary: $BIN"
VERSION=$("$BIN" --version)
echo "$VERSION"
[ "$VERSION" = "git version 2.45.0" ] || { echo "error: unexpected version: $VERSION" >&2; exit 1; }
