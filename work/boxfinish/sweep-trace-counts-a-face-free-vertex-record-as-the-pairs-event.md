---
id: sweep-trace-counts-a-face-free-vertex-record-as-the-pairs-event
kind: issue
title: The sweep trace counts a face-free vertex record as the (edge, face) pair's event, so the pruning superset check flags pairs whose boxes never meet
status: closed
opened: 2026-10-01
priority: P4
cost: E
closed: 2026-12-26
pr: 11247
---

Found by TANG's circle × cylinder crossing cell (branch
`tang/circle-cylinder-crossing`), on the one corpus pair of
`crates/sweep/tests/n3r1_prune.rs` the cell let through the sweep.

## The finding

`sweep_direction` (`crates/topo/src/boolean/reduce.rs`) pushes
`(edge, face)` onto `SweepPairs::accepted` whenever `curved_face_arm`
returns anything but `CurvedEvent::None`. One way an arm returns
`Recorded` is face-free: `vertex_on_curved_face`, finding the endpoint
definitely outside this face's trim, still looks the point up among
ALL of `y`'s vertices and records a v-v contact on a hit — by its own
comment "the SAME record the holding face's pair produces (the
accumulator dedups)". So the trace attributes that record to every
face on the carrier, including faces the edge's box never meets.

The realized sweep prunes those pairs (their boxes are disjoint, with a
gap of order the face's own size) and loses no contact, because the
record is a duplicate. But the pruning comparators read `accepted` as
"events box pruning must not lose", so they flag them.

## Measured

`three_arc_cylinder` at the origin against the same shifted 0.3 in `x`
(`n3r1_prune`'s "cylinder x cylinder shifted 0.3"). Each rim arc
pierces the partner wall at a rim point (`OnEdge`, which splits the
partner's rim and records the v-v). The pierced arc's two fragments
then each take `Recorded` against all three partner wall faces in the
idealized walk — the two non-holding thirds through the face-free
lookup. The realized walk examines only the holding faces, so 16
idealized-accepted pairs (4 in A → B, 12 in B → A) are unexamined. With
the pad raised to 10 the realized trace equals the idealized one
exactly. With the pad at 0.05 the A → B loss falls from 4 to 2, which is
the gap between the fragment's box and the wall third's box.

The row pins that 16 as a named exemption (`FACE_FREE_RECORDS`), so
this item has a red-able witness.

## What would close it

Make the trace's `accepted` mean a FACE-BOUND event: a pierce, a split,
or a record this face's own trim placed. That is either a separate
`Placement` (and `CurvedEvent`) for the face-free hit, or the face-free
lookup moved out of the per-face arm into one per-vertex pass. Then
drop the exemption. Whichever is chosen, `Placement::declared` and
`undeclared_no_interior` decide on `Recorded` today and must keep
deciding the same way.

## Measured again, 2026-10-06: the witness reads 0

The sweep's curved arm now reads a narrow phase behind its tree
(`boolean::separating::apart`, on
`reach/operand-gate-separating-direction`): an edge, or either face it
lies on, certified apart from a curved face along a direction that
turns with the operands is not dispatched, in either strategy. The 16
face-free records were all against wall thirds parted from the
fragment that way, so the idealized walk no longer makes them, and
`FACE_FREE_RECORDS` is empty. The defect stands: `accepted` still
counts a face-free record wherever the narrow phase does not part the
pair (a fragment whose reach comes within two pads of a non-holding
face), and this item no longer has a corpus witness that reds.

With the list empty, `n3r1_prune.rs` drops `FACE_FREE_RECORDS` and its
filter (PR 4122's last fix pass), and the row asserts that no accepted
pair goes unexamined. A face-free record against a pair the tree
prunes reds it again, so a new witness is a non-empty exemption to
restore here, not a silent pass.

Moved from HONESPLIT to CLEAVETAIL on 2026-11-20, by `git mv`, when HONESPLIT merged into CLEAVETAIL: HONESPLIT held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CLEAVETAIL carries.

Moved from CLEAVETAIL to BOXFINISH on 2026-12-26, by `git mv`: a leaf came to rest on the event.

**Closed as it says above, by the first way.** An end at a vertex that another face of `y` holds is a
placement and an event of its own (`Placement::FaceFree`, `CurvedEvent::FaceFree`), and the trace does not
accept it. `Placement::declared` and `undeclared_no_interior` refuse, record and defer where they did. The
event says too whether the pair is clear: the trim certifies the end off this face, and the rest of the edge
was read clear of it. That is what makes the same pair with no record no event.

Measured at `f64`, over 550 random Booleans, on the pairs that the separating test parts, each read whole all
the same: 167 end at a vertex of another face, all of them read clear, and none reads as sharing a point.
Before, each of those was `Recorded`.
