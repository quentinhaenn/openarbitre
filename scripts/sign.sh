#!/usr/bin/env bash
# Signs target/release/arbitre with a stable local identity so the keychain keeps "Always allow" across rebuilds (README, "Signing on macOS").
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
name="${ARBITRE_SIGN_IDENTITY:-openarbitre-local}"
bin="${1:-$root/target/release/arbitre}"
if ! security find-identity -p codesigning | grep -q "\"$name\""; then
  echo "sign: creating the self-signed code-signing identity \"$name\" (ECDSA P-384) in the login keychain"
  d="$(mktemp -d)"
  trap 'rm -rf "$d"' EXIT
  openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-384 -sha384 -nodes \
    -keyout "$d/key.pem" -out "$d/cert.pem" -days 3650 -subj "/CN=$name" \
    -addext "extendedKeyUsage=critical,codeSigning" -addext "keyUsage=critical,digitalSignature" \
    -addext "basicConstraints=critical,CA:false" 2>/dev/null
  # -legacy: the keychain cannot read OpenSSL 3+ default PKCS#12 encryption; the file lives only until import.
  openssl pkcs12 -export -legacy -inkey "$d/key.pem" -in "$d/cert.pem" -out "$d/id.p12" -passout pass:import
  security import "$d/id.p12" -k "$HOME/Library/Keychains/login.keychain-db" -P import -T /usr/bin/codesign
fi
codesign -f -s "$name" -i dev.openarbitre.arbitre "$bin"
codesign -dr - "$bin" 2>&1 | grep designated
