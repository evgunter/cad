---
id: the-rim-routings-sense-guard-has-no-finished-fixture
kind: issue
title: The rim routing's second-sense guard has no finished fixture: its row reversed a torus's walls, which the at-rest gate refuses
status: closed
opened: 2026-10-03
closed: 2026-12-24
priority: P3
cost: M
refs: [3987]
---


Found by REACH's `boolean-door-adopts-the-finished-body-type` (the
boolean door takes finished operands).

`route_rim` (`crates/topo/src/boolean/mod.rs`, the glue door's rim routing) hands
`classify_shared_rim` one sense bit per declared face: two adjacent
`bool`s, so a call site passing the first face's bit twice compiles.
`sweep/tests/mate7a_torus_rest.rs`'s
`the_rim_routing_reads_the_second_faces_sense_and_not_the_firsts`
guarded that by reversing the outer torus's walls with
`Body::set_face_sense`. Those walls then face inward, and the body is not
a finished body: `AtRestBody::validate` refuses `CurvedSenseInverted` on
exactly the reversed walls, which the row now pins. So no row guards
the transposition.

What closes it: a finished fixture whose two rim faces carry different
sense bits with correct outward normals (a torus charted the other way,
its sense `false`), through `union_with` with the `Tangent` claim, so a
door reading the first bit twice answers wrong; or a unit row on
`classify_shared_rim`'s caller inside `topo`.

## Re-pointed from the D10 hold (2026-10-08)

Waits on `intent-stage4-is-built`, not on the whole program: the guard is on verify_tangent_declaration → classify_shared_rim, the declared-Tangent door stage 4 retires. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Released by stage 4 F (2026-10-11)

Stage 4 F (`declared-pairs-retire`) retired every boolean declaration: no author can declare a pair, the glue is what the margins decide, and the declare offer, the flush detector and the carried declarations are gone. What this row waited on has fired; re-read it against that tree.

Moved from TANGTAIL to TANG on 2026-11-20, by `git mv`, when TANGTAIL merged into TANG: TANGTAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one TANG carries.

## Closed (2026-12-24, tracker clean-up): moot

The hazard named, two adjacent `bool`s, is gone. `rim_wedge::classify_shared_rim` takes one `SideFace { surface, sense }` per face, and its caller `rim_routing` takes one `(body, face, surface, sense)` tuple per operand. The declared-`Tangent` door the proposed fixture would have gone through is retired. The doc of `mate7a_torus_rest.rs`'s `the_rim_routing_reads_the_second_faces_sense_and_not_the_firsts` still describes the old signature and cites this row.
