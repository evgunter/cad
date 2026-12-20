# Review A of PR 9541 at 381ac4835a

**Verdict: APPROVE-WITH-FIXES.** The fold, `distinct` and the grown piece are sound: no miscount by inspection or in about 16,000 probe trials. Three things want fixing or filing: a simple crossing the walk still refuses, one demonstrated regression against main, and an unpinned refusal arm.

## Findings
**MINOR 1 — a crossing on a box edge at the foot of one of the walk's cuts is still refused. sure, DEMONSTRATED.** Fixture: unit box, line through (1, 63/128, 0), plane normals (0.6, 0.3, 1) and (0, 1, 0) (the PR's edge fixture moved to y = EXIT_CUT): `face_roots` None; at y = 0.5 and 63/128 + 1e-9, Some(2). Probe class "edge at a cut": 150/150 and 250/250 refused. Cause: `fold_piece`'s `narrowed` gate needs the face's own Krawczyk image strictly inside the piece along the edge; a root on the piece's corner never satisfies it; the grown piece is clipped to the face. Gate removed: 250/250 count, 27 rows pass. A refusal, not a miscount; the fix minting a narrower instance of the tie it closes; silent (REACH's and fold_piece's docs say this case is held).

**MINOR 2 — one pose main counts now refuses, through `distinct`. sure, DEMONSTRATED (1 in 5,404 paired trials).** Plane × sphere circle crossing a face 1e-12 inside an edge: main Some(2), head None (fixture given). Cause: two folds isolate the same root, each enclosure 1e-6..1e-4 wide after one narrowing; neither lies in the other's plane box. With NARROWINGS = 8 it counts, plus four more refused simple edge/corner crossings. The constant's doc ("enough that two isolations ... read one inside the other's region") is false at 1. Net strongly positive (~2,200 trials refused on main now counted). Whole-boolean regression not checked.

**MINOR 3 — `distinct`'s refusal arm is pinned by no test. sure, DEMONSTRATED.** Mutants "undecided pair merged" and "undecided pair read as two" both survive all 27 rows.

**MINOR 4 — the e2e row's accepted refusal is wider than the PR body says. sure, BY-INSPECTION.** The arm stands down any of the six ops on the fat pose below 1e-10; the body says union only. Hosted CI ran the row at the default ε only; 1e-6 and 1e-12 rest on local runs.

**MINOR 5 — the filed ring-homing row near-duplicates one on main. likely, BY-INSPECTION.** `work/secttorus/a-tilted-plane-against-a-donut-refuses-ring-homing-uncrossable-at-1e-12.md` records the same stop; the new tang row does not cite it (discipline §6).

**NOTE 6 — README and module docs read as completeness. sure.** "Counted once wherever ... it falls" fails as "always counted" by MINOR 1 and 2, and near a corner whose third face has the other sign.
**NOTE 7 — `Fold.g` is not what its doc says. sure.** Midpoint of the gradient enclosure over the piece, not the gradient at the middle; harmless.
**NOTE 8 — fold reads are not charged to `EXIT_PIECES`. unsure.**

## Claims
1 holds (edge and corner folds cover 2π; G·(p(w) − c) = w exact; mean-value across sectors; `read` keeps p(W) on the cone's faces). 2 holds. 3 holds (Cauchy–Binet; 500+500 touch probes all None). 4 holds for soundness, correction: two are also read apart by region (`apart`); refusal clause untested. 5 holds. 6 holds. 7 holds for the five claimed mutations; correction: the chart joint rule is not this PR's code; three further mutants survive. 8 holds with MINOR 4. 9 fails in part (NOTE 6, 7; REACH, NARROWINGS, fold_piece docs). 10 fails at walk level (MINOR 2).

## Style (Q1–Q8 exercised)
- Q1 sure: `fold.rs` `krawczyk` is a fourth Krawczyk beside `image_with`, `four::image`, `node::krawczyk`; `meet` closure written twice, `inside`/`misses` twice, a midpoint helper three times; undisclosed.
- Q1 sure: `one_arc::NARROWINGS = 1` beside `four::NARROWINGS = 64` (loop until the meet stops shrinking): same name, same job, different rule; MINOR 2 is the cost.
- Q1/Q4 likely: ℝ⁴ keeps the tie; filed for ssiarith on main, but `work/ssiedge/the-r4-one-arc-walk-duplicates-r3s.md` now understates the drift.
- Q2 sure: `fold_piece`'s doc asserts what the gate does not ensure.
- Q3 sure: MINOR 3; the corner-touch row asserts None, which a stall also returns.
- Q5 sure: NOTE 6, 7.
- Q6 likely: near-tie evidence pinned by no row; other measured poses (through (0, 0.05, 0), (0.05, 0, 0)) not reported; cost figures unguarded.
- Q7 likely: `Region::Fold(usize, …)` indexes a parallel Vec; `face_of` rebuilds a face by float equality; `Walk.folds` a three-tuple in an Option; `fold_piece` returns Option<()>; `jacs` filter_map over a lookup that cannot fail. Q7 unsure: the census blurb grew.

## Spec deviations
Reported and filed: fat torus at 1e-12 (tang row); NaN margin (ssiarith row). Silent: edge-at-cut refusal; regression through `distinct`; the refusal arm covering six ops.

## Rubric
Idiom/structure 3; test quality 3; doc/comment honesty 3.

## Executed
27 unit rows; hosted run confirmed; eight mutants; line probe 16 classes × 150–250 × 3 seeds; circle probe 6 classes × 3 seeds against sampled truth; same probes on main's `one_arc.rs`, paired; again at NARROWINGS = 8. Not run: e2e row locally, slow set, whole booleans.
