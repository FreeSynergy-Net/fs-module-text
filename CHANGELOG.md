# Changelog

## 0.1.0

Working version, only lightly tested, may change. A LIBRARY only: there is no service and no command, so nothing can be installed or used by a program yet; other modules may depend on the crate `fs-text` for the value kind `InlineText`, the mention words and the declared types `Document` and `Page`. Not published to the registry yet (no allow-list line); a dependant asks for it.

- The minimum Rust version is 1.95 (the floor of the gates).

- `fs-text`: the value kind `InlineText` (`InlineTextKind`, checked against the marks and targets of the field), the
  registry `TextKinds`, the mention-word catalog `MentionWords` (from `kinds[].mention`), the shared words `SharedWords`,
  the declared types `Document` and `Page` (no commands yet), `catalog/commands.json` and the words in English and German.
