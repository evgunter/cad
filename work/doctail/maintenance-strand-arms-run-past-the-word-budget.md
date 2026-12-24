---
id: maintenance-strand-arms-run-past-the-word-budget
kind: issue
title: Maintenance's Strand and StrandedAppearance arms render 54 and 62 words
status: closed
opened: 2026-10-01
priority: P4
cost: E
closed: 2026-12-24
---


(PROPS's recourse-grammar lane, from the re-derived census
`work/props/props-refusal-prose-outgrows-the-viewer` describes: every
`impl Display for` block in `crates/*/src`, split into match arms,
counting each arm's string literals with a `{…}` placeholder as one word
and named recourse constants NOT expanded. The standard — 75 words on the
RENDERED text, with its test — is stated once in
`work/chrome/error-and-check-text-overflows-its-region.md`, section "The
standard a refusal is rewritten to".)

## What

In `crates/editor-core/src/edit.rs`, `Maintenance`'s `Display`:

| words | arm |
|---|---|
| 62 | `Self::StrandedAppearance` |
| 54 | `Self::Strand` |

Both are over the 50-word line the census lists at, before any payload.

## Why it is filed here

`crates/editor-core/src/edit.rs` is `edit`'s by territory.

**Territory**: `crates/editor-core/src/edit.rs` was RECIPE's when this
was filed, and is DOCTAIL's own since RECIPE closed (2026-10-11,
`docs/doc-ledger/recipe-leaves-the-tracker.md`); INTENT shares it.

## Banded (2026-11-17, DOCTAIL triage)

P4, E: prose. Check the counts against the current `Maintenance`
Display before rewriting, because `a-reshaping-that-joins-a-kept-piece-into-a-run-reports-nothing`
may add or reshape a strand arm first.

## Closed (2026-12-24, tracker clean-up): fixed

`impl crate::Say for Maintenance` (`crates/editor-core/src/edit.rs`) says `Strand` in about 20 words and `StrandedAppearance` in about 33, both under the 50-word line.
