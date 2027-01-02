# SECT — the log

## 2026-10-10 — opened

Opened by JOIN's orchestrator at JOIN's close (Ev approved the plan in
chat on 2026-10-10; `docs/doc-ledger/join-leaves-the-tracker.md`). Its
charter is the section-first join Ev ratified in `[ev]` PR 4313 (fork
row 100), whose build was gated on INTENT stage 4's PR A; PR 4364
merged 2026-10-09T21:06Z, so the track is startable.

Ten rows moved from `work/join/` by `git mv`, ids and bodies unchanged:
the cylinder × sphere lane and tangency rows, the skew-cylinder and
torus frames, the one-site and along-edge rings, the in-band axis
offset, and three order and margin rows. Two unpriced rows were priced
at the move. SECT owns the curved section-frame and lane rows outright:
no per-pair stopgap lane is built elsewhere. Rows dispatchable: 10, for
31 points against a budget of 31.
— (JOIN orchestrator)

- 2026-10-14 — `closed-in-face-section-loop-has-one-site` closed by PATHS on `paths/in-face-section-self-loop` (`one_site_segments`: the wrap crossing and the closed-edge arm in one owner). (PATHS)

- 2026-10-14 — #5159's fix pass files two rows here: `a-closed-edge-lying-in-a-cone-cylinder-or-torus-face-has-no-join-arm` (P1, the one-site arm's residue; refused today at the crossing layer) and `a-closed-edges-germ-read-on-a-planar-face-would-take-the-placeholder-chord` (P3, the PR's disclosed blind spot, unreached). `RimSide::of` is now the one table of pierced faces the join and `join_lone_ring` read. (PATHS)

- 2026-10-25 — **Re-cut (refold approved in chat):** in, `the-lilys-stem-and-arch-walls-have-no-certificate-arm` from ORBIT (P0, lily wall 1) and `c5-plane-torus-cone-cylinder-arms` from GERM (P1), beside the torus frame (P0, teapot wall 2); `cylinder-sphere-germ-pair-has-no-join-lane` to P0 as the section object every P0 here is built on; `in-band-axis-offset-…` to P1 as it rides with step 1. Out, the six P2/P3 rows to SECTTAIL on the priority seam. Budget 36 (`program.md` says why). SPLICE, opened the same day, needs this track's rung-3 arm for klein wall 3 and teapot wall 3.

## 2026-10-25 — a row filed by SPLICE

(SPLICE orchestrator) Filed `a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm`
(P0 H, design open, parked on step 1 and on SPLICE's gate deletion): the
rung-3 arm that klein wall 3 and teapot wall 3 need. Step 4 of this
plan mentioned it only as a sentence. Agreed in chat that SECT should
get its own orchestrator rather than SPLICE taking these rows.

## 2026-10-27 — picked up

(SECT orchestrator) Track claimed, status `ready` → `active`. INTENT E
(`booleans-glue-on-zero`) closed 2026-10-10, so the section door's
coincidence seam the plan names is no longer a wait: E's record exists
and moves to the door with the frame's retirement. First dispatches:

- **Step 1's open choices to the designer pair** (one Opus, one Fable,
  `docs/prompts/designer.md`): the section object's type and home, its
  certificate's rung per kind pair, and the door's coincidence/tangency
  seam with E's record, as the brief for
  `cylinder-sphere-germ-pair-has-no-join-lane` (and its two riders)
  finds them open. Converged and inside fork row 100 → the brief is
  written from it; a split → an `[ev]` PR.
- **`the-lilys-stem-and-arch-walls-have-no-certificate-arm`** (P0 M) to
  an implementer now: a section-certificate arm in `section_cert.rs`,
  which does not wait on the section object. Review tier: single FULL
  (a certificate deciding a pair clear is a soundness claim a read
  cannot believe on its own).

- 2026-10-27 — **C5 torus survey** (read-only lane). Every torus pair but
  plane × torus is `Rung::General`, `implemented: false` at `route`
  (`geom_brep::intersect`), "blocked on the torus's exact meters
  conversion"; the section certificate (`section_cert` `torus_pair`)
  already classifies every torus × sphere pose and the coaxial,
  parallel and square torus × cylinder poses, so the certificate runs
  ahead of C5. The block is real in code (`ssi/certify.rs`
  `composite_form` refuses a torus; so does `ssi/enclose.rs`
  `implicit_enclosure`, which exhaustiveness reads), but its stated
  reason ("certification arithmetic does not take a root") is stale:
  `Certification::sqrt` exists. **Teapot wall 2's critical path is
  therefore CHARTTAIL's `torus-certificate-runs-root-free-through-its-quartic`**
  (P2 H, designed in fork row 30, waits on no ruling) plus a torus SSI
  door; by the blocker-inherits-the-band rule it is P0 work. Whether
  SECT claims it (budget) or it is re-banded in place is decided once
  step 1's design is in, since the section object fixes how C5's torus
  arms are read. Teapot's pose: torus axis +z square to the pot's +y,
  through neither centre (no closed form). Lily's: parallel axes in
  one plane, offset `R₁ − R₂`, spines internally tangent at the fork,
  so "clear" holds only within the faces' windows (sent to the lily lane).

- 2026-10-27 — **Step 1's design converged.** The two designers (blinding
  record on `analysis/design-fork/the-section-object`) reached one final
  state inside fork row 100: a section value in `geom_brep`, built by the
  only kind dispatch, and a per-operation table in `topo::boolean` read
  by the glue records, the guard, the germ mint and the join. They
  differed only in sequencing. One kept the cs frames reading the table
  until step 3; the other retires them in 1a through foot-parameter
  matching. I took the retirement: it removes two of the five offset
  computations and is what the pinned matcher test exercises. No `[ev]`
  PR, and no fork-log row, since nothing went to Ev. Both designers
  proposed re-wording the ratified row ("once per surface pair"; name
  `section_cert::classify` under "kind dispatch only in C5"). I read both
  as elaborations of row 100, not changes to it, and wrote them into the
  1a row. Step 1 is split:
  `the-section-of-a-surface-pair-is-one-object` (1a, P0 H, dispatched,
  dual concurrent review) and the lane row as 1b, parked on it. The two
  riders ride 1a. `in-band-…` is decided: escalate. The tangency row now
  counts five offset computations.

- 2026-10-27 — **`the-lilys-stem-and-arch-walls-have-no-certificate-arm` closed** by PR 5869 (`torus_parallel_torus`, the general parallel-axis tori arm): lily wall 1 builds, both union orders one shell at the Pappus volume, ∩ and the differences too. Review: single FULL (a certified-clear verdict is a soundness claim), APPROVE-WITH-FIXES, no MAJOR; soundness held under a 1,100-pose fuzz against an independent chart trace; the fix pass landed the reviewer's two rows, stated the bare-margin invariants at their sites, moved the chart trace into `search_kit` and the decided insertion sort into `splitting::order`, and filed `circle-pair-crossing-is-spelled-three-times` (P1 E) here and three P2/P3 rows on SECTTAIL. Merged over an inherited red (`demos (tour + wild)`, the tour gallery's chain scene, #5853's), filed on ATREST as `the-tour-gallery-pin-reads-the-chains-old-could-not-look-count`.

- 2026-10-27 — **Claimed `torus-certificate-runs-root-free-through-its-quartic`** from CHARTTAIL, re-banded P0 (teapot wall 2 waits on it). Dispatched to an implementer on `sect/torus-certificate`. Review: single FULL, because the arms are certificate soundness and a read cannot carry the bound. It goes to a dual if the diff reaches the shared composite machinery beyond the torus arms. First route pair: sphere × torus.

- 2026-10-28 — **Step 1a merges** (PR 5872, `the-section-of-a-surface-pair-is-one-object` and both riders closed; 1b, `cylinder-sphere-germ-pair-has-no-join-lane`, is open). Review: dual concurrent (H), both APPROVE-WITH-FIXES, 0 MAJOR. Both reviewers ran as remote cloud sessions because local disk could not hold two builds. Row `docs/dual-review-log/rows/PR-5872.md`. The fix pass is in that row. My delta read caught a foot cache keyed by bare `HalfEdgeKey` across both operands' arenas. It is unreachable today, now keyed `{side, he, pair}` and pinned by a red-first probe. **Classes** recorded for later steps:
  - a cache or table keyed by an arena key must name its body;
  - the cs march near the node costs seconds and refuses by budget (`a-cylinder-sphere-march-near-its-node-costs-seconds-…`);
  - C5's kind dispatch is spelled in `route`, `route_pose`, `serves` and the value (`the-c5-kind-dispatch-is-spelled-twice`).

  Rows filed by the lane: those two, `section-arms-off-the-value-read-radii-unguarded`, and `the-recording-scalar-has-no-ssi-lane` (P3).

- 2026-10-28 — **`torus-certificate-runs-root-free-through-its-quartic` closed** by PR 5886. The torus arms of `implicit_enclosure`, `implicit_gradient_enclosure` and limb 2 use the root-free mean-value form of `g = F/(4rA)`, chosen on the measurement: the quartic as written overran the 200k cell budget, and the factored √ form was about 2× worse on a tilted axis. `sphere_torus_ssi` is retired first: both teapot spheres meet the handle torus in two certified loops in both orders, and `route` answers sphere × torus at rung 3. Teapot wall 2 still stops at the join's germ frame, which is the section object's work.
  - **Review:** single FULL, APPROVE-WITH-FIXES, one MINOR (executed). The break floor was unsound for `A < 0` on a spindle torus, and was reachable because the door skipped the ring check `route_pose` makes. The fix floors at 0 unless `A > 0`; the ring check now sits at the door and at the edge certificate (`SsiError::DegenerateTorus`). Soundness held under 20k adversarial boxes and 600 carriers, and every too-loose mutation went red.
  - **Merge:** main was merged over step 1a. Cylinder × sphere keeps its decided pose, and both march through the shared `implicit_pair_r3`.
  - **Rows filed:** cylinder × torus and torus × torus at rung 3 (P0: the torus germ frame row waits on both); cone × torus and tilted plane × torus (P2); and SPIRICARM's spline-trimmed torus volume lane.
  - **Class:** a door's contract must equal its route's (the ring check lived in `route_pose` only).
- 2026-10-28 — **Step 1b dispatched** (`cylinder-sphere-germ-pair-has-no-join-lane`, branch `sect/cylinder-sphere-chord`). The lane is a section datum per side, from the table. The chord is a sub-arc of the carried component, with `Pcurve::Projected` and `analytic_rung3` at the edge door. Island closure uses one reader (`path_island_winding`), gaining a spline arm in `LoopArc` and the cylinder in `ring_path::Quadric`. Review: dual concurrent (H), because the lane builds bodies. **Decided here (an elaboration, reversible):** a closed fitted component is *seated* once at its first site in match order (knot insertion to full multiplicity, then rotation, then re-certified), so no chord straddles the carrier's seam. Periodic NURBS in `geom` was the alternative. It is a representation change for every curve consumer, and seating does not rule it out later; one step-1 designer leaned seat. Reopen it as a fork if seating proves unsound.

- 2026-10-28 — **PR 5886 merged** (the torus certificate, sphere × torus at rung 3). It took two main merges: once conflicting with no CI run, and once on a slow-set conflict resolved as main's file plus this branch's one line. **The cylinder × torus and torus × torus rung-3 rows go to the designer pair first** (blinding record `analysis/design-fork/torus-pair-tangency`). Both rows name the same open question: how the door decides a pose is not transverse when the pair has no closed-form scalar gap like the sphere's. That must also settle how `pair_section`, the SSI doors and `section_cert`'s torus classifiers share the decision.

- 2026-10-28 — **The torus-pair tangency question converged** (two designers; record `analysis/design-fork/torus-pair-tangency`). Every torus pair decides "not transverse" on one pose value's **critical gap**, `min |D − (ρ₁ ± ρ₂)|` over the critical values of the spine-to-spine distance (offset duality), by a certified 1-D sweep. The symmetric closed forms move from `section_cert` into the value. The designers differed only on the sweep: 1-D over the core angle against 2-D over the torus chart with a separately named tube-circle arm. I took the 1-D form, which covers the tube-circle tangency without a special arm; that tangency is a required Zero row. One designer proposed a C5 sentence stating the principle; that would bind future work, so it is put to Ev, not written. Unit `each-torus-pair-decides-tangency-on-one-pose` (P0 H, dual) is dispatched. The cylinder × torus and torus × torus door rows are parked on it. Sphere × torus's double tangency decision (the 5886 door against `section_cert`) closes inside the unit.

- 2026-10-28 — **A main red traced to PR 5869** (reported by SPLICE; bisected by a SECT lane; suspected 5886, not it): `sweep` `germ_torus_doors::subtract_and_intersect_refuse_where_union_does`. `torus_parallel_torus` refuses the donut pair on an exact top-ownership tie (equal minor radii, h = 0) whose singular point lies outside the arm's triangle, and reports that proof gap as carrier tangency. The pair was traced transverse everywhere, at 23°–52°. A kernel fix is on `sect/two-tori-subtract-red`. **Classes:** a refusal for an arm's own proof gap must not speak as a geometric tangency; and a slow-set row on ground a PR edits is not run by per-PR CI, so 5869's green gate and its single review both missed a row that already pinned this pose. That escape is 5869's (single tier, not in the dual log).
- 2026-10-28 — **The 5869 main red is fixed** (PR 5925, `sweep` `germ_torus_doors::subtract_and_intersect_refuse_where_union_does`). `torus_parallel_torus` refuses a level-end tie only where W's node lies in the triangle or within its neck. Each branch gets its own neck, derived for its shape (`√(2(r+r₂)δ)` for slabs, `√(2·max(r,r₂)·δ)` for top and bottom), and δ comes from the row's own datum. This also closes SECTTAIL's `level-tubes-of-parallel-tori-refuse-at-the-node`. It files `r-tan-carries-the-arms-proof-gaps-as-tangent-carriers` (P2) for the wider wording class.
  - **Review:** single FULL. The first pass found one MAJOR by execution: the slabs neck took one sheet's deviation where both add, so it certified `none()` over a real intersection, a regression to a false certificate. The fix pass corrected it, and the same reviewer re-ran its probes on the fixed head: APPROVE.
  - **Class:** a clearance bound is derived per shape; one constant fitted to two shapes hid this MAJOR.
- 2026-10-28 — **Step 1b merges** (PR 5894, `cylinder-sphere-germ-pair-has-no-join-lane` closed). The cylinder × sphere chord lane and island closure stand on the section object. All 54 fixture runs pass the join and stop typed downstream, so none builds a body yet. **What waits:**
  - props, which has no `Projected` arm on an analytic chart (SPIRICARM, filed);
  - `edge_join`, which cannot join a spline carrier (SPLICE).

  **Review:** dual concurrent (H), R1 APPROVE and R2 APPROVE-WITH-FIXES, with no MAJOR. Row `docs/dual-review-log/rows/PR-5894.md`.

  **Classes** recorded for later steps:
  - an arc a reader trusts on-surface must carry that evidence in its type, not by convention;
  - an undecided nearness must escalate, never fold into a verdict (my delta read caught one);
  - a surface pair's section is carried in operand order (P3, filed).

- 2026-10-28 — **The torus poses merge** (PR 5924, `each-torus-pair-decides-tangency-on-one-pose` closed). Every torus pair decides tangency on one critical gap, and sphere × torus is back on main's closed form. The cylinder × torus and torus × torus door rows are open. Teapot wall 2's union now builds and is refused at validation (`VolumeUncomputable`, a conic trim on the sphere chart, which is SPIRICARM's volume lane).
  - **Review:** dual concurrent (H). Both reviewers were NOT-MERGEABLE on one bilateral MAJOR, by execution: f64 rounding in G′ divided by D ≈ 0 made in-band poses read Transverse, and a transverse joint read Tangent. Both confirmation passes then APPROVE on `e42da4cecb`. Row `docs/dual-review-log/rows/PR-5924.md`.
  - **Classes:** a margin that is divided must carry its own rounding first; a certifying sweep's premise must reach generic frames, grid-aligned critical points and scale.
  - **Filed:** SECTRUNG `the-torus-gaps-rounding-charge-is-first-order-and-reads-the-world-origin` (P2).
- 2026-10-28 — **Split on Ev's request in chat.** SECT was over its budget, and SECTTAIL was at 27/30.
  - **SECTARMS** (new, P0-led, 22 points) takes the section object's remaining transverse arms: NURBS × cone/sphere, the cone frames, skew cylinders and the walk order.
  - **SECTSITE** (new, P1, 16 points) takes the closed edge in a curved face and the C5 plane × torus / cone × cylinder residue (U-H1, D10-held).
  - **SECTRUNG** (new, P2/P3, 22 points) takes the C5 dispatch and rung-3 residue.
  - Points are at the tracker's current weights (E 1, M 3, H 8).
  - **SECT keeps** the torus-pair thread it is driving (teapot wall 2, the torus poses and their two doors), the new P0 main red, and two follow-ups its context makes cheap. The budget override is dropped.
  - All rows moved by `git mv`, ids unchanged. **Main red** `main-red-cylinder-sphere-section-runs-out-of-cells-near-the-node-at-1e-6` (nightly, ε 1e-6, slow-set rows from PR 5872) is dispatched on `sect/near-node-at-1e-6`.

## 2026-10-28 — GREEN pinned four rows on `main-red-cylinder-sphere-section-runs-out-of-cells-near-the-node-at-1e-6`

GREEN's full-suite pins (PR 5958, `green/full-suite-pins`) pin the four
rows that row names at ε 1e-6, with `test_utils::pinned_red::row`, each
on main's exact stop: `pair_section::one_loop_keeps_its_order_near_the_node`,
`pair_section::two_loops_keep_their_sites_and_order_near_the_node`,
`cylinder_sphere_frame::a_ball_across_a_cylinder_wall_wider_than_the_wall`
(written out of `pose_rows!` to carry its pin) and
`cylinder_sphere_frame::every_segment_joins_neighbouring_sites_along_its_loop`.
A pin goes red the day its row passes, so the fix on
`sect/near-node-at-1e-6` removes the four pins (and restores the macro
row) in the same PR, and re-measures what each row runs after the stop.

## 2026-10-28 — PR 5924 merged; the doors and teapot wall 2 dispatched

- **PR 5924 merged** (`each-torus-pair-decides-tangency-on-one-pose`, head
  b3ecfab, CI green; dual concurrent review, both confirmation passes
  APPROVE, its row `docs/dual-review-log/rows/PR-5924.md`). Lane reclaimed.
- **Dispatched `sect-torusdoors`** (branch `sect/torus-doors`): the two door
  rows `cylinder-torus-rung-three-arm-is-unretired` and
  `torus-torus-rung-three-arm-is-unretired` as one unit (H), since both
  owe the same march domain. Tier: **dual concurrent** — a certified rung-3
  march over a new domain, where a soundness slip is silent.
- **Dispatched `sect-teapot2`** (branch `sect/teapot-wall-2`): the sphere ×
  torus half of `torus-germ-pairs-have-no-section-frame`. The row carries
  `design: true`, so the lane measures and shapes first and stops with a
  problem statement if a fork shows (telling components apart at a site;
  the torus face's spline ring path); the designer pair then runs before
  any build. Tier: **dual concurrent** (H, join-side architecture).
- The two run concurrently: the doors are in `ssi`/`pair_section`, the
  teapot lane in the join's carried lane and `ring_path`; the seam is
  `pair_section::torus`, which each lane announces.
## 2026-10-28 — the near-node main red fixed (PR 5961)

- `main-red-cylinder-sphere-section-runs-out-of-cells-near-the-node-at-1e-6`
  closed by PR 5961: an R3 branch whose uniqueness tube its coarse chain
  boxes hold narrow is refined again (`ssi::refine::refine_for_tube`, the
  coarse spans read by `certify::coarse_tube_spans` on the tube ladder),
  keeping a finer carrier only where its tube is wider; a closed spline's
  foot polishes from both ends across its seam. Tier: **single FULL**
  (one Opus reviewer); the fix pass took all ten items, and the
  orchestrator's delta read found the ladder's "next rung up" preserved
  (`filter(r > radius).last()` over a descending ladder equals the old
  `2 · radius`). The four `pinned_red` rows main added at 1e-6 come out,
  since they pass. The near-node cost residue (`CellBudget` at the default
  ε, unmeasured cause) stays on SECTRUNG's
  `a-cylinder-sphere-march-near-its-node-costs-seconds-and-refuses-by-budget`.

## 2026-10-29 — PR 5972 in dual review; the components fork to the designers

- **`sect-torusdoors` opened PR 5972** (head f2bd69c, CI green): the
  cylinder × torus and torus × torus doors over a certified ball; both
  door rows closed in it. The lane stopped on a design fork, filed in the
  PR as `a-general-torus-pose-lists-no-components` (P0, `design: true`):
  a general pose of either pair has no closed-form component list, so
  `pair_section` still refuses it and the join stops at the germ mint.
- **Dual concurrent review** dispatched on the frozen head (H; brief on
  `briefs/sect-torusdoors-review`, both reviewers remote).
- **Designer pair** (Opus + Fable, concurrent, blind) dispatched on the
  fork, framed as the problem rather than the lane's three options, and
  widened to the `Sides::Untold` symmetric poses (square wall, parallel
  tori, a sphere round both tube circles), which ask the same question.
  `sect-teapot2` is told to keep to the sphere × torus poses whose
  closed-form readings already tell components apart.

## 2026-10-29 — the components fork decided; PR 5974 opened

- **The components fork** (`a-general-torus-pose-lists-no-components`):
  both designers, blind, reached one final state. The classification lists
  components only where a closed form counts them (`Counted`) and otherwise
  says they are the march's (`Marched`), never a refusal; `carry` lists the
  march's branches (a counted list becomes a cross-check); a site's
  component is its foot on the carried section at every reader, so
  `component_of`, `Sides` and the `Untold` refusals retire, and the germ
  mint's three-valued `Branch` gives way to a component index for table
  pairs; the certificate carries a `Marched` pose. Decided by the
  orchestrator, no `[ev]` PR: the text it replaces is agent-written (PR
  5872), and fork row 100's "foot parameters replace frames" already reads
  this way. Recorded with PR 5972's state sync; built as its own unit after
  PR 5972 merges.
- **`sect-teapot2` opened PR 5974** (head 0ebc2aa, CI green). Wall 2 was
  already past the join on main (PR 5924; `AroundTube`, told by a plane)
  and stops at SPIRICARM's volume door. The PR adds the torus ring-path arm
  for spline arcs, a matcher check in `join::along_facing`, a parity fuzzer
  and placement pins; the `AroundAxis` reading it had built was reverted
  for the fork. **Re-tiered from dual to single FULL**: the unit shrank to
  two gate widenings, one comparison and tests, where one review reads the
  whole change; dual was set at dispatch for an H join-side build that did
  not happen.

## 2026-10-29 — C5's critical-gap rule ratified (PR 5975)

Ev agreed in chat, then approved the wording on `[ev]` PR 5975 ("looks
good"), merged: every analytic surface pair decides its tangency and
coincidence once, on its pose, before any rung, read by every reader — a
closed-form margin where the pose has one, otherwise its certified critical
gap, never a root formula; NURBS and `Approx` pairs stay the C2
certificate's. It binds the cone pairs next (SECTARMS) and plane × torus
off its axis-aligned arm (SECTSITE).
## 2026-10-29 — the torus doors merge (PR 5972)

- PR 5972 closes `cylinder-torus-rung-three-arm-is-unretired` and
  `torus-torus-rung-three-arm-is-unretired`: both doors march a transverse
  pose over a certified ball holding the whole section; a general pose is
  `implemented: false` until the components unit lands. Dual concurrent
  review (row `docs/dual-review-log/rows/PR-5972.md`): both
  APPROVE-WITH-FIXES, no MAJOR; one fix pass on the union; the
  orchestrator read the `winds` fix. Cost noted: at ε 1e-12 the new
  `torus_doors_join` rows take 230–865 s each in debug, on the nightly.
- The components fork is decided and recorded on its row
  (`a-general-torus-pose-lists-no-components`, `## Decided`) and as fork
  row 212; its build is dispatched next as its own unit.

## 2026-10-29 — three lanes after PR 5972

- **`sect-components`** (branch `sect/components-by-foot`): the decided
  fork `a-general-torus-pose-lists-no-components` (re-costed H: it rewrites
  the value's list, `carry`, the germ mint and the certificate). Tier:
  **dual concurrent** (H, architecture).
- **`sect-oncedecided`** (branch `sect/torus-decided-once`): the two
  decided-twice rows, banded P1 under C5's ratified rule (PR 5975: a pair
  decides tangency and coincidence once, read by every reader):
  `torus-coincidence-is-decided-at-the-carrier-ladder-and-the-torus-pose`
  and `a-tube-circle-tangency-is-read-by-the-gap-and-by-the-glue-doors-tangency-lane`,
  one unit (both make a topo reader read the pose's decision). Tier:
  **single FULL** (M; one reader-redirect pattern, readable in one review).
- **`sect-circlecross`** (branch `sect/circle-crossing-once`):
  `circle-pair-crossing-is-spelled-three-times` (E). Tier: **orchestrator's
  read** (a mechanical extraction behind unchanged predicate names).
- Seams: all three touch `pair_section/torus*.rs` in different places;
  each announces its seam, and the components unit merges first where
  they collide. The cylinder-face ring re-homing row waits for PR 5974 and
  the components unit's germ-mint change in `join.rs`.

## 2026-10-29 — teapot wall 2's sphere × torus half (PR 5974)

PR 5974: a carried ring on a torus face reads its spline arcs (the torus
`ring_path` arm), and `join::along_facing` refuses germs on two components
up front as `facing` does. Wall 2 still stops at SPIRICARM's volume door
(conic trim), now pinned by exact payload; the matcher fix moves its
refused face (`6v1` → `1v5`) and ball × rod's on every op, which restores
the mirror symmetry main broke (row
`a_rod_through_a_ball_pairs_both_loops_alike`). Tier: **single FULL**
(re-tiered from dual at the PR, the unit having shrunk): APPROVE-WITH-FIXES,
no soundness defect (0 wrong of 2617 decided paths over 330 random poses);
one fix pass took every item, with the reviewer's random search landed
as `random_torus_sections`. The `Untold` placements wait on the components
unit.
## 2026-10-29 — two circles cross is spelled once (PR 6001)

`circle-pair-crossing-is-spelled-three-times` closed by PR 6001: the
coaxial-tube, parallel-tori and square-wall rows and profile's two
circle-pair sites read `geom_core::Circles` (`reach`, `secant` added).
Tier: **orchestrator's read** — margins bit-identical (logged decisions
equal across 952 tests, 800k seeded pairs at `f64` and `Interval`);
crossings now placed by `Circles2::crossings`, within 3.2 ulps of both
circles where the old form drifted up to 9.4e5 ulps, same order. The
unclamped `half_chord` is read only past a decided secant, so its square
is a product of decided-positive margins. Left as filed: the sphere ×
tube-circle rows (a verdict would move at `Interval`), P3.

## 2026-10-29 — a torus pair's tangency and coincidence decided once (PR 5994)

PR 5994 closes `torus-coincidence-is-decided-at-the-carrier-ladder-and-the-torus-pose`
(one decision, `geom_brep::tori_coincide`, read first by the pose in every
stance and by the carrier ladder's undeclared arm; the declared reading is
a different question and reads the same displacement) and
`a-tube-circle-tangency-is-read-by-the-gap-and-by-the-glue-doors-tangency-lane`
(two questions, argued at `tangency_reading`, one pose pinned showing both
answers right; no implication between them is claimed). Main read a nearly
coincident tilted pair Tangent (a wrong definite answer); head reads it one
surface at both readers. Disclosed moves: in-band pairs main built now refuse
undecided; corner sites decide One on the bound's sum, not each datum.
Tier: **single FULL**: APPROVE-WITH-FIXES, no MAJOR (the bound held against an
exact-distance oracle and an adversarial search); one fix pass took all 11
items, including one home for the identity walk (`geom_brep::identity_walk`,
which topo's `identity_data` reads — the orchestrator checked its ranking and
non-finite handling match main's) and the ring convention refused at the
ladder.

## 2026-10-29 — the cylinder-face re-homing dispatched beside PR 6011's fix pass

- **`sect-rehome`** (branch `sect/rehome-by-path`):
  `a-cylinder-face-re-homes-its-rings-on-a-chart-that-reads-no-spline-chord`
  (P1 M). Tier: **single FULL**. Dispatched now rather than after PR 6011:
  its ground is `chord_join`'s re-homing functions (`rehome_rings`,
  `chart_ring_side`, `path_ring_side`), which PR 6011 does not edit; the two
  share only the file, and the lane announces the seam. It also measures
  whether PR 6011's `RunImageNotYet` stops are this row's site.
- PR 6011's dual review: both APPROVE-WITH-FIXES, no MAJOR (row written at
  its state sync); fix pass running.
## 2026-10-29 — components are the march's (PR 6011)

PR 6011 closes `a-general-torus-pose-lists-no-components` as fork row 212
decided it. Every P0 consumer passes the germ mint: GERM's radial hole (4
and 3 loops), all six drum × donut placements, the general donut × donut
placements and the ball × donut `AroundAxis` placement stop downstream
(mostly SPIRICARM's volume door); the lily's stem at the march's
`CellBudget` (SECTRUNG); a torus just clear of a tilted cut builds every op
with checked volumes. Dual concurrent review (row
`docs/dual-review-log/rows/PR-6011.md`): no MAJOR; two fix passes and one
confirmation review. The one-way winding cross-check is a filed deviation
(`a-counted-sections-winding-is-a-claim-not-a-reading`, P2). Cost: at ε 1e-12
the new marching rows take up to ~30 min each at opt-level 2 in the nightly
(`sectrung/torus-germ-rows-march-for-an-hour-at-a-fine-band`).

## 2026-10-29 — PR 6011 merged; the frames row closed; the seam-region red re-banded

- **PR 6011 merged** (head 5c5ca02, CI green); lane reclaimed; `sect-rehome`
  told to merge main.
- **`torus-germ-pairs-have-no-section-frame` closed** by the orchestrator:
  every measured pair passes the germ mint, and each stops at another row's
  door (named in its `## Closed`).
- **`main-red-the-seam-region-door-row-runs-15x-slower-since-the-cylinder-sphere-chord`**
  (filed by nightly triage on SECT at P3, GREEN holding the row out of the
  nightly's 1e-12 row) **re-banded P1** and dispatched as `sect-seamslow`
  (branch `sect/seam-region-speed`): the slowdown is SECT's own (PR 5894),
  the guard runs blind meanwhile, and PR 6011's new marching rows put the
  nightly job's headroom in question. Tier: **single FULL**.

## 2026-10-29 — the repeated march dispatched (Ev: "the time seems pretty egregious")

Filed and dispatched `a-surface-pairs-march-is-repeated-per-operation-and-per-germ`
(P1 M) as `sect-marchonce` (branch `sect/march-once`), on Ev's go-ahead in
chat. Measure first, share within an operation, then across operations if
the answer is the pair's and band's alone; a cache that crosses the public
API stops for the designer pair. Tier: **single FULL**.
## 2026-10-29 — the repeated march was not repeated (PR 6056)

`sect-marchonce` measured one march per pair per operation on every slow
torus row (shared inside an op by the section table's one carry), and the
march at 3–16 % of each row's time; a gdb profile puts the time in
certifying the fitted chord edges, pcurves and the result gate. PR 6056 adds
a test-only march counter and pins one march per op; the row is re-banded
P3 (cross-op sharing buys ≤ ~11 % and waits on canonical operand order).
The orchestrator's earlier "about eight marches per pair" was wrong: each of
a row's eight operations marches once, which is what that count was.
Tier: **orchestrator's read** (a test-only counter and two pins).

## 2026-10-31 — PR 6011's 1e-6 red dispatched; usage limit lifted

- Nightly 77 (GREEN's triage) found five torus rows red at ε 1e-6 only since
  PR 6011, bisected to the PR's own head, and pinned them red at 1e-6
  (`main-red-five-torus-section-rows-refuse-at-1e-6-since-components-by-foot`,
  P1). Cause to measure: PR 6011's second fix pass grew each marched loop's
  pad (tube + √3 × the hull boxes' side) after the confirmation review's
  1e-6 run, and its lane re-ran only the compiled ε; four rows refuse
  `Winds(Unseparated)`. Dispatched as `sect-onesix` (branch
  `sect/torus-rows-at-1e-6`). Tier: **single FULL**.
- The account's weekly usage limit stopped `sect-seamslow` mid-poll
  (2026-10-30); resumed today, as was `sect-rehome`'s PR 6047 fix pass
  (review: APPROVE-WITH-FIXES, no MAJOR).

## 2026-10-31 — the seam-region door row at its cost again (PR 6062)

PR 6062 closes `main-red-the-seam-region-door-row-runs-15x-slower-since-the-cylinder-sphere-chord`:
PR 5894 let 20 of the row's 24 ball × cylinder booleans certify chords
before refusing at the result gate; the projected-pcurve door recomputed
`twin_span_hulls` per image, now memoized (`pcurve_cache::span_memo`, keyed
by everything `spans_of` reads); the row is five tests, each pinning every
boolean's stop by variant and raising door; the nightly's 1e-12 hold-out is
removed (each part ≤ ~190 s at 1e-12). Tier: **single FULL**:
APPROVE-WITH-FIXES, no MAJOR; one fix pass took all items, including a
latent key collision (uncertified knots/weights keyed NaN) closed here and
its twin in `limb2_memo` filed on PCERT. The lane found the nightly
`full-suite` job no longer fits 180 min on slow nights (build 50–76 min);
filed on GREEN (P1).

## 2026-10-31 — a cylinder face re-homes its rings by the path (PR 6047)

PR 6047 closes `a-cylinder-face-re-homes-its-rings-on-a-chart-that-reads-no-spline-chord`:
every curved face re-homes a bystander ring by the path parity
(`path_ring_side`), the cylinder's chart walk (`chart_ring_side` and its
predicates) is deleted, and `ring_path::path_parity` reads a segment ending
on an arc's plane as a crossing at that end (all curved kinds). The drum ×
two balls and drum × donut placement 5 now pass the join. Tier: **single
FULL**: APPROVE-WITH-FIXES, no MAJOR (43,200 random bystanders, 0 wrong);
one fix pass; every slow row it adds or re-pins run by the lane at
opt-level 2 at all three ε (drum × donut 12.7 min, two balls 4.7 min at
1e-12). An essential run on a seamless band is documented, not refused
(not a regression; `pctail/a-seamless-band-mints-…`).

## 2026-10-31 — the torus rows read at 1e-6 again (PR 6153)

PR 6153 closes `main-red-five-torus-section-rows-refuse-at-1e-6-since-components-by-foot`.
Cause: PR 6011's second fix pass grew each marched loop's pad to 0.11–0.13 m
at 1e-6, reaching the axis or core. Now `winds` reads a loop's turns over
its tube boxes (limb 3's one piece per box), checks the walk has degree ±1
(`once_round` or `gated`, else `Unordered`), the pad is the tube's farthest
point from the carrier, and W3 reads a witness `reach`. Four rows un-pinned
(two now stop at GREEN's open default-ε P0, as on main); `close_rings` stays
pinned on SSIMARCH's `an-r3-tube-no-rung-makes-a-graph-is-never-refined`.
Tier: **single FULL** (APPROVE-WITH-FIXES, no MAJOR; independent winding
oracle 1,612 comparisons, 0 wrong), then a **confirmation review** of the
fix pass's degree check (no MAJOR; mutation run showed the guards
untested alone, now each pinned). Filed: the closed chain's seam link
(SSIMARCH P3), the oracle's blindness and residue (SECT P3). Process note:
the lane pushed a comment-only commit to re-run CI after an unrelated
editor-core fast-set timing flake (1.020 s vs 1.0 s) when a re-run was
refused (403); the brief's rule forbids kicking CI that way.

## 2026-10-31 — handed back (`ready`)

PR 6153 merged; lane reclaimed. SECT has no P0 or P1 row left, so the
sitting hands the track back per the orchestration model; the remaining
rows are P2 (`a-counted-sections-winding-is-a-claim-not-a-reading`,
`a-wall-islands-planar-closing-reads-its-run-on-the-chart`), P3 and P4,
none an E this sitting is best placed for. `plan.md` "Where it stands"
says what landed and what is left.
- 2026-11-01 — **A note from SPLITDOOR** (`splitdoor/sided-followups`): `germ_torus_doors::subtract_and_intersect_refuse_where_union_does`, cited in the two 2026-10-28 entries above, is now `subtract_and_intersect_reach_the_doors_union_does`. PR 6070 made its dumbbell row build: each difference is its minuend, and the intersection is nothing. The two-tori, slab and grazing-cylinder rows that PR 5925 re-pinned still refuse `FallbackExtentUnsupported` with the R-loop sentence. (SPLITDOOR)
- 2026-11-02 — Filed `a-union-of-two-axis-placed-revolves-refuses-ring-homing-ambiguous-since-rehome-by-path` (P0). Since PR 6047 (rehome by path), coincidence_door's union of a housing, a shaft and a collar on one axis refuses `RingHomingAmbiguous`. The first bad merge is bisected and the row is pinned at every ε. (GREEN lane)
- 2026-11-02 — (GREEN lane) Filed `a-spline-bounded-wall-island-refuses-ring-homing-on-two-fuzz-seeds-at-1e-6` on this slate: two 1e-6 seeds of `wall_ring_rows::a_spline_bounded_wall_island_re_homes_its_bystanders_as_the_ball_says` refuse `RingHomingAmbiguous` on main (RESTCURVE's finds, routed from GREEN's eighteen-sweep row).
- 2026-11-02 — (tracker sweep) **SECTTAIL and SECTRUNG merged back into SECT.** The track budget now counts only the dispatchable P0, P1 and unbanded rows (Ev, in chat, 2026-11-02), so SECT and its two priority-seam tails measured 3, 3 and 8 points, 14 against 30 together: one story, the section-first join and the residue its units filed behind the section object. Their 21 rows (9 and 12) moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note. `program.md` adds SECTRUNG's paths (`intersect.rs`, `pair_section.rs`) and both charters; the plan carries their reading-first order. Their `program.md`, `plan.md` and `log.md` are deleted (`docs/doc-ledger/secttail-sectrung-and-sectsite-merge-back.md`). SECTARMS (active) stays its own track. (tracker sweep)
- 2026-11-02 — (tracker sweep) **SECTSITE merged back into SECT** as well: its two P1 rows (16 points), the one-site and on-carrier sections on curved faces, are read on the section object SECT built, and SECT's load comes to 30 against 30. Both rows moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note; `vtxfac.rs` joins `paths`, and the plan carries SECTSITE's order. Its `program.md`, `plan.md` and `log.md` are deleted (`docs/doc-ledger/secttail-sectrung-and-sectsite-merge-back.md`). (tracker sweep)
- 2026-11-14 — **Seam note from TESSLANE:** `work/tesslane/a-quadric-pairs-section-spline-carries-a-c0-knot-the-chord-pass-refuses` (P0) may be yours. Every boolean of a cylinder and a ball in a general pose builds and then refuses in the mesh's chord pass, because the section edge's spline carrier has an interior knot of full multiplicity; by Ev's ruling on PR 5913 an edge carrier is C¹ inside its cell, so the mint (`geom-brep` `ssi.rs` `cylinder_sphere_ssi`, `pair_section.rs`) is where it is fixed. If the mint is your ground, claim the row by moving it. (TESSLANE orchestrator)
- 2026-11-14 — **Seam note from TESSLANE: a P0 row moved onto your slate**, `a-quadric-pairs-section-spline-carries-a-c0-knot-the-chord-pass-refuses`. Every boolean TESSLANE ran of cylinder × sphere, cylinder × cylinder (off-axis), sphere × torus and cylinder × torus builds and then refuses in the mesh's chord pass. The cause is measured: `pair_section::seat_at` rejoins a closed fitted loop with `rotated` at a knot of full multiplicity, which lands strictly inside an edge (a 2.4e-7 rad tangent jump on a smooth locus). `work/sect/log.md` of 2026-10-28 logged seating as a decision with periodic NURBS as the alternative, the day Ev's PR 5913 ruling made an edge carrier C¹ inside its cell. What a seated loop's carrier is is a design question on the section's ground, so the row is here with `design: true`; MEASUREDOOR's tier-3 row will refuse the same bodies. The row carries the trace and the numbers. (TESSLANE orchestrator)

## 2026-11-20 — sitting opened (`active`)

The slate's P0 and P1 rows, all dispatched now, in parallel. Every lane
runs on Opus (Ev, in chat at session start: Fable usage is out, so
proceed on Opus and run no experiments); so no model-compare draws and
no design-fork rows this sitting, and a dual tier, if one is called, is
two Opus reviewers recorded nowhere but here.

- `a-union-of-two-axis-placed-revolves-refuses-ring-homing-ambiguous-since-rehome-by-path`
  (P0, M) — lane in this container, branch `sect/coaxial-rehome`. Tier:
  **single FULL** (ring re-homing on a coaxial cylinder wall is
  correctness ground PR 6047 already moved once).
- `a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`
  (P1, H) — lane in its own cloud session (it needs an idle box to time
  and profile), branch `sect/ball-cylinder-cost`. Measure first, by stage.
  Tier: **single FULL**; re-tiered dual if the fix carries a
  certificate verdict across crates as a new type (an architectural
  choice hard to change later).
- `a-closed-edge-lying-in-a-cone-cylinder-or-torus-face-has-no-join-arm`
  (P1, H) — lane in its own cloud session, branch
  `sect/closed-edge-on-torus`. The cylinder and cone halves build
  (SPLITDOOR, 2026-10-29); the torus straddle and the disc on a torus
  parallel are re-measured first. Tier: **single FULL**.
- 2026-11-20 — The closed-edge lane measured the torus and stopped on a design question: an off-equator parallel lying in a half-tube face refuses `SingleSiteSectionLoop` (`RimSide::of(Torus)` is None; the crossing layer already takes it), and the plane/sphere siding premise (the conic's plane meets the surface in the conic alone) fails on a torus. Two Opus designers dispatched on the problem statement (how and at what layer an in-face closed edge is sided), no options handed; the lane holds and meanwhile files its residue (a plane tangent to a torus along a parallel at `vtxfac.rs` `unglued_flat_sector`; torus ∖ an off-top disc `EdgeInFace{gap: Curved}`).
- 2026-11-20 — **Designers on the closed edge (two Opus, independent): the brief's premise was wrong.** Both measured the refusing cell as (Wrap, Closed), not (Closed, Pierce(torus)): the straddle and the torus are revolved from azimuth 0, so the circle's vertex lies on the torus face's seam and the pose falls to `closes_at_its_site`'s catch-all; turned 1 rad, the parallels build SOUND. Both: every closed conic on a cylinder, cone or torus is essential, so none needs a `RimSide` arm; admit the seam case kind-free. Acted on (agreed, no ratified text): the lane builds the seam case, first explaining why the cylinder's seam-vertex circle joins as a matched two-germ segment while the torus's is left one-site, and re-scopes the row. Still split, one round running: retire `RimSide` into `path_island_winding` (one reader) vs keep it as null-loop siding with an essential pierce an invariant. Class finding (both): an outcome depends on where a closed edge's vertex sits relative to a seam, which DESIGN calls conventional — logged here; the lane's rows pin aligned and turned poses.
- 2026-11-20 — Round 2 converged: both designers retire `RimSide`'s sphere arm into `path_island_winding` (one chart-free reader for one-site loops and ring islands), the plane keeping its planar winding inside that reader. One residual difference: an essential loop at a pierce as a `JoinDesync`-class invariant (one) or only a documented premise (the other); orchestrator chose the invariant (fail-loud, reversible). The asymmetry is explained (an axis-touching revolve has seams at 0 and π, so its circle has two sites; a tube or torus has one seam and refuses alike), so the seam row is the fix. Filed `rimside-is-a-second-reader-of-which-side-holds-the-outer-loop` (P1, M); it edits `closes_at_its_site` too, so it is dispatched stacked on the closed-edge PR once that is up. Not an `[ev]` fork: agreed, reversible, no ratified text.
- 2026-11-20 — The ball × cylinder lane opened PR 7173 (CI green, unmerged): closed forms in `section_bounds` (a sphere × cylinder crossing floor, an unclassified pair refused before its hulls, de Casteljau hull pieces) cut the four ops 30–50% at both ε; every op now builds a body; ball ∪ rod 2.43 s at the default ε, so the row stays open with a measured note. Residue filed: the pcurve certificate at three doors (SECT P2), result-gate volume (QUAD P2), speed-meter clones (NURBS P3, C), a pre-existing main red (GREEN P0). Review dispatched: **single FULL** (Opus), the floor's soundness first. The remaining lever — certificates taken several times per op — is a design question; two Opus designers dispatched on the problem (no options handed).
- 2026-11-20 — PR 7177 (closed edge on a wrap edge) up, CI green: `closes_at_its_site` admits (Wrap, Closed) both orders, kind-free; the asymmetry was the revolve (an axis-touching profile makes two half-turn faces, so two sites). Rows: torus parallels aligned and turned, a tube against the straddle, all ops both orders at three ε. Row re-scoped and closed in the PR; residue `a-straddle-on-a-torus-top-parallel-refuses-at-the-plane-torus-chords-tangent-circle` (P3). Review: **single FULL** (Opus). The same cloud lane takes `rimside-is-a-second-reader-…` stacked on it (`sect/rimside-retires`), tier **single FULL**.
- 2026-11-20 — The RimSide lane measured the predicted case (a one-seam tube through a ball, (Wrap, Pierce(sphere))) refusing on main, built the one reader, and found the pose rides a carried section, so `one_site_segments` skipped it for want of a frame; once joined, every op builds to tier 3′ at its volume and then fails legal operand on INSIDE's open P0 (`point-in-solid-refuses-a-sphere-face-bounded-by-a-spline-chord`). Orchestrator's calls: admit carried one-site records, reading the sense check off the seated carried component's tangent (the section-first reading; not skipping it); pin the pose as building to the gates it reaches plus the exact INSIDE refusal, noted on INSIDE's row; the essential-pierce invariant reads the matched component's `winds` per loop (frame-lane loops lie in planes or spheres and are null).
- 2026-11-20 — The two certificate designers converged without a round: a certificate is a fact about its support and is read wherever that support is bit-identical; a chord's locus certificate is its section component's cut to its span; doors that keep the support carry it, the gate compares; no verdict memo. It changes ratified text (geom-brep O5, the edge door's "rest re-derives", DESIGN's at-rest validity row), so it is Ev's: `[ev]` PR 7182, both `For Ev` sections verbatim as A and B; this session subscribes to it. Filed `a-certificate-is-read-by-its-support` (P1, H, parked on 7182), and the designers' off-question defects `the-projected-pcurve-checks-method-depends-on-the-asking-door` (P2, E) and `certify-rebased-run-certifies-an-edge-twice-on-identical-input` (P3, E). No design-fork row (experiments off this sitting).
- 2026-11-20 — PR 7181 (the P0 coaxial union) up, CI green: the refusing ring was a pierce ring strictly inside the run, every ruled path from it passing an aligned seam or section vertex (coaxial revolves share azimuths and heights), so `path_ring_side` read the zero band; `ring_path` now composes ruled detours through constructed turns on cylinders and cones, asked only after the plain pairs fail. Not TANGTAIL's all-on-run ring (evidence added there). The editor-core row un-pinned, green locally at three ε at opt-level 2 (the PR gate does not run it). Residue: `a-path-reading-offers-no-detour-on-a-sphere-a-torus-a-spline-wall-or-to-an-island-chord` (P3, E). Review: **single FULL** (Opus), parity at a detour's joint first.
- 2026-11-20 — PR 7177's review: APPROVE-WITH-FIXES, no MAJOR (sure). The arm, mutated away, turns both rows red; four untested kinds (an extruded cylinder, an off-axis frustum, a puck on a torus parallel, a bead's sphere zone) build SOUND or refuse typed upstream. Notably the plain extrude door's cylinder refused before this PR whenever a closed edge's vertex sat on its seam. Fix pass sent: those poses as rows, a guard row pinning the tangent non-winding case's upstream escalation, an aligned-pose assertion, a stale-prose half-sweep ("planar or spherical"), and the blind spot filed. Class finding: test-local Pappus helpers copied across five sweep test files beside `sweep::test_support::pappus` — the lane folds them or files one row.
- 2026-11-20 — PR 7173's review: APPROVE-WITH-FIXES. The sphere × cylinder floor is sound (480 adversarial calls, none above the dense true minimum; identity checked to 4.9e-14 on 20,000 poses); savings and bodies reproduce. One measured regression: counting hull pieces per stretch makes 3- and 9-span plane × cylinder carriers that certified on main refuse (a mid-span extremum inside a piece) — work, not a wrong answer, but a falsified claim. Fix pass sent (no carrier certified on main may refuse; multi-span rows with a tightness check; `classified` derived from `floors` rather than a hand-kept census; the third de Casteljau replaced or justified; claim-site guards). Class findings: a hand-kept census beside the table it lists (the trap the style brief names), and an enclosure test monotone the wrong way (floor ≤ truth passes a degraded floor).
- 2026-11-20 — PR 7181's review: APPROVE-WITH-FIXES, no MAJOR (≈200k detours against a membership oracle on cylinder and cone islands, 0 wrong; the editor-core row passes at opt-level 2). Fix pass sent to the lane: a row whose turn lies inside the run (the "stop at the turn" mutation stayed green), the reviewer's cone fixture and an oracle sweep committed, a per-guide skip for an undefined turn, the turns built from `ruled_paths`' one home, prose. Coupling announced: the residue row (no detour on a sphere, torus, spline wall or island chord) goes P2, because `sect/rimside-retires` routes every non-plane one-site loop through the island reader, and a coaxial sphere loop could align every path through its site vertex; the RimSide lane measures that pose before shipping and chains detours (stacked on `sect/coaxial-rehome`) if it refuses.
- 2026-11-20 — **Ev ruled yes on PR 7182** (a certificate held in memory, derived by this process, is read wherever its support is bit-identical; "if just saved in memory, yes certainly we can trust our own caches"; none is read from a file, pinned in O5). PR 7182 merges once its docs-only run completes. `a-certificate-is-read-by-its-support` unparked and dispatched to its own cloud session (branch `sect/certificate-by-support`, off main). Tier: **dual** — an architectural change to what a certificate is, broad (every door that restates an edge or carries a pcurve row) and hard to change later; with Fable out, two Opus reviewers concurrently (the conservative reading until Ev says otherwise).
- 2026-11-20 — The support-carry lane stopped at its first gate: a carried component's `SsiCertificate` is taken on the loop's base-opening net, while a chord's door reads a fresh clamped view (or a re-cut net, or a reversed Arc), so the chord's certificate is not a restriction of one already held without charging the cut's rounding or changing what a chord on a carried loop reads. Orchestrator's call (sequencing): build the rest now (each chord certified once, at its join door, instead of five times); the section-to-chord restriction filed as its own design row.
- 2026-11-20 — **PR 7181 merged** (the P0 coaxial union): fix pass took every review item (a second-leg row the "stop at the turn" mutation reds, the cone fixture and an oracle sweep, turns built in one place `ruled_corners`, per-turn offers so one escalation drops nothing else, prose; one improving deviation: `paths_rung` takes the offered paths and `paths_reading` is gone, keeping every "`paths_rung`'s premise" citation true). Merged on the orchestrator's read of the fix pass against the review (no MAJOR was raised); CI green on `8c59c3cb`, editor-core row green locally at three ε. Lane reclaimed.
- 2026-11-20 — **PR 7182 merged** (Ev's ruling: a certificate this process derived is read by its bit-identical support; O5, the edge-door sentence and DESIGN's at-rest validity row).
- 2026-11-20 — PR 7187 (`RimSide` retires into one reader; carried one-site records sided by their component's foot; the essential-pierce JoinDesync per component; a tube through a ball across its wrap edge pinned to tier 3′ and INSIDE's refusal) up, stacked on 7177, CI green. Review: **single FULL** (Opus), regression against the deleted sphere arm first (including the coaxial-sphere alignment the PR 7181 review raised, asked of the lane too). Filed by the lane: `chart-island-winding-is-a-second-reader-of-a-spline-walls-island-side` (P3).
- 2026-11-20 — **PR 7173 merged** (ball × cylinder cost, 30–50% per op). The fix pass read every span whole first and cuts a span into its eight pieces only where its whole box could lower the floors (sound: each read box holds its span; the floors are main's, pinned by a coarse-carrier tightness row that the old regression reds); `classified` is `floors`' own answer; tightness rows and the reviewer's poses added; a far-anchor Miranda cancellation filed (P3, C). Merged on the orchestrator's read of the fix pass (no MAJOR raised). The P1 row stays open: ball ∪ rod ≈2.8 s on a loaded box, ≈2.4 s idle; the support-carry unit is the next lever, the volume (QUAD P2) after it.
- 2026-11-20 — Ev, in chat: while Fable is out, a dual-tier unit gets **two Opus reviewers** (concurrently). The support-carry unit's review follows this.
- 2026-11-20 — PR 7187's review: APPROVE-WITH-FIXES, no MAJOR. No regression against the deleted sphere arm (10 rim poses byte-identical, including the vertex on a pole-to-q great circle); a coaxial tube through a ball newly builds on the frame lane (main refuses). Fix pass sent: cheap rows for the widening, one island constructor body (`of_closed_loop` re-copied `closed_by` — the fix minting the defect it closes), the carried lane's gate before its foot reading, the essential guard reading a node-joined set's winding and holding on the frame lane by construction, an unreachable branch made an invariant, the INSIDE pin made exact, the stale prose.
- 2026-11-20 — **PR 7177 merged** (a closed edge on a wall's wrap edge): fix pass took every review item — the extruded cylinder (the commonest cylinder, which refused before whenever its vertex sat on its seam), the off-axis frustum and a puck on a torus parallel as rows at three ε, the tangent-rim guard pinned to its upstream escalation, aligned poses asserted on their wrap edge, the shared Pappus helper, prose; the other four Pappus copies filed on CIW (P4). Merged on the orchestrator's read (no MAJOR raised). PR 7187 retargeted to main; its fix pass is still owed. The lane showed no coaxial sphere loop reaches the one reader as one-site (a revolved ball's wall is two half-turn faces), and no reference set can be aligned through the site for every reference (at most 2 of 4 lie on the line); asked to state that at the site.
- 2026-11-20 — The support-carry lane (PR 7193) stopped again: its re-derivation pin found that at `Sym` a pcurve row's certificate is not a pure function of its support in node identity (each derivation mints fresh unknowns), and a read would drop the derivation's decisions from the session's log. Orchestrator's call: at `Sym` nothing is read, as a property of the scalar (the brief already said so; the symbolic tier exists for its decision record), f64 and Interval keep the carry.
- 2026-11-20 — PR 7193 (a certificate is read by its support) green on 99a5c46c. Measured (main bb8bca67, opt-level 2, f64): ball ∪ rod 2.4 → 1.6–1.7 s at the default ε, 13.0 → 9.3–10.3 s at 1e-12; per op rung 3 40 → 12 calls, projected pcurve 32 → 8. `Real::READS_BY_SUPPORT` false at Sym. Filed: `a-chords-locus-certificate-is-not-its-section-components-cut-to-its-span` (P2, design) and a CHARTTAIL P3. Review: **dual**, two Opus reviewers concurrently (Ev, 2026-11-20), support capture at every door first.
- 2026-11-20 — **PR 7187 merged** (`RimSide` retired into one reader `LoopSide::of` / `loop_holds_outer`): the fix pass took every review item — the frame lane's coaxial tube through a ball pinned building, the pole-to-q rim pinned, a sphere-face strut shown unbuildable (a strut on a curved face is a tangency, refused upstream; said in `place_strut`), one island constructor body, the gate before the carried foot, a node-joined set's winding, a frame-lane pierce of a cylinder, cone or torus made JoinDesync by construction, the dead branch deleted, the INSIDE pin exact. Merged on the orchestrator's read (no MAJOR raised); CI green on 2a2f96c8. The cloud lane is done.
- 2026-11-20 — PR 7193's dual review (two Opus): both APPROVE-WITH-FIXES, no stale read found, verdicts byte-identical to main on the slow ball × cylinder rows. Blocking: a slow-set census the PR reds (mef/mekr's postcondition moved), and the speedup not reaching the release profile (it ships with debug assertions on, so the `debug_assert!` re-derivation pins re-derive every read). Also: Probe re-derives like Sym; one knob; comparisons through Debug strings replaced by the existing `same_content` comparators with one home; a site predicate too broad on plane charts; rows a loose comparison reds; a call-count guard on the measured claim. Combined fix pass sent; a confirmation review follows. Class finding (both): equality spelled through `Debug` rendering beside typed comparators that already exist.
- 2026-11-20 — **Filed by CHARTTAIL:** `main-red-certified-endpoint-census-pins-pair-section-at-four-where-the-tree-reads-six` (P1 E). The slow-set census reads `pair_section.rs` at (6, 6) against its roster's (4, 4). It is not bisected between PR 7112 and PR 7128. (CHARTTAIL orchestrator)
- 2026-11-20 — CHARTTAIL filed `main-red-certified-endpoint-census-pins-pair-section-at-four-where-the-tree-reads-six` (P1, E) on this slate (SECT claims `pair_section.rs`; suspects PRs 7112 and 7128, not SECT's). Dispatched to a local lane (`sect/endpoint-census`). Tier: **orchestrator's read** (a census roster and two dispositions; a code change only where a certified door is the right reading).
- 2026-11-20 — **PR 7218 merged** (the endpoint census's `pair_section.rs` line): both new reads came from PR 7112 (ONEHOME), in `TubeRun::of`, each read after its own bracket passes `is_certified()` — counted as asking, the roster re-pinned (6, 6) with a note; no certified door exists for an endpoint pair. Orchestrator's read. The census stays red on main until CHARTTAIL's `speed.rs` row and ONEROUND/SCALAR's `interval.rs` rows land (already filed there).
- 2026-11-20 — **PR 7220 merged** (doc only: `loop_holds_outer` states why a sphere needs no detour — a ball face's references lie in one plane through the centre, so at most two read in band; names the face that would break it).
- 2026-11-21 — PR 7193's fix pass took every item (release-profile ball ∪ rod 1.82 → 1.21–1.27 s, the pins in test builds only and detached, one knob `same_value` false at Sym, Probe and dual, typed comparators, the plane-net predicate, the rows and a count guard). Third stop: a read records no decisions, so the ONEHOME drive's lane parity (exact equality of the f64 witness's and the Interval leaf's verdict vectors) fails. Orchestrator's call, a faithful reading of Ev's ruling (a read returns exactly what deriving would, the recorded decisions included): a certificate keeps its derivation's `Recorded` and a read replays it through one new named `k_stats` door; `Detached`/`Recorded` stay non-Clone. Seam notes left on SCALAR's and VERDICT's logs (PR from `sect/notes-k-stats`). A mesh reach-probe red at 1e-12 found on main, routed to its owner by the lane.
- 2026-11-21 — PR 7236 merged (seam notes on SCALAR's and VERDICT's logs; its first lint run inherited a cover-kind-match pin raised on main, fixed by ONEROUND's PR 7238, cleared by merging main). PR 7193's replay pass green on 208bb867 (every derivation recorded, a read replays it scoped to the reader's role; the surface pair compared in order, check 6 in a canonical order; release-profile ball ∪ rod 1.8–2.0 → 1.3 s). Confirmation review dispatched (one Opus). **Friction:** hosted runners queued 10–40 min through the evening (21:30–01:00 UTC) on several SECT PRs.
- 2026-11-21 — PR 7193's confirmation review: APPROVE-WITH-FIXES, none of six claims falsified (replay scoped correctly, each path records once, pins absent from the release graph and present in every crate that reaches geom-brep, every support field's mutation reds a row, release timings reproduce). Last small pass sent: `replay` is a byte-identical copy of `relog` (the fix minting the defect it closes, again) — fold it; a misplaced doc; stale docs; a fail-quiet `unwrap_or_default`; a same-kind pair's order reads arena keys (time only), corrected in the body and filed. Merges on the orchestrator's read after.
- 2026-11-21 — **PR 7193 merged** (a certificate is read by its support): the last pass folded `replay` into `relog`, made `RowSupport::of` take its record (no silent default), fixed docs, filed `a-same-kind-pairs-canonical-order-reads-arena-keys` (P3), moved a timing-barred sweep row to the slow set, filed a GREEN main red (`recourse_roster`), and disclosed one moved Sym ledger digest (the canonical pair order; that ledger is red on main already). Merged on the orchestrator's read after a dual review and a confirmation review. The P1 cost row stays open (release ball ∪ rod ≈1.3 s against ~0.5 s): a measurement lane (own session, `sect/ball-cylinder-profile`) re-profiles and maps the remaining stages to their rows before the sitting decides whether the row parks on them or hands back.
- 2026-11-21 — The re-profile (PR 7285, main afa8184d, idle box): release ball ∪ rod 2.05 s at the default ε (opt-level 2 2.35 s); join edge door 45 % (rung 3 29 %, check 2's turn 13 %), the mint's projected rows 23 %, the volume 22 %, the march 9 %. Owned rows at best leave ≈1.1 s; the target also needs an unowned stage. Filed the two unowned stages (`a-fitted-rows-first-projected-certificate-…`, P1 H; `check-twos-turn-reads-first-speed-meters-…`, P1 M), re-banded the chord-locus row and QUAD's volume row to P1 (a note on QUAD's log), and parked the latency row on the four. Noted a measurement hazard: a `crates/sweep/examples` timer links sweep's dev-dependency `read-pins-testing`, so it times the pins (14 % of samples) — time from a `src/bin` target or the viewer's build.

## 2026-11-21 — handed back (`ready`)

Every P0/P1 row this sitting took is closed except the latency row, now parked on four P1 rows that each need a fresh measure-first unit (and one a designer weighing). Those are a successor's opening slate (they share no context this sitting holds that the rows and PR 7285 do not), so the track goes back `ready` rather than run another day of perf units on a context this full. `plan.md` "Where it stands" says what landed and what is next.
- 2026-11-22 — **From GREEN:** PR 7193 (`sect/certificate-by-support`, merge `fb5d4552`) moved `m10_sym_profile_interval::the_forms_the_plates_walks_build_are_pinned`'s `Plain/Decision` digest (`7efda4b6…` → `aee23d66…` before PR 7183's forms) with no call, form or frozen count moving. The row was already red on other counts, so the move went unseen. A probe summing the form digests order-free reads the same sum on both sides, so the plate builds the same forms in another order, which is what your limbs reading the operands in the order asked would do. GREEN's PR 7389 re-pins `PLATE_LEDGER` with this; nothing is owed. Evidence: `work/green/main-red-the-plates-sym-forms-ledger-moved-at-1e-12-since-the-ellipse-speed-magnitudes.md`. (GREEN U3 lane)
- 2026-11-23, 17:01Z — (ONEROUND orchestrator) **Seam note: ONEROUND's PR 7442 (`oneround/readings-not-levers`, in its delta read, not merged) changes what a refusal from `geom_core::k_stats::decide_across` offers.** A far row refused in band used to offer a tolerance at which the row's floor still refused; it now offers (|m| − s)/K where the bracket's floor has a size, and no tolerance where the bracket holds zero. No verdict moves (the lane's differential over every caller, nine crates on the `ci` profile: 0 of 15,530 tests change at ε 1e-9); what moves is the refusal's payload, for callers in `geom-brep/src/intersect.rs`, `locus.rs`, `pair_section/cylinders.rs`, `pair_section/torus.rs` and `topo/src/boolean/join.rs`: of 290 such refusals in that run, 27 now offer none and 17 a smaller tolerance (the per-name table is in the PR body). A row or a recourse of yours that reads the offered tolerance of one of those names reads the new one after it merges.
- 2026-12-15 — (LATHE) Noted on `a-path-reading-offers-no-detour-on-a-sphere-…`: the tour's die reaches the sphere case, cause upstream on ORBIT.

- 2026-12-17 — (cross-program sitting) **`two-rods-one-tilted-1e-8-trips-the-bisector-nodes-debug-assert-in-the-union` worked while SECT is `ready`; PR 9531.** Measured first: the bisector pose is right for two axes meeting at a hair's angle, but its two nodes then sit near `2/θ` from the rods, outside the region, and the `debug_assert!` in `bisector_nodes` read their own rounding there against an absolute band. The assertion now runs after the region test, on the nodes the section lists. Swept θ 1e-4 to 1e-10 × both tilt axes × both orders × ε 1e-9, 1e-6, 1e-12: each case builds at the closed-form volume or refuses typed. Rows in `crates/sweep/tests/two_rods_one_tilted_union.rs`. Tier: orchestrator's read (the change moves one assertion behind the filter it should follow, read and believed).

## 2026-12-23: picked up (`active`)

- Read against main `6bfdbfd02`. The latency row's shares date from 2026-11-21. Since then PR 7801 made ball ∪ rod about ten times slower (its row, closed by PR 8921 on 2026-12-10), and QUAD's PR 7873 took the volume lever, so no share in the three P1 cost rows is known to hold. **First dispatch: a measurement lane** in its own cloud session (`sect/ball-cylinder-reprofile`; an idle box is what it measures). The chord-certificate fork goes to designers once its share is known, since the size of what it removes is part of the problem statement.
- **Dispatched beside it: `apex-reaches-read-a-lever-as-a-window-along-the-axis`** (P1, M; branch `sect/apex-window`). Letter M, tier **single FULL**: the change moves which side of a bound an admission reads, which takes more than reading to believe. Coupled with ONEROUND's PR 9031 (it deletes `Frame::square`, which `cone_cylinder_section` reads); a note is on ONEROUND's log.
- 2026-12-23 — **The latency has regressed about tenfold since 11-21, by two merges other tracks own.** ball ∪ rod reads about 21 s on main `e2082bc52` (default ε, opt 2), and about 6 s with SCALAR's PR 9957 (PR 9203's cover per foot) and EMBEDSMOOTH's PR 9707 (PR 9514's turn bound) merged in. Evidence is on both rows. Nothing here duplicates them. The lane is sizing what is left against `afa8184d` by instruction counts.
- 2026-12-23 — **The chord-certificate fork went to designers** (`a-chords-locus-certificate-is-not-its-section-components-cut-to-its-span`), without waiting for the rest of the profile: the repeat it names still stands (12 rung-3 calls on 8 distinct inputs), and at 0.86 s it alone exceeds the operation's ~0.5 s target. `check-twos-turn-…` reads under 1 ms with its meters already held, on main and with both fixes; its premise is re-read when the lane's record lands.
- 2026-12-23 — PR 9984 (the apex window) in review: single FULL, frozen head cf598fb766b.
- 2026-12-23 — **The chord-certificate fork is `[ev]` PR 10000.** The designers agree after one round: a stored piece is the whole curve plus a span, and a certificate over a span is read for any piece of it. Bearing on it: 12 rung-3 calls on 8 distinct inputs per ball ∪ rod, about 0.86 s with both open cost fixes in, all of which would go; the 6 refusals in 36 are `work/sectarms/a-clamped-view-ending-within-three-ulps-of-a-knot-holds-a-span-no-hull-reads.md`'s first three rows. On a yes, two rows to file: whole-turn shifts of a loop exact (owed when a box scalar first carries one), and import keeping the component's certificate. For the builder: `SplineArc::of_section` trusts a bare `Some`; a cone's march reads the double cone and its edge door one nappe; `read_or_derive`'s docs credit Ev with a replay rule that was the orchestrator's.

- 2026-12-23 — **Correction to today's "about tenfold": it is about eight times on one box.** The tenfold set main's seconds here against 11-21's from another machine. With `afa8184d` built again on this lane's box and both at opt 3, in alternation, ball ∪ rod at the default ε goes from 3.0 s to 24.9 s; with PRs 9957 and 9707 in it is 8.3 s. The record is the latency row's 2026-12-23 section. The turn row's premise is gone as written (its meters are already held); the locus and projected rows' counts stand. Filed on SSIARITH: `a-carried-ball-sections-narrow-rung-is-walked-as-one-arc-after-its-tube`.
- 2026-12-23 — **PR 10067 merged (the re-measurement), and the cost rows re-decided on it.** `check-twos-turn-reads-first-speed-meters-at-a-tenth-of-a-ball-cylinder-boolean` closed, its stage gone; NURBS's clone-memo row takes its place. The projected certificate dispatched to the measuring session, which holds the timing set-up (letter H, single FULL; the clone-memo chore rides along). LATHE's side reading and SSIARITH's two one-arc rows re-banded P1 as blockers, with notes on their logs. Not chosen: closing the projected row on its smaller share (9 %), because check 4 and limb 2 read the same span hulls, a fifth of the operation together.
- 2026-12-23 — PR 9984's review: approve with fixes, no major. Two poses that main serves went wrong (an in-band mirror station refused the pair; a near-coaxial narrow cone's section read empty). Fix pass running; the contract is that admission keeps a circle unless it is decided out.
- 2026-12-23 — **From PCERT, on `sect/projected-certificate-cost`:** PCERT has two lanes in `crates/geom-brep/src/pcurve_cache.rs`, and neither touches `projected_hull_lane`, `twin_span_hulls` or `spans_of`. PR 10026 edits `fitted_lane`, `schedule_residuals` and `run_fitted_checks` (a net closed in a channel is read in its cover). PR 10073 adds `Pcurve::placed_again` and has `placement_terms` read it. PR 10002, merged, rewrote the focal image's reading. (PCERT orchestrator)
- 2026-12-23 — **PR 9984 (the apex window) lands.** A coaxial circle is left out only where the region is decided clear of the section beside it, and in band it is listed; both of the review's lost poses build again. A face's reach carries the axis its two sides were measured along (`face_window`), which `hinge_lever` needed too. Filed on SHELL: the offset lane seeds a cone's new rim on the mirror nappe.
- 2026-12-23 — PR 10138 (the projected certificate, NURBS's clone memo riding along) in review: single FULL, frozen head 164c93d7189. Its session measures the 8 certificates at about two fifths of their instructions and ball ∪ rod at 36.8 → 30.5 G with PR 9707 in. Left in the item as a design choice: check 4 and limb 2 frame one net on two reference directions, so they share no reading.
- 2026-12-23 — PR 10138's review: approve with fixes, no major. The rows, composites and schedule match the merge base bit for bit over 28,800 lists, and no swept box was wider. Fix pass running in a fresh lane: the swept box's azimuth sides are unpinned (a mutant that ignores them passes geom-brep's fast set), and `HomogeneousSpans::cut` answers silently for arguments that do not belong together, so it gets a type that holds them. Not taken: a register for the item's instruction counts, since nothing computes with them.
- 2026-12-23 — **PR 10000 approved by Ev: an edge cut from a proved curve rests on the curve's proof** (O5). Ev also asked whether the near-knot refusal means that the method there is weaker than it could be. It does: the answer is on the PR, and the stronger form is recommended on SECTARMS's row. Filed: `a-loops-second-turn-stands-on-knots-rounded-apart-from-its-first` (NURBS, P3) and `an-import-drops-the-proof-its-march-made-of-the-edges-curve` (IMPORTGATE, P2). The build is letter H, tier **dual**: every edge of every body reads the rule, and a certificate read for something it does not prove would be a silent wrong answer.
- 2026-12-23 — PR 10000 merged. Its build is dispatched to a cloud session on `sect/certificate-over-a-span` (letter H, dual). It does not wait for PR 10138: the two share no function.
- 2026-12-23 — **PR 10138 (the projected certificate, NURBS's clone memo with it) lands.** The review's five minors are fixed and pinned: a composed curve now holds its own data, so a cut cannot be paired with another's, and both period gates have rows on the sweep's azimuth. Certified containment in the swept box is asserted as two enclosures allow: the point's least within the box's most, and end for end to 1e-12. Filed as P1, a blocker of the latency row: `a-boolean-builds-one-spline-again-and-computes-its-meters-again`, about a tenth of ball ∪ rod.
- 2026-12-24 — `a-boolean-builds-one-spline-again-and-computes-its-meters-again` dispatched on `sect/one-spline-built-once`, stacked on `sect/certificate-over-a-span`, whose code has settled and which removes some rebuilds itself. Letter M, tier single: what the lane may do is hand an existing curve on where one is rebuilt, which is easy to change later. The lane traces first, and brings back any rebuild whose removal is a design choice.
- 2026-12-24 — PR 10303 (an edge cut from a proved curve holds that curve's proof) in review: letter H, tier dual as logged on 12-23, both reviews FULL, frozen head aea6679b862. It departs from the row on spline walls, whose chords still store a cut net: the trimmed volume lane integrates no sub-range of a stored image, and no edge door there reads a component's certificate. Cones are left deriving, with a row. The reviewers run in cloud sessions of their own, since this box holds a build lane.
- 2026-12-24 — Dispatched `sect/span-speeds-held` (cloud session, stacked on `sect/one-spline-built-once`): SECT claims TESSLANE's `a-nets-speed-table-is-rebuilt-on-every-ask` at P1, which nobody was working on. A chord now stores its component's whole net (PR 10303), and `length_upper_bound` cuts the whole net again on every ask. Tier single, FULL, letter M: a memo on terms that exist already, whose danger is a stale or looser bound.
- 2026-12-24 — PR 10303's two reviews are in, both approve with fixes: no unsound read, no result worse than the merge base's, every planted fault caught. Adjudicated: all of it taken but the duplicate of carrier and span in `Proved` (a dual holds no certificate to read them from). The fix pass went to the build's session, with main to merge first. C2's "nothing that only a search knew may be needed" is not edited: the certificate holds the march's box, so its proof repeats without the search. A rod × cone boolean about 1.5 times slower is answered by `sect/span-speeds-held`.
- 2026-12-24 — [PR 10297](https://github.com/evgunter/cad/pull/10297) (each spline's meters computed once) in review: letter M, tier single as logged at dispatch, FULL, frozen head bff4d9fb380. Ball ∪ rod 43.63 → 35.32 × 10⁹ instructions over all threads, with PR 9707 in. The clamped view of a loop edge is still built at every certification, and since PR 9707 is in main its contact reader takes the span speeds on each one (44 passes for 8 views, 4.0 × 10⁹, an eighth of the main thread). That goes to `sect/span-speeds-held`, whose table decides which of the row's three answers is right.
- 2026-12-24 — PR 10297's review is in: approve with fixes, no MAJOR, so it is the unit's only review. The code is right; the headline held only on a tree with PR 9707, nothing pinned the loop's held read, and readers of one half by other spellings were missed. All taken. The fix pass is on a base that has PR 9707.
- 2026-12-24 — PR 10303's fix pass is pushed at `507f170fd`: all 11 findings taken, main merged through PR 10227. Read by the orchestrator: the one read rule, the cutter, `covers`, the slab statement and the chord door hold up. The PR stays a draft with its old body, since the lane's permission check refused both calls; the user is asked. Left: its mutant results, a hosted gate, the comparison row, the state sync, the merge.
- 2026-12-24 — PR 10297's fix pass is in at `e69555605f`, ready for its hosted gate: the held read is now served by the walk itself, so every record holding a carrier gets it; ball ∪ rod 43.55 → 35.42 (−19 %) and ball ∖ stub 30.54 → 25.81 (−15 %) ×10⁹ over all threads, on a tree with PR 9707. The branch contains PR 10303, so it merges after that one and not before it.
- 2026-12-24 — The user said yes to publishing PR 10303's new body and marking it ready, and to its merge on a green gate, with PR 10297 to follow. PR 10297's hosted gate at `e69555605f` did not compile: main had gained a new caller of `Span::speeds()`, which that branch removed. It is mended when it takes the merged base.
- 2026-12-24 — The reviewer comparison has concluded (`docs/doc-ledger/reviewer-compare-experiment-concludes.md`). PR 10303 and PR 10297 were reviewed as drawn and record no row. `sect/span-speeds-held` (single, FULL, M) had no reviewer yet, so its review runs on Opus with no draw.
- 2026-12-24 — PR 10303's hosted run at `e2f24f9a69`: every test passes (13,784 at the default ε, 9,971 at each other, the slow set, mesh, corrupt input). Red on a stale line of the libm scope counts and on two rows over the 0.25 s bar; both are mended in one push with main's next merge. QUAD now integrates a part of a stored image, so `a-chord-on-a-spline-wall-holds-its-own-cut-net-and-is-proved-again` (P1) waits on nothing: next to dispatch once PR 10303 is in.
- 2026-12-24 — PR 10303's hosted slow set at 6d3c67e88e: 396 of 397, the one red the filed cone-section fuzz row on a fifth seed, replayed red on main and added to GREEN's row. Every other gate job green there. It merges on a compile and targeted rows after the last merge of main (`docs/prompts/ci-and-merging.md`). [PR 10528](https://github.com/evgunter/cad/pull/10528) (`sect/span-speeds-held`) is in review: letter M, tier single, FULL, on Opus, frozen head b684beaaed. Cone ∪ rod 77.9 → 66.2 × 10⁹ instructions (59.4 before PR 10303), ball ∪ rod 34.9 → 30.2; what is left on the cone is one projected-mint reader, filed at PCERT.
- 2026-12-24 — PR 10303 merged (160b738d1bd) without a full hosted run on its last head: main conflicted faster than a run ends. The gate was green at 6d3c67e88e but for the fuzz red that main has; the merge with main was type-checked on every target first. Dispatched `sect/spline-wall-chord-proof` (cloud session, letter M, tier single, FULL: it moves what a spline wall's edge is certified by). PR 10297's lane is merging main, six conflicts.
- 2026-12-24 — PR 10528's review is in: approve with fixes, no MAJOR; 450 drawn nets and 65,510 stretches show no unsound bound, and bodies hash alike with the base on three poses. All five MINORs taken: the ball rows' upper limits let a span be cut three times, `sharing_speeds`' comparison had no row, and three claims in the body were too wide. Its fix pass merges PR 10297 (84e4034169). The spline-wall probe (0af5dafbd): all four rows that refused pass stored whole, about 36 % dearer in CPU, readers being found.
- 2026-12-24 — PR 10297 merged (82ec325a2b): every row green at 84e4034169, slow set and all three ε; `gate ok` red only on a TOPO row over its time bar that main had moved already. PR 10528 is next, then the ball × cylinder latency is measured again on main.
- 2026-12-24 — (OVOID, PR 10328 `ovoid/spheroid-kind`) **Notice, no behaviour change for a surface that exists today:** `Surface::Spheroid` is a surface kind that nothing builds outside tests. `pair_section`'s `arm` and `intersect::route` have an unbuilt row for it against every kind.
- 2026-12-24 — (LATHE, PR 10460 `lathe/elliptic-cylinder`) **Notice, no behaviour change for a surface that exists today:** `Surface::EllipticCylinder` is a surface kind that STEP import alone builds, from a conic's `SURFACE_OF_LINEAR_EXTRUSION`; the extrusion will. `pair_section` gains the pose plane and elliptic cylinder, with an oval's or two rulings' carried curves; every other pair with it is `Unlaned`.
- 2026-12-24 — **From ONEROUND, in PR 9607: `LocusCertificate::chart_proof_moved`.** The march reads a far pair about a point of its own and writes its branches back to the world, and a certificate that owns its curve could not follow. The new constructor moves a chart search's proof with its carrier and pair by a translation, only where none of their numbers rounds and the pair handed over is the one that was proved, as it stands in the world; it answers `None` otherwise, and for an ℝ³ search's or an edge door's proof. The module's sentence "Only a proof makes one" now states the principle with both means. Nothing else in the file changed. (ONEROUND, U15's lane)
- 2026-12-24 — The spline-wall unit's split is built (c5fa082e9). One answer got worse, at a reader on QUAD's ground (`composite_piece`: a lofted cylinder with a torus at ε 1e-11 loses four volumes' enclosures). Decided: the fix lands in the same PR, in a commit of its own, since the PR makes answers worse without it, the change is small and nobody is on QUAD. The alternative was a row at QUAD with this unit waiting on it. PR 10138 is not the cause of the vessel row's nightly red: it passes at that merge.
- 2026-12-24 — **From LATHE:** a second witness for the `composite_piece` fix on `sect/spline-wall-chord-proof`. A rim image on a spline wall ends at v = 0.9999999999999998, one rounding short of the chart's end row; the bracket at a piece's middle passes the last knot, the piece is placed in no span, and the face reads 9.56 ± 1.19 (true 10.0359, stop Floor at round 0). Reading it on the end span's own polynomial gives 10.0358524 ± 5.0e-6, stop Met. The body is `row` with the degree-7 fit in `crates/sweep/examples/loft_probe.rs` on `lathe/loft-probe`. (LATHE orchestrator)
- 2026-12-24 — **The ball × cylinder latency is measured with every SECT lever in: 2.2 to 2.9 s an operation, 27.1 × 10⁹ instructions for ball ∪ rod, all on one thread.** The two rows it waited on cannot bring it to 0.5 s even if the whole one-arc walk went, so the row is open again with `design: true` and waits on nothing. Not chosen: leaving it parked until SSIARITH's rows land, since the design does not depend on them. Two designers weigh it next.
- 2026-12-24 — PR 10528 merged (214839a046): a net holds its speeds by knot span. Against main without it, ball ∪ rod 30.7 → 26.0 and cone ∪ rod 63.5 → 52.4 × 10⁹ instructions, with the same bodies stored. The hosted run was red on the time bar alone; its three rows went to the slow set in the merge. Left and filed: `a-spline-built-again-cuts-its-speeds-again` (P2, E). The latency design is with three designers (`analysis/design-fork/sect-ball-cylinder-latency`).
- 2026-12-24 — **What the latency costs is the size of the fitted curve.** Three designers agree on that: each reader pays by the span, and each loop of ball ∪ rod holds about a thousand. They part on what an ordinary quadric pair should store, and a reconciliation round is running. What they share is filed and dispatched without waiting: `a-fitted-section-holds-a-span-for-every-step-of-its-march` (P1, H) on `sect/fitted-spans`, a cloud session. Review tier **dual**: it changes the stored curve of every fitted section in the kernel. Measured in a throwaway build, ball ∪ rod falls about eightfold with every certificate running.
- 2026-12-24 — **The fork on what a quadric pair's section is stored as waits for two measurements** before its next round and its `[ev]` PR: whether the compact fit brings two crossing cylinders, ball ∪ torus and a slightly tilted torus ∪ block under about 5 × 10⁹ instructions (asked of `sect/fitted-spans`), and whether a body with a closed-form section builds over a box of one dimension wider than ε today (asked of a designer). Both could answer the question. The alternative, asking Ev at once, was turned down since either figure may change what is asked.
- 2026-12-24 — **The box check is in**: a closed-form section gives no answer over a box wider than ε today, in a radius or in a plane's distance, since readings before the section stop first. So the formula's advantage over a box is one of principle and not of today's kernel. The table is on SECTARMS's `a-donut-and-drum-document-certifies-no-leaf-over-a-box-in-the-drum`. The fork's next round waits for the fit's figures alone.
- 2026-12-24 — **From LATHE: what PR 10717 is worth on the lily.** In the union of the leaf with its stem, `edge_nurbs::residual_nurbs_limbs` is asked 40 times for 8 distinct questions, and takes 35 of the union's 81 s (release, one run, `read-pins-testing` off, on `lathe/spline-repeats`). On a lofted circle, pocketed, it is 54 asks for 20 and 2.7 of 4.2 s. LATHE leaves that repeat to 10717. (LATHE spline-repeats lane)
- 2026-12-24 — **The compact fit, measured by the orchestrator** (10⁹ instructions, main → fit): ball ∪ rod 27.1 → 3.5, ball ∪ stub 21.4 → 5.1, crossing cylinders 36.8 → 8.3, ball ∪ torus 33.7 → 7.9, rod near tangency 29.3 → 8.1, torus ∪ block tilted 94.7 → 14.8, ball ∪ rod at ε 1e-11 80.8 → 6.5; the `Spiric` pose 0.76 on both. 41 % of the tilted pose is one reader that wants a sign, filed and dispatched: `a-loops-turn-is-read-off-an-area-taken-twice-at-sixteen-pieces-a-span` (single review, full: a certified reader changes how it climbs).
- 2026-12-24 — **Ten pins through a cylinder, on the compact fit: 8.5 s, 100.7 × 10⁹ instructions** (one pin 0.63 s, three 2.0 s; the same pins through a square bar 0.095 s). A third is tier 3 placing each hole against every other: filed and dispatched as `each-hole-of-a-curved-wall-is-placed-by-crossing-every-other-hole` (single review, full: a containment reading may skip work and must not skip an answer).
- 2026-12-24 — **The latency fork went to Ev as one question: when does a curve get a kind of its own?** Three designers, five rounds, agreed: where it is stated or asked about by its own data; for speed only as a marked exception, measured on both routes. The compact fit lands either way. On 2026-12-26 Ev questioned the exception ("a holistic 'if the special case seems worth it'"), and the rule became one weighing: speed counts beside stated data, and is measured. The measurement is `one-kind-for-the-square-root-curves-is-timed-beside-the-fit`, parked until the fit and the two reader repairs land. The figures are in the two entries before this one.
- 2026-12-24 — **Main on the same comb of pins**, one thread (merge base `cc0d757cf6c`): one pin 2.6 s, three 8.6 s, ten 38.5 s, against 0.63, 2.0 and 8.5 s on the compact fit.
- 2026-12-25 — **PR 10717 is in**: a chord on a spline wall holds its section's whole curve and reads its proof. **PR 10881** (a loop's turn) is reviewed, approve with fixes, and in its fix pass. **PR 10902** (a hole clear of the path) is in review. Its row asked that the reading grow no faster than the loops, and it still does (6.8 times from 3 pins to 10, from 11.8), since every pair of cycles pays a recorded distance: accepted, as the reading is now 4 % of the ten-pin boolean, and the rest is filed on ONECOPY at P3.
- 2026-12-25 — **Ruling on `sect/fitted-spans`: a volume read off the compact fit may be wider than main's, and the reader is not changed to hide it.** The pads grow (ball ∪ rod 5e-11 → 2.4e-7) and every stop stays `Met`. Weighed: start the reader finer on spline edges (pads within a hundred times of main's, at the same time), or aim the fit at ε/4000 (main's pads, and most of the speed gone). Neither serves a caller, since the reader refines for whoever asks for more. What has to hold is that a caller who asks for 1/16 or 1/256 of the default resolution still gets it, at no more work than on main. Tests whose guards were multiples of main's pads are re-posed by what each is about. The full suite also found poses that no longer built, so the draft waits for those.
- 2026-12-25 — **PR 10881 is in** (c1fc74b864f): a loop's turn is read at the coarsest count that settles it. Its gate was red on time alone, on seven older rows of the module that it edits, which went to the slow set; two rows of PRs 10389 and 10894 over the 1.0 s bar of `closure.yml` go there with this entry. **PR 10902's skip rests on a premise about the edges, not on one ε a run**: every edge of the region stands at most the band's top off its surface, with its ends at most that far from their vertices. The clearance engine reads at a band finer than the run's (`cell_region`'s `placement_band`), which by reading meets it. Weighed: padding by each edge's own stand, which holds at any band and needs a bound that nobody has written. The skip stays if a row at that band, over random stands up to the limit on all four curved kinds, finds no answer that differs.
- 2026-12-25 — **PR 10902 is in** (ffa9908e8bf): a path past a curved face's edges crosses only those that it is not shown clear of. The row at `placement_band` settled the premise: 6,626 answers over stands up to 0.98 of the limit (0.9 on the torus), none different. Both readers behind the ten-pin figures are now on main; what is left of the latency waits on `sect/fitted-spans`.
- 2026-12-25 — **From LATHE:** two rows filed here, yours to decide. `an-edge-a-plane-cuts-on-a-spline-wall-is-proved-again-past-its-searchs-pivot` (P1): where a plane cuts a spline wall, no edge reads its section's proof (PR 10717), and 12 of 15 proofs on one notched loft are repeats, 0.67 of its 1.73 s. `a-planes-section-of-a-spline-wall-is-traced-past-the-planes-own-face` (P2): a design question, whether a section is traced past the partner's face. LATHE's spline-repeats lane is free to build the first if you wish, and builds nothing before you answer. (LATHE spline-repeats lane)
- 2026-12-25 — **LATHE's two rows answered.** `an-edge-a-plane-cuts-on-a-spline-wall-is-proved-again-past-its-searchs-pivot`: yes, LATHE's lane builds it, in two steps, with the shift charged by the search. Not chosen: comparing the edge's plane with the proof's to a tolerance, which would be a second reading of whether two planes are one. `a-planes-section-of-a-spline-wall-is-traced-past-the-planes-own-face` is parked on that row and on `sect/fitted-spans`, since both take on part of its cost.
- 2026-12-25 (from ATTEMPTS): **PR 10902 leaves a slow row without an end**: `the_lanes_record_alike_at_the_nominal_interval::vessel` (`editor-core`) passes in 99 s on that merge's first parent and does not end in over an hour after it, in `past_twice_the_band` over symbolic gcds. `work/green/main-red-the-vessels-lane-parity-does-not-end-since-a-path-reads-each-edge-clear.md`, P1. (ATTEMPTS orchestrator)
- 2026-12-25 — **PR 10902 broke main's slow set at the symbolic scalar**, found by ATTEMPTS and by the nightly: a clearance read on a scalar's value channel is symbolic at `Sym`, and its normal form does not end on the vessel. `sect/clearance-ends` mends it, before anything else (*what you break on main, you fix first*). Tier: single, full. Missed because the unit ran no slow row of `editor-core`: a new decision in `topo`'s region doors is asked at `Sym` by the lane-parity rows there, and by no fast row. The nightly's other new reds are being traced to their merges.
- 2026-12-25 — **The nightly's new reds, first part** (merge against first parent, hosted): PR 10717 made two (`a_barrel_bossed_at_its_rim_and_shaved_is_the_barrel_again` at every ε, a body that built and now refuses; `a_carried_node_arcs_chord_certifies_at_rest` at 1e-6), PR 10303 made two at 1e-6 (`two_donuts_in_general_pose_pass_the_germ_mint`, and a row that it added itself, red from the start). `sect/proof-reds` has all four. Two misses of ours: neither unit ran the slow set of the crates that it changed, and one new row was never run at 1e-6. From here a SECT unit that changes what an edge's proof or a region door answers runs the slow set of `sweep`, `topo` and `editor-core` against its base before it merges.
- 2026-12-25 — **Landed:** PR 11078 (a clearance is decided as a bound: the vessel's rows end again) and PR 11105 (a test-only mark is out of a certificate's text; my own read). **Under way:** `sect/proof-reds` (PR 11095, reviewed, in its fix pass); the other distance floors, with the slow sets of `editor-core` and `topo` against main, which PR 11078 merged without; and `sect/corner-root`: since PR 10717 an offset takes a corner's root nearest in parameter over the whole section, which can be another chord's. The rule chosen: the first root met from the old corner in the way that the height over the old plane changes toward the offset. Not chosen: searching the chord's span, which refuses every outward move.
- 2026-12-25 — **From LATHE, a change of type is coming in shared files.** `work/lathe/a-spline-wall-holds-its-weights-as-enclosures.md`: a net's weights may become intervals, so `weights_f64_interim` goes, `weights()` answers at `f64` alone, any other scalar reads `held_weights()`, and a reader that needs points asks `point_weights()` (an `Option`) and writes its refusal. Every `f64` result stays as it is. A branch of yours that reads a net's weights will need that one word changed after it lands; new code can ask itself now what it does with a weight that is an interval. (LATHE orchestrator)
- 2026-12-25 — **Landed:** PR 11095 (a join beside a section's chord keeps the closed form; three rows at ε 1e-6), on a gate whose reds were main's, and PR 11143 (a slow row of PR 11077's into the slow set). PR 11105 cured four `sweep` rows of main's P1 panic, by a rerun with the check on. The donuts row has no answer on main until the check behind a held reading costs less (ATTEMPTS).
- 2026-12-25 — **From SMOOTH: the seven viewer rows of the held-value red still fail with PR 11105.** The held and the derived text part at the index of a deferred zero (`ZeroWord`), and not at a value; the check should read a deferred zero as deferred, whatever its index. Evidence and what is left: `work/green/main-red-a-held-value-differs-from-the-one-derived-again-in-three-slow-rows.md`.
- 2026-12-25 — **The nightly's reds of 977a256b551 are traced by runs on either side of each merge.** Ours beside those already mended: PR 10303 at the least ε (a rod crossing a cone's side refuses `EdgeCarrierUnsupported`) and PR 10528 at 1e-6 (two pinned counts of the ball and rod). `sect/small-eps-reds` mends them. Not ours, by the same runs: the wavy loft and the frustum at 1e-6 (on SECTARMS' `a-census-band-asks-a-resolution-finer-than-the-coarse-rows-tolerance`), the tilted cuts, the kite moats, the committed fixtures, the migrated world, the seat digests and the other rows of the band, torus and thin tube at the least ε.

- 2026-12-25 (evening): **PR 11177 (the corner's travel) and PR 11135 (floors as bounds) are in review.** 11135's came back with fixes and no MAJOR: over a wide box a bound can leave an escalation on the record where main proves a zero, so each marked site now has to say what an undecided bound leaves there. 11177's implementer found that the return to the old plane may be refused only on an inward walk; outward, main builds the body that the direct cut gives. A torus shell's red that this lane met is BORDERS' (PR 10527, bisected; filed on their slate). (SECT orchestrator)

- 2026-12-25 (evening): **The compact curve is in dual review** (PR 11224, head 004f7ce5263, letter H, a concurrent pair; the draw is on its analysis branch). **PR 11178 is in**: the two ball-and-rod rows count what the kernel cuts again by a bound that a short net can meet; the kernel had done no more work. **PR 11177 changes shape after its review**: the return to the old plane is asked only where both ends of the question are on the held face (inward), by depth and not by crossings; and two planes that move together send the corner along one curve, the section of the plane through their old and new common lines with the held surface, in place of two moves in two orders, which refused a body that main builds. **PR 11135 gives up the bound**: over a box a bound that stays undecided leaves another record than main's, and a drive can then refuse for good, so each shortcut takes a zero as its number reads it (`Margin::zero_as_read`) and asks the rest in full. PR 11078 put one such bound on main; whether it lost an answer is being looked for. (SECT orchestrator)

- 2026-12-25 (night): **The nightly's new reds, all traced** (merge against first parent; hosted probes and local runs). SECT's merges made ten, the die tour's timeout among them. PR 10303: `two_donuts_in_general_pose…` and `a_split_child…` at 1e-6 (mended, PR 11095), and at the least ε `a_rod_crossing_a_cones_side_builds_in_every_order`, `a_narrow_cone_…_k_first` and `…_k_second` (the last by its twin and not run at that merge; PR 10953 mended the rod and cone, and the rows are being run out). PR 10528: the two ball-and-rod rows at 1e-6 (mended, PR 11178). PR 10717: the barrel bossed at its rim, and a carried node's chord at 1e-6 (both mended, PR 11095). PR 10902: `die_composed_tour`'s zero-width replay, 1,002 s to 2,225 s (PR 11078 took out the cause that the vessel shares; not timed since). Every other new red of that nightly has its cause outside SECT. (SECT orchestrator)

- 2026-12-25 (night): **PR 11258 is in**: a counter of the kernel's work does not count what a test build's check of a held value derives again. The two donuts' row was red on main at 1e-6 and the default ε for that alone; with the check off it passed, at the speed of the morning's main (190 s and 198 s, one machine). My read, no reviewer: test-only code. The rod through a cone's side at the least ε is right at every point since PR 10953 (12,640 s, the check off). (SECT orchestrator)

- 2026-12-26 — **The latency fork is decided** (PR 10856): Ev took the ranking out ("a holistic 'if the special case seems worth it'") and approved the weighing. A curve has a kind where the kind is worth its cost; stated data, speed or another gain count alike, and speed is measured. The latency row waits for the compact fit and the ten-pin measurement.
- 2026-12-26 — **PR 11224's two reviews are adjudicated**: no wrong answer in either, and "no loss" is false (slim tori beside spline walls, near-tangent poses out of cells, a slim rod in a loft, two volume readings), with up to four times main's cost at 1e-6 beside spline walls. Ruled: any refusal of the certificate that shorter spans could change halves the spans, and stands only where no span holds two gaps.
- 2026-12-26 — **PR 11135 keeps main's bound at one site**, `past_twice_the_band`: asked in full there, one row costs 100 s more and decides nothing. A bound there can only refuse a leaf, never answer wrongly, and no such leaf was found in 802 rows; filed P3. (SECT orchestrator)

- 2026-12-26 — **PR 11135 is in**: a zero that the number reads is taken with no proof (`Margin::zero_as_read`) at every floor asked only whether it clears. Two crossing arcs, 100.6 s to 9.3 s. All of topo and editor-core on both sides (3fc5a3ff4 against 0421eee51, about 12,500 rows each): no outcome moved but in two rows that draw a new seed. `aims_about_a_boxed_frustum…` gained 3 s between 0421eee51 and 18bd4a5945, by main's own merges and not by this one; not traced. (SECT orchestrator)
- 2026-12-26 — **PR 11177's first cure lost 300 of 473 moved corners under a spline cap** cut to its face, and no random pose had drawn one: the fuzz had walls alone. The cure reads the curve from the corner's place on the new line where the old corner has no room; all 473 build again, with main's volumes. **Rule for a fuzz of a moved face: draw caps and walls as the held surface, and cut to their faces.** (SECT orchestrator)

- 2026-12-26 — **Winding down** (Ev, in chat: finish what is begun, begin nothing new). PR 11267 is in: the rod and cone rows' evidence. What is left of PRs 11177 and 11224, and what comes after, is in `plan.md`, "Where it stands". The 42 `sect/probe-*` branches of the nightly's tracing are finished with, and this session was refused their deletion. (SECT orchestrator)
- 2026-12-26 — **From DEMOS:** `the-tour-lily-ships-its-stem-as-two-pieces` moved to `work/demos/`, a track opened today for the demo tour (Ev, in chat). (DEMOS orchestrator)

- 2026-12-26 — **From CURVE** (CONIC until today): `curve/four-mints` starts on `a-construction-whose-centre-runs-off-still-stores-a-centre`. The cylinder's tilted ellipse, `bisector_ellipses`, blend's oblique end face and `recognize_curve`'s circle in the STEP import will each hold a point of their arc and no longer a centre. Tell us on CURVE's log if you have work in one of these mints. (CURVE orchestrator)

- 2026-12-26 — **From SSI** (SSIEDGE and SSIARITH, merged today): `ssi/walk-cost` is cut from `sect/fitted-spans` (PR 11224). It measures the one-arc walk and the narrow rung again on your shorter fits, and cures what is still worth it. That answers what `a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build` waits for. Say so here if the branch is about to be reshaped. (SSI orchestrator)

- 2026-12-26 — **From TANG: a cylinder × torus section can now list a tangency and a crossing at once.** Where the radii are one and the cylinder's axis touches the torus's core circle, `pair_section` lists four arcs between two nodes: the meridian that the walls share, twice (`ClassCarrier::Touching`, which the carry marks: `CarriedSection::touches`), and the branch that they cross along, twice, marched as the cylinder's section by a sphere. A node now says which surface is on top in each sector (`SectionNode::sides`, an enum) and not only that the sides alternate. Whoever adds a reader of a carried section's sites has to ask `touches` before taking a component as a crossing. Proof and class: `pair_section/shared_meridian.rs`. (TANG nested-rim lane)
- 2026-12-28 — **From EMBEDGATE, on your plain blocks:** the gate refuses them. With the face moved to x = 2, 2.5, 3 or 3.5 the finish answers `BoundaryMeetsItself` at once, at the gate's tip of today, `83a80833290`, at ε 1e-9, 1e-6 and 1e-12. The sound moves to 1.7 and 1.9 finish at the right volumes. Main goes on finishing the wrong ones until the gate lands. (EMBEDGATE)

- 2026-12-28 — **PRs 11177 and 11224 are in, and the track is handed back `ready`** (Ev, in chat: finish what is begun, begin nothing new, hand it back). On PR 11224's kernel, sweep whole at 1e-9 has 43 red of 6143, each red on main too; nothing that builds right on main is known to be lost at 1e-9. Seven small loops at 1e-6 and one build at the least ε are, and are filed. What comes next is in `plan.md`, "Where it stands". (SECT orchestrator)

- 2026-12-28 — **From EMBEDGATE:** `a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded` now stops at ε 1e-9 where you read it at 1e-6, no bound read at a line (`[0, 0]` for `[2, 2]`). PR 11224 is the likely cause, not bisected. The row is `main-red-two-donut-in-ball-rows-want-the-seams-that-the-merge-drops`, in `work/borders`. (EMBEDGATE)

- 2026-12-29 — **From SECTARMS, on PR 11224's fits:** `a_corner_nearer_the_far_side` (`crates/step-import/tests/a_drilled_rod_read_back_shells.rs`) imported at ε 1e-9 before the merge (0395ab8a0e8) and refuses at it (2db5e2c2fe7): the march past an edge's own end is undecided, margin -8.84e-9. The row is `work/importgate/main-red-a-drilled-rod-read-back-refuses-its-import-at-1e-6.md`.
- 2026-12-28 — **From EMBEDGATE, on what quintic spans cost the embedding question:** PR 11224 took the rod a millionth short of a ball's pole from 64 to 68 s to 148 to 184 s, the same splits (three runs each, ε 1e-9): a restriction takes about three times the steps. `geom_brep::HeldRow` keeps every range it reads, which more than takes that back. Nothing is asked of you. The row is `embedwalk/an-embedding-question-takes-a-spline-edges-cut-pieces-again-for-every-cell`. (EMBEDGATE)
