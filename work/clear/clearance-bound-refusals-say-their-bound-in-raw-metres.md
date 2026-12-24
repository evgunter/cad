---
id: clearance-bound-refusals-say-their-bound-in-raw-metres
kind: issue
title: A clearance bound's refusals (NotADistance, EmptyBand) say the bound as a raw metre count, not in the reader's notation
status: closed
opened: 2026-11-02
closed: 2026-12-24
priority: P3
cost: E
---

Found by DOORS' `the-gui-has-no-clearance-consumer`, whose clearance
row draws these sentences under the requirement's equation.

`ClearanceRefusal::say` (`crates/editor-core/src/clearance.rs`, the
`NotADistance` and `EmptyBand` arms) writes the offending bound as the
bare `f64` it evaluated to: a requirement written `≥ -1 mm` reads
"the bound -0.001 is not a distance", and a band written `20 mm … 5 mm`
reads "the band's lower end 0.02 is above its upper end 0.005" — in
metres with no unit, beside an equation the viewer spells in the
reader's notation (`viewer::nodes::Cleared::equation`). The number is
the right one; the reader is left to recognise `0.02` as their
`20 mm`.

## Repair shape

Say the bound as a length (a unit), or carry it typed in the refusal
so a consumer spells it in its own notation, as the viewer spells
every other computed value (`viewer::props::Computed::spelled`).

- 2026-11-02 — moved from CLEARTAIL to CLEAR when CLEARTAIL merged back into CLEAR (the budget rule now counts P0/P1 only); id and body unchanged.

## Closed (2026-12-24, tracker clean-up): merged into `engine-refusals-give-no-recourse-and-name-raw-node-ids`

Carried under `## Merged from clearance-bound-refusals-say-their-bound-in-raw-metres` in `work/clear/engine-refusals-give-no-recourse-and-name-raw-node-ids.md`.
