# FreeSynergy text module

The one place for the rules of a text: the value kind `InlineText` (one paragraph, text and marks) that other modules hold
inline in their records, the words by which a mention is written, and the declared kinds `Document` and `Page`
(ActivityStreams 2).

**Status: only the library `fs-text` exists**, first slice (MT-1c). There is no service and no command yet, so nothing can
be installed or used by a program.

## Crates

- `fs-text`: `InlineTextKind` (`ValueKind` + `ChecksWhole` of `fs-types`: what a mark or a mention may be is data of the
  FIELD that holds the text), `TextKinds` (registry), `MentionWords` (read from `kinds[].mention` of the declarations of the
  modules), `SharedWords` (`mention.hidden`, `mention.gone` from `texts/`), the types `Document` and `Page`
  (`catalog/types.bin`), `texts/`.

The text model itself (marks, blocks, edit rules) is `fs-document`; this module has no second one. Rights are not decided
here: the service that serves it checks them at its door. Backlinks and the commands on documents come later.

## About the AI help

This repository is written with the help of Claude (Anthropic), an AI. The commits say so (`Co-Authored-By`). Every change
is checked by tests and by a second review before it lands on `main`.

Licence: MIT OR Apache-2.0.

## Auf Deutsch

Die eine Stelle für die Regeln eines Textes: die Wertart `InlineText`, die Wörter für Erwähnungen und die Arten `Document`
und `Page`. Bisher gibt es nur die Bibliothek `fs-text`, noch keinen Dienst und keine Befehle.
