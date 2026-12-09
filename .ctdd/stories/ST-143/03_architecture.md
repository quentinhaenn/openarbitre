# ST-143: architecture

| From | To |
|---|---|
| `core/src/presence.rs:104-135` `Authenticator`, `fields`, `from_fields` | adds `sign_count`; `no_std` code unchanged otherwise |
| `serve/webauthn.rs:111` `verify_assertion -> &Authenticator` | `-> (&Authenticator, u32)`; `check_counter(stored, new)` pure beside it |
| `serve/presence.rs:329-351` `verify_proof` | calls the check, then writes the record field through the store (`records("arbitre","authenticator")` is where `enrolled` reads) |
| `serve/webauthn.rs:335` test "counter zero or seven" | rewritten by the owner on CASE-143-1..6 (a contested test, in the owner's own commit) |

Crates: core, cli. `ponytail:` compare and write are not one transaction; two proofs need two single-use challenges, so a race could at worst accept the same counter twice within the window of one write.
