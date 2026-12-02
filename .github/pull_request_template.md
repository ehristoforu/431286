## Summary

<!-- One paragraph. What changed and why. -->

## Type

- [ ] feat
- [ ] fix
- [ ] docs
- [ ] test
- [ ] refactor
- [ ] security

## Checklist

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets`
- [ ] `cargo test --workspace`
- [ ] `make -C native test`
- [ ] `cd android && ./gradlew :app:compileDebugKotlin` (if Android changed)
- [ ] new behaviour has a negative test
- [ ] secrets are not logged, committed, or placed in fixtures
- [ ] `docs/status.md` updated if capability changed
- [ ] wording is neutral and research-framed
- [ ] no binaries, APKs, `.so`, archives

## Evidence

<!-- Paste test output, not screenshots of text. -->

```text
cargo test --workspace
...
```

## Risk

<!-- What can break for existing users? What did you not test? -->

## Related issues

Closes #
