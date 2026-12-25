# Reviewer B — PR 10814, the merge at e91abdc8244

## Verdict: APPROVE-WITH-FIXES
The resolution is right in all three files and the kernel reads as before. But **the merge commit turns one of the branch's own rows red**, and that has to be fixed first. No hosted test shows it: the PR is a draft, so `gate ok` ran nothing.

## Findings

**1. MAJOR as a blocker, not as a kernel fault. DEMONSTRATED, sure. `ray_order::tests::corners_share_what_their_sweeps_do` fails, every run, at ε 1e-9, 1e-6 and 1.37e-12.**
`ray_order.rs:371`: rays [1.1472, 0.1, 5.3360, 3.2416], left `None`, right `Some(true)`.
- Cause: to make the row faster, the merge commit cut `angles()` from eight steps a turn to six. Steps of 60° put pairs exactly on the row's own bounds, 60° and 120°. With `most = 2π/3`, three rays that split the turn evenly can each be called "opposite" to the others, by rounding, and that is no order.
- The kernel is not at fault. `Round(None)` needs both a cosine proved under −½ and no side proved past a half; at 120° the sine is 0.87, so `Leaving::of` names a side.
- A step count that lands on no multiple of 60° mends it. Seven would do, or the old eight, which took 203 to 234 ms here.

**2. NOTE, sure. The PR body is still behind:** "one of five things", "within thirty degrees of the opposite way", the mutant count, and Verification on `0823ae6b0f`.

**3. NOTE. Main has moved on:** a trial merge with it now conflicts in `docs/predicate-dimension-audit.md` only.

## 1. Both meanings kept: yes
- **`boolean/overlap.rs`** (PR 10872): `piece_meets` keeps main's ladder (points, edges, area), raises before it refuses, and leaves a line region before any corner is read. Inside an edge it asks `touch_arc::reads` with this branch's two courses. Against main the file differs only by those, so nothing was lost or doubled.
- **`census.rs`**: this branch's `Leaving` stands whole. PR 10752 had mended the parameter of a *divided straight edge's* middle in the code that this branch removed. The meaning is kept: `face_cone` and `Course::of_edge` both take the parameter from `carrier_read`, and so does the overlap's `edge_span`. Main's row for it, `a_divided_edges_midpoint_answers_as_the_touch`, is there and green.
- **`touch_arc.rs`**: main changed one doc link. It is kept, in this branch's wording.
- **PR 10818** touches none of these places in a way that meets this change.
- No caller is left on a reading that the branch retired (`says`, `touch_answers`, `ProbeAt`, `OVERLAP_CORNER`, the middle's doors). Tracker rows still name `piece_witness`, which main renamed; that is main's.

## 2. The four small items
| | |
|---|---|
| the boxed row over the bar | **in, right**: 49 to 76 ms alone, was 392 to 572. It keeps the pose that denied, with that member named. It has fewer draws; I did not replant the fault on this head |
| the conflict with main | **in** |
| one edge met at both ends | **in, right**: by its directions, and `Open` where the two leave nearly alike. The row covers both |
| the PR body | **not in** (finding 2) |

The other row to time, `corners_share_what_their_sweeps_do`, stops at 18 to 22 ms because it fails. That is no timing.

## 3. The surveys on the merged head
- **f64 corners**: 48 seeds of 150 draws, three ε, three tightnesses. The counts are the same in every seed as at 9e9046a68c0. 0 wrong, and no answer depends on the order of the faces.
- **Boxes near the bounds**: 40,000 at ε 1e-9 and 1.37e-12. 20,439 answered, **0 denied**.
- **The distance at the first end**: 1,500 draws, no wrong side.

## What else I ran
- `arc_interiors`, `ray_order`, the overlap rows and on-vertex, at three ε: 61 of 62 at each, the one red being finding 1.
- The slow rows of this change: green.
- Census rows by module (same side, self touch, undecided pairs, touch beside its carrier, curved, in plane, run sheets, pierce): green at 1e-9.

Probes: `review/10814-X-merge`. Its commits add only my test module and make one test helper visible to it.

## Not checked
The rest of the merge outside these files, `editor-core`'s naming rows that read `region_meeting`, sweep, geom-brep's rows on the merged head, 