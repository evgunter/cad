---
id: bracket-reads-decide-outside-the-decision-door-with-the-expression-in-hand
kind: issue
title: Generic kernel code decides on a value's bracket outside Decide::sign_within with the Sym in hand, so the read door does not reach it
status: parked
opened: 2026-12-06
priority: P1
cost: H
blocked_on: [a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice]
---


Found by the reach census (PR 7852). The reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`, 2026-12-06; read or swept, nothing built) holds the site lists with file and line (B-geom, B-topo, B-editor).

About 25 sign reads and the blend's about 40 bracket reads decide on
`lo`, `hi`, `told_reading().ends()` or `upper()` of a value that is
a `Sym<Interval>` over a box, outside `Decide::sign_within`:
`edge_nurbs::free_residual`; `Size::of`, `size::le_zero`,
`HalfAngle::of`; `UnitVec3::measured`, `chord`,
`bracket_within_reach`; `measured_frame`; `square_to_rounding`;
`Along::metres`; `ssi/four.rs`'s `along_side`; limb 2's
`projected::upper`; the blend's `sure` and `sure_below` (and
`battery.rs` storing `aligned` from `hi() < 0`);
`fillet_select::nearest_joint`; `arc_fillet::map_refusal`;
`transform::map_isometry`; `whole_width_len`; `far_from`;
`face_reading`; `carrier_touch`; `intersection_pieces` ordering by
`lo`; the region lane's arm floors; mate's `on_an_axis`; lever
`upper()` bounds; `value::distinct`'s key; `turn::zero` and
`aligned`; `turn_to`; `coordinates`; `box_atan2`; the slide sign;
`verbs::shell::fold_shell_error_at`'s numbers.

The unit, once the read door exists: each site reads through the door
or says why its bracket read is not a decision (a refusal's reported
number, an ordering that cannot change an answer). The gate
(`nothing-stops-a-new-reader-from-consulting-a-box-values-bracket-outside-the-read-door`)
is pinned at this list and shrinks with it. Whether this is site work
or the door made mandatory for every bracket read is the census's
open question, answered when the door's shape is in.

Signed: (BOXFINISH orchestrator)
