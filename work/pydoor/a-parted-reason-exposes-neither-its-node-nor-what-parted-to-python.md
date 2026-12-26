---
id: a-parted-reason-exposes-neither-its-node-nor-what-parted-to-python
kind: issue
title: pncad-py's NotDecided names a parted floor "parted" and exposes neither its node nor what parted
status: closed
opened: 2026-12-13
closed: 2026-12-24
---


Found by the review of PR 9198 (2026-12-13). A certified range's
`NotDecided.reason` (`crates/pncad-py/src/py/range.rs`, the tag in
`src/tags.rs`) says `"parted"` for a frontier refused as
`RefusalReason::Parted { node, at }`. No getter reaches the node,
whereas the Rust facade and the viewer's sentence name it. Nor does
any getter reach `at`, which says which walk parted (choices or
checks), how (at a query's candidates, at another step, where one
walk ran out, or a check moved against the choices) and the step along
that walk. `node` was never exposed, so the gap predates PR 9198;
`at` is new there. What it wants: a getter per field the reason
carries, or a `gap:` saying why not, as the other reasons'
getters (`budget`, `predicate`) do. (BOXFINISH parted-at lane)

## Closed (2026-12-24, tracker clean-up): merged into `notdecided-names-the-bound-but-not-the-node-it-stopped-on`

The finding is carried in `notdecided-names-the-bound-but-not-the-node-it-stopped-on` under "Merged from"; one lane would do both.
