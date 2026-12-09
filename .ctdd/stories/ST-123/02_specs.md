# ST-123: specs (crosses codegraph, memory, cli)

- RG-123-1 `Locator::parse`: prefixes `symbol:` and `spec:` handled before the `<repo>:<path>` split (like `session:` and `gesture:`).
- RG-123-2 `fresh::Anchor { File{repo,path}, Symbol{repo,id}, Spec }` from `fresh::anchor(key)`; `split_key` stays for files.
- RG-123-3 The wiring reads symbol prints through one function `symbol_prints(repo_place, ids) -> BTreeMap<id, Option<String>>` over `arbitre_codegraph` (chantier 2); `Seen` keys are the key texts.
- INV-123-1 A key's text identifies its anchor kind unambiguously: no repository named `symbol` or `spec` (refused in `set_project`).
- INV-123-2 `key_id(partition, locator)` for existing `File`, `Session`, `Gesture` keys is unchanged (ids are stored).
