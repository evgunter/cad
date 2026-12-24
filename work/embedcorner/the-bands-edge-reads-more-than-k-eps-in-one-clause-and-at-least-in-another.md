---
id: the-bands-edge-reads-more-than-k-eps-in-one-clause-and-at-least-in-another
kind: issue
title: DESIGN says pieces that do not meet are more than Kε apart in [topology.tiers] and decided at least Kε apart in [verdicts]; Band reads ≥
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P3
cost: E
refs: [a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget]
---


## Finding

From the 2026-12-13 design fork on the strip's remainder (`analysis/design-fork/a-strip-in-the-band`). Both designers flagged it; neither recommends a particular wording.

The ratified text states the band's edge two ways:
- `docs/DESIGN.md` `[topology.tiers]` (line 1002): "Pieces … that do not meet … are **more than** K·ε apart." Lines 1016 and 1022 say "more than the band".
- `docs/DESIGN.md` `[verdicts]` (line 523): "two pieces decided **at least** K·ε apart".
- The code is closed at K·ε for point values: `crates/geom-core/src/predicate.rs:3921` (`magnitude >= band.escalate`) and `crates/geom-core/src/interval.rs:1510` (`lo >= band.escalate()`).

Only a measure-zero value tells the two wordings apart, but a test fixture built on exactly K·ε reaches it. That is the tight rim's witness: the `f64` door admits it as definite, and every certified enclosure of it straddles.

Both designers would say the principle once: *a reading that cannot be told from the band's edge refuses as in band*. They have not written a wording into any text.

## What deciding it needs

Ev's call on which way the edge falls in text. It does not block the decided mechanism: the in-band or stuck refusal on the share-nothing face pair's bracket refuses at the edge whichever wording stands.

## Closed (2026-12-24, tracker clean-up): merged into `design-says-more-than-the-band-where-the-kernel-reads-at-least`

The same two wordings in DESIGN against the same comparison. One answer settles both.
