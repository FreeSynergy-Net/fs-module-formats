# Open work – fs-module-formats

- [ ] The module sheet (`commands.toml`): the words of the module (find a format for a thing; read the embedded objects of a text) and the kinds it needs, if any; today the repo holds only the two crates.
- [ ] Any other format logic the core must not hold comes here (A1 ruling): collect the cards of the fs-core-format family before its first tag.
- [ ] Remove `.fs/ci-patch.toml` before landing; the lock comes from the index; rows A3+A4 on the first main.
- [ ] `fs-formats-media` (the MediaFinder adapter of the object host, now `fs-core-object-content-media`) is not in this repo yet: C2 moves it here (ruling item 7); until then the host holds it.
- [ ] Tool or kit check (A2 K3): only `fs-formats-finding` calls `Declared::answers`; every other caller must go through `handled_by`.
