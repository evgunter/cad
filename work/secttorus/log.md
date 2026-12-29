# SECTTORUS — log

## 2026-12-17 — picked up
Picked up `ready` on Ev's request in chat (Claude Duet: the orchestrator runs as a Duet task and every lane as its subagent in the task's own container; no Claude Code or remote sessions, Ev's instruction). No other session holds the track: no open `secttorus/` PR. Program `active`. No monitors are armed (`local-scripts/monitors/README.md`'s note stands); the orchestrator subscribes to its own PRs.

The slate's one P0/P1 row is `c5-plane-torus-cone-cylinder-arms` (P0, X, design). Its P0 band came from lily wall 8, and on main wall 8 builds at ε 1e-9 (`demos/tour/src/lily.rs` `wall8_measures`); at 1e-6 and 1e-12 it stops on SSIEDGE's and SECTARMS' rows, not here. The tilted pose's section is built on the value (`pair_section/plane_torus.rs`, ORBIT PR 7713), and the touching poses (U-H1) are no longer held by D10. So what the row still carries, and at what band, is measured before anything is built.

**Dispatched:** lane `secttorus/c5-survey`, a read-only survey on main (Opus 5.5): the tilted, axis-parallel and touching (U-H1) plane × torus poses through the six public ops, and whether the rows parked on this one (`sectarms/a-nurbs-face-against-a-torus-has-no-section-arm`, `tang/a-ring-on-a-cone-or-torus-face-has-no-island-winding`) and this track's P2 `tilted-plane-torus-rung-three-arm-is-unretired` still read true. **Tier: orchestrator's read** (a measurement, no code lands).

Coupling: SECTCONE's U2 (`sectcone/the-plane-torus-conic-pairs-on-the-section-value`, lane `sectcone/plane-torus-on-the-value`, dispatched today) moves plane × torus onto the carried lane in `pair_section` and `join.rs`. The survey measures main; anything built here after it is told of U2. (SECTTORUS orchestrator)

## 2026-12-17 — the c5 survey; the row closed and split
The survey (lane `secttorus/c5-survey`, Opus 5.5, read-only, main `8bb750d9d5`) ran the tilted, axis-parallel and touching plane × torus poses through the six ops, both orders, at ε 1e-6, 1e-9 and 1e-12, with volumes checked against an independent quadrature. The general rung is built (PR 7713) and U-H1's sectors build, so `c5-plane-torus-cone-cylinder-arms` and this track's `tilted-plane-torus-rung-three-arm-is-unretired` closed. What still refuses is filed where each stop lies (the c5 row's closing section lists them): the 45° march refusal (P0, here), the seam touches (P1, TANG, beside the ball's rows), the touches inside a face (P2, here), a 1e-12 ring homing (P2, here), a cusp edge in box ∖ one-face torus (P2, HELDRECORDS). TANG's ring row is re-parked on ORBIT's ring-run row; SECTARMS' NURBS × torus row loses its c5 blocker.

Banding, logged: the seam touches went to TANG at P1, not here at P0. A donut on a table is everyday, as the ball on a brick was, and that row was P1; the stop is TANG's reduction, where the ball's siblings live. The off-seam touches are P2, as the ball's seam-meridian touch is.

**Dispatched:** `a-plane-tilted-45-degrees-against-a-torus-refuses-its-march-at-limb-three`, lane `secttorus/tilt-45-march` (Opus 5.5), measure-first. **Tier: single, FULL** (Fable 5.2): the cause is in a certified walk's margin and is not traced, so believing a fix takes more than reading it. Letter H. The raising file (`ssi/certify.rs`) is SSIARITH's and SSIEDGE's ground; the lane runs `work.py territory` and says in its PR how the fix sits there. (SECTTORUS orchestrator)

## 2026-12-17 — the 45° march: cause measured, a design question weighed, not put to Ev

The lane `secttorus/tilt-45-march` stopped before any change, as briefed, at a fork: the section crosses a cover box's boundary exactly on a box edge (the hull-plus-uniform-pad boxes put the edge on the plane when |a| = |b|), and the ℝ³ one-arc walk isolates roots only strictly inside a face piece. Measurements are in the row's "Where it is raised".

Weighed by two designers on the protocol's dispatch (bytes 219, 136: two designers; mapping on `analysis/design-fork/a-crossing-on-a-box-edge`). Both, blind, reached one final state: the walk counts every simple crossing of the box boundary once wherever it falls, the cover unchanged; every cover-side answer rejected. **Not put to Ev, unilaterally:** one answer, no ratified principle changes (the README's "ℝ³ faces by Krawczyk" is a means clause, re-worded with the code, per CLAUDE.md "a detail is the current means"). So no `[ev]` PR and no fork-log row (rule 1 counts only forks that go to Ev). Alternative considered: putting it to Ev anyway as a fork; rejected because nothing in it is a preference of Ev's and the P0 would wait on it.

Filed for SSIARITH: `the-four-dim-one-arc-walk-cannot-count-a-simple-crossing-on-a-box-edge` (P2, M), the ℝ⁴ walk's same blind spot (`EndOnSides`), by reading.

**Re-dispatched:** the same row, lane `secttorus/tilt-45-march` (Opus 5.5), to build the agreed rule in the ℝ³ walk. Tier: single FULL (Fable 5.2), unchanged. Ground: SSIARITH's and SSIEDGE's (`ssi/one_arc.rs`), both `ready`.

## 2026-12-20 — the 45° march landed (PR 9541); the track handed back

Built the agreed rule: the ℝ³ one-arc walk counts a simple crossing on an edge, at a corner or on a cut of its own, and one root once. Review tier raised from single FULL to dual at review dispatch, before the draw (a new uniqueness proof in the certified section): byte 111, arm FF. R2's first dispatch was refused by the weekly Fable limit; Ev was asked whether to run it on Opus or wait, did not answer, and R2 ran on Fable after the reset (an unfair pair, recorded, not tallied). Both reviews APPROVE-WITH-FIXES; the fix pass took the union (narrowing, the fold gate, seven pinning rows, an off-centre e2e row, docs, main's census drift). Row: `docs/second-reviewer-log/rows/PR-9541.md`.

The fat torus at 45° at 1e-12 stands down at ring homing past the march; its evidence is on `a-tilted-plane-against-a-donut-refuses-ring-homing-uncrossable-at-1e-12` (P2). Filed on ssiarith this sitting: the ℝ⁴ walk's edge/cut row, the NaN-margin payload (P3), the hair-off-an-edge residue.

**Handed back:** SECTTORUS has no P0 or P1 row left (the rest is P2 and below), so the program goes to `ready`. Survey and lane scratch are local only; nothing in flight.

## 2026-12-22 — from ORBIT (cross-program sitting)

Filed `a-rod-through-a-donuts-tube-marches-for-most-of-an-hour-at-1e-12` (P2, M). A thin rod through the donut's tube runs three ops in 37 s at ε 1e-6 and 325 s at 1e-9 in a dev build, and over 44 minutes without finishing at 1e-12; one stack sample sat in a plane × torus section site's foot search building spline cover nets. The pin that meets it stands down at 1e-12. (ORBIT, cross-program sitting)
- 2026-12-25 — (SECTCONE, `sectcone/pair-own-reach`, PR 11236) **Seam note: `pair_section_over` and the pair's own region.** `geom_brep::pair_section` now dispatches through `pair_section_read`, which takes a `Reach` (`Reach::Ball` from `pair_section`, `Reach::Region` from the new `pair_section_over`), and every arm but plane × cone reads `Reach::ball` of it. The torus and sphere arms read their own balls as before and read no region, and the table hands a region of its own only to plane × cone (`geom_brep::reads_its_own_region`), so no torus or sphere pose changes here. Making the other arms read the pair's own region is filed as `work/sectcone/the-other-region-arms-read-the-operations-region-not-the-pairs-own.md`.

## 2026-12-24 — seam note from SECTCONE (PR 10843)

SECTCONE's `sectcone/tangent-circle-clear` (PR 10843) touches this program's ground in `geom-brep` `pair_section`:

- `torus.rs`: `tangent_parallel_component`, `sphere_torus` and `cylinder_torus` take the operation's region.
- `plane_torus.rs`: `plane_torus` takes it too.
- `cone_torus.rs`: `cone_torus` takes the region and the band.

A coaxial pose's tangent parallel, the plane's cap circle and cone × torus's tangent component are now listed, with their tangency among the verdicts, only where the region is not decided clear of their ball (`pair_section::locus_listed`). With no region each arm reads as before, and the poses' rows are still read over the torus's ball.

Filed on SECTCONE's slate, on this program's ground: `a-torus-pairs-tangent-loop-with-no-carrier-is-listed-whatever-the-region` (P3, E). The tangent loops with no carrier (torus × torus, cylinder × torus square or general, sphere × torus apart, plane × torus at a saddle) still list whatever the region.

## 2026-12-25 — seam note from SECTCONE (PR 10843's fix pass)

In `torus.rs`, `plane_torus.rs` and `cone_torus.rs`, each arm's match now answers `(components, listed)` through `pair_section::listed_locus`, in place of a `let mut listed = true` flag; `tangent_parallel_component` answers the listing and its flag together. The readings are unchanged.

## 2026-12-26 — seam note from SECTCONE (PR 10843, after main's coaxial move)

Main now lists a coaxial torus pair's tangent parallel (`torus.rs` `torus_torus`, tube row `Zero`). On PR 10843 `torus_torus` takes the operation's region and lists that parallel, and keeps its tangency, only where the region is not decided clear of it (`tangent_parallel_component`, `where_reached`), as sphere × torus and cylinder × torus do. The pose reading is unchanged. The parallel or general torus pair's tangent loop with no carrier stays on `a-torus-pairs-tangent-loop-with-no-carrier-is-listed-whatever-the-region`.
- 2026-12-27 — (SECTCONE, `sectcone/pair-own-reach`, PR 11236, main merged) **Seam note, correcting 2026-12-25's.** Main now has the sphere and torus arms read the region's ball to list a tangent circle or loop (`locus_listed`). `pair_section_read` hands them `Reach::ball` of the region, the same ball `pair_section` hands, so no torus or sphere pose changes; the table hands a cover only to plane × cone.
- 2026-12-28 — (SECTCONE, `sectcone/every-pair-own-region`) **Seam note.** Every surface pair traced in ℝ³ but the cone pairs and plane × cylinder of either kind is now read over the region its own faces can share: `glue::section_door`'s `pair_domains` builds one for each, and `SectionReader::read` takes a `PairRegion` (`Own` cover, `Operation`, `Unread`) in place of `Option<Cover>`; hand-built readers in rows pass `PairRegion::Operation`, which reads as `None` did. `SectionTable::region_for` takes kinds and serves only a pair the table does not hold; `SectionTable::pair_ball` is what `ops::pair_verdict` and `interior_cuts::loop_cut_in` read. The sphere and torus arms now list a tangent locus against the ball of the pair's own region rather than the operation's (no pose rows change; slow-set compare in the PR).
- 2026-12-29 — (SECTCONE, `sectcone/cone-pairs-own-region`) **Seam note on cone × sphere.** `ConeRuledPose::decide_sphere_over` reads a cone against a sphere over the sphere's own ball as before, cut by the pair's own region where the table hands one: levers at the lesser reach, the apex's form only where the cover may hold the apex, and the ruling sweep and its march cut by the cover's window along the cone's axis (`march::WindowExit`). A ball beside a cone's apex, whose far-nappe loop no face reaches, now builds every op at its oracle where it refused at the interior-loop guard.
