"""Run: python3 -I test_render.py. The render gate drops model sentences that restate code-owned facts."""
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import render
A = "crates/a/b.rs"
assert render.check("Il y a 3 appelants.", A, "") == "digit 3"
assert render.check("Le bloc est expliqué.", A, "")
assert render.check("Voir crates/x/y.rs", A, "") == "file name y.rs not in this unit"
assert render.check("Voir crates/a/b.rs", A, "") is None
assert render.check("Voir ST-215", A, "ST-215 story") is None
assert render.check("Voir ST-216", A, "ST-215 story") == "digit 216"
assert render.check("Cinq modules.", A, "") == "number word"
assert render.check("Voir crates/a/b.rs.", A, "") is None
assert render.check("Dans agents.rs.", "crates/a/b.rs", "") == "file name agents.rs not in this unit"
assert render.check("Dans b.rs.", "crates/a/b.rs", "") is None
assert render.api_fr("adds 22, removes 0, changes 1") == "22 ajouts, 0 suppression, 1 modification"
print("ok")
