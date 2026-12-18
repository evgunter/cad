---
id: a-conic-arc-starting-on-a-torus-beside-a-crossing-reads-no-meeting
kind: issue
title: a conic arc that starts on a torus, just past a shallow crossing, reads no meeting
status: closed
opened: 2026-12-12
priority: P0
cost: M
closed: 2026-12-17
pr: 9508
---


Filed by the ONEROUND orchestrator, 2026-12-12, from the conic-walk fork's edge rows (`[ev]` PR 9001). Both of that fork's designers read it as main's defect; neither designed a fix.

## The finding

`geom_brep::curve_face::cross` answers "no meeting" for a circle's arc against a torus when the arc starts within ε of the surface and the true crossing lies just before the arc's start.

C5 (`crates/geom-brep/README.md`) defines a stretch as a longest interval of a span nowhere definitely off the other object, and says a stretch holding exactly one meeting is reported as that meeting and one holding none escalates; its end rule (PR 7887, Ev's "sounds good!" of 2026-11-30; module doc of `crates/geom-brep/src/curve_pair/span.rs`, "The end rule", home `Span::place_root`) says a root joined to a span end by a run everywhere decided on the other object is that end's meeting, whichever side of the end it lies on. An arc whose end stands on the surface is therefore owed a meeting at that end, or a refusal where the reader cannot decide it, and never "no meeting".

## Measured (the lane's figures, not re-run here)

864 arcs that start within 1e-5 m of a shallow crossing of a circle with a torus (`oneround/conic-distance-walk-wip-alt-probe` @ `4f7509ecc`, `r8/edge_main_pos.tsv`; main is `7e37b47ce`). Among arcs starting past the crossing with the start within ε of the surface (at most 0.103 ε on the rows measured):

- main answers a meeting at the arc's start on 84;
- main answers "no meeting" on 98: on R 100 / r 0.01, R 300 / r 299.99, R 100 / r 99.9 and R 1 / r 0.25, the crossing 1e2 to 1e7 ε before the start;
- main refuses 109.

A further 17 rows have the start in the band's gap (between ε and Kε) and main answers "no meeting"; whether C5's "a stretch holding no meeting escalates" reads against those is a question for whoever takes the row.

The harness's own oracle counts roots strictly inside the arc, so it scores these "no meeting" answers as right; judged by C5 they are not.

## Confirmed on 24 of the 98, the other 74 not traced

The conic-walk lane traced the 24 rows where the recommended state's answer differs from main's (its figures, main at `7e37b47ce`; traces `edge_{main,LDF}_why.tsv` on `oneround/conic-distance-walk-wip-alt-probe`): `carrier_distance::run_on(surface, carrier, (root, start), band)` is true on all 24, the runs at most 1e-5 m long and the start within 0.103 ε of the surface, so the end rule owes each a meeting at its start. On 22 of them main's own walk refuses the root that lies just before the arc's start by its root-slack meter (`Unsettled::Meter`), over a window wholly before the start, which `place` drops: main's "no meeting" is a refused root out of the arc's sight, not a reading that no meeting is owed. On the 74 rows both main and that state answer "none"; nobody has traced them.

## What the conic-walk unit does to it

The unit's recommended state (PR 9001) answers the end meeting on 22 of the 98, refuses 2, and leaves 74 as main has them: the defect is in the reading of a span's ends, not in the walk's root step, and that unit neither fixes nor worsens the 74.

## 2026-12-17: closed by PR 9508 (SPLICE lane I)

All 98 rows, and the 17 gap-band rows, follow one mechanism: a `circle_torus_sub_root_slack` window wholly before the start, which `on_span` drops. No row has a settled root there.

`cross::place_past` now reads such a located root by the end rule, at the root and at both ends of its slack: on the battery, 85 of the 98 answer the start's meeting.

The rest is not closed. 13 of the 98 still answer "no meeting", and so do the reviewers' further instances (at ε 1e-9 as well as 1e-12). In each, the run certificate runs out of its budget and reads the root past. They are the same C5 violation, carried at P0 by `an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out`. The 17 gap-band rows are unchanged, and their question rides on that row too.
