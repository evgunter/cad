---
id: the-operand-gate-reads-two-faces-one-plane-over-the-edge-they-share
kind: issue
title: The boolean's operand gate reads two plane faces as one plane over the ball of the edge they share, and refuses NonMaximalFaces on a valid finished body whose two faces stand 50ε to 90ε apart
status: closed
opened: 2026-12-01
closed: 2026-12-24
priority: P1
cost: M
---


Found by the second review of PR 7931 (ONEROUND's `a-whole-face-verdict-is-minted-only-from-the-face`), its MAJOR-1; beside that diff, not introduced by it (base and head read alike). Filed here because SPLITDOOR's charter is boolean shapes that refuse where a uniform reading would build, and this is a valid operand refused at the door. It was pinned by a sweep row whose 1-high poses a repair turns red.

**The reading.** `crates/topo/src/boolean/reduce.rs:755-848` (`gate_maximal_faces`). For each edge with two plane faces it builds the ball about the edge's start that holds the edge (`reduce.rs:798-819`) and hands that extent to `geom_brep::oriented_plane_eq` (`reduce.rs:821`). A Zero is `BooleanError::NonMaximalFaces` ("a pair the producing op should have merged"); in band it is `CoplanarNeighbours` or the plane rung's escalation.

The verdict is used over the two faces: it says they are one face left unmerged. Its lever is the length of the edge they share. A turn of one face against the other about that edge displaces a face by the turn times its depth away from the edge, which the edge's length says nothing about. The face-pair door (`boolean::carrier_pair_decided`), which the merge reads, levers the same pair over the ball of both faces.

**The body.** Through the public doors only: the profile `(0,0) (100,δ) (200,0) (200,50) (0,50)` with `δ = k·ε·50`, extruded by `sweep::extrude`, finished, then united with a brick 100 away so that only the operand gates run. The two walls under the mid-side vertex are each 100 long, turn `k·ε` about the edge they share, and stand `100·k·ε` apart at their far ends. At ε = 1e-9, and the same at 1e-12 (the reviewer's probe `review2_two_walls_hinged_on_a_short_edge_through_the_doors`, outputs on `oneround/whole-face-verdicts-review-2` under `analysis/oneround/whole-face-verdicts/review2/out/hinged-walls-real-doors-head-*.txt`):

| k | walls apart at their far ends | extruded 1 high (shared edge 1 long) | extruded 100 high (shared edge 100 long) |
|---|---|---|---|
| 0 | 0 | 6 faces (the walls are one), union answers | 6 faces, union answers |
| 0.05 | 5ε | the profile refuses (in band) | the profile refuses |
| ±0.5 | 50ε | 7 faces, finished; `NonMaximalFaces { edge 7 }` | 7 faces, finished; union answers |
| 0.9 | 90ε | 7 faces, finished; `NonMaximalFaces` | union answers |
| 2 | 200ε | 7 faces, finished; `Escalated { Neighbours(Parallel) }` (in band at 2ε) | union answers |
| 5 | 500ε | 7 faces, finished; `Escalated { Neighbours(Parallel) }` (in band at 5ε) | union answers |
| 50 | 5000ε | union answers | union answers |

On every finished row the face-pair door reads every pair of the body's faces apart. So the finish keeps the two walls as two faces, the merge would not merge them, and the operand gate refuses the body as un-merged. No door can repair that body: there is nothing to merge. Whether a valid body is a legal operand turns on how tall it was extruded.

**Wanted.** The gate's one-plane reading levered over what it is used over, the two faces (the face-pair door's ball, or the door itself), so that it agrees with the merge it polices. The 2ε and 5ε rows' in-band refusals at the edge's lever go with it. Whether a definite sign at the pair's ball is sound is `work/lever/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`'s question, not this row's.

**On main at `eb01dbd02` the body answers (2026-12-04).** Merging main into PR 7931's branch turned the pin red: k = 0.5, extruded 1 high, the union with the far brick returns `Ok`. Main's `a07670a5d` ("gate fixtures read the pair's reach") made the gate tier 3's check 12, the merge's own reading over the pair's ball (`merge_faces::unmerged_pairs`, `planes_continue` over `carrier_pair::pair_extent`), and no public boolean door asks it of a finished operand. The row is now the answer: `crates/sweep/tests/two_walls_hinged_on_a_short_edge_are_an_operand_whatever_the_edges_length.rs` asserts the union answers at both heights for k = 0.5, -0.5, 0.9, red where the reading is levered at the edge. Not re-run: the table's k = 2 and k = 5 lines.

## Closed (2026-12-24, tracker clean-up): fixed

The gate (`gate_maximal_faces`, `crates/topo/src/boolean/reduce.rs`) reads `merge_faces::unmerged_pairs`, so it asks of two neighbours what the merge asks. `crates/sweep/tests/two_walls_hinged_on_a_short_edge_*.rs` pins the hinged walls at k = ±0.5 and 0.9. The k = 2 and 5 poses were not re-run for this closure.
