# ST-143: specs

- RG-143-1 `Authenticator.sign_count` (u32); `fields()` writes `sign_count`; `from_fields` reads it, absent is 0, not a u32 is `None` (the record is ignored as malformed, as today).
- RG-143-2 `verify_assertion` reads the counter, big-endian bytes 33..37 of `authenticator_data`, after the signature check, and returns `(&Authenticator, u32)`.
- RG-143-3 Accept iff `(stored, new) == (0, 0)` or `new > stored`; else refusal `proof_invalid` ("counter did not increase").
- RG-143-4 After a full success `verify_proof` writes `sign_count = new` on the authenticator's record when it differs.
- INV-143-1 The stored counter never decreases.
- CASE-143-1 (0,0) ok, stored 0. CASE-143-2 (0,7) ok, stored 7. CASE-143-3 (7,7) refused. CASE-143-4 (7,6) refused. CASE-143-5 (7,0) refused (rollback). CASE-143-6 (7,8) ok, stored 8.
