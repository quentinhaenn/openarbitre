
const b64 = (buf) => btoa(String.fromCharCode(...new Uint8Array(buf)))
  .replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
const unb64 = (t) => {
  t = t.replace(/-/g, '+').replace(/_/g, '/');
  while (t.length % 4) t += '=';
  return Uint8Array.from(atob(t), (c) => c.charCodeAt(0));
};
export async function post(url, body) {
  const r = await fetch(url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body });
  return await r.text();
}
export async function prove(challenge, credentials) {
  const allow = JSON.parse(credentials).map((id) => ({ type: 'public-key', id: unb64(id) }));
  const c = await navigator.credentials.get({ publicKey: {
    challenge: unb64(challenge), rpId: 'localhost', userVerification: 'required',
    allowCredentials: allow, timeout: 60000 } });
  const r = c.response;
  return JSON.stringify({ credential_id: b64(c.rawId), client_data_json: b64(r.clientDataJSON),
    authenticator_data: b64(r.authenticatorData), signature: b64(r.signature) });
}
export async function enrol(challenge, label) {
  const c = await navigator.credentials.create({ publicKey: {
    challenge: unb64(challenge), rp: { name: 'arbitre', id: 'localhost' },
    user: { id: crypto.getRandomValues(new Uint8Array(16)), name: 'pilot', displayName: 'pilot' },
    pubKeyCredParams: [{ type: 'public-key', alg: -7 }],
    authenticatorSelection: { authenticatorAttachment: 'platform', userVerification: 'required' },
    attestation: 'none', timeout: 60000 } });
  const r = c.response;
  return JSON.stringify({ credential_id: b64(c.rawId), client_data_json: b64(r.clientDataJSON),
    authenticator_data: b64(r.getAuthenticatorData()), spki: b64(r.getPublicKey()),
    alg: r.getPublicKeyAlgorithm(), label });
}
