---
id: needs-enclosures-recourse-sends-the-reader-to-a-parameter-box-and-a-type-path
kind: issue
title: MeasureUnavailableAt's recourse sends a reader to 'a parameter box' and names a type path, and its two arms name two doors
status: closed
opened: 2026-11-01
closed: 2026-12-24
priority: P4
cost: E
---


Found by the clearance-consumer designers (DOORS fork, `[ev]` PR 6261, 2026-11-01).

`MeasureUnavailableAt`'s two arms (`crates/editor-core/src/eval/wire.rs`, the `min_clearance` arm) disagree on which door answers:
- `NeedsEnclosure` names `topo::ClearanceLane`;
- `NoUpperBound` names `topo::clearance::min_separation`.

The recourse also says to evaluate "over a parameter box". At nominal no box is needed: a point box suffices, and that is the reading the GUI consumer will take.

This is reader-facing text, so it should name the action and not a type path. If PR 6261's design lands, the action is the certified reading, which the GUI then performs on its own. That leaves the sentence for API readers. (DOORS orchestrator)

- 2026-11-02 — moved from CLEARTAIL to CLEAR when CLEARTAIL merged back into CLEAR (the budget rule now counts P0/P1 only); id and body unchanged.

## Closed (2026-12-24, tracker clean-up): moot

The min-clearance measure and its `NeedsEnclosure` refusal are gone from the crates, and the recourse text with them.
