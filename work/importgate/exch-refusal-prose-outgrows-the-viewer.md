---
id: exch-refusal-prose-outgrows-the-viewer
kind: issue
title: step-import/export: the exchange refusals over 50 words (Ev's concision request)
status: open
opened: 2026-09-22
refs: [error-and-check-text-overflows-its-region]
priority: P4
cost: E
---


## What

Refusal `Display` arms on this program's ground that the viewer shows
and that run past 50 words (literal words, before payload):

| words | site | arm |
|---|---|---|
| 67 | `step-import/src/error.rs` `StepImportError::TierInvalid` | |
| 62 | `StepImportError::RimOffWallBoundary` | |
| 54 | `StepImportError::RecognitionAmbiguous` | |
| 54 | `step-export/src/lib.rs` `StepExportError::UnsupportedSurface` | (also EXPORT's ground) |

These reach the viewer through the document import/export doors
(`crates/viewer/src/docio.rs`).

## The standard

The standard these arms are held to is stated once, in
`work/chrome/error-and-check-text-overflows-its-region.md` (section
"The standard a refusal is rewritten to"), with its word budget and the
test that enforces it.

## How the census was taken, and what it could not see

A static pass over every `impl Display for` block in `crates/*/src`,
split into match arms, counting the words of each arm's string
literals (a `{…}` placeholder counts as one word; a named recourse
constant such as `COINCIDENCE_RECOURSE` is NOT expanded, so a
constant-carrying arm is longer on screen than its count). A realistic
payload adds to every count: a nested refusal (`{e}`, `{source}`)
renders its own arm inside this one. Arms at or above 50 literal words
are listed. The pass does not prove each arm is reachable from the
viewer — most reach it through `NodeErrorKind`'s forwarding arms
(feature tree fault line, status line) or through the checks window —
and a `Display` written outside `impl Display` (a helper returning a
`String`) is not seen.

## 2026-12-23: two more, by PR 10231's reviewer

- An interpretation refusal prints its decision's key, such as
  `(step_import::Reading::BuiltSense)`, to the reader of a file
  (`Refusal::payload`, `crates/step-import/src/interpret.rs`).
- `TierInvalid` joins its findings with "; ", and each ends in its own full
  sentence, so an inside-out cube says "There is no way through: the file is
  damaged; report it to the program that wrote it" six times in one line.
  Findings that end alike could share one ending.
