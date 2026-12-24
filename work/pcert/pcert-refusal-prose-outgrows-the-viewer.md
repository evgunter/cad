---
id: pcert-refusal-prose-outgrows-the-viewer
kind: issue
title: geom-brep: PcurveCertifyError::FittedCertificate is over 50 words (Ev's concision request)
status: closed
opened: 2026-09-22
closed: 2026-12-24
refs: [error-and-check-text-overflows-its-region]
cost: E
priority: P4
---


## What

Refusal `Display` arms on this program's ground that the viewer shows
and that run past 50 words (literal words, before payload):

| words | site | arm |
|---|---|---|
| 55 | `geom-brep/src/pcurve_cache.rs` `PcurveCertifyError::FittedCertificate` | |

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

## The at-rest route no longer renders these whole (2026-09-24, ATREST-8, PR 3185)

A `topo::ValidationError` that carries a `PcurveCertifyError` (through `PcurveMintError::Certify`) used to render it whole
behind the at-rest and product badges (that composed length was not
measured before the change). It now classifies each
variant to a short reason and one recourse in the viewer's terms
(`crates/topo/src/validate.rs`, `classify_*`), so that route is
measured by `editor-core/tests/refusal_concision_at_rest.rs` and no
longer by this row. This row's subject is unchanged: the sentence
itself, as the callers that hold a `PcurveCertifyError` (through `PcurveMintError::Certify`) directly still read it.

- 2026-11-02 — moved from PCTAIL to PCERT by `git mv` when PCTAIL merged into PCERT, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and PCTAIL had fallen far under it).

## Closed (2026-12-24, tracker clean-up): fixed

`FittedCertificate`'s sentence in `crates/geom-brep/src/pcurve_cache.rs` is
now "the fitted lane's certificate refused at <limb> — <what>" with the
measured number, well under the budget (75 words in
`crates/editor-core/tests/refusal_concision.rs`).
