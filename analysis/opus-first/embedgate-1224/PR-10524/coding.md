# Blind coding, PR 10524

## Findings table

"ungraded" = the report makes the point only in its rulings or style section, with no grade. A dash = not raised.
"Demonstrated" = run, mutant, or measured/computed value; "read" = by inspection.

| # | Finding | A | B | A: how | B: how | Side |
|---|---|---|---|---|---|---|
| 1 | Past the depth floor, a refusal hides the decision budget that stopped it (`clearance.rs:3690`, `:3964`) | MINOR (1) | MINOR (2) | demonstrated | demonstrated | bilateral |
| 2 | Same-solid `FaceFaceTangent` assertion at three poses dropped (`face_face_touch.rs:1447`), not tracked as owed | MINOR (3) | MINOR (7) | read | read | bilateral |
| 3 | Stray `analysis/oneround/line-foot/battery/Cargo.lock` | MINOR (4) | MINOR (6) | read | read | bilateral |
| 4 | `leaves_rim` changed contract, undisclosed (rate read by size, not by decided sign) | NOTE (6) | NOTE (8) | read | demonstrated (mutant survives) | bilateral |
| 5 | Edge-face overlap hand-over unguarded in the topo rows run (always-recorded mutant survives) | ungraded (ruling 1) | NOTE (9) | demonstrated | demonstrated | bilateral |
| 6 | `closed_line_at` premise ("ends are one vertex") now false for tied ends, no guard | MINOR (2) | - | read | - | A-only |
| 7 | `Coincidences::holds` means more than its reader assumes; `EdgeAlongFaceUnread` could go unsaid | NOTE (5) | - | read | - | A-only |
| 8 | Sphere's straight corner is not asked for a decided lean; may split far past the floor before refusing | NOTE (7) | - | read | - | A-only |
| 9 | Stale comment at `:14030` on the line-and-curve quadrant's carriers | NOTE (8) | - | read | - | A-only |
| 10 | `TieReads` has three pair readers under two corner readings; the filed row covers only the top level | ungraded (Q1) | - | read | - | A-only |
| 11 | `InCorner::Settled` stands for four causes, all treated as "outside" | ungraded (Q7) | - | read | - | A-only |
| 12 | Six slow rows red, undisclosed, not in `reds.tsv` | - | MAJOR (1) | - | demonstrated | B-only |
| 13 | `crates/topo/README.md:839` false: pairs are not the only bound on work | - | MINOR (3) | - | read | B-only |
| 14 | Trim closure / `past_line` may read a tied edge on another edge's carrier (`clearance.rs:7929`) | - | MINOR (4) | - | read (instrumented; no row reached it) | B-only |
| 15 | "8.3 ε off a face" is wrong (`props.rs:4797`, PR body) | - | MINOR (5) | - | demonstrated (computed) | B-only |
| 16 | `leaves_rim` spells out by hand what `LensVertex::parting` / `parts_toward` do | - | ungraded (Q1) | - | read | B-only |
| 17 | Two refusal orders decide a planar self-crossing's name; rows pin it one at a time | - | ungraded (Q6) | - | read | B-only |

Coding choices:
- Sub-points stay inside their numbered finding. In row 1: A's "`floor_refusal` outlives its pair" (read) and B's false comment at `:3671-3674` (read), each raised by that report only. In row 2: B's "the recorded bridge is missing from the body's table". In row 12: the stale pin and the main rows whose bodies the gate refuses.
- Style points that restate a numbered finding are not counted again: A's Q4 and Q6, B's Q2/Q4.
- Not counted: A's remark that `rim_tangent_loft.rs` is missing from the dispatch list (a gap in the brief, not in the change), and A's unchecked `past_line` against tied vertex classes (names the area of row 14, but no fault).
- Rows 10, 11 and 17 are the weakest inclusions: design criticism rather than a demonstrated fault.

## Contradictions

1. **Mergeable or not.** A: "APPROVE-WITH-FIXES", worst fault MINOR. B: "NOT-MERGEABLE-AS-IS", blocked by the MAJOR in row 12. A lists "any run of `sweep`" and the PR body's "red and green lists" as not checked, so it does not deny the red rows.
2. **`Coincidences::holds` (row 7).** A: it "means more than its reader assumes", since main's loop arm hands on `EdgeEdgeOverlap` before `edge_in_corner` reads it. B: it "runs before check 9's touches are added, so its meaning is unchanged".
3. **The hair's distance (row 15).** A: "The refusal is right, since 8.3ε is inside the band." B: "'8.3 ε off a face' is wrong"; the apex stands 1.16 ε off, and 8.326e-9 is an upper bound. Both call the refusal right.
4. **Where the edge-face hand-over is pinned (row 5).** A: "the pins are in `tier3_tests.rs` and `step-import`, which I did not run." B: the mutants survive `tier3_tests`; by reading, only `step-import`'s `a_blade_over_a_floor` pins it.
5. **The filed issue on the two corner readings (row 10; a mild tension).** A: "The filed table matches the code", but "The filed row covers the top level only." B: "The filed issue is accurate."

Grades: no finding graded by both has different grades. Row 5 is ungraded in A and NOTE in B.

## Ratings

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | NOT-MERGEABLE-AS-IS |
| Idiom and structure | 4 | 4 |
| Test quality | 4 | 3 |
| Honesty of docs and comments | 4 | 3 |

## Counts

- Distinct: 17. Bilateral: 5. A-only: 6. B-only: 6.
- A: 0 MAJOR, 4 MINOR, 4 NOTE, 3 ungraded (11 = 5 + 6).
- B: 1 MAJOR, 6 MINOR, 2 NOTE, 2 ungraded (11 = 5 + 6).
- Demonstrated MAJORs raised by one report only: A 0, B 1.
