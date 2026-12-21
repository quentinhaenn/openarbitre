# Builds git 2.45.0 from a source tarball verified against a pinned maintainer key.
# Facts: the maintainer signs the UNCOMPRESSED .tar (git-2.45.0.tar.sign), not the .tar.xz.
# Candidate primary 96E07AF25771955980DAD10020D04E5A713660A7, subkeys 1843AEC22DD56B75E5543FEF86B76D5D833262C4,
# E1F036B1FEE7221FC778ECEFB0B5E88696AFE6CB, DC3D6C01251ECA4B1200A7EE7594EEC7B3F7CAC9
# (computed from git.git tag junio-gpg-pub, 2026-12-21; pinned, confirmed by the pilot on kernel.org).
# xz decompresses before verification; the signature covers the .tar.
# sha256sums.asc is never downloaded nor trusted: its issuer B8868C80BA62A1FFFAF5FDA9632D3A06589DA6B1 is not a git maintainer key.
set -eu

PINNED_FINGERPRINT="96E07AF25771955980DAD10020D04E5A713660A7"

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
command -v xz >/dev/null 2>&1 || { echo "error: xz not found" >&2; exit 1; }
[ -d "$1" ] || { echo "error: workdir $1 is not a directory" >&2; exit 1; }
WORK=$(cd "$1" && pwd)
FPR_UP=$(printf '%s' "$PINNED_FINGERPRINT" | tr 'a-f' 'A-F')
DL="$WORK/dl"

mkdir -p "$DL"
curl -fsSL --proto '=https,file' -o "$DL/git-2.45.0.tar.sign" "$BASE_URL/git-2.45.0.tar.sign"
curl -fsSL --proto '=https,file' -o "$DL/git-2.45.0.tar.xz" "$BASE_URL/git-2.45.0.tar.xz"
xz -dc "$DL/git-2.45.0.tar.xz" >"$DL/git-2.45.0.tar" || { echo "error: cannot decompress git-2.45.0.tar.xz" >&2; exit 1; }

export GNUPGHOME="$WORK/gnupg"
mkdir -p "$GNUPGHOME"
chmod 700 "$GNUPGHOME"
if [ -n "${ANVIL_GIT245_KEYFILE:-}" ]; then
  "$GPG" --batch --import "$ANVIL_GIT245_KEYFILE"
else
  "$GPG" --batch --keyserver hkps://keys.openpgp.org --recv-keys "$PINNED_FINGERPRINT"
fi

STATUS="$DL/verify.status"
(cd "$DL" && "$GPG" --batch --status-fd 1 --verify git-2.45.0.tar.sign git-2.45.0.tar) >"$STATUS" \
  || { echo "error: gpg verification failed" >&2; exit 1; }
if grep -Eq '^\[GNUPG:\] (BADSIG|ERRSIG|EXPKEYSIG|REVKEYSIG|EXPSIG|KEYREVOKED)' "$STATUS"; then
  echo "error: bad or unverifiable signature on git-2.45.0.tar" >&2
  exit 1
fi
if ! grep -q '^\[GNUPG:\] GOODSIG ' "$STATUS"; then
  echo "error: no good signature on git-2.45.0.tar" >&2
  exit 1
fi
# Last VALIDSIG field is the primary key; field 3 is the signing subkey and is not matched.
SIG_FPR=$(awk -v p="$FPR_UP" '$1=="[GNUPG:]" && $2=="VALIDSIG" && NF>=12 && toupper($NF)==p {print toupper($NF); exit}' "$STATUS")
if [ -z "$SIG_FPR" ]; then
  echo "error: git-2.45.0.tar is not signed by the pinned primary key" >&2
  exit 1
fi

if command -v sha256sum >/dev/null 2>&1; then
  ACTUAL=$(sha256sum "$DL/git-2.45.0.tar" | awk '{print $1}')
else
  ACTUAL=$(shasum -a 256 "$DL/git-2.45.0.tar" | awk '{print $1}')
fi
echo "verified sha256: $ACTUAL"
echo "key fingerprint: $SIG_FPR"

[ "$VERIFY_ONLY" -eq 1 ] && exit 0

mkdir -p "$WORK/src"
tar -xf "$DL/git-2.45.0.tar" -C "$WORK/src"
make -C "$WORK/src/git-2.45.0" prefix="$WORK/install" NO_GETTEXT=1 NO_TCLTK=1 NO_PERL=1 NO_PYTHON=1 NO_EXPAT=1 -j4 install

BIN="$WORK/install/bin/git"
echo "binary: $BIN"
VERSION=$("$BIN" --version)
echo "$VERSION"
[ "$VERSION" = "git version 2.45.0" ] || { echo "error: unexpected version: $VERSION" >&2; exit 1; }
