# ST-92: Google connect: id token check detail, back to arbitre after consent

Light cycle (`docs/decisions/light-cycle.md`). Size S, zone Std. No review agent (pilot decision 2026-12-08): CI green merges.

## Need

Connect Google (Settings > Environments, ST-84) ended in `bad_id_token` after a successful consent, with the pilot's own Desktop client. One id covered six checks, so the cause could not be read. The loopback page then left the pilot on "you can close this tab".

## Hypothesis (not confirmed: no real token)

Code read against Google's id_token format: `aud` string, `iss`, numeric `exp` in seconds, `email` present with scope `openid email`, `email_verified` a boolean. The code passes the same `client.id` to the auth URL and to the check; the clock is in seconds (`system_now() / 1000`). Nothing in the code is wrong for a regular token. Likely causes left: no `id_token` in the response, or an `aud` that is not the configured id (client id file edited between runs, or another client). The new ids tell which.

## Acceptance criteria

1. Each failed check gives its own id: `bad_id_token` (absent or unreadable), `id_token_audience`, `id_token_issuer`, `id_token_expired`, `id_token_no_email`, `id_token_unverified`, `id_token_account`. Neither the token nor the email is shown or logged. `aud` may be a list holding the client; `email_verified` as the string "false" is refused.
2. After consent, the loopback page (success or failure, correct state only) links and redirects to `<serve origin>/#/settings`. `connect` takes an optional `return_to` (`http://localhost:<port>` or `http://127.0.0.1:<port>`, else ignored); the Environments screen passes `location.origin`. The state check is unchanged: a wrong-state request gets the plain 400.

## Tasks

- T-1 id token checks and ids (`crates/calendar/src/oauth.rs`).
- T-2 return page, `return_to` input, one line in `Environments.tsx`.
