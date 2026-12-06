# M20-pruning — does a decided leaf's record part from its witness's with answer-only on

*(as sent 2026-12-05 23:15 UTC; tree `boxfinish/probe-switch-off`)*

M20-PRUNING (probe lane): YES. With answer-only ON, a DECIDED leaf's record parts from its witness's with no decision turned, on a driven document through the public doors, no kernel change. Tree `boxfinish/probe-switch-off` at the tip pushed before the run (test `boxfinish_m19_probe::m20_pruning`); answer-only on, form reading off, 64-leaf budget. Measured unless marked.

THE DOCUMENT: the tilted cut (unit block; a prism over the polygon (−1, lift), (2, 0.9), (2, 3), (−1, 3) slid and subtracted), then a second subtract of a pocket, x in [0.4, 0.6], from below up to a roof at y = `roof`. The slanted face's lowest point is at y0 = (2·lift + 0.9)/3 on the block's left edge, while over the pocket it stands 0.13 higher: so its box reaches down to the roof for lift below a threshold (−0.15 for roof 0.2; 0 for roof 0.3) and not above it, and the two faces are clear of each other throughout. Poses lift : half-width : roof.

| pose | certified | budget | named flip | PARTED (no turned decision) |
|---|---|---|---|---|
| −0.1 : 0.2 : 0.2 | 5 | 36 | 0 | 23 |
| −0.2 : 0.2 : 0.2 | 0 | 56 | 0 | 8 |
| −0.1 : 0.04 : 0.2 (control, threshold outside the box) | 60 | 0 | 0 | 0 |
| −0.15 : 0.05 : 0.2 (threshold at the nominal) | 0 | 39 | 12 | 13 |
| −0.1 : 0.2 : 0.3 | 1 | 63 | 0 | 0 |
| 0.0 : 0.1 : 0.3 | 0 | 34 | 14 | 16 |
| −0.25 : 0.15 : 0.2 | 7 | 47 | 1 | 9 |

69 parted leaves in all; the control, whose box does not reach a threshold, certifies whole.

WHAT PARTS (the record-diff line of each parted leaf: first differing step, and the lengths)
- `plane_eq_parallel` verdicts present in one record and absent from the other, at a Boolean node, the records then of different LENGTH: 55 leaves. At the second subtract (the pocket): the leaf's record shorter by 151 or 209 verdicts (18 leaves), or longer by 151 or 153 (10). At the FIRST subtract (the plain tilted cut, no pocket involved): shorter by 11 (11 leaves, pose 1) or longer by 7 (16 leaves, pose 6). Inferred from the shape, not traced to the function: a face pair handed to the plane comparisons in one run and pruned in the other.
- `point_in_loop_side` in the witness where the leaf has `point_in_loop_arm`, the leaf's record longer by 2: 11 leaves, at the second subtract.
- `bool_point_in_solid_edge` where the leaf has `bool_point_in_solid_advance`, longer by 1: 3 leaves, at the first subtract. This is the Boolean's own point-in-solid cast (M13b's "another ray"), which answer-only does not cover: it is in `side_at_infinity` only.

50 f64 MEMBER REBUILDS PER PARTED LEAF, against the witness's vector. Two kinds:
- (A) NO member equals the witness, 62 leaves: every `plane_eq_parallel` leaf (55), 4 of the `point_in_loop` ones, 2 of the `advance` ones, and 1 with 33 of 50 equal. Here the f64 members' own records part from the witness's: the pruning test's outcome changes with the parameter at f64 too, with no decision turned and (inferred) no change of the body. The leaf is right to refuse; it cannot name why.
- (B) ALL 50 members equal the witness, 7 leaves: 6 `point_in_loop_side` / `_arm` (poses 2 and 7) and 1 `bool_point_in_solid_edge` / `_advance` (pose 1). Here every member's record is the witness's and only the BOX's differs: the leaf examines what no member examines. This is the shape PR 7700's panic would fire on with every member agreeing with the witness.
- The Budget leaves show the same split by members (e.g. pose 1: 18 leaves all 50 equal, 18 none equal), so the member records change inside these boxes at about the threshold; the named flips' members all differ.

SO, for PR 7700: a parted leaf is NOT always a kernel defect in the sense of a wrong reading. Answer-only removes the side reader's route from the record; the Boolean's pair walk and its own point-in-solid cast still put a route on it (which pairs were examined, which arm of `point_in_loop`, which ray), and that route changes with the box and, in kind (A), with the member.

NOT MEASURED: which function prunes (the diff names the predicates and the step, not the caller); the same poses with the form or the affine reading on; whether the body's topology is identical across kind (A)'s threshold (I infer it is: the faces are clear by 0.13). The run took 24 minutes; with the build and the tabulation the cap of an hour was overrun by about ten minutes.

NEXT, as you ordered at 22:46: (1) the f64 rebuild of the one new flip region on `the_unresolved_budget_is_refused_mass_plus_tail`; (2) A1 / A3 leaf time on the tour and the cut with the observe overhead off (a lean answering path is written, and an option to ask the reading BEFORE the ladder, since today's switch asks it after the ladder has climbed and failed); then M22d and the report. M22e dropped as told.
