# ST-218 amendment: `tmp()` returns a guard (to sign)

Frozen scope: test tooling under `crates/cli/tests/support/` (`CONTRIBUTING.md`, "Frozen contract"; thawed during the engine-first rebuild: the change states itself here and its migration in the code PR). Copy also in `docs/contract/ST-218.md`. Only `tmp()` changes; the observer API, the surface contract, the conformance helpers and the fake module do not.

## Before (`crates/cli/tests/support/mod.rs:40-51`)

```rust
/// Fresh empty directory under the system temp dir.
pub fn tmp(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "anvil-st03-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
```

## After

```rust
/// Fresh empty directory under `CARGO_TARGET_TMPDIR`, removed with its content on drop (ST-218).
/// Not removed on `mem::forget`, abort or kill: those leftovers go with `cargo clean`.
pub struct Tmp(PathBuf);

impl std::ops::Deref for Tmp {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Tmp {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn tmp(tag: &str) -> Tmp {
    static N: AtomicUsize = AtomicUsize::new(0);
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"));
    loop {
        let d = root.join(format!(
            "anvil-st03-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        match std::fs::create_dir(&d) {
            Ok(()) => return Tmp(d),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("tmp {}: {e}", d.display()),
        }
    }
}
```

## What changes for a call site

- `let home = tmp("x");` unchanged; `home.join(..)`, `&home` as `&Path`, `home.display()` unchanged.
- A `PathBuf` is wanted: `home.to_path_buf()`.
- `tmp(tag).join(..)` inside a helper no longer works (the temporary is dropped at once and the directory with it): the guard is held by the test (4 sites, `04_plan.md` T-2).

## Pilot signs

Lines: the "After" block above; points P-1 (root `CARGO_TARGET_TMPDIR` only) and P-2 (no escape hatch), `03_archi.md`. Signature: __________ (pilot), date __________.
