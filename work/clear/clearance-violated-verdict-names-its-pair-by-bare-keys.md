---
id: clearance-violated-verdict-names-its-pair-by-bare-keys
kind: issue
title: ClearanceReport's VIOLATED line and serialize's faces= print a cross-body witness pair as two bare FaceKeys
status: closed
priority: P3
cost: E
opened: 2026-10-29
closed: 2026-12-24
---


Found by CLEAR's CLEARTEXT unit (PR 5977), whose item 1 named each
face of a REFUSAL's pair by its side, and placed here by the CLEAR
orchestrator's adjudication of that PR's review: the same defect in a
verdict, which the unit's fence (refusals) left out.

`crates/editor-core/src/clearance.rs`, `ClearanceReport`:

- `render` writes `VIOLATED: {d} m between faces {a:?} and {b:?}`.
- `serialize` writes `verdict violated … faces={a:?}/{b:?}`.

`GeometryWitness::a` is a face of the first selection's body and `b`
of the second's. A `FaceKey` keys one body's arena, so a witness
between two bodies (two instances of one pattern, say) routinely
prints one key value twice for two different faces: the class
`clearance-refusal-names-one-face-twice-across-bodies` closed for the
refusals.

## Repair shape

The refusals' shape (PR 5977): name each face with its side.
`render` says the selections' bodies (the report holds no selection
today, so the door that builds it passes them, as
`ClearanceRefusal::Engine`'s `sides` does). `serialize` labels them
`first=`/`second=`, as `EngineRefusal::payload` does. That moves
every goldened violated report's `verdict` line, so it re-pins them.

## Update (2026-11-02, DOORS' `a-clearance-assertion-is-decided-by-the-sweep`)

User-facing now: a clearance assertion's verdict carries this report
(`AssertionVerdict::Clearance`), and the viewer's clearance row will
draw its pair (`work/doors/the-gui-has-no-clearance-consumer.md`).
`serialize` labels the pair's faces by side
(`faces=first:…/second:…`, through `Witness::serialize`, for `within`
and `violated` alike) and `render` says "face … of the first scope and
face … of the second". What is still open: `render` names each face by
its key and its side, not by the body or seat it is of; the pncad door
(`pncad::analysis::clearances_at_nominal`) hands the assertion id beside
the pair, from which a consumer reads the seats.

- 2026-11-02 — moved from CLEARTAIL to CLEAR when CLEARTAIL merged back into CLEAR (the budget rule now counts P0/P1 only); id and body unchanged.

## Closed (2026-12-24, tracker clean-up): merged into `engine-refusals-give-no-recourse-and-name-raw-node-ids`

Carried under `## Merged from clearance-violated-verdict-names-its-pair-by-bare-keys` in `work/clear/engine-refusals-give-no-recourse-and-name-raw-node-ids.md`.
