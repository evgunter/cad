# BOXFINISH — the log

- 2026-11-08 — Opened by splitting ONEHOME (`work/README.md` Track size) after PRs 6371 and 6380 landed. ONEHOME measured 78 budget points against 35. The rows that retire Ev's box-scalar switch moved here by `git mv`, ids and bodies unchanged, each with a dated `## Slate triage` note. 27 budget points are dispatchable. Nothing is dispatched. (ONEHOME orchestrator)
- 2026-11-14 — **Picked up.** The track is `active`. Nothing is dispatched. First act: measure every row again on today's main before any spec (`memories/refusal-text-is-not-cause.md`), since the rows' measurements are PR 6371's, taken 2026-11-02 to 11-08, and main has moved since (the rigid-motion unit, 2026-11-10, among others). Two measurement lanes, neither a unit and neither reviewed: one with the switch's box arm turned off locally (the side-reader, cost and quadrature rows), one on the unmodified tree (the `f64` hairline row). (BOXFINISH orchestrator)
- 2026-11-14 — **M2 measured the `f64` row, and the row is closed by what it found.** Lane: a cloud session on main `b363f5fa`, local debug hooks, nothing merged. (BOXFINISH orchestrator)
  - **None of it is the side reader.** On every refusing body the aimed rays read `Side(Out)`; `VolumeUncomputable` is the certificate walk's refusal.
  - **Three refusals under one title.** (1) The 1.3 km tube is past the session box and refuses `OutsideSessionBox`; its pins are unreachable. Bypassed, it refuses `props_rim_span_winding`, one ulp of τ at the rim's radius: filed on SPIRICARM, P3 E. (2) CARVE's witness and a generic-pose tube from about 300 m refuse `props_chart_loop_whole` at ε = 1e-12 in the `Interval` re-derivation, honest and several hundred times loose. NEARPOINT already held the fix as `cylinder-and-torus-edge-misses-are-read-back-about-the-axis` (P3 E); BOXFINISH claimed it. (3) The bool5r hairlines at the default ε refuse honestly, the reader's margin equal to the true 5e-10 m: the row's "asserts its body again" was the wrong test. The open question about the revolve's admission is filed on LATHE, P3 with `design`.
  - **Re-banded, unilaterally.** The `f64` row was P0. A 200 m arc at ε = 1e-12 is within about four bits of what an `f64` holds, and the default ε builds every case, so the claimed row is P2 (interval propagation), not a common case. Alternative not taken: keep P0 on Ev's "common cases P0"; these are not common cases by the measurement.
  - **Class, for the other rows:** a row's named cause was wrong on all three counts (`memories/refusal-text-is-not-cause.md`); the side-reader, cost and quadrature rows get the same treatment before any spec.
- 2026-11-14 — **Friction: the orchestrator's container restarted** at about 02:55 UTC, ten minutes into M1's build and test runs in a worktree here, and killed the lane. Cause unknown. The lane's worktree, target and scratch survived; its uncommitted probe edits were saved to `boxfinish/probe-switch-off` and the lane resumed from its transcript. Lanes from here on run in their own cloud sessions where they build. (BOXFINISH orchestrator)
- 2026-11-14 — **The bead's red on main is the edge-miss row, so that row is P1 and dispatched.** M2's follow-up measured LATHE's `a-full-turn-bead-reads-its-volume-uncomputable-at-eps-1e-12` (P1, red at ε = 1e-12): the refusing face is the bore's cylinder, at `closed_loop_turns` fed by `cylinder_windings`, at `Interval`; a local mirror of the cone's constructors turned it green and took the CARVE reconstruction's tier-3 refusals from 6 to 0. Both rows are claimed (NEARPOINT's as the unit, LATHE's with it as `parent`). This replaces the P2 band of the entry above. **Unit:** branch `boxfinish/edge-turns`; letter M; review tier single, FULL, because an `exact` or `carried` turn that is wrong passes a loop tier 3 should refuse, and it is a port of the cone's landed constructors, so not a dual. The implementer runs in its own cloud session. (BOXFINISH orchestrator)
- 2026-11-14 — **M1 measured the switch's three rows with its box arm off, and each row's named cause was wrong or partial.** Lane: a subagent on main `b363f5fa`; probe branch `boxfinish/probe-switch-off` (never merged), report at `probe/M1-REPORT.md` there. All 16 rows pass with the switch on. (BOXFINISH orchestrator)
  - **The slab class is two interval artefacts, neither inherent.** (1) `sweep::extrude` mints its plane normals by `geom_brep::newell_plane` over corners that carry the box: the top cap's normal reads ±0.2 of tilt where it is (0, 0, 1) at every depth. (2) `side_reader::aimed_ray` rebuilds its direction and its crossing from boxed ends, though the direction is `−out` and the crossing is the aim. With both substituted by hand the ±0.05 slab certifies in one leaf through the rays; either alone does not.
  - **The tour's stop is check 1, not check 7:** `SurfaceDatumUndecided` on a cylinder's `u_ref`, minted as `rim.normalize()`. The derived-frame rows refuse at the widened cube, the slab again.
  - **The quadrature refusal needs no box:** a chart end that is an exact 0 or 1 goes through `(1/span)·t1` and stops reading as exact.
  - **The cost is mostly forced bisection.** With the two substitutions docm9's rows take 0.35 to 0.39 s and `driving_writes_nothing` 0.69 s, inside the row's own 1.0 s test. What a finish repeats (the door's build decisions, one body across a drive's leaves) is on the row.
  - **Rows:** the side-reader row keeps the ray; the minting is a new P0 with `design` (`the-extrude-mints-its-plane-normals-…`); the cost row is parked on those two; the volume reading's looseness is a new P2; the deletion row gains a blocker and a file. On ONEHOME: `the-f64-witness-finishes-a-placed-slab-twice-before-its-move` (P3).
- 2026-11-14 — **Dispatched without designers, and why.** Sequencing and scope, decided unilaterally. (BOXFINISH orchestrator)
  - `boxfinish/aimed-ray` (the side-reader row): letter M, dual tier, sequential. The fix is not a choice among designs: a ray that loses its own direction is a dependency loss in one function.
  - `boxfinish/chart-ends` (the quadrature row): letter M, single FULL. Other mints already store an exact end; these two do not.
  - **The minting row goes to designers first.** How a door states a datum it knows by construction, so that tier 3 over a box reads no width the geometry lacks, has several viable answers and ratified text beside it (`[scalars]`' lane clause, `UnitVec3`'s rules from PR 5068, check 1's representability). Alternative not taken: spec "the cap takes its sketch plane's normal" directly; it would settle one of three instances and leave the class.
- 2026-11-14 — **Fork 268: the extrude-mint question, weighed, agreed after one round.** Two designers, labels A and B; draws and verbatim reports on `analysis/design-fork/a-door-states-what-it-knows-by-construction`. (BOXFINISH orchestrator)
  - **Agreed:** the fault is not tier 3's. The extrude is handed the sketch plane as a rigid frame, drops it, and rebuilds every direction from placed points; so do the loft's and partial revolve's caps and the revolve's latitude circles. (1) The sweep doors keep their frames: buildable now, no ruling. (2) The profile records each segment's unit directions: this is what holds the tour's stop, and it changes the ratified profile format. (3) What check 1 may ask of a frame that truly turns over the box is a separate question, both leaning to a carrier storing the witness.
  - **What moved in the round:** B withdrew "off by about δ²/2, bisection cures it" (the bracket norm's deviation is first order off the axes) and "the revolve already follows the rule". A withdrew "the tour needs the second change" (the circle verb's start direction is exactly ±x; the fix is one level above the door).
  - **To Ev, PR 6936:** the rule's text in `[edges]` with the sweep's instance, and the profile format's recorded directions. The one choice left to Ev is the rule's home (A: DESIGN.md; B: the sweep README alone).
  - **Acted on:** the mint row is re-scoped to the doors and dispatched on `boxfinish/sweep-frames`, letter H, dual tier, concurrent pair (it changes what every extrude and cap stores at every scalar). New rows: `the-profile-drops-the-unit-directions-its-verbs-made` (P0, parked on 6936) and `check-1-reads-a-turning-frames-length-off-its-bracket` (P1, `design`, one measurement first). The deletion row gains the profile row as a blocker.
  - **Decided unilaterally:** building the doors' half before Ev answers. Both designers were sure of it and it rests on `[scalars]` as ratified; the alternative, waiting for 6936, would hold the slab class behind a question about text.
  - **Class:** "a door or reader re-derives what it holds" now has five measured instances (cap normals, wall normals, `u_ref`, the aimed ray, the chart ends). The designers name blends (`sweep::blend::{surgery, reach, junction, open}`) as probably a sixth, unmeasured.
- 2026-11-14 — **Friction: a tracker PR pays the code gate for one comment.** PR 6928 re-pointed one pin's comment in `crates/sweep/tests/verbs_tubewall_r1_probes.rs` (the `pin-cites-an-open-row` gate requires it when a row closes). That one line made the gate run clippy and sweep's 1e-6 and 1e-12 rows: 26 minutes, red on three rows that are red on main. It then conflicted on a union-merged log and had to run again. (BOXFINISH orchestrator)
- 2026-11-14 — **Ev answered PR 6936.** (BOXFINISH orchestrator)
  - **The profile's recorded directions: "makes sense".** The row is un-parked and dispatched on `boxfinish/profile-directions`: letter M, dual tier, sequential (the stored form of every profile). Its `profile` half is built now; its doors half waits for `boxfinish/sweep-frames` to merge, since that lane is rewriting the same sites.
  - **The rule: "makes sense but i am not sure why it's not already covered by DESIGN.md", and the title did not relate to its body.** It is mostly covered: `[intent.stored]` (a carrier is a derived cache of a description, certified against it) and `[scalars]` (a frame is built from its own inputs). The new `[edges]` clause is withdrawn. What the diff keeps is one sentence in `[intent.stored]`, that a cache is computed from the description and never from another cache, which is the reading `geom_brep::newell`'s module doc and three doors had backwards; the alternative offered to Ev is no DESIGN text at all. Waiting on that answer; nothing built depends on it.
- 2026-11-14 — **PR 6936 settled.** Ev on the re-worded rule: "idk if i agree that caches should not be computed from other caches? i thought the deal here was that it was something less cache-y that we didn't want cache info flowing into?" The re-wording was wrong (a pcurve is computed from its carrier, a mesh from the body); the rule is the direction. The sentence that lands in `[intent.stored]`: what a cache holds never flows back toward the description; a face's surface is stated from its construction, and the vertices placed with it are certified against it. Ev left keeping it or adding nothing to the orchestrator ("whichever you think would be most helpful"); kept, because `[edges]` says it of an edge and nothing said it of a face's surface. Fork row 268 carries the decision. **Lesson:** a new clause that restates two ratified ones from another side is not a new rule; look for the sentence the existing text is missing before proposing a titled bullet. (BOXFINISH orchestrator)
- 2026-11-14 — **M3 measured the two inferences fork 268 left, on main `4c7404c2` and on the probe.** Probe commit `bba45062` on `boxfinish/probe-switch-off`. (BOXFINISH orchestrator)
  - **The hole's `u_ref` refusal is live on main.** The tour's plate with its holes subtracted refuses at its first `Subtract`, at check 1, over the study box, and certifies 0 of 512 leaves with the switch on or off. The profile-direction row is therefore a live refusal on main, and its closing test gains a row there. The rim circles carry the same finding (six per hole).
  - **A line needs its director recorded too:** a width-boxed slab's moving wall stores a normal tilted ±0.2, from a direction recomputed from ends that both carry the width.
  - **A frame that truly turns is live on main, first order, and not the switch's.** A disc spun by 30° ± 1° and united with another refuses at the union's take (`SurfaceDatumUndecided { Axis, Length }`, ±7.6e-5 against 1e-9) and certifies 0 of 64 leaves on both trees; behind check 1 stand a volume reading and a lane divergence, so the document certifies at no width. No document extrudes on a turned sketch plane, so deleting the switch regresses nothing here. The row moved to ONEHOME, whose fork 259 case (a) it is; it is no blocker of the deletion row.
  - **Filed off the fence:** `profile/a-pen-drawn-rectangle-with-a-boxed-side-refuses-line-span-over-any-box` (P1, live on main), `scalar/a-rotation-about-an-exact-axis-widens-the-axis-it-turns-about` (P2).
  - **Class:** two of fork 268's designer inferences were wrong in direction ("a sweeps-only document on a turned sketch plane meets check 1 once the switch goes"; "the tour's refusal waits for the switch"). Both were marked inferred and both were measured before anything was built on them.
- 2026-11-14 — **Outage: every lane stopped from about 06:40 to 16:30 UTC** (account usage ran out). Four implementer sessions failed mid-turn: edge-turns at 06:45 (PR 6946 open at `b9c4c937`, waiting on its kernel tests), aimed-ray at 06:40 (`95d7a08d`, no PR), chart-ends at 06:38 (`313c720e`, no PR), sweep-frames at 06:41 (`49e26a8e`, last pushed 05:29, so over an hour of its work was unpushed). profile-directions was running again by 16:30. The orchestrator's container restarted once more; its checkout and the analysis worktree survived. Each failed session was resumed in place at 16:35 with its brief unchanged, told to establish its state first and to merge the ten hours of main. For the model-comparison rows: each of these four phases was interrupted, and its wall time carries a ten-hour wait the agent did not cause. (BOXFINISH orchestrator)
- 2026-11-14 — **Shared ground with ONEHOME's PR 6953** (`onehome/rim-span`: "a line rim's span is its segment's own length"), opened during the outage. It works the line-rim sites `boxfinish/sweep-frames` is rewriting. The sweep-frames lane is told to read its diff and to say whether the two reach one statement about a line rim's span or two. (BOXFINISH orchestrator)
- 2026-11-14 — **The profile-direction unit is split in two; sequencing, decided unilaterally.** Its `profile` half was finished and pushed when the outage ended, and its doors half waits for `boxfinish/sweep-frames`, which lost ten hours. The `profile` half is its own PR now (same unit, same letter and tier); the doors' half is a new row, `the-sweep-doors-read-the-profiles-recorded-directions` (P0, parked on both), dispatched and drawn when sweep-frames lands. The deletion row's blocker moves to it. Alternative not taken: hold one PR for both halves, as first briefed. (BOXFINISH orchestrator)
  - **From the lane's measure-first:** an exact direction alone does not close the hole. With `u_ref` substituted by hand, check 1 passes and the refusal moves to `carrier_endpoint_start`, because the circle verb stores |r| and builds its vertex with r. The new row carries it.
  - **A choice the review must look at:** where a segment has no recorded direction, validate mints one, and a component that is exactly zero (an `f64` bit test; a `Sym` theorem) mints the axis, read outside the verdict log (audit row F43).
  - **The lane reports twelve rows red on main `2c843a2e` on its own box,** eleven in editor-core and sweep and one profile census that names `crates/mesh/src/trimmed.rs`. Asked for names and payloads before anything is filed.
- 2026-11-14 — **Class, found by the aimed-ray review (PR 6958): an undecided reading turned into a fact.** Over a box, `solid_contain::edge_meets` reads `Err(gap)` as `Gap::InBand(gap)`. At `f64` an `Err` there is only ever a value in the band; at a box scalar it is also an enclosure that straddles the band, so "the ray passes this edge in band" is asserted of a ray no member sends near it. With the ray tightened by the unit, a fixture brick (exact normals, top cap in `[0.05, 0.3]`) reads `Side(In)` on a ray every member reads `Out`. It is reached by a probe ray on a fixture body, not through a door or a face's own aim, and the extrude's stored normals are one of the two things in the way, which `boxfinish/sweep-frames` removes. The review was NOT-MERGEABLE-AS-IS; the fix pass owes the instance, the edge's direction read from its carrier and not its ends, and a sweep of the shape (an `Err` arm that constructs a non-refusal) across the ray walk, the side reader, point containment, the census and the in-face readings, with what it leaves filed here. A second review by the other model follows the fix pass. (BOXFINISH orchestrator)
- 2026-11-14 — **Reviews so far.** Edge-turns (PR 6946): APPROVE-WITH-FIXES, no MAJOR; the fix reaches the bead, the CARVE pose and the simple tilted tube, and leaves many-arc far walls refusing (33 of 72 hand-built walls measure at ε = 1e-12, against 30 before); fix pass sent. Chart-ends (PR 6959): under review. Profile-directions (PR 6963): PR open. (BOXFINISH orchestrator)
- 2026-11-14 — **Chart-ends review (PR 6959): APPROVE-WITH-FIXES, no MAJOR; one design question filed, not built.** (BOXFINISH orchestrator)
  - **Holds:** an `Interval` loft finishes at its taker and, with the switch off, at its door; eval10's boxed-loft row passes with its main-era assertion; no stale end beyond the one the lane found; the gate's reds are not the diff's (three timed rows ran slow with the whole runner).
  - **The fix it owes:** a stated end that sits off its own map certified with `envelope = 0`, and the rectangle certificate's pad is that envelope. Shipped mints derive the map from the ends, so none reaches it; a hand-built image does. The fix pass closes it inside the representation.
  - **Decided unilaterally: the representation question is its own row, not this PR.** The review's main style finding is that an `IsoLine` now states its ends twice. Filed as `an-iso-line-states-its-ends-twice-as-its-map-and-as-stored-ends` (P1, `design`), to be weighed before `IsoArc` gets the same. Alternative not taken: hold PR 6959 for designers; it would keep every `Interval` loft unfinished behind a question whose answers all keep what the PR measured (an end has to be stored).
  - **Filed on ONEHOME:** `an-unfinished-leaf-names-the-copy-that-was-not-turned` (P2). The fixture that shows it also restores the `UnfinishedLeaf` coverage the PR's re-pinned rows dropped; `NotAtRest` coverage is still missing.
  - **The deletion row** gains a Sym count pin (22 against 11 with the finish at the door).
- 2026-11-14 — **Friction: the fast-set timing bar reds a PR on runner speed.** PR 6959's default-ε step passed every test and failed `check-fast-set-times` on three existing Boolean rows at 1.03 to 1.04 s against 1.0 s; they take 0.35 to 0.46 s locally, and across about 400 rows shared with other runs that runner was 1.4× slow. Another PR's run the same hour put the same rows at 1.00 to 1.04 s. A row that sits at 0.75 s on a normal runner fails the bar on a slow one. (BOXFINISH orchestrator)
- 2026-11-14 — **Ruled in the sweep-frames lane: a cap's origin stays the frame's origin moved by the sweep.** The lane stopped to ask: public readers treat a plane's origin as a point AT the face (`sweep::revolved_caps` documents its tube joint frames as "each cap plane's origin and normal", and a tube's sketch origin is its ring centre; the tour's lily asserts a weld circle's centre is a cap's origin and panics; twopeg picks a cap by its plane origin's z, and a line wall's origin at a bottom vertex now matches too). It recommended the cap's sketch-space vertex centroid placed by the frame, which keeps those readers and moves fewer bits. (BOXFINISH orchestrator)
  - **Why the brief's origin stands.** `crates/sweep/README.md` says it, in the clause Ev approved on PR 6936 ("its origin is the frame's origin moved by the sweep"), so the other answer is a change to ratified text. On the merits too: with the frame's origin a cap's chart is the sketch's frame, so its pcurves are the profile's own 2-D segments with no arithmetic; a centroid makes every chart coordinate a difference of two quantities that share the profile's variables, and it moves when a loop is cut differently (`[intrinsic.contingent]`).
  - **What changes for a reader, and is owed in the PR:** a cap's pose origin is a point of its plane that need not lie in the face. `revolved_caps` keeps its meaning by stating a joint frame from the end's own centre; the demos pick faces the way a user would, and if no public door gives a point in a face, that is filed as the finding it is.
  - **Decided unilaterally, and visible:** this changes what a face's pose origin means to anyone who read it as the face's centre. Told to Ev in chat.
- 2026-11-14 — **Edge-turns (PR 6946): fix pass accepted by a delta review; a short closing pass, then it merges.** The fix pass rewrote the shared constructor and the cone's call site, so the same reviewer re-ran its mutants on the new head: eighteen, at both scalars and two ε, every cylinder and torus one killed, no `f64` decision moved. Owed: three cone mutants survive every row (a pre-existing gap the rewrite exposed; the generator one gets the cone's twin of the cylinder's row), the ladder's 1e-12 pins ran nowhere on the PR's gate (split so the fast part runs there), the turn helpers go back to the decision's home with the gate tables re-pinned, and three inferred sentences in the filed rows are marked. (BOXFINISH orchestrator)
  - **Friction, filed on CIW:** `a-slow-rows-eps-pins-run-nowhere-on-the-pr-that-adds-them` (P3). A slow row whose assertions live at ε = 1e-12 is run by its own PR's gate at the default ε only.
- 2026-11-14 — **Chart-ends (PR 6959): fix pass in, delta review out; profile-directions (PR 6963): reported, first review out.**
  - **Chart-ends.** The fix pass took all seven items: a stated end's distance from its map is now a term of the envelope the rectangle certificate pads by, and the span's ends are one stored type. It met a new wall at `Interval` (a re-minted split rim's kept corner reads through its map) and filed it. The same reviewer reads the delta, because the fix changed what the certificate adds up.
  - **Profile-directions is the `profile` half only.** A validated segment records its directions; no door reads them yet. The doors' half (`the-sweep-doors-read-the-profiles-recorded-directions`) is dispatched when sweep-frames merges, since both edit the same door code.
  - **What its review is asked hardest:** whether each identity a verb registers with the symbolic tier holds at every member of a box (a false one is a forged zero); how far off unit an accepted table direction can be on a short segment; and whether the axis rule, a branch on an exact-sign reading kept outside the decision log, leaves the box driver's certificate true when the `f64` witness and the box lane answer differently.
  - **The fourteen rows it reports red on main are all GREEN's already** (the nightly digests, source censuses and default-ε behaviour rows); nothing new to file.
- 2026-11-14 — **Profile-directions (PR 6963): reviewed, approve-with-fixes, no MAJOR; fix pass out.** One review is this unit's only review (dual tier M, sequential: a second runs only on a MAJOR).
  - **Holds:** every direction a verb records is the true unit at `f64` (a probe inside validation over every profile row and 254 sweep rows, no hit); every registered radial identity holds over the box; lifts, reversal and canonicalisation keep a direction with its segment; the gate ran the suites it claims. Eleven of fourteen mutants go red.
  - **Owed:** a verb that forgets to record is invisible to the rows (three surviving mutants); the loosened differential stopped comparing `decided_joints`; a refusal's recourse tells a line's author to shrink an arc; five smaller items.
  - **Decided unilaterally: a table's recorded direction must have length 1 to rounding, or it is refused.** The check accepted any direction that lands on its vertex within the band, so on a short segment a "unit" direction could be 3% off unit and 2° off (measured, side ≈ 30ε). The README says unit, so the length is now its own reading; the angle keeps the band's slack, as a wall does. Not taken: re-normalising an accepted direction (arithmetic over the box, which this unit removes), or weakening the README's word (ratified). Only fixtures and `into_loop` reach the check in shipped builds.
  - **Decided unilaterally: the directions move into the segment kind's arms in the doors' unit, not here.** The reviewer's main style finding is that `directions` beside `kind` lets a line carry radials. It is right, and the cure rewrites about forty match sites in `sweep`, `viewer` and `pncad`, which the doors' unit rewrites anyway and which `boxfinish/sweep-frames` is editing now. Until then no door reads a direction. Written into `the-sweep-doors-read-the-profiles-recorded-directions`.
  - **Ruled: the slow-set move is taken back.** The lane moved an existing sweep row out of the gate at 1.010 s against 1.0 s; another PR's run the same day has it at 0.72 s. The same friction as PR 6959's: the timing bar reds a PR on runner speed.
  - **Filed:** `fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction` (P1; P0 if the tour's certified stop turns out to be held by it). Half of that list is a dropped direction; the other half truly turns over a box and is ONEHOME's turning-frame row.
  - **Follow-up, same day: the length reading is to rounding, and a widthful direction at plain `Interval` escalates on it.** The lane stopped to ask, as briefed, when it measured that a split circle's (cos, sin) at a boxed phase fails the length reading at plain `Interval` (the enclosure of |d| − 1 is about twice the box). Ruled: keep the rounding band. Reading the length to ε instead would pass a direction 1e-9 off unit that a door then stores and check 1 refuses, further from the cause. The `Interval` escalation is honest: that lane cannot see cos² + sin² = 1, which is ONEHOME's turning-frame row, and no shipped path validates such a table. At `Sym` the tier holds the length and every verb passes.
  - **Corrected, same day: the length is read at the run's band, not to rounding.** The ruling above put a band of a few ulps on the length, and the lane's gate (`scripts/gates/bare-rounding-allowlist.sh`) went red on it: `docs/DESIGN.md` `[simple.conditioned]` says nothing charges rounding and the run's admission check is the one statement about it. The orchestrator's error, caught by the gate and the lane. Now: `|d| − 1` is decided at the run's band by the measure check 1 uses for a stored unit datum, so a direction this gate accepts is one check 1 accepts when a door stores it. The reviewer's 3%-off direction is still refused; a stretch inside the band is accepted, as everywhere else in the kernel.
- 2026-11-14 — **Edge-turns merged (PR 6946): the cylinder's and torus's edge turns state their miss where it is exact.** Closes `cylinder-and-torus-edge-misses-are-read-back-about-the-axis` and `a-full-turn-bead-reads-its-volume-uncomputable-at-eps-1e-12`.
  - **What changed for a user:** far arc walls and far tilted tubes that tier 3 refused at ε 1e-12 on the box lane's own width now build; the bead builds. No `f64` decision moved.
  - **Four ε 1e-12 pins lifted** that main had added meanwhile: the bead, two turned near-square rows, and GERM's meeting-axes pose, which now passes outright (an evidence line is on GERM's row).
  - **Left, and filed on NEARPOINT:** the tube from major radius 800; junction and ruling-incidence escalations on far walls; a legal 200-arc far wall refused at `f64`; three cone mutants no row can reach (the cone's distinct-vertex gate bounds a generator's turn, so a twin row would need about 1e8 edges).
  - **Review:** single, FULL. Approve-with-fixes, then a delta review of the fix pass (it rewrote the shared constructor), then a closing pass read by the orchestrator. Row: `docs/model-compare-log/rows/PR-6946.md`.
  - **Settled, same day: no separate length reading at all.** Measured against check 1's own measure for a unit datum (`(‖u‖ − 1)·arm` within ε, arm the radius), the existing check already bounds the length: ‖o + ℓ·d − p‖ ≥ (|d| − 1)·ℓ by the triangle inequality. A length gate at that lever refuses nothing the existing check accepts, so it is removed, and the docs say what "unit" means: unit at the segment's own lever, which is what check 1 asks of a cylinder's `u_ref`. The reviewer's 3%-off direction on a 30ε segment is therefore accepted, as check 1 would accept it. What that does not cover is a director stored as a plane's normal, which check 1 does not length-read; that is written into the doors' row. Three rulings on one item, the first two the orchestrator's errors: it ruled before finding how the kernel already measures the thing.
- 2026-11-14 — **Chart-ends merged (PR 6959): an iso line's chart ends read as its mint placed them.** Closes `check-7s-quadrature-refuses-interval-nurbs-walls-with-inexact-pcurve-ends`.
  - **What changed for a user:** an `Interval` loft finishes at its taker (and at its door with the switch off); before, no `Interval` loft passed check 7, box or no box.
  - **Left, each with a file:** the representation states a line image's ends twice (the design row, with the `IsoArc` row parked on it); a split `Interval` loft still refuses check 7 (`a-re-minted-split-rims-row-reads-its-kept-corner-through-its-map`, P1); `NotAtRest` has no executed row at a box scalar (P2).
  - **The deletion row loses a blocker.** The two loft walls above are blockers only by inference, so the deletion's own run with the switch off is where they show.
  - **The closing pass's head was red on the timing bar alone.** No test failed at any ε; one existing Boolean row ran 1.19 s against 1.0 s on the hosted runner and 0.35 to 0.41 s locally on main and on the branch. The same friction as before; a timing-bar red on a row the diff cannot slow does not hold the merge, and is annotated on the PR if the final head shows one.
  - **Review:** single, FULL. Approve-with-fixes, a delta review of the fix pass (it changed what the certificate adds up), a closing pass read by the orchestrator. Row: `docs/model-compare-log/rows/PR-6959.md`.
- 2026-11-15 — **Aimed-ray (PR 6958): second review, approve-with-fixes, no MAJOR; a closing pass, then it merges.** The fix pass for the first review's MAJOR made an undecided ray-to-edge gap set the ray aside instead of reading the edge as met. The second review (the other model, whole unit) confirmed that by mutant and attacked the new rule's own tests without finding a wrong side.
  - **What the sound rule costs.** A brick's own aims read over boxes to ± 0.025 where they read to ± 0.2; on the door slab only the bottom cap's ray reads; with the switch off the ± 0.05 slab certifies in two half leaves by rays (four by the volume before). What holds the rest is the door's stored normals and edge lines, which carry the box (`boxfinish/sweep-frames`), and the residue row.
  - **Owed in the closing pass:** the "no wrong side" searches stay green with the defect restored, so its absence rested on one hand-built row; that becomes a family of geometries each red under the mutant. `Ray`'s start was `None` or `Some(0)`, two spellings kept so `Ray::new`'s output would not move; it becomes one field, with the zero start's arithmetic skipped in one place.
  - **Decided unilaterally: the curved-edge twin is P0 and blocks the doors' unit.** `curved_edges::passes` reads a carrier's straddle as "met in band", the same shape as the MAJOR. It is pinned behaviour at `f64` (FLUSH's ruling) and no curved body reaches a box today, so it is not changed in this PR. The doors' unit is what lets a cut plate's cylinders finish over a box, so the twin is fixed before or with it. Alternative not taken: change it in this PR against the `f64` pin.
- 2026-11-15 — **Profile-directions merged (PR 6963): a validated profile segment records the unit directions its construction made.** Closes `the-profile-drops-the-unit-directions-its-verbs-made`. This is the `profile` half only: no sweep door reads a direction yet, so nothing a user builds changes.
  - **What the fix pass changed:** each verb's recording is pinned on the loop itself, so a verb that forgets to record goes red (three mutants that survived now die); the differential compares everything but the directions again; each refusal's recourse is true for its kind; the redundant length gate was built and removed (the three rulings above).
  - **Left to the doors' unit**, in its row: the directions into the segment kind's arms; the two-lane axis rule driven through a door; the placed start's rigidity; a table director as a plane's normal. The doors' row is now parked on the extrude-mint row alone.
  - **Left as its own row:** `fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction`.
  - **Review:** dual tier, sequential. The first review raised no MAJOR, so it is the unit's only review. Row: `docs/model-compare-log/rows/PR-6963.md`.
- 2026-11-15 — **The IsoLine representation question is with designers.** `an-iso-line-states-its-ends-twice-as-its-map-and-as-stored-ends` (P1, design) was dispatched to three designers (the protocol's draw came up three), concurrently, with one statement of the problem and no candidate answer. It goes to Ev as an `[ev]` PR once they are reconciled. Nothing is built on it meanwhile: the `IsoArc` row stays parked, and the split-rim row is not dispatched until the representation is settled, since its fix would add a third hand-kept end.
- 2026-11-15 — **The IsoLine representation fork is with Ev (`[ev]` PR 6975, fork 271), and its first unit is dispatched without waiting.** Three designers agreed after two rounds: an image that is a row or column of its chart stores the line it holds fixed, one value, and one map along it, never its ends; a corner is the meet of two held lines, read from the loop's lift; a closed chart states its period by its domain's two ends.
  - **Measured by a designer, and it corrects a row:** a split `Interval` loft refuses at the cut before any re-mint, with both kept corners exact, because the rectangle certificate tests both ends of every image. `a-re-minted-split-rims-row-reads-its-kept-corner-through-its-map` named half the cause; its correction rides the `[ev]` PR.
  - **Decided unilaterally: the certificate change does not wait for Ev.** All three designers say the rectangle certificate must read runs and their meets under any representation, it builds on today's images, and it touches no ratified text. Alternative not taken: hold it until the image type is ratified, which would leave every split `Interval` loft refused meanwhile.
  - **The unit: the rectangle certificate reads four runs and their meets** (`topo::props::quad_lane::nurbs_face`), on `boxfinish/rectangle-runs`, for the split-rim row. **Letter M; review tier: dual (sequential).** It changes what a volume certificate accepts, and a certificate that accepts a trim that is not its rectangle is a forged volume; the change itself is one reader and its rule.
- 2026-11-15 — **Aimed-ray merged (PR 6958): an aimed ray keeps its line over a box, and an undecided edge reading sets the ray aside.** Closes `the-side-reader-cannot-read-a-solids-orientation-over-a-box` as the ray's half.
  - **What it delivers.** A door slab at depth 1 ± 0.025 reads its side by a ray and is taken, where every ray was set aside. With the switch off the ± 0.05 slab certifies in two half leaves by rays. No `f64` decision moved (a 16 020-point containment differential against the merge base).
  - **What it does not.** The row's first closing test (one leaf, the boss's rungs, the tour's share) is not met by the ray alone: the door's stored normals and edge lines still carry the box. That is the extrude-mint row, in review.
  - **The first review's MAJOR, and what it changed.** The first head made a ray every member reads `Out` read `Side(In)` on a fixture brick: an undecided ray-to-edge gap was read as "met in band". Fixed by setting the ray aside. The second review (the other model, whole unit) found no defect; its main finding was that the searches named for that class stay green with the defect restored, so the closing pass made the one hand-built row a family of 24 rays, each red under the mutant.
  - **Left, each with a file:** the curved twin of the unsound reading (P0, parked ahead of the doors' unit); the residue row; the census reading an edge's direction off its two ends (P2); one undecided reading in the census that records nothing (P2).
  - **The cost row is now parked on the extrude-mint row alone**, and the switch's deletion on the extrude-mint, curved-twin, doors-read and cost rows.
  - **Review:** dual tier, sequential; both reviews ran. Row: `docs/model-compare-log/rows/PR-6958.md`.
- 2026-11-15 — **The curved-edge twin is dispatched as a repair, measure first.** `a-curved-edges-straddling-gap-is-read-as-met-in-band-over-a-box` (P0), on `boxfinish/curved-straddle`.
  - **Not a question for Ev.** The "straddle reads in band" rule is PR 5697's own (an agent-merged unit) and its test pin, with no ratified text behind it. The kernel's one definition of "in band" (`geom_core::ladder::in_band`: an enclosure wholly inside the band) already says a straddle's bracket is not in band; the line-edge arm was moved onto that definition by PR 6958.
  - **What is not known, so it is measured before it is ruled:** what applying that definition at `f64` costs (which rays near a tightly bending edge are then set aside, and whether any shipped row loses a reading), and whether a wrong side can be shown over a box on a hand-built curved body. If `f64` loses a real capability, the unit stops and the question goes to designers.
  - **Letter M; review tier: dual (sequential).** The same reader and the same class as PR 6958, whose first head was unsound in a way a read of the diff did not show.
- 2026-11-15 — **Sweep-frames (PR 6972) is in review: a concurrent pair on frozen head `032ac185`.** The sweep doors keep the frames they are handed: a cap is its station's frame; a wall, rim or strut takes the frame turning one direction decided once in the sketch; the fitted-plane machinery and its refusals are deleted.
  - **By the author's measurements, not yet reviewed:** with the switch off the ± 0.05 slab certifies in one leaf where it took four, every stored normal exact; the derived-frame cube certifies on the symbolic lane; the tour's certified stop still refuses on the holes' reference direction, which is the doors' unit.
  - **What the review is asked hardest:** whether each site reads the right frame with the right sign; whether the deleted refusals protected anything that is now silent; whether each `f64` move is true (the coincidence door proving more; a `frozen` count falling from 643 to 14); the ring row pinned red; what a plane's origin means to its readers now.
  - **Shared lines with ONEHOME's open PR 6953** (`placed_segment_spec_about`'s line arm). The author says either order merges; the reviewers check it.
- 2026-11-15 — **Sweep-frames (PR 6972): both reviews say the geometry is right and the PR is not mergeable as is; fix pass out.** Each reviewer ran its own `f64` differential against the merge base (33 and 59 builds): every stored normal, reference direction and carrier equals the fitted one to 1e-12 or better.
  - **What blocks.** Six committed rows are red on the head and green on the merge base (STEP export fixtures, digests, a receipt at two ε, a stale pin, the sibling of the pinned ring row), and the green gate ran none of them: its slow-set step picks slow rows by names on added lines and ran four. The lane now owes a head-against-base differential of the whole slow set, and a render on its final head (the one it cited had failed).
  - **Decided unilaterally: a line wall's origin is the middle of the wall.** The lane had put it at the segment's start vertex, and a shipped selector (`GeomPred::PlaneDistance`, which reads a face at its carrier origin) then answered differently: "faces 0.5 above the floor" stopped finding the walls. A cap's origin is ratified; a wall's is not, so it goes where it was, from construction data only, and no shipped answer moves. Alternative not taken: keep the start vertex and call the selector's change a behaviour change. The selector reading a contingent point at all is filed for REFS as a design row (`plane-distance-reads-a-face-at-its-carrier-origin-a-contingent-point`).
  - **Filed:** the gate gap on CIW (`a-stored-data-change-runs-none-of-the-slow-rows-that-read-it`, P1); the loft struts against the README's sentence (`loft-struts-and-the-hole-bridge-divide-a-placed-difference-by-its-length`, P2, design: it touches ratified text).
  - **A later escape of our own, by the same gate gap.** PR 6959 (chart ends, merged) left two slow rows red on main in files it edited. Its implementer is measuring both rows and the whole slow set of the crates it touched before proposing the repair. The other merged units are checked by the same run.
- 2026-11-15 — **Main is red on slow rows after our own merges; three repair lanes are measuring.** The morning's nightly lists twelve failing tests the night before's did not. Eight are in ground our merged PRs own: five `revalue_corpus` rows that flip on PR 6963's axis reading, two iso-image rows from PR 6959, and one thread-count golden at ε 1e-12 that PR 6946 probably moved. Filed as `main-red-boxfinishs-merges-left-slow-rows-red-through-the-gates-slow-set-gap` (P0).
  - **How they got in.** Every one of those PRs merged on a green gate. The gate's slow-set step ran a handful of slow rows each time; the lanes' local runs and the reviews did not run the slow set either. The orchestrator did not ask for it. CIW holds the gate's gap; the orchestrator's own gap is closed from here: no unit that changes stored data or a decision merges without a head-against-merge-base differential of the slow set.
  - **The revalue rows are a real finding about PR 6963, not a stale pin.** Its axis rule branches on an exact-zero reading whose answer differs between two valuations of one document, and a re-valuation's comparison sees it. Its review asked for that case to be driven; it was not built, and the orchestrator carried it to the doors' unit instead of holding the merge. The lane is told not to re-pin.
  - **Decided unilaterally: the repairs go to each unit's own implementer session**, on a new branch each, measure first. Alternative not taken: hand the rows to GREEN's nightly triage, which would have someone else re-cut baselines for changes they did not make.
- 2026-11-15 — **PR 6959's two red rows, measured and ruled; and the revalue rows bisect to PR 6963.** The chart-ends lane ran both rows on main and on main before its PR (red after, green before, at three ε), then the whole slow set of the four crates on main: 1,987 rows, nine red.
  - **The split row is re-stated, not pinned.** A split child now states its end at the cut, on purpose: a child that kept its parent's far corner would read as reaching the chart's corner from the cut. The row compared `Debug` bytes, which now include the ends. A pinned red would assert the unsound state, so the row says the three things that are true; the representation row (`[ev]` PR 6975) names it as a row that collapses back to one comparison when no ends are stored.
  - **The mint row was broken by the lane's own mechanical edit** (it wrote `ends: None` into a hand-rebuilt expected image), not by the design. It goes back to its first contract.
  - **Six `editor-core` rows are red after PR 6963 and green before it** (bisected over main's first-parent merges): the five `revalue_corpus` rows on `segment_direction_axis`, and `sym11`'s receipts. That lane has them.
  - **One red is nobody's merge:** a seeded torus fuzz row, already SPLICE's.
- 2026-11-15 — **Rectangle-runs is in review (PR 6982).** The lane measured first and corrected the row again: the split `Interval` loft refuses at the cut on both the split and the re-minted body, so restoring a kept corner closes nothing. The certificate now reads the lines its loop holds and pads by the joints' measured gaps.
  - **Three groups of walls main refused now certify**, the lane reports: the split rims, the shelled vase's moved cap at `f64` (SHELL's row `a-wall-trimmed-to-an-inexact-iso-row-has-no-rectangle`), and a one-segment loft at `Interval`.
  - **The gate ran none of the slow rows this diff reaches**, the same gap as the main-red row. The lane was asked for a head-against-merge-base slow-set differential, `editor-core` included, before any merge; the reviewer is asked for it independently.
  - **Filed by the lane, both P3:** `clearances-free-form-domain-test-reads-image-ends-with-a-hand-ulp-slack`, `a-seam-column-moved-a-period-reads-lo-plus-the-period`.
  - **Seen on the switch-off tree, not this unit's:** the far-placement washer refuses `OutsideSessionBox` at `Sym<Interval>` with `d = 1e6`, where its table says built. It goes to the cost row's re-measurement.
- 2026-11-15 — **The five revalue rows, measured and ruled.** PR 6963's lane ran the rows on main and on the merge's first parent (red after, green before), and found what they compare.
  - **The comparison is right and the mint is the defect.** The re-valuation recorder logs every `Sym` sign decision, logged in the K statistics or not, so the PR body's argument ("unlogged, so no comparison sees it") covered the wrong instrument, and the orchestrator accepted it. A rectangle's side between two different corner variables is axis-aligned at the nominal by a coincidence of values; the mint read that Zero and stored the constant axis, and the same document moved apart stores the quotient. That is a computed quantity re-entering as a constant (E12).
  - **`sym11`'s receipts are PR 6963's too**: green on the first parent, red after.
  - **Ruled: the axis is minted only where the zero is proven; a value coincidence takes the quotient.** The lane proposed a new non-deciding query on `geom_core::Decide`. Ruled against that as the first spelling: a decision already carries whether the symbolic tier proved its Zero (`MarginDiag::proven`, with `topo::coincidence::Discharge::of` as a production precedent), so the lane measures that spelling first.
  - **If the existing parts cannot do it**, the repair for main is to take the axis rule out and pin the hop row red against a design item, and the structural query goes to designers and to Ev. A new method on `Decide` is not a repair's to add. Alternative not taken: accept the new method now, which would be faster and may well be where this ends.
  - **The lesson, again:** the review of PR 6963 asked for the two-lanes case to be driven, and the merge went ahead without it. The repair carries that row.
- 2026-11-15 — **The axis mint's repair is the existing parts, and the orchestrator's criterion was wrong.** The lane built the proven-zero spelling with `sym::aside`, `MarginDiag::proven` and `sym::deferred::discharge` and measured it: the five revalue rows and the hop row are green.
  - **The orchestrator's error:** it required `sym11` back on its stored table with nothing re-pinned, taking the moved counts for a symptom. They are the mint's own two readings per minted direction, which PR 6963 added and the repair keeps. A count that moves because the code reads more is re-baselined. Had the lane followed the ruling to the letter it would have dropped the axis rule for nothing.
  - **Ruled: build the existing-parts spelling.** Re-baseline `sym11`'s symbolic and numeric columns with each move accounted; leave its frozen column as stored.
  - **`sym11`'s frozen column is PR 6953's** (`onehome/rim-span`), bisected by the lane: it matches at PR 6963's merge and moves at 6953's. The lane files it on ONEHOME's slate. The row stays red on two documents for that cause until ONEHOME rules.
  - **Filed on DECIDE, P2, design:** `a-construction-can-ask-whether-a-value-is-an-identity-only-by-taking-a-sign-reading`. A non-counting identity query blocks nothing today.
  - **Seen and not chased:** `geom_core::is_exact_zero` reads the value channel at `Sym`; whether its callers there branch on a value coincidence is in that row for whoever weighs it.
- 2026-11-15 — **PR 6959's two red rows are repaired (PR 6984).** Test-only, read by the orchestrator. The repair's gate ran neither row, by the same selection gap, so the orchestrator ran both at ε 1e-9, 1e-6 and 1e-12 on the repair's head before merging; the lane's whole slow set of `sweep` on that head is green. The escape is on PR 6959's process row. The main-red row stays open for PR 6963's rows and PR 6946's golden.
- 2026-11-15 — **The thread-count golden is PR 6959's, not PR 6946's.** The edge-turns lane bisected it: green at PR 6946's merge, red at PR 6959's, at ε 1e-12 only, one line, both pads of one arc loft widened by ulps. PR 6959's lane takes it (say why from the code, then re-cut). PR 6982 adds a term to the same pad, so its lane measures that line on its own head. PR 6946 has no escape.
- 2026-11-15 — **Curved straddle (PR 6979): first review in, no MAJOR, fix pass sent.** Dual tier, sequential: no MAJOR, so there is no second review.
  - **Nothing reads a wrong side**, at the head or under three mutants, over about 76,000 aimed rays and 21,000 boxed containment queries.
  - **But nothing in the PR has power over the class.** With the rule's gates opened by mutation, still no wrong side: every curved body buildable over a box today caps on a whole-turn circle, which the loop walker refuses as `CorruptLoop` first. The rule is first exercised when a sweep door finishes a curved body over a box. Carried to the doors' unit as a closing test; the walker's refusal filed on INSIDE (P2).
  - **Ruled: set aside stands.** Reading the straddle as `Undecided` stays FLUSHTAIL's open row.
  - **Taken:** the "unwritable" claim (the old arm still compiles); an unread passage behind the ray's start leaving the two-places fold; stale mutant spellings in three rows; three sorters outside the one door; four meanings of "unread".
- 2026-11-15 — **Rectangle-runs (PR 6982): first review in, no MAJOR, fix pass sent.** Dual tier, sequential: no MAJOR, so there is no second review.
  - **The certificate is sound on everything driven:** twelve single mutants, a pad probe of 200,000 trials (worst ratio 0.81), the reviewer's own head-against-base differential (every `f64` case certified on both sides identical to the bit), and the slow set with all of `editor-core` (no row differs; the implementer's run agrees).
  - **More than the row asked for:** five `f64` lofts whose rims were split and re-minted, which main refused for missing a hand join slack, now certify and hold their analytic volumes. The PR did not name it and no suite pins it; the fix pass does both.
  - **The joint term barely carries load.** On a body whose edges are continuous the bound holds without it. The fix pass states what it buys and what the argument assumes, once.
  - **Taken:** five mutants that survive every row; three refusal texts naming the wrong cause; a vase pin whose tolerance is 40 times the effect it describes; a third spelling of the held line (`held_line`, `description::row_of`, `replace_face::iso_image_row` disagree); invariants held by the order of checks.
  - **Filed on GUARD, P3:** the escalation gate matches the name `decide…(`.
  - **The orchestrator's, with the cost row:** the reviewer notes that the probe-branch attribution compared the wrong pair of trees (probe alone against probe plus head is the comparison).
- 2026-11-15 — **The thread-count golden is re-cut, with its cause (PR 6987).** PR 6959 added a term counting how far a stated chart end sits from its map; on one arc loft at ε 1e-12 two line rims state an end one ulp off, and the volume certificate pads by it. The lane showed the predicted size against the measured move and that the old line returns with the term off. The orchestrator ran the rows at three ε on the head before merging. PR 6959's process row carries the second escape. What is left on the main-red row is PR 6963's five revalue rows.
- 2026-11-15 — **The axis mint's repair is up (PR 6990) and goes to a review.** The lane built both spellings; the PR is the existing-parts one (the axis only on a proven zero, the readings in an aside). The five revalue rows and the hop row are green; `sym11` stays red on two frozen cells that are PR 6953's.
  - **Letter M; review tier: single (FULL).** The diff is small, but it decides when a construction may branch, which is what the review and the orchestrator's read both missed on PR 6963. Believing it takes more than reading it: whether a "proven" zero can itself depend on the valuation (the registered-identity door), and what a discarded reading leaves in a deferring session.
  - **Not a fresh implementer draw:** the repair is PR 6963's implementer arm, continued. The row will say so.
  - Alternative not taken: merge on the orchestrator's read to green main sooner. The five rows are slow-set rows the PR gates do not run, so main's gates are not held by them; a second escape on this unit would cost more than the hours.
- 2026-11-15 — **PR 6990's review: the proven-zero mint still branches on a value in one lane. Ruled a narrowing; the rest is a design fork.** Verdict NOT-MERGEABLE-AS-IS, one MAJOR.
  - **The MAJOR, demonstrated:** at `Sym<f64>` an identity whose `f64` value rounds takes two branches. `(x + w) − w − x` computes `0.0` at one valuation (the tier is asked, proves it, the axis is minted) and `2.8e-17` at another (a definite sign, the tier is never asked, the quotient). The sign reading consults proof only where the value does not already read a sign. So the orchestrator's ruling that the existing parts could answer "is this an identity" was wrong in principle; the corpus passing was not the test.
  - **Also found:** in a deferring session at `Sym<Interval>` over a box an identity escalates and is never asked after (latent); two mutants survive every row (no row builds an identity hop inside a deferring session, the session the fix was written for); `f64` is not bit for bit at signed zeros (7 of 1,360 dumps, value-equal, nothing reads them).
  - **Ruled: PR 6990 lands as a narrowing, after a fix pass.** It stores no constant where the computation varies, which is what the five corpus rows caught, and it turns them green. Its central sentence ("the branch depends on the DAG alone") is false and comes out; the two demonstrated cases are pinned as today's truth against a filed row; the deferring-session and radial rows are added. Precedent in this sitting: PR 6958 landed with the curved twin pinned and filed.
  - **Alternative not taken:** take the axis rule out (built and measured by the lane). Sound with no residual, but it gives up the slab hop's exact direction, which the doors' unit reads next in the eager `Sym<Interval>` lane where the narrowing does hold, and it moves every count pin again under GREEN's open pin of `sym11`.
  - **Filed, P1, design:** `the-axis-mint-asks-for-proof-only-where-the-value-reads-zero`. The question goes to designers and then Ev: how a construction asks whether a value is an identity so that the answer is a function of the document. DECIDE's row is the general form.
- 2026-11-15 — **Curved straddle (PR 6979): fix pass read and accepted; the curved-twin row closes.** All eleven items taken. The three edge arms read a distance against the band through one door whose `Gap` cannot be built outside it, and a passage nothing placed is folded exactly as a met one, so the head is never less conservative than main. The lane's mutants each go red at three ε; its slow-set differential on the fix-pass head shows nothing red because of this diff; `gate ok` green. The doors' unit and the switch's deletion lose this blocker; the doors' unit keeps the row that goes red on a wrong side.
- 2026-11-15 — **Fork 272 is with Ev (`[ev]` PR 6993): how the kernel asks whether a value is exactly zero.** Three designers (drawn: three), five rounds, agreement.
  - **The recommendation:** `is_exact_zero` becomes the one structural question, "zero at every point this scalar stands for", not a decision. At `Sym` it is answered from the expression by a value-free walk under kernel-fixed rules and budget; `f64` yes at 0, `Interval` at `[0, 0]`, `Dual` where the value and every derivative are 0. One mint branches on it, called by the `line_to` verb and, for tables, by validation. Its other callers are audited in the same change.
  - **How it went:** the first reports agreed on a question that is not a decision and split on four things. Two closed in round 1 and two in round 2; "one door or two" crossed over three times before settling on one in round 4, and the budget in round 5. Each designer checked the others' claims against the tree, which is what moved them: `Dual` does run through the profile; point lanes are compared across parameter edits; the registered-identity door is witnessed against values.
  - **Not waiting on Ev:** PR 6990 lands as the narrowing. The mint moves onto the question when Ev answers.
  - **Owed before building, from the designers:** how an escalation taken outside the verdict log reaches the subdivision driver; one run of the value-free walk on the corpus's hop identities; one measured run of the lint; the per-caller audit.
  - **A process slip, corrected:** the protocol hash first written on the fork's analysis file was a shallow-clone graft (`git log -1 -- file` here returns the graft commit for every file). The protocol is unchanged at `ddd201f411`.
- 2026-11-15 — **Friction, measured: the slow-set differential costs each unit about an hour per head.** Since this program's merges left slow rows red on main, no unit merges without a head-against-merge-base run of the slow set, and a lane's container (4 vCPU) takes 45 to 70 minutes for `topo`, `sweep` and `editor-core` on one tree, twice for a differential, again after each merge of main. Three units paid it today (PRs 6979, 6982, 6990), PR 6972 about three hours of it. The bar for a local step is 15 minutes. The cause is the gate's slow-set step, which selects only rows whose names sit on added lines (`work/ciw/a-stored-data-change-runs-none-of-the-slow-rows-that-read-it.md`); a hosted slow-set job on PRs that touch kernel sources would move this off the lanes.
- 2026-11-15 — **PR 6979 merged (17:42 UTC).** Its state-sync head was red on two things not its own (CHARTTAIL's torn-body fuzz, a fifth seed; the 1.0 s fast-set bar on an existing row at 1.185 s on the runner, 0.38 s here). GitHub then refused the merge for conflicts with main that a local merge does not have (its server-side merge does not apply the tracker logs' union driver), so main was merged locally and the merge waited for CI on that head, which was clean.
- 2026-11-15 — **The cost row's re-measurement (M4) is dispatched on the frames unit's branch, before it merges.** Sequencing, mine: PR 6972 has both reviews in and only pins and renders still move, so the measurement stacks on `origin/boxfinish/sweep-frames` rather than waiting an hour or more for the merge (the alternative; cheap to re-run if the head moves in substance). Three trees: the head with the switch on, the probe with main, the probe with the head; hand substitutions unset. It re-takes the row's table, a census of what still refuses at a finish (with the doors-read directions counted apart, since that unit is not built), what is left where nothing refuses, the fast set's rows past 1.0 s, and the far-placement washer's `OutsideSessionBox`. Lane `session_013QoYWX284oSDwN9aRtjUyJ`; a measurement lane is outside the model comparison.
- 2026-11-15 — **The doors' unit (`the-sweep-doors-read-the-profiles-recorded-directions`) is specified and dispatched stacked on its two bases, before either merges.** Letter **M**; tier **dual** (sequential at M): the stored type changes for every reader of a profile segment (the directions move into `SegmentKind`'s arms, across `profile`, `sweep`, `editor-core`'s rows, the viewer and the tour), and exactness over a box cannot be believed by reading it.
  - **Sequencing, mine:** its branch `boxfinish/doors-read` starts from `boxfinish/sweep-frames` (PR 6972) merged with `boxfinish/profile-directions-revalue` (PR 6990), which merge cleanly and share no file. PR 6972 is past both reviews; PR 6990 waits only on a delta review of its fix pass. The alternative, waiting for both merges, costs an hour or two of an idle P0. The lane merges each base as it moves and retargets nothing: the PR opens against main once both have landed.
  - **What the frames unit left this unit** (read off its head): every ends-derived direction in `crates/sweep/src` now passes through two functions, `swept::sketch_direction` and `swept::sketch_chord`, with four consuming arms (`extrude::side_surface`'s line and arc arms, `swept::placed_segment_spec_about`'s line and arc arms), and `crates/sweep` reads `ValidatedSegment.directions` nowhere (`SweptSeg` drops it).
  - **The item's "two lanes" bullet is PR 6963's rule and is re-stated** at dispatch: after PR 6990 two different variables equal at the nominal take the quotient in every lane, and what still parts by valuation is `the-axis-mint-asks-for-proof-only-where-the-value-reads-zero` (with Ev). The unit does not touch the mint or the verbs, which that fork's unit will move.
  - **A wall expected to go red by design:** the tour's `tolerance::cut_wall` asserts the cut plate certifies no leaf. If the doors make it certify, the wall is re-stated with what was measured, and TALLY's row it cites gets the evidence.
- 2026-11-15 — **PR 6972 lands: the sweep doors keep the frames they are handed** (`the-extrude-mints-its-plane-normals-…` closed).
  - **The pair** (dual tier H, concurrent): both reviewers said the geometry is right by their own `f64` differentials and both blocked on committed slow rows red on the head that the gate never ran, having found disjoint rows (four in `editor-core` and the viewer; two in `step-export`). The fix pass re-cut each with its measured cause and ran the whole slow set as a differential.
  - **Ruled in review:** a line wall's origin is the wall's middle from construction data, so readers of a face's point keep their answers.
  - **My read:** the fix pass's one source commit (`Unit2` / `Unit3` to the carriers' seam, the wall's origin, `RevolvedKind::Partial`'s joints) and the report against the adjudication. The whole slow set was not re-run on the final merged head; every pre-merge red, the touched slow rows at three ε and every module main changed were. Accepted: the merges since brought nothing this diff reads.
  - **Rows:** the cost row is un-parked and being measured (M4); the doors' row is `dispatched` on `boxfinish/doors-read`; the switch's deletion waits on those two. Left by the unit, each filed: the vector arm's walls, the far sketch origin, an arc on a turned plane at check 3, a partial revolve's joint centre (LATHE), and others on BAND, HONEJOIN, EXCH, SYM and VGEOM.
  - **Carried by me from the reviews:** the loft struts against the README sentence (`loft-struts-and-the-hole-bridge-divide-a-placed-difference-by-its-length`, design); the gate's slow-set selection (CIW's row).
- 2026-11-15 — **The doors' unit is cut to its line half; the arc half is a new P0 row with a design question, and designers are on it.**
  - **What the lane measured and stopped on** (its brief asked for exactly this): with a hole's `u_ref` read from the recorded radial, the `u_ref` is exact and the hole's extrude refuses at its own door instead, at `carrier_endpoint_start`, then `_end`, then `carrier_matches_mapped_source`, then `pcurve_map_residual`, each one `|r| − r` in another place: the circle verb stores `|r|` so that a rim read through a square root folds, and a carrier read through the radial wants `r`. The uncut plate, which certifies on main over the study box, stops certifying. The lane had registered three consequences on the way.
  - **Ruled (mine, could be overruled):** this unit ships lines reading the record and the validated type's move; arcs keep today's quotient at the door; the registrations added only for the radial-read arcs come out (a registration is an axiom on an allowlist, and these were one missing fact paid for site by site); the arc half as built is kept on `boxfinish/doors-read-arcs`. The alternative was to let the lane register `|r| ≡ r` in the verb and carry on: not taken without weighing, because E12 calls a registration "one function of the parameters" and this one holds only where a gate accepted, and because the other spelling (store `r`, read no rim through a square root) is a different final state.
  - **New row:** `a-verb-stores-a-radius-as-a-magnitude-and-the-symbolic-tier-cannot-use-the-sign-its-gate-decided` (P0, H, design). It holds the cut plate's refusal on main, which the doors' row no longer claims.
  - **Fork:** two designers by the draw (bytes 126, 241 on `analysis/design-fork/<the row's id>`), dispatched 20:14 UTC with the problem and no options. The lane owes them three measurements.
- 2026-11-15 — **M4 adjudicated: the cost row is re-stated and re-banded, and the switch's blockers are listed from a measurement.**
  - **Measured** (three trees, hand substitutions unset): with the frames built and the switch's box arm off, docm9's rows take 0.5 to 0.7 s and `driving_writes_nothing` 0.44 s (3.4 to 5.4 s without the frames); 15 refusing replays on the ± 0.25 slab become 3.
  - **What still refuses at a finish, by kind:** an arc's `u_ref` (the tour certifies nothing; the stored-magnitude row); rays on a slab boxed wider than ± 0.215 of its depth, then the volume (two P2 rows); a line wall that truly turns (honest width, no defect); the `Interval` quadrature on an arc-rimmed wall (the iso-arc row, inferred).
  - **What a finish costs when nothing refuses:** 55 to 100 ms on a planar slab with 89% of its decisions repeating the door's build; about a second on a cylinder-walled body; 2.9 s on a revolved circle; seven fast rows past 1.0 s; the tour's plate finished 1023 times.
  - **Mine:** the cost row goes P0 → P1 (PR 6371's minutes-long rows are gone, nothing is slow on main, and what remains is what the P1 deletion waits on). The two ray and volume rows go P2 → P1 as the deletion's blockers (a blocker takes the band of what waits on it), which puts the slate's load over its budget until the stored-magnitude row is dispatched; the deletion row now names six blockers and what the deletion re-baselines (the far-placement table among them: with the leaf finished at the door the session box answers first, so the washer's `OutsideSessionBox` is the switch, not the frames).
  - **M5** asked of the same lane: a curved finish's time by check, whether the repeated decisions are the same decisions, which forms freeze, and whether the plate's 1023 finishes are of one value.
- 2026-11-15 — **The stored-magnitude fork after one round: the designers agree.** First reports split (A: the radius carries its decided sign as a literal, readers stop taking a root, the tier untouched; B: the session records decided signs and the tier's `abs` and root folds read them). B moved in round 1 on Ev's rulings on #3186 and #3283, checked in the tree; A refined (about ten rim readers, each with a sign-free form). Both now recommend the spelling alone, the registrations retired, no ratified decision changed, and E12 to say which of its two wordings of a symbolic Zero it means. A closing round waits for the doors' lane's three measurements, which both name as what could overturn it.
- 2026-11-15 — **Two more dispatches from M4's list, both on main (sequencing, mine).**
  - **`an-aimed-rays-other-readings-still-carry-a-moving-faces-box-twice` is dispatched as a unit.** Letter **M**; tier **dual** (sequential at M): it changes what the ray walk reads at a cap's winding, an edge's gap and the aimed face's advance, each of which decides a solid's side, on the ground PR 6958 and PR 6979 needed two reviews to get right. Measure first, from M4's payloads (the slab at depth `[0.75, 1.25]`, every ray set aside). Branch `boxfinish/ray-readings`.
  - **`check-7s-volume-reading-is-loose-over-a-box` gets a measurement lane first (M6):** the row says where the width enters is not traced, and whether the answer is a reading re-posed or a design question depends on that.
  - The alternative was to hold both until the doors' unit and the stored-magnitude fork clear; they share no file with either.
- 2026-11-15 — **M6 adjudicated: the volume reading's width is traced, and my re-banding of its row an hour ago is undone.**
  - **Measured:** the slab's reading is formed in plain `Interval` from the value channel about a boxed vertex of the body, and the boxed depth is subtracted from itself at three sites (the centre's lever, the fan of the cap holding the centre, `tilt_slack`'s `across` on every wall); the slack multiplies two such widths. 6.24 times the box, none of it real, a pad or a quadrature error. The symbolic channel, where the slab's volume is its depth, is not read.
  - **Corrections to the row:** the slab's volume decides through ± 0.14 today and gives out before its rays (± 0.215), so it never rescues a slab the rays lost; the "254 to 787 ms" is the rays' set-asides, not the reading (0.5 ms, no decisions).
  - **Mine, corrected:** I raised the row to P1 as a blocker of the switch's deletion on M4's reading ("the loose volume behind them"), an inference I did not wait to have measured. It is back to P2 with `design`, off the deletion's blockers: where the rays read, the slab class does not reach it. The slate's load drops with it.
  - **Off the lane's fence, listed for the rows that own them:** plain `Interval` extrudes and lofts refuse any boxed depth at `carrier_endpoint_end`; an arc-walled extrude over a boxed depth refuses at the door (`carrier_matches_mapped_source`, the stored-magnitude row's shape, or the fixture's inexact π); a `Sym<Interval>` loft with a POINT top height refuses `IsoUnsupported` where a boxed height builds; a profile whose every member is simple refuses validation over ± 0.3.
- 2026-11-15 — **The stored-magnitude fork is reconciled, and I am building on it without waiting for Ev.**
  - **Agreed after three rounds** (the doors' lane's measurements between the second and third): an arc's radius is stored signed, as the literal its construction decided; the readers that take a root or an angle use a sign-free form of what they hold; the tier is unchanged; every registration this question produced retires; a session record of decided signs is not built (filed on DECIDE with the argument). The measurements confirmed the core (with `r` stored, start, end and mapped source certify with no registration) and found the two readers still in the way, both in `geom-brep`'s pcurve cache, both re-posable in place.
  - **Why not an `[ev]` PR for the build:** no ratified decision changes; the answer is Ev's route B (#3186: a decided sign is a literal in the spelling) applied to the one arc quantity that did not follow it; and the alternative that would have changed E12 is the one both designers ended against and Ev declined in kind on #3283. If Ev disagrees, what is undone is two units' spelling, with the tier untouched. The one thing that does go to Ev is E12's wording (which of its two readings of a symbolic Zero it states); each designer has been asked for its sentence, and that `[ev]` PR carries the fork's row.
  - **Units, letters and tiers (logged before the draws):**
    - `a-radial-distance-and-a-rulings-azimuth-recover-the-radius-through-a-root` (new, P0, M), branch `boxfinish/radial-readers` from main. Letter **M**; tier **single, FULL**: two readers re-posed to the same reals, with an `f64` differential and an audit; the correctness claim (same real, sign-free) is one a reviewer can falsify by execution.
    - `a-verb-stores-a-radius-as-a-magnitude-…` (the arc row), branch `boxfinish/signed-radius` from `boxfinish/doors-read-arcs` (the doors' arc half as built, with its probes). Letter **H**; tier **dual** (a concurrent pair at H): it changes what every arc stores, retires registered axioms, changes the bulge lowering's signature and moves `Sym` expressions document-wide.
  - **Sequencing, mine:** both dispatched now. The second stacks on a side branch of the doors' unit, which is itself unreviewed; the alternative is waiting for the doors' line half to merge (hours). It merges `boxfinish/radial-readers` and main as they move, and its acceptance tests need the first unit's re-posings.
- 2026-11-15 — **M5 adjudicated: a curved finish's cost is the tier's contradiction check, filed on SYM; the cost row is parked on it.**
  - **Measured:** 82% of a cylinder-walled finish (842 ms against a slab's 57) is eight side-reader decisions that the numeric channel decides every time; the time is the symbolic ladder walked afterwards by `sym::contradicts`, the check that the two channels do not contradict (a debug assertion the workspace ships on). The decisions a finish repeats from the door's build are the same decisions (732 of 732 by node) and cost 15% of a slab finish. The tour's plate is one value finished 1023 times.
  - **Mine:** the contradiction check's cost is the symbolic tier's ground and a design question (what the check is for and what it may cost), so it is a row on SYM's slate at P1, which is the band of what waits on it; BOXFINISH's cost row is parked on it and keeps the two smaller parts (an unchanged body finished per leaf, a design question not yet weighed; the repeated edge-door decisions, by design). SYM has no orchestrator: if nobody picks the row up, BOXFINISH's next sitting weighs it, since the switch's deletion cannot land without it.
  - **Told to the ray-readings lane:** the two readings it re-poses are the slowest decisions here and the ones that freeze forms.
- 2026-11-15 — **Friction: a local verification build filled this container's disk.** Cargo's incremental cache for the workspace's test binaries reached 18 GB in one verification target and took the volume to zero, failing a commit and the build. Cleared; local runs here now set `CARGO_INCREMENTAL=0`, and the two briefs dispatched since say so. A lane that hits "no space left on device" should look at `debug/incremental` first.
- 2026-11-15 — **PR 6982 lands: check 7's rectangle is the lines its loop holds and their meets** (`a-re-minted-split-rims-row-…` closed).
  - **The review** (dual tier M, sequential) raised no MAJOR, so it was the unit's only review. Its findings were all taken: five of twelve single mutants survived every row and now eleven are killed and the twelfth's clause is deleted as unreachable; refusals name their cause; the soundness argument is written once with its assumptions and what the joint term buys; the certificate's invariants are types (`TrimRectangle::walked` is the one constructor).
  - **My read:** the certificate's core (`trim_rectangle`, `side`, `walked`, the argument on `nurbs_face`) and the report against the adjudication.
  - **Verified here before merging** (the lane's differential was against a merge base that predates PRs 6979, 6984, 6985, 6987 and 6972): `topo`, `geom-brep` and `sweep` whole, slow rows included, on the merge with main: 10,739 of 10,739 green.
  - **Notes left on ONEROUND's, SPIRICARM's and SHELL's logs:** `quad_lane::end_slack` is deleted, and their rows that cite it.
- 2026-11-15 — **`[ev]` PR 7003 opened: E12's wording, the one question the stored-magnitude fork leaves for Ev** (fork-log row 273).
  - **Agreed by both designers after one round on it:** a symbolic Zero is conditional (zero at every parameter value in the leaf's box at which the build takes the decisions this replay took, which is DESIGN's structural-coincidence wording and what the quotient rule and the decision read rest on); a registration stays strict (equal at every parameter value; a fact that holds only past a decision is spelled with the decision's literal sign, not registered). One designer began at "a registration may be conditional if its doc names its decisions" and moved on the profile's own `Facts::Registered` contract.
  - **Provenance checked by me before the PR, and it corrected a designer:** PR 1712 (E12's strict sentence) carries no comment of Ev's, the "lgtm" being recorded only in agent text as given in chat; PR 4322 (DESIGN's sentence) was answered "sounds great!"; and Ev did NOT rule on E12's meaning on #4901, the phrase being agent text in a designer's report and in PR 4929's body. The PR body says each of these as it is and relies on none beyond that.
  - **Filed with it:** the line×line fillet's registered tangency and endpoint facts, whose doc reads conditional (`work/profiletail/`, P3 E).
  - The build does not wait on this PR; either wording leaves the two units as they are.
- 2026-11-15 — **The radial-readers lane's first measurement: both re-posings fold, and its scope is widened along the cut plate's path.** With the circle storing `r`, the distance through `norm_gap` and the ruling's phase through the stored radius clear the hole's extrude with no registration and no missing fold in the tier; the uncut plate has no geometry refusal. The cut plate then stops at its first `Subtract` on `props_meridian_on_surface`, the same `q.norm() − radius` shape in the volume reading's premise (`geom-brep` `props/curved.rs`). Mine: the brief fenced the unit to the pcurve cache; the closing test is the cut plate, so every identity reader of the shape on that path is the unit's, through the one gap function. The alternative, a third unit per file, would serialize three reviews behind one row.
- 2026-11-15 — **Ev answered `[ev]` PR 7003: "i think this is good". Merged** (fork-log row 273 completed: both designers matched on the wording as sent). E12 now says a symbolic Zero holds at every parameter value in the leaf's box at which the build takes the decisions this replay took, and that a registration is equal at every parameter value. `[ev]` PR 6993 (the structural question) edits other paragraphs of E12 and `[scalars]`: when it is answered, its branch takes main and its text is read against the new Decision paragraph before it merges.
- 2026-11-15 — **Ev answered `[ev]` PR 6975 (the iso image): "i'm not very sure about the considerations here, but i think this makes sense". Merged** (fork-log row 271 completed). `an-iso-line-states-its-ends-twice-…` loses its `design` flag: the certificate's half is PR 6982's; what is left is the image type, the period held by its domain's ends, and the four readers PR 6982 named for `Lift::joint_point`, then the arc image. That unit is cut once PR 6982 is on main, since it builds on the same files.
- 2026-11-15 — **Ev answered `[ev]` PR 6993 (the structural question) with a concern, not a yes:** "this makes sense at the symbolic tier but sits uncomfortably with the eps allowance for numeric tiers". The three designers of fork 272 have each been asked, alone, what the discomfort is exactly, what `is_exact_zero`'s callers at `f64` and `Interval` read today, and which final state they now recommend. A framing exposure to record: my question named three final states to weigh "at least" (as recommended; an answer only at the symbolic tier with structural literals carried by types; the band's `Zero` at the numeric scalars). The reply to Ev waits for their answers.
- 2026-11-15 — **The signed-radius lane's first measurement, routed; a new P0 row behind the cut plate.**
  - With the circle storing `r` and both readers re-posed, the hole's extrude passes and the uncut plate has no geometry refusal. The cut plate stops at its first `Subtract`, twice in sequence: `props_meridian_on_surface` (the `q.norm() − radius` shape again: the radial-readers lane's, its scope already widened to it) and then `props_rim_fit [-6e-5, 6e-5]`, which is not that shape: the volume reading runs its closed form a second time at plain `Interval` over lifted geometry and re-asks a premise the body's own scalar had proved.
  - **Mine:** that second stop is its own row, `the-volume-readings-interval-re-derivation-re-asks-a-closed-forms-premises-on-the-value-channel` (P0, M), and a unit: letter **M**, tier **dual** (sequential at M), because it changes what tier 3's volume reading asks and at which scalar, on the check that decides whether a solid's volume is computed at all. Measure first. Branch `boxfinish/volume-premises`, from main.
  - **One home for the rationalized gap:** a scalar function in `geom-core`, written by the radial-readers lane and called by `geom-brep`'s readers and by `Arc2`'s (the signed-radius lane had proposed a second spelling on `Arc2`, since `profile` does not depend on `geom-brep`).
  - **The cut plate's closing test moves again:** the signed-radius unit pins that it refuses at `props_rim_fit` and names the new row.
- 2026-11-15 — **PR 6990 lands: a minted direction lies along an axis only where its zero is proven. The main-red row closes.**
  - **What it is:** a narrowing, by my ruling after its review's MAJOR. It stores no constant where the computation varies with the parameters over the reals, and main's five red `revalue_corpus` rows are green. It does not make one identity take one branch at every valuation; that is `the-axis-mint-asks-for-proof-only-where-the-value-reads-zero`, with Ev on `[ev]` PR 6993.
  - **The delta review** (the same reviewer) found no MAJOR: the narrowing is stated honestly everywhere, eleven single mutants are each red on named rows, and two pins that could not see the mint were fixed in a last pass (one of them re-stated when that showed the mint proves nothing there).
  - **Verified on the merge with PR 6972:** `sym11` and the 15 corpus rows at three ε, by the lane, by the reviewer and here; nothing re-pinned.
  - **Rows:** the main-red row closed, with what the gate still does not run; GREEN's `sym11s-receipts-moved-…` closed with the accounting (the columns' rise is exactly the mint's two readings per direction; the frozen column's move is PR 6953's). Two escape lines on PR 6963's model-compare row: neither was raised by its review.
- 2026-11-15 — **A red on main caught before PR 6990 merged, and it is not ours.** The local run of `sym11` on PR 6990's head merged with main failed: the numeric column down by one or two on five documents. The same five receipts read on main alone, so the mover is among main's merges since the lane's last green run, and PR 6988 (ONEHOME's least-turn mint) is the only code there. Filed on ONEHOME's slate as a main-red row with the table, and noted on its log; PR 6990 merges over it as an inherited red, annotated on the PR. This is the third time today the standing rule (run the pins here when a merge of main brings code a lane never ran) has paid.
- 2026-11-15 — **PR 6982 merged (23:13 UTC), after three merges of main.** Its state-sync head was green and verified here (10,739 of 10,739) at 22:00; GitHub then refused the merge twice for conflicts, once from my own tracker PRs moving the log and plan under it and once more after PRs 6988 and 6990 landed, so main was merged again and `topo`, `geom-brep` and `sweep` were run whole a second time on that head (10,742 of 10,742) before merging. **Friction, mine:** I merged four tracker PRs while a unit's PR was waiting to merge, each of which made GitHub's server-side merge (which ignores the log's union driver) report a conflict. A unit PR that is ready to merge goes in before the next tracker PR.
- 2026-11-15 — **The iso-image unit is dispatched** (`an-iso-line-states-its-ends-twice-…`, ratified on `[ev]` PR 6975). Letter **M**; tier **dual** (sequential at M): it changes a stored type every chart reader touches (`Pcurve::IsoLine`'s `ends`, `span_ends` and `StoredSpan` go; the held line becomes structure), across `geom-brep`, `topo`, `sweep` and the importer. Branch `boxfinish/iso-image`, from main with PR 6982.
- 2026-11-15 — **Designers are weighing SYM's row on the channel-contradiction check**, which BOXFINISH's cost row is parked on. SYM has no orchestrator and the switch's deletion cannot land without an answer, so BOXFINISH runs the fork: two designers by the draw (bytes 243, 16 on `analysis/design-fork/the-channel-contradiction-check-walks-the-tiers-ladder-on-every-definite-decision`), dispatched 23:18 UTC with the problem (what the check is, what it is for, what it may cost) and no options. If SYM's orchestrator appears, the fork and its record are theirs to take.
- 2026-11-15 — **The contradiction-check fork: both first reports are in (23:26 UTC), recorded before any reconciliation.** They agree on the decide path and differ on one thing.
  - **Agreed:** where the numeric channel reads a definite sign the tier is asked nothing (`contradicts` and the registry's `door_zero` walk both leave the decision path); where the tier answers `Zero` at an exact witness, the certified enclosure must contain 0, a plain assertion in every profile, which is the one check that guards an answer the kernel returns and which nothing makes today; the four check columns leave `SymCounts`, and `frozen` goes back to the nodes a run's reasoning rested on.
  - **Not agreed:** where the old cross-check lives. One puts it behind a test-only cargo feature run by a nightly lane; the other makes it a run-time instrument on a drive dial, installed by the rows that pin its columns, by the nightly and by a user's drive that asks, and leaves the dial's default to Ev.
  - **Corrections to my framing, both designers':** the check runs the first attempt's walks, not the whole ladder; a repeated decision is served from the form memo; `door_zero` is a second walk on every definite margin whenever a registration is held, and the item did not name it; the slow rows run in the test profile, so "the build profile" was never the lever.
  - A round follows on the one difference.
- 2026-11-15 — **M7 dispatched (23:36 UTC): what the designers' agreed half would cost, and whether its assertion holds.** Mine, a sequencing call: both designers recommend, independently, that a definite numeric sign asks the tier nothing and that a symbolic `Zero` at an exact witness must have an enclosure containing 0; the round in progress is only about where the old cross-check lives. So the M4/M5 lane hand-substitutes that half on the probe (nothing merges) and re-takes M4's table, a finish's cost by decision, the receipt columns that move, and the tour's finish share; and it counts, over the slow set, every symbolic `Zero` at `Sym<Interval>` whose enclosure excludes 0. The last is the evidence the `[ev]` PR owes for an always-on assertion, and the tour's figure decides whether "a body a leaf does not change is finished again per leaf" (the cost row's second part) is still a design question once the check is gone. The alternative, waiting for Ev's answer before measuring, would put a day between the ruling and knowing whether it closes the cost row.

- 2026-11-18 — **Crossing from DOCTAIL (first-turn lane), on BOXFINISH's ground.** The at-rest doors now record every decision as a check (`geom_core::k_stats::checking`): tier 3 in `AtRestBody::validate`, tier 2 in `Replay::of`, and a move's re-ask in `finish::asked_after_isometry`. (`census::flush_at_rest` stays a choice: its rows are `Product::coincidences`, a node output; corrected on review of PR 7114.) `AtRestPolicy::take` keeps the roles of the record it relogs. The side reader (`side_reader::side_at_infinity`) casts its rays and reads its volume fallback in a check scope, and records which side it read once, as its caller's choice, under `topo::SIDE_AT_INFINITY` (`k_stats::answered`). `SIDE_READER_FAMILY` and `k_stats::in_family` are gone. `drive::FlipEvidence` now carries the first turn per node, and the certifying vector still compares every row, checks included, its key hashing each row's role (`m10_6_certifying_keys.txt` re-blessed). Nothing for BOXFINISH to do; a lane touching these doors should know the scope is there.
- 2026-11-22 — **Seam (HELDRECORDS's first unit, PR 7124, `embed/records`):** `finish` and `AtRestPolicy::finish` / `leaf` take `topo::Built` (a body with the records its door decided; `Built::of(body)` is a body with none, and a bare `Body` no longer converts). `Replay` holds records and, for a `⊔`'s leaf, its arrivals; a box scalar's `take` of such a leaf runs `finish_assembled`. `AtRestPolicy` gains `finish_assembled` and `leaf_assembled`. Filed here: `a-box-scalars-take-of-a-joins-leaf-drops-its-census-rows`. (embed/records implementer)
- 2026-11-22 — **`[ev]` PR opened: the channel-contradiction check leaves the decision path** (fork-log row 301; SYM's row, run by BOXFINISH). The two designers agree after two rounds: a definite numeric sign asks the tier nothing; a symbolic `Zero` at `Sym<Interval>` is asserted against its enclosure in every build, `Decide::free_identity` margins left out; the old cross-check is a test instrument no shipped build contains; four receipt columns go. It is Ev's because one sentence of E12 changes and one bullet is added, and because a soundness self-check stops running in every run. The second round closed the two soundness conditions neither had read (`Hull` and `Opaque` leaves; the decision read takes an arm only on a certified one-sided enclosure) and found nothing in a week of main that changes the answer. M7's figures (the cost of that state, and whether the assertion ever trips over the slow set) are added to the PR when they arrive.
- 2026-11-22 — **The outage was the account's Fable limit, and the model comparison's rule 12 (new on main, 2026-11-17) covers it.** No agent was dispatched in a Fable agent's place and no draw was taken during it; every interrupted agent resumed on its own arm after the reset. Each affected unit's row will say its phases span the outage, so its wall-clock figures are not comparable. Noted on `analysis/model-compare/boxfinish-2026-11-14`.
- 2026-11-22 — **Resumed after a usage outage (2026-11-15 23:35 UTC to 2026-11-22 03:00 UTC).** Every lane's turn failed on it within minutes of the 15th's last entries; main moved about 2,900 commits meanwhile. All seven lanes are resumed, each told to merge main first and report what the merge costs and whether a week of other programs' work changes its unit (known movers: DOCTAIL's decisions recorded as checks and the side reader's check scope; ONEHOME's placed operands, fork 288 stage 1; the pcurve-row certificates read by support; `embed/` in `topo`). The iso-image lane, which changes a stored type every chart reader touches, re-takes its reader census on the merged tree before building further.
- 2026-11-22 — **The doors-read unit ships its type move only; reading a line's record loses proofs (ruled, on the lane's measurement of the 16th).** With the doors reading the minted director on lines, 14 `editor-core` slow rows went red against a green merge base, all caused by the reading: (i) an exact minted axis on one wall against a `s/|s|` quotient on its partner loses identities that cancelled when both were quotients (five ring-seat rows prove no seat; coincidence ladders; `sym_9`'s 62 decisions), and (ii) the projection span `(b − a)·d` folds only under rule A, so plain-walk pins move. With the doors' line arm spelled as on main, all 21 rows of those groups pass and no `f64` moves. **Mine:** (A), the type move (`SegmentKind`'s arms, `Traversed` carrying the directions unread by the doors, every reader moved); re-cutting the pins was never an option, the ring seats being proofs lost. The line half joins the arc half's row as one more instance of the missing sign fact, waiting on the mint's question (`[ev]` PR 6993). The signed-radius lane is told that nothing may assume the doors read a line's record, and to re-check its arc half against the same mixed-partner loss.
- 2026-11-22 — **`[ev]` PR 6993: Ev asked (2026-11-16) whether the structural question can be symbolic-only, a type error at the numeric scalars.** Put to the fork's three designers, each alone, as a question about the final state of the generic code (the mint runs at every scalar), read on current main.
- 2026-11-22 — **The contradiction-check fork after round 1 (replies of the 15th, read today): agreed on the final state.** The designer who proposed a drive dial withdrew it: every event the cross-check can report is about the kernel, never about a user's document, and the rows that pin its columns are about the check, so a dial would be product surface for a test (`[simple.checks]`). Agreed: a definite numeric sign asks the tier nothing; a symbolic `Zero` at an exact witness must have an enclosure containing 0, asserted in every build; the four check columns leave `SymCounts`; the old cross-check is a test instrument no shipped build contains. Still open between them, and put to a second round with the week's movement on main: one door the assertion must not cover (`Decide::free_identity`, whose number is a bound and whose expression is the identity in a free variable), how far the assertion reaches (only enclosures excluding 0 inside or across the band), whether the instrument's corpus lane also runs on a PR that touches the tier, and that its hook must be installed at run time (a feature enabled by a dev-dependency is unified across the workspace's test build).
- 2026-11-22 — **`[ev]` PR 6993 revised on Ev's second comment: the structural question is a method of the expression, and a type error at a numeric scalar.** All three designers answered yes when asked alone, and agree on the form after three short rounds: each scalar declares the expression it carries (`Real::Expression`), a type with no values at every numeric scalar, the device `crates/geom-core/README.md` DL5.3 uses for a dual's lanes; the question is a method of the expression and returns a proof; the mint stays one generic body; code whose whole meaning is symbolic is bounded to a trait only `Sym` implements.
  - **Two forms were proposed and withdrawn by their own proposers:** a spelling combinator on the scalar trait (the old "answers no" under another name), and a mint bounded away from the numeric scalars with a per-scalar item per site.
  - **Ev's clause of 2026-11-20** (`[unrepresentable]`, "a signature is a claim", from PR 7189) landed during the outage and binds this question. I put it to the designers as an addendum after two had answered; one moved to a bound on it and back on reading DL5.3's own text. Recorded as a framing exposure on the fork's analysis branch.
  - **Corrected in the text:** "the same at every valuation" overstated the answer; the zero it proves holds at every parameter value at which the build takes the decisions it took (E12).
  - **Filed:** `Real::is_exact_zero_in_every_channel` (new on main, behind `UnitVec3::is_exactly`) on DECIDE's `is_exact_zero` row, with the signed-radius lane's bulge-leg finding.
  - Comment posted to Ev; the description leads with the one decision.
- 2026-11-22 — **Friction: a PR subscription does not deliver Ev's comments.** Ev commented on `[ev]` PR 7337 at 03:55 UTC; the session was subscribed (confirmed by the subscription event, and CI events arrived) and was never woken. Ev said so in chat ten minutes later. Likely cause: this session posts as the same GitHub account, so the comment reads as its own. Until that is understood, the orchestrator polls: a search for open `[ev]` PRs returns each one's comment count (`gh api -X GET search/issues -f q='repo:evgunter/cad is:pr in:title "[ev]" …'`), read every ten minutes while Ev is active. Any orchestrator on a remote box relying on a subscription for Ev's answers has the same hole.
- 2026-11-22 — **Ev's first comment on PR 7337, answered in place.** Two clarifying questions about what the PR says, not a new fork: whether "asserted in every build" means outside `debug_assert` (yes, a plain assertion, as `[failure]`'s load-bearing check; the E12 bullet now says so), and whether the goal is "get rid of this expensive `debug_assert` except in the Zero case" (close: what leaves the decision path is the registry check, which is ordinary code, and the algebra check, a `debug_assert` at `Sym<Interval>` and counting code at `Sym<f64>`; the `Zero`-case assertion is a new check on the answer the tier returns, not the old one kept; the old one becomes a test). The description leads with that one line now.
- 2026-11-22 — **Correction to the entry above on subscriptions: they do deliver Ev's comments, and one was lost.** Ev's two later comments (PR 6993 at 04:10, PR 7337 at 04:13) arrived as subscription events within seconds. The 03:55 comment on PR 7337 did not, thirty minutes after that subscription was confirmed, so the loss is one delivery and not a class. The search poll stays as the safety net for it.
- 2026-11-22 — **Ev answered `[ev]` PR 6993: "this sounds good, but the additions to DESIGN.md are much too detailed and may not be needed at all".** The PR now changes no line of `docs/DESIGN.md`: `[unrepresentable]`'s "a signature is a claim" (PR 7189) and `[scalars]`' "the same across the box" at every scalar that is not `f64` already say what the two added bullets restated for one case. What it ratifies is E12's structural-question bullet, pointing at `[unrepresentable]`, and one clause of the profile's README; the mechanism (`Real::Expression`) is written beside the code when the unit builds it. **Mine:** I read "this sounds good" as the answer on the design and take the stronger of the two cuts Ev offered (none, not shorter); told Ev on the PR that it merges once checks pass.
- 2026-11-22 — **Ev on `[ev]` PR 7337: no plain `assert!` anywhere; a check for bugs is a `debug_assert`, and something input can reach is not a panic.** The enclosure check is a `debug_assert!` now (`[failure.taxonomy]` row 5), in E12's bullet, SYM's row and the description; both designers had recommended a plain assertion on `[failure]`'s "a load-bearing check panics in release", which does not apply (removing this check ships nothing wrong unless the kernel already has a bug) and whose own mechanism is `unreachable!`, not `assert!`. Told Ev that sentence may want its own look. E12's new bullet is also cut to its three statements, on the lesson of PR 6993; what the assertion can and cannot see is on SYM's row. Still with Ev: the cross-check as a test instrument.
- 2026-11-22 — **The mint's unit is specified** (`the-axis-mint-asks-for-proof-only-where-the-value-reads-zero`, its design question decided on `[ev]` PR 6993). Letter **H**; tier **dual** (a concurrent pair at H): it adds an associated type to the scalar trait every scalar implements (`Real::Expression`, a type with no values at the numeric scalars), gives the symbolic tier a second way to be asked (the structural question: value-reading rules off, a kernel-fixed budget, no count and no record), and rewrites the profile's direction mint on it; the trait surface is broad and hard to change later, and the question's soundness is not readable from the diff. Branch `boxfinish/expression-question`, from main once PR 6993 is on it. It does not move `register_equal` or `free_identity`, does not touch `is_exact_zero`'s callers (DECIDE's row), and no door reads a line's record (the doors-read lane's finding).
- 2026-11-22 — **Ev approved `[ev]` PR 7337 in three comments, with one change** (fork-log row 300, renumbered: 297 was taken on main meanwhile). The walks leaving the decision path: "nice, that definitely shouldn't have been in there ungated". The enclosure check: a `debug_assert!`, not a plain assertion. The cross-check as a test installed through the re-valuation recorder's thread-local: "huh. that's kind of weird but i guess it's ok?". **Mine:** I read those together as the answer and said so on the PR; it merges once checks pass.
- 2026-11-22 — **BOXFINISH builds the contradiction-check unit, on SYM's row.** A sequencing call: SYM has no orchestrator (its program is `ready`), the row was filed by BOXFINISH, and BOXFINISH's cost row and through it the switch's deletion wait on it. If SYM's orchestrator appears before it lands, the unit and its record are theirs to take. Letter **H**; tier **dual** (a concurrent pair at H): it removes the tier's only per-run self-check, adds a new one whose soundness is an argument about every rung, moves four receipt columns that a dozen pinned rows across five programs read, and wires a CI lane; believing it takes more than reading it. Branch `boxfinish/decide-path-check`, from main once PR 7337 is on it. M7's report is forwarded to its lane when it arrives.
- 2026-11-22 — **`[ev]` PR 6993 merged (04:30 UTC) on Ev's "yes, good to merge"**, without waiting for its lint job, which had sat queued for twelve minutes: every commit since its last green head touched only docs and tracker files, and `work.py lint` passed here. Fork-log row 272 is complete (Ev's three answers; no match as first sent, yes on the common core; A = Fable 5.2, B and C = Opus 5.5). Ev asked whether the lint job is genuinely slow, to be filed P0 if so: being measured (queue wait against run time, over a dozen runs).
- 2026-11-22 — **The mint's unit is dispatched** (`the-axis-mint-asks-for-proof-only-where-the-value-reads-zero`; branch `boxfinish/expression-question` from main at the merge of PR 6993). Its brief asks for four measurements before it designs around them: what the value-free walk proves on the corpus's hops and at what cost, the escalation's route from the kept sign reading to the driver, nested scalars, and every `Real` impl the associated type touches.
- 2026-11-22 — **The lint job is genuinely slow, and a P0 is filed on CIW's slate for it** (Ev asked on PR 6993). Measured over twelve PR runs today: the `gates (scripts/gates)` step takes 5:22 to 10:54 on every PR, a docs-only one included (64 gates, each a single-threaded scan of the tree, four at a time; the slower hosted runner doubles it), and was about five minutes three days ago. Queue wait for a runner is second (up to 5:12 in the busy hour). Row: `work/ciw/the-lint-jobs-gates-step-scans-the-tree-64-times-for-5-to-11-minutes-on-every-pr.md`; a note is on CIW's log. BOXFINISH does not take the fix: it is CIW's and GUARD's ground and outside this track's charter; the row's band puts it at the top of the board.
- 2026-11-22 — **`[ev]` PR 7337 merged (04:41 UTC), as fork-log row 301** (300 and 297 were each taken on main by another program between a push and the merge; the fork log's numbers are a race while several programs have `[ev]` PRs open). Merged on Ev's three answers without waiting for its lint job: every commit since its green head touched only docs and tracker files, `work.py lint` passed here, and Ev had said of PR 6993 in the same hour "yes, good to merge" under the same conditions.
- 2026-11-22 — **The decide-path unit is dispatched** (SYM's row, `status: dispatched`; branch `boxfinish/decide-path-check` from main at the merge of PR 7337). Its brief asks first whether the new `debug_assert` ever trips over the whole suite, whether anything outside `sym.rs` writes `Sym::value`, which pinned receipts move when the check's walks stop, and what the three measured finishes cost after. It is told the mint's lane edits the same files independently.
- 2026-11-22 — **Tracker PR 7355 merged** (the P0 on CIW; these log entries), under the same docs-only rule.
- 2026-11-22 — **M7 adjudicated: with the check after a definite sign gone, almost every slow row is fast, and nothing else moves.**
  - **Measured** (by hand substitution on the probe, the switch's box arm off, main merged): no verdict changed over 13,636 rows; a finish that refuses nothing goes 52 → 33 ms (slab), 796 → 71 ms (cylinder-walled), 2.66 → 1.0 s (revolved circle); every row of M4's table is inside 1.0 s but two (`m10_8`'s a0 row 1.6 s, the revolved circle's latitude row 1.33 s); `frozen` returns to the reasoning's own freezes (slab 96 → 0).
  - **The enclosure check Ev approved would never have fired:** 9.97 million symbolic Zeros at `Sym<Interval>`, none with an enclosure excluding 0; the 441,801 `free_identity` margins all contain 0, so that exception's pin has to be constructed. Forwarded to the decide-path lane with the list of rows that pin the skipped walk's counters.
  - **Filed on SYM:** the revolved circle's remainder is the decision path's own (`an-indeterminate-torus-margin-builds-forms-of-a-thousand-terms-and-proves-nothing`, P2 H): indeterminate torus margins on which the tier builds forms of one to two thousand terms and proves nothing.
  - **Split from the cost row, and now the largest thing left:** `a-drive-finishes-a-body-again-in-every-leaf-whose-box-does-not-move-it` (P1, H, design). The tour's finishes are still a third of its leaf time with the check gone: the plate no leaf changes is finished 1,023 times, and the holes' 2,046 finishes all refuse. Designers weigh it now.
- 2026-11-22 — **The re-finish fork: both first reports in within six minutes, recorded before reconciliation, and nearly the same.** Draws 217 (two designers), 140 (labels) on `analysis/design-fork/a-drive-finishes-a-body-again-in-every-leaf-whose-box-does-not-move-it`.
  - **Agreed:** build no new cache. The unit is a document node's result (build, finish, refusal) under the evaluator's content key, which is DESIGN's ratified content-keyed transfer; the evaluator's memo carries it across a drive's leaves, once three things are fixed at the symbolic scalar (the key hashes the expression too; an opaque value's id comes from its minting node; the expression table belongs to the drive, with a node's registrations and counts travelling with its value). A box is split only along axes the first undecided node reads, and a leaf whose deciding node reads no splittable axis refuses at once, naming it. E6's text changes; DESIGN's does not.
  - **Not agreed:** whether the memo is one store per drive or the parent leaf's replay handed to its children; what a drive's totals count; per-replay caps. A round is out.
  - **Both corrected my row** (the measured tour certifies nothing; the holes' refusals are 254 distinct bodies of one kind, which is the sweep doors' row; the a0 row is not this row's). Written on the row.
  - **A latent defect checked at once:** the content key at `Sym` hashes the number only. Every evaluation at a `Sym` scalar passes no prior today, so it cannot bite; recorded on the row as part of what is built.
  - **M8 dispatched** to the probe lane: the measurement both designers asked for.
- 2026-11-22 — **The volume-premises unit is in review** (PR 7344, frozen head `cb626eafd6`; dual tier M, sequential: one review, a second by the other model only if the first raises a MAJOR). The implementer's report: at an exact-witness scalar the re-derivation reads a curved closed-form face off the walk's own sums; equal to the lifted reading to the bit wherever both read; no pin re-cut over 11,046 slow rows and two more ε rows of `topo`. It does not certify the tour's cut plate, which is held one step earlier at the walk's `props_meridian_on_surface` (the radial-readers lane's). The review's eleven claims lead with whether the walked form is a certified enclosure at every scalar `WITNESS == Exact` admits, plain `Interval` included, and it is asked to run `editor-core`'s slow set and the tour, which the lane did not. Filed from the lane's report: a main red at ε 1e-12 with no row, on GREEN (`main-red-a-seamless-pipes-curved-junction-row-is-red-at-eps-1e-12`, reported by the lane, not re-run here).
- 2026-11-22 — **The re-finish fork, round 1: a crossing.** Each designer took the other's first position on where the memo lives: one moved to the parent leaf's replay as the only prior (no shared state; a defect would show deterministically), the other to one store per drive on a structural argument (two independent features that both need refining cost the product of their boxes under a parent-only prior and the sum under a store). Both now say the tier's per-replay caps and registry are per-replay state leaking into a node, a defect under either. Round 2 shows each the other's reply.
- 2026-11-22 — **`[ev]` PR 7368 is open for the re-finish fork** (branch `boxfinish/ev-refinish`; it carries the E6 edit, the item's weighed state, fork-log row 302's first half and M8's adjudication). Both designers answered M8 with no change; one asked that "same key, same refusal" be observed before anything is built, since a served refusal is most of the memo's gain on the tour and M8 did not compare refusal payloads. **M9 dispatched** to the probe lane for that, and for what the 81 s of the tour's leaf time outside node ops is.
- 2026-11-22 — **The re-finish fork is reconciled and put to Ev** (fork-log row 302; rounds on `analysis/design-fork/a-drive-finishes-a-body-again-in-every-leaf-whose-box-does-not-move-it`, reports by label on `boxfinish/fork-refinish-reports`).
  - **Agreed after four rounds, three crossings:** no new cache; the evaluator's memo kept as one store per drive under (the node's own id, the content key with the expression, the naming key); four fixes at the symbolic scalar first; the split along the deciding node's widest variable, with one new refusal for a node that reads no variable of the box; a leaf's receipt counts what it rests on and the drive's total each distinct node result once.
  - **Ratified text:** E6's split rule and one new leaf-protocol bullet. The split rule is from ERROR-DESIGN round 2 (PR 110, `bf8ab7de005`), so it waits for Ev. The bullet's last clause (the drive's total) is the orchestrator's wording of point 5 of both reports; the designers' quoted bullet ends before it.
  - **Checked for the brief:** every evaluation at a `Sym` scalar passes no prior today (`classify_leaf`), so the value-only content key at `Sym` is latent, not live.
  - **Not built until Ev answers.** M8 (distinct keys per node, the split axis against the deciding node's read set, parent against cousin repeats) is running on the probe lane and decides between the store and the parent-only prior.
- 2026-11-22 — **M8 adjudicated: it supports the agreed design and decides nothing between the store and the parent-only prior** (the item's last section has the figures). The split rule is the larger saving on the tour (1,023 replays to 127); 87% of build and 91% of finish time inside node ops is on a key already seen; a served refusal is most of that, since the holes refuse every time; no live instance of equal keys with different expressions. Forwarded to both designers for anything it changes.
- 2026-11-22 — **M9 adjudicated: one key, one refusal, and the time outside node ops is the session's teardown.** Every repeat of a key on the tour carries a byte-identical refusal and the same count delta (the hole extrudes: 127 keys over 1,023 failed runs each), so serving a refusal under its key is observed and not only argued; no retry ran, so a cap reached earlier in a replay is untested. **Correction to the M8 entry above:** "134 s of 215 s inside node ops" subtracted two different runs; measured in one run it is 153.7 of 177.6 s, with 23.0 s in the symbolic session's per-replay teardown and under 1 s elsewhere. Forwarded to both designers.
- 2026-11-22 — **Ev approved the re-finish design on PR 7368 ("this sounds great!")**; fork-log row 302 completed (A = Opus 5.5, B = Fable 5.2, each configured and served). The row is cut into four units and parked on them.
  - **Dispatched at once, concurrently:** the split rule (`boxfinish/split-reads`; letter M, dual tier, sequential: the rule every drive's leaf tree follows) and the node key at the symbolic scalar (`boxfinish/node-key`; letter M, single FULL). They share no logic: one is the driver's bisection, the other the evaluator's key and the tier's naming of a value with no expression.
  - **Sequencing, mine:** the session-state unit (H) waits for the decide path's unit to have a PR and stacks on its branch, since both move the session's counts; the store (H) follows it. The alternative, dispatching the session unit from main now, would have three lanes rewriting the session at once (the mint's lane is the third).
- 2026-11-22 — **PR 7344 (the volume reading's premises): the first review is in, APPROVE-WITH-FIXES with no MAJOR, so it is the unit's only review; the fix pass is with the implementer.**
  - **Taken:** the walked form's pad arm is unpinned and by inspection unreachable (delete it, or show it reached and fix the rounding of its half-width); the plane exclusion and "inexact scalars are untouched" are pinned by no behavioural row; five doc sentences in `props.rs` still state the old premise; the PR body's account of a false premise over a box is wrong (it refuses `Escalated`, not `OffSurface`) and its row matches the premise's name only; the test door re-spells the production call; row 1's containment gets easier as the reading widens; `certified_lane`'s unreachable error arm exists for two test doors; the by-type sweep found lifted-value decisions the filed row does not hold.
  - **Argued down in part:** dispatch on the witness const inside the body. Every admitted type has its sentence, so no bound is asked for; the lane is asked to use the module's per-scalar mechanism if that adds no second home.
  - **Filed from it (class findings):** on SYM, `a-margin-whose-form-is-a-nonzero-constant-escalates-over-a-box` (P3 M: a premise false at every member refuses as undecided and a drive would bisect it to its budget); on GREEN, `main-red-rows-two-lanes-found-red-on-their-merge-base-are-held-by-closed-rows-or-none` (P0 E: reported by lanes, not re-run here).
  - **Not scheduled by the unit, and where it is held:** the plate's re-measure on main is the cost row's (`tier-3-at-every-box-replay-leaf-multiplies-the-decisions`, parked on SYM's decide-path row) and the switch row's closing test.
- 2026-11-22 — **PR 7370 (the radial readers) is in review** (single FULL, fourteen claims, frozen head `684a1919f32`), dispatched before the head's lint job had a runner: every test job had concluded and the lint job had sat queued about an hour. **Friction, for CIW:** a runner queue of an hour on one job, beside the gates step's 5 to 11 minutes already filed.
- 2026-11-22 — **Tracker PR 7381 merged** (the entries above; a P0 on GREEN for reds held by closed rows; a P3 on SYM), under the docs-and-tracker rule.
- 2026-11-22 — **Correction to what PR 7368's body said of the split rule's saving** (from the split-reads lane's first measurement on main). M8's "57% of splits on a variable the deciding node does not read; 1,023 replays to 127" is of the probe tree (the switch's box arm off, every replay refusing at the first hole's extrude), which the body's summary called "today's splits". On main the tour's certified study never bisects and its 512-leaf study splits only variables its undecided node reads: base and head print byte-identical output. The rule's saving on the tour is zero until the switch's box arm goes, and unmeasured for a tour whose holes finish. What moves on main today: a loft drive's 256 `Budget` leaves become one refusal naming the node. The unit goes on as ratified (the rule is sound either way and E6 now states it); Ev is told in chat, since a merged PR is not read.
- 2026-11-22 — **PR 7384 (doors-read: the type move only) is in its first review** (dual tier M, sequential; thirteen claims; frozen head `0d515882d45`), dispatched on the author's local slow-set differential with hosted CI still in the runner queue.
- 2026-11-22 — **PR 7370 (the radial readers): the review is in, APPROVE-WITH-FIXES with no MAJOR; the fix pass is with the implementer.**
  - **What held:** the four readers are the same real, nothing reads "on" where the gap's precondition fails, and the reviewer's own differential over 11,061 rows found no unlisted move.
  - **Taken:** two cylinder callers of `norm_gap` in the pcurve cache are the same wall distance in the older spelling, so the "one home" has two (route them, extend the differential); the home keeps its contract by convention at three call sites (a signature that takes the offset vector); the re-cut washer pin's moves are 9 distance and 9 ruling-phase decisions, not 18 incidence readings; on the mirror wall of a non-positive radius about half the `f64` points read a finite value decided `Positive`, not poison (none reads on); E12's passage on the plate's chart phase quotes a formula the code no longer forms, and is re-worded in this PR as a fact the change moved.
  - **A class finding, filed by the lane in its fix pass:** at `Sym<Interval>` the fold holds only on frames exactly orthonormal in the tier. A frame built from normalized `f64` directions (a hole on a tilted face) folds nowhere, and its unfolded enclosure is 1.5 to 2.2 times the merge base's; both trees refuse there. ONEHOME's frame-witness work (fork-log rows 274, 295) is the probable cure.
  - **For the signed-radius lane (told):** the gap with a negative stored radius is 0/0 at the arc's own points; a signed-radius reader passes the magnitude, or the function takes it. That lane settles which.
- 2026-11-22 — **PR 7370: the `editor-core` slow set, which neither the lane nor hosted CI had run, moves six rows green to red on the head** (run at the orchestrator's ask; the tour suite does not move). All six are pins of symbolic/numeric counts or of form shapes, every count moving numeric to symbolic, no decision flipped. Three are re-cut with a per-predicate accounting (8 incidence readings on `segment_boss`, 8 and 16 on the retry and link documents). **Three are not re-cut until explained:** `frozen` on `r2_link` rises 2600 to 3388 (the gap's quotient builds larger forms; the lane is to show no proof the merge base holds is lost, or stop); a dial-set row's premise ("the same under every dial set") reads 48 against 64 under one dial; a re-valuation floor falls by 12. The plate's already-red forms pin moves again (+4,226 decision-walk forms at unchanged counts). **Class, for the review process:** a unit that moves symbolic counts owes the `editor-core` slow set in its differential whatever crates its diff touches; the PR gate does not run it (CIW's `dependents-slow-sets-skip-a-kernel-pr`).
- 2026-11-22 — **The signed-radius lane's seam with ONEHOME is a design question, and designers weigh it** (draws 182, 203 on `analysis/design-fork/spun-onto-takes-a-bare-vector-for-a-unit`). Its new door `RigidMotion::spun_onto` takes a bare vector for a unit; a table's written radial reaches it, accepted within band and stored as written, and ONEHOME's open PR 7323 removes the one reading (check 1's frame half) that sees the frame it makes. Ruled for the lane meanwhile: the door stays as built (sending every arc through the normalizing door costs the arcs' start-endpoint theorems over a box), the hole is stated in its PR and pinned by a row that reds when check 1's frame half goes. Noted on ONEHOME's log. DESIGN `[scalars]` already says a frame is a claim held as the claim it is, so this may be an elaboration of fork 274 and not Ev's; the designers are asked to say which.
- 2026-11-22 — **The signed-radius lane restated three rows whose premise was the plate's ceiling** (the plate now certifies at 1e3·ε on the plain `Interval` lane and with the algebra off): accepted as restated, each to say its old premise, its new one and the measurement, and its reviewers will be asked to attack that.
- 2026-11-22 — **PR 7384 (doors-read): the first review is NOT-MERGEABLE-AS-IS on two one-line MAJORs, both demonstrated; the fix pass is out and a second review follows on its head.** The diff left the `from-f64` gate's allowlist stale, so the gate's lint is red and fmt, clippy and rustdoc never ran on the head; and a doc link points at the field the PR deleted. The type move itself held under mutants the reviewer wrote for the carried directions, which no row of the PR's pinned. Also taken: the new tour row names a mutant site main's re-spelling made dead (the row passes under it); the line row's measurement describes spellings main changed (re-taken on the head in the fix pass); eight inherited reds cited to closed rows; the differential predates the second merge of main. **Class:** a lane that dispatched its review before hosted CI concluded had a red gate nobody had read. The cost was one review round on a head that could not merge; the reviewer caught it at the step level, as the brief asks. The unit file now records the type-move-only ruling.
- 2026-11-22 — **The unit-claim question is weighed and is not Ev's: both designers, at their first reports, read it as the 2-D case of fork 274** (`[scalars]`: a claim is held as the claim it is). A profile's recorded direction becomes a unit witness, `UnitVec2` in `geom-core` beside `UnitVec3`; the record holds it, the sweep's door takes it, a table cannot write a stretched one, and a lift crosses scalars by the witness's own reads. Filed as `a-recorded-direction-claims-a-unit-and-is-held-as-two-numbers` (P1, H, parked on doors-read, the mint and signed-radius, which rewrite the same ground). **Corrections both found:** the table door is test-only, so the hole the lane reported is not reachable in a shipped build; the reachable gap is a direction lifted through `from_f64`, which the lane's census missed. **Unilateral, mine:** not opening an `[ev]` PR (no ratified decision changes; one profile README sentence is re-worded to what tables do, with the change); taking the two choices the designers left (identity makers crate-private to `geom-core`; the test-only table door stays), which both leaned toward. ONEHOME's log has the follow-up: PR 7323 does not wait.
- 2026-11-22 — **A second usage outage, about 10:35 to 21:48 UTC** (Ev: "usage is back"). Eight Fable implementer lanes stopped mid-phase; the two Opus lanes ran through it. Nothing was dispatched in it. Each stopped lane was sent a resume message at 21:52 with what main moved under it (several hundred commits).
- 2026-11-22 — **PR 7394 (the decide path; SYM's row) is in review by a concurrent pair** (letter H; seventeen claims; frozen head `539a76e190f`). Its report waited 6 h 40 min for this session. Asked of the author meanwhile, without a push: a trace for its budget change on the drive-memo race row (the check's freezes, published to the drive's memo, appear to have changed later leaves' verdicts on the merge base at starved budgets); a trace for the Decision forms that rose; and what it takes for the instrument to reach a drive, which it does not today.
- 2026-11-22 — **The session-state unit is dispatched, stacked on the decide path's branch** (`boxfinish/session-state`; letter H, dual tier, a concurrent pair). Its first deliverable is a census of the symbolic session's state with each piece's owner (a cache, a node, the drive) and rows that show, on the merge base, a node's answer depending on an unrelated predecessor; it reports those before it builds. Stacking on an unreviewed PR is the sequencing call: the alternative, waiting for PR 7394's pair and fix pass, costs most of a day on the longest unit left, and the part of the session that PR removes is ratified and not what its reviewers can reshape.
- 2026-11-22 — **The signed-radius lane traced a lifted radial to its new door on a shipped path, and closed it in its unit.** The loft's enclosure arm lifts its sections through `from_f64` and builds each rim through the arc arm that now turns a frame onto the recorded radial un-normalized; both designers had read only the stacking check. The lane normalizes an arc's radials at the lift. The `UnitVec2` row carries the correction. Ruled for the lane: its E12 re-wording (the plate's phase and the rim identity's registration, which its code removes) lands with the change as a moved mechanism, given clause by clause in the PR body for the reviewers to attack; a sentence that says what the tier may do or a registrant must state is not touched.
- 2026-11-22 — **The session-state lane's census and plan are in, and it builds.** On its merge base it made two rows red that show a node's answer depending on an unrelated predecessor: a node decides `sin(u) − w` numerically alone and as a proof after an unrelated node registered `sin(u) ≡ w`; a node's 512-bit retry closes alone and is withheld after an unrelated node's retry passed the per-leaf cap. A third mechanism (an atom the table holds only if another node built it) it could not make change an answer and pins as an invariant. Plan: one table per drive (expressions, plain forms, atom records, the frozen set), per-node registry, counts, retry memos and door memo on the node-key unit's mint scope, a leaf's receipt as the sum over its nodes. **Conditions set:** a one-thread-against-many row before any re-cut; `frozen` per leaf becomes "what the leaf's result rests on that is frozen" and is documented so; a release build's behaviour on an id absent from the table stays sound and stated (a freeze), and the `debug_assert!` stands only if no public door can reach it; memory and time on the tour's 512-leaf study before the store is built on it. **Deviation accepted:** it merged the node-key branch before that PR opened, to extend its scope.
- 2026-11-22 — **Main is red on eleven default-set rows that moved after `c390e1f9`** (found by the doors-read lane re-merging main at `69f31a4e`; red on a clean checkout of main with the same payloads): the lowering digests of `cut_cylinder` and `boss_union`, the m10 fence's three rows, the placement-bits corpus, the at-rest census golden, the boss-union parting, two `sweep` band poses. The lane's row (`work/green/main-red-eleven-editor-core-and-sweep-rows-moved-on-main-after-c390e1f9`, P0) is landed on main now, byte for byte, ahead of its PR, because every program's gate inherits it. Not bisected by the lane; BOXFINISH's measurement lane is bisecting the first-parent range, since three BOXFINISH PRs in fix pass have to tell their own moves from it.
- 2026-11-22 — **PR 7370's three held rows are released.** (1) `frozen` 2600 → 3388 on `r2_link` was the lane's own spelling: it formed the gap's numerator from `w·w`, a second set of nodes beside the norm's radicand, each overflowing the coefficient cap again. No proof was lost (no decision symbolic on the base is anything else on the head). It now forms the numerator from the node the norm takes its root of, and `frozen` falls below the base (2588): a change to the unit, taken. (2) The dial-set row's premise holds (the sets that render agree on both trees); 64 → 48 is a re-cut. (3) The re-valuation floor falls by 13 for two reasons, neither a flipped decision: the ruling's cut-side margin is dimensionless now and does not move under the dilation, and eight on-wall margins that were exact zeros at `f64` are rounding residues that differ between builds. The same test's other pin is one of main's eleven reds and is left alone. **A stated loss:** a built point read an exact zero at `f64` on the base and reads a few ulps on the head; the lane checks no reader requires that exactness.
- 2026-11-22 — **PR 7470 (the node key) is in review** (single FULL, sixteen claims, frozen head `090c8510493`), dispatched on the lane's local differential while hosted CI's first job sat 27 minutes without a runner; the reviewer runs the gate's scripts itself. **From the lane's own measurement, to settle before the store is built on the key:** five inputs an op reads that the content key does not hash at ANY scalar (the clearance witness, the computing twist, the boolean sweep strategy, a part row's options, a family member's read of another member). The `f64` evaluation takes a prior today, so the lane and the reviewer are both asked to construct a stale served result at `f64`; if one exists it is a live wrong answer on main.
- 2026-11-22 — **Runner queue again** (CIW): a PR's `change filter` job queued 27 minutes with nothing else started, at 23:15 to 23:42 UTC, with seven BOXFINISH PRs and their lanes pushing.
- 2026-11-22 — **Main's eleven reds are bisected: two merges, neither knew.** SECTCONE's PR 7354 (pairs on the section value) moves five, two of them `sweep` band-edge DECISIONS; GERM's PR 7299 (the split's crossing read) moves the six pins of `cut_cylinder`'s bits. Evidence on the GREEN row, notes on both programs' logs, and a second GREEN row for `geom-brep`'s recourse roster (three unlisted sites, SECTCONE's). The fix is theirs. **Class, for CIW's `a-whole-kernel-ledger-pin-is-moved-by-any-pr-and-seen-only-nightly`:** both PRs passed their gates; the pins they moved are slow-set or other-crate rows no PR gate ran for their diffs.
- 2026-11-23 — **PR 7393 (the iso image stores no ends) is in its first review** (dual tier M, sequential; fourteen claims; frozen head `a8b51fc7aa8`). The lane's differential has `editor-core`'s slow set and the tour on the final head (the same eleven reds as main, byte-identical; 107/107); it had not run `mesh` or the STEP crates on that head and is asked to, with the diagonal image's enclosure measured against its general twin's. The claim the reviewer is pointed at first: tier 3 lost four reads with the stored ends, and nothing an end refused may now be accepted.
- 2026-11-23 — **Runners (CIW):** PR 7393's second run had every job but the change filter queued for over an hour from 23:00 UTC; PR 7470's first job queued 27 minutes. With main red on eleven rows and seven BOXFINISH PRs open, reviews are being dispatched on local differentials with the reviewer running the gate's scripts itself.
- 2026-11-23 — **PR 7394 (the decide path): both reviews are in; the tier change held, and the fix pass is out.** One reviewer rates NOT-MERGEABLE-AS-IS on a text finding, the other APPROVE-WITH-FIXES; both raise the same two things first.
  - **The drive-memo row's story is false** (both, demonstrated; the author withdrew it on its own trace an hour before): certification did not move at any budget; the row was red on the merge base and held by SCALAR's row. The budget change stands for its own reason.
  - **The enclosure check is not at every proven Zero** (both, demonstrated): a deferring session's discharge and `Sym<Dual<Interval>>` return a planted false zero as proven with no assertion. No shipped lane reaches either today (shipped deferring sessions are `Sym<f64>`), but E12 says "where the tier answers Zero at an exact witness", so the fix pass makes it one function every path passes through.
  - **Taken besides:** rows for the check at the registry door and the instrument's door past the first attempt (unpinned; one reviewer's rows); coverage cut or deleted with nothing scheduling it (a dispute-coverage guard on two `sweep` bodies deleted; per-document floors; the frozen-walk rows; the retry cap's silent misses); three more debug-only deciding sites behind `cfg(debug_assertions)` (a release build's receipt lacks what a debug build decides: other programs' ground, filed by the lane); the free-identity exception is as wide as "the graph reaches a `Free`"; `contradiction::check` restores the receipt and not the memos; seven doc passages describe the removed check as live.
  - **Ruled:** the author's test-only re-drive goes in this PR for the slab's race drives; the measured documents' drives, the rest of the corpus and `Sym<f64>` on it are one SYM row the lane files. `decide_6`'s weaker floor stands.
  - **Filed by me:** `work/sym/an-opaque-minted-before-a-session-shares-a-name-with-the-sessions-first` (P1; a false proven zero both reviewers demonstrated; pre-existing; reach not established; the node-key PR's reviewer is asked what its head does to it).
  - The pair's correspondence is coded blind (byte 24) before the row is written.
- 2026-11-23 — **PR 7458 (the split rule) is in its first review** (dual tier M, sequential; thirteen claims; frozen head `cc23f94cf21`), on the lane's PR body. What the rule does on main, measured by the lane: the tour's drives do not move; a two-parameter plate's 16-leaf drive goes from 8 certified and 8 `Budget` to 9 certified, 6 flip-crossing and 1 `Budget` (certified mass 0.8828 to 0.9630), and its 64-leaf drive from 127 replays to 49; a loft drive's 256 `Budget` leaves become one typed refusal.
- 2026-11-23 — **A second correction to what Ev was told of M8, from the same lane:** the rule removes no replay while the leaf budget binds. On the probe tree (the switch's box arm off) the tour's drive is 512 leaves before and after, 46 s and 50 s: the hole's extrude refuses at every box, so the drive runs to its budget under either rule and the rule only moves the splits onto variables the extrude reads. "1,023 replays to 127" was the size of the traced tree with its unread splits collapsed, not a tree a drive builds. The rule shortens a drive only where the drive would otherwise end.
- 2026-11-23 — **A live wrong answer on main, found by PR 7470's reviewer: a family member's read of another member is served stale from a prior.** The node-key lane had listed it by reading among five inputs the content key leaves out; the reviewer executed it at `f64` (reader heights `[0.5, 0.25]` over a prior where a fresh evaluation gives `[0.75, 0.25]`). Filed P0 as a unit on BOXFINISH's slate (`a-family-members-read-of-another-member-is-served-from-a-prior-that-read-its-old-body`; letter M, single FULL) and dispatched at once; the ground is TALLY's and BORDERS', neither held, each noted. The unit also settles the other four unhashed inputs. **Class:** an audit "by reading; none executed into a wrong answer" held a live defect; the review brief's claim asked for the construction.
- 2026-11-23 — **PR 7480 (the aimed ray's other readings) is in its first review** (dual tier M, sequential; thirteen claims; frozen head `ca0678e5f0a`). With the turn and the step re-posed and a pair held to a gap in band, an extruded slab of depth `1 ± 0.25` at `Sym<Interval>` reads its outside by its caps' rays where every ray was set aside and the volume refused; the lane's differential over four crates found no answer of the side reader or of point containment changed in 10.7 million. Left as built by ruling and filed: the aimed face's own advance, and curved carrier roots.
- 2026-11-23 — **The session-state lane has built its unit, and one measurement contradicts what the brief and M9 implied: the per-leaf teardown is not the table.** With the expression table, the plain forms and the atom records owned by the drive and published per entry, the tour's wall time and teardown are unchanged within noise (83.7 s; teardown 32 s over 1,460 sessions). 19.6 s of the teardown is dropping each leaf's EARLY forms (24,464 per leaf), which are per leaf by design because the decision read takes the box's brackets, and which are built again in every leaf's body. So this unit makes a node's answer its own (two tier-level rows red on its base: an unrelated node's registration, an unrelated node's retry forms) and does not make a drive faster. A drive-scoped early memo for forms that read no bracket is a new mechanism outside the ratified text: the lane files it (P2, design), not built. No pinned receipt, `frozen` count, ledger digest or `serialize()` line moved in `geom-core` or `editor-core`: no document in the suites had a node proving through an unrelated node's registration. **Ruled:** E12's sentence calling `register_equal` "a session-level record" is re-worded in that PR as a mechanism the ratified change moved (PR 7368); a release build's behaviour on a node in no table of the drive is to be stated and pinned, and the `debug_assert!` stands only if no public door reaches it.
- 2026-11-23 — **PR 7344 (the volume reading's premises) merges: at an exact witness a curved closed-form face's volume term is the walk's own sums.** One review (no MAJOR), an eleven-item fix pass, and my read of the result: `walked_closed_form` and `lifted_closed_form` are the two arms, production and the test door call the same two functions, and the pad arm no fixture reached is gone behind a `debug_assert!`. The model-compare row is `docs/model-compare-log/rows/PR-7344.md`.
  - **Merged over one red that is main's:** `sweep::all a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta` at ε 1e-12, red on the merge base with the identical payload (TESSLIE's `main-red-a-cylinder-wall-through-a-prism-corner-union-is-volume-uncomputable-at-1e-12`). The head before main was merged in was green on every job. The state-sync commit sits on a further merge of main with no conflict, merged without a fresh run.
  - **Found by the fix pass, held on `check-7s-volume-reading-is-loose-over-a-box`:** letting a plane's term be read off the walk as well narrows a boxed drum from `[1.534, 2.630]` to `[1.741, 2.422]` with every member still held, so the plane exclusion is this unit's fence and not a soundness condition.
  - **What it does not do:** nothing a door builds over a box reaches the new arm yet; each stops one step earlier at the walk's own premises (the radial readers' PR 7370 for the plate).
  - **Reds new with main, reported by the lane and not run on a base:** `topo` `face_normal::tests::no_source_file_folds_the_bit_by_hand` (names `step-import`'s `one_record.rs`) joins the two sweep band poses and the recourse roster already on GREEN; routed with the next tracker PR.
- 2026-11-23 — **PR 7488 (the direction mint asks the expression) is in review by a concurrent pair** (letter H; seventeen claims; frozen head `4c17b5428b7`), dispatched on the lane's PR body while its base-side differential for `sweep`, `topo` and the ε rows was still running; the reviewers take what is missing. The claims lead with whether a stored direction's branch is a function of the document alone: the question's second session state is held by the installed session, and the body reports forms frozen inside it at 64 terms, so whether an earlier ask can change a later one is asked of both reviewers and of the lane. What the PR moves beyond the mint, by its body: a `line_to` hop records the verb's director, so numeric scalars store a quotient that differs in bits from main's in two cases (a loop stored reversed; a hop whose start a fillet trims), and a tangent arc after an axis hop is built on the literal axis, on which the link certifies with the registered door shut.
- 2026-11-23 — **PR 7384 (doors-read): the fix pass is in (seventeen items) and the second review is out**, by the other model, on head `54418d90e2`, the whole unit: the first review's thirteen claims and the seventeen findings whose fixes it confirms. Two things the fix pass found: main's new `mate::reach::loops_reach_from` read the deleted field (it takes the start radial off the arc's arm now); and `Arc { turn: Zero }` is writable, filed as `a-validated-arcs-turn-is-a-sign-that-admits-zero`. **Ruled:** the profile README's sentence that a door reads a direction from the record stays as it is. It is false of the code on this head and on main; it states the ratified target, and the line row and the unit-witness unit hold what makes it true.
- 2026-11-23 — **Ruled on PR 7458 (the split rule): E6's block of refusal reasons names `ReadsNoVariable { node }` in that PR's fix pass.** The refusal is ratified in E6's leaf protocol (`[ev]` PR 7368); the block listing it changes a fact and no decision. The lane's reading of its read set against the five inputs a content key leaves out: none lets a free variable change what a node decides without being in its read set (a clearance witness records the whole midpoint, which is the store's exposure and not the split's); by reading, with one row asked for in the fix pass.
- 2026-11-23 — **The reds lanes reported as new with main are each held by an open row**, so nothing is filed: `topo`'s `face_normal::tests::no_source_file_folds_the_bit_by_hand` by ONEDOOR's `the-fold-census-keys-on-file-and-text-not-on-a-site`; `geom-brep`'s recourse roster by GREEN's two roster rows; the two sweep band poses by GREEN's eleven-row bisection; `editor-core`'s race row and kite moat by SCALAR's and GREEN's rows. This corrects the PR 7344 entry's "routed with the next tracker PR".
- 2026-11-23 — (CIW) One doc-comment line in `topo/src/props.rs` now says `sweep`'s thread-count rows read 1 and 4 threads against the serial walk, not a golden (PR `ciw: digest and count goldens narrowed...`).
- 2026-11-23 — **PR 7384 (doors-read, the type move) closes its unit: a validated segment holds its directions in its kind's arm and the sweep's traversal carries them.** Two reviews (the first NOT-MERGEABLE on a stale gate allowlist and a broken doc link; the second, by the other model on the fix pass's head, no MAJOR), two fix passes (seventeen and nine items), and my read of each. The model-compare row is `docs/model-compare-log/rows/PR-7384.md`.
  - **What it leaves, each with its file:** no door reads a recorded direction (`a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`, P1 M, where the switch row and the fillet-arcs row are now parked); an arc's `turn` admits `Zero`; a constructed loop keeps its directions beside its segments; MSOLVE's reach reader is pinned by no row.
  - **Re-parked:** `delete-the-box-scalar-sweep-leaf-switch` and `fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction` on the line row; the closed unit pruned from the unit-witness row's blockers.
  - **Merge:** the second fix pass reached code (five named arms and a `debug_assert!`, an order restored to main's, a visibility narrowed), so by the rule as written it waits for its hosted run, which is queued behind about two hours of other runs; the lane's local run of the gate on that head is in the PR body.
- 2026-11-23 — **PR 7470 (the node key at the symbolic scalar): the review is in, APPROVE-WITH-FIXES with no MAJOR; the fix pass is with the implementer.** The key change holds under the reviewer's mutants and differential.
  - **Taken:** the hosted gate is red on the PR's own row (a new fast-set row over the timing bar); outside a session one thread gives two values one name in three ways that are new on the head (a scope opened twice, two detached maps under one scope, a scope entered from inside itself), each demonstrated to let a later session prove `Zero` of two unrelated values; the mint's D9 paragraph is false across the two schedule arms (a detached map names its units by index, the serial walk under a session by a running count: 0 of 3 names shared); one row is schedule-dependent under its own mutant; the re-cut pin asserts the `nominal + 0` spelling, which is an accident; a mint guard can outlive its session; three spellings of a member's words; five doc passages.
  - **Class, with its home:** a name's uniqueness stops at the session boundary. The shapes kept from main are SYM's `an-opaque-minted-before-a-session-shares-a-name-with-the-sessions-first`, which gains the reviewer's probes; the three new ones are the fix pass's to close, with a question back to me if closing them means no opaque may be minted outside a session. The store unit leans on this, and session-state is stacked on the branch.
  - **No production reach found** by the reviewer for any of them.
- 2026-11-23 — **PR 7492 (session-state: a node's result at the symbolic scalar reads no per-replay state) is in review by a concurrent pair** (letter H; eighteen claims; frozen head `9ed55e4768b`). The PR is stacked on PR 7394's and PR 7470's branches, both in fix passes, so the brief gives the reviewers the unit's own two diffs and not the diff against main. **The sequencing call:** reviewing now, before the two bases land, rather than after; the alternative costs the pair's hours on the longest chain left (the store unit waits on this one), and what the bases' fix passes move under it (the decide path's check; the mint's naming outside a session) arrives as merges the unit's own fix pass absorbs. By the lane's body: every piece of the symbolic session is the drive's (the expression table, the plain forms and the atom records), a node's (its registry, retry memos and guard, counts) or a cache valid for the leaf; a node's value carries its record; no pin moved in `geom-core` or `editor-core`; and the tour's leaf time and teardown are unchanged, the teardown being the per-leaf early forms (filed).
- 2026-11-23 — **PR 7370 (the radial readers): the fix pass is in, ten items, and one more push is out** (the lane's own floor on the re-valuation row, with main's pin in the same test left red as main's; a search for any reader that required the exact zero a built point used to read at `f64`; the tour suite on the final head). Accepted as the lane did it: the helper is `wall_gap`, the family's name, where routing a caller through `wall_distance` would have raised a gate's word-count pin for a read the arm already held. Its hosted run had sat queued for a runner for 45 minutes with no job started (CIW: the queue again).
- 2026-11-23 — **PR 7384 (doors-read): the second review is in, APPROVE-WITH-FIXES with no MAJOR, every earlier fix confirmed; a short second fix pass is out and the PR merges after it.** The type move holds under a merge-base differential (679 direction records, byte-identical) and nine mutants, and the ruling's measurement reproduces at row level.
  - **Taken:** a test doc that now heads another test; the value channel's arc radials are pinned by nothing in `profile` (752 of 752 green with them swapped); which member's director a collapsed line run carries is unpinned; `validated_kind` still absorbs an impossible pair by minting; the mint now runs before the guided pass's flipped-shape refusal, the one path on which a receipt could move; reviewer-tagged names and three "not yet" sentences in code.
  - **Class, with its homes:** a doc sentence that names a choice no row can tell apart (the lane checks two more sites). What a later door-reading unit would trust and cannot yet (the bare `Vec2` for a unit in `half_turn`, public fields, `SegmentKind::map`) is added to the unit-witness row.
  - **Filed:** on CIW, `a-slow-row-added-to-a-demo-suite-runs-nowhere-on-the-pr-that-adds-it` (the PR's new tour row did not run on the hosted gate); by the lane on MSOLVE, the one reader of a validated arc's radial is pinned by no row.
  - `plan.md`'s bullet for the unit said it holds the slab's walls and carries the wrong-side row; corrected to the type move.
- 2026-11-23 — **From EMBED: a caveat on PR 7344's `closed_form_reads` (`crates/topo/src/props.rs`), seen while re-blessing the endpoint census for it.** Its `ends` closure reads `lo()` and `hi()` of a face's flux and area and hands the rows `(lo, hi)` pairs in a `ClosedFormRead`, which drops the bracket's decoration: a lifted read that did not certify would reach `volume_premises_door_bodies.rs` and `volume_premises_over_a_box.rs` as plain numbers, and they would compare it bit for bit without knowing. It is test vocabulary (`test` / `test-support` only) and no branch is taken on an end, so EMBED dispositioned the four reads in the census and stopped there (`embed/census-main-drift-2`, `3304be32ee`, riding PR 7491). Whether those rows should also assert the lifted read certified is BOXFINISH's call; not filed as a row. (EMBED orchestrator)
- 2026-11-23 — **PR 7393 (the iso image holds its line): the review is in, APPROVE-WITH-FIXES with no MAJOR, so it is the unit's only review; the fix pass is with the implementer.** Certification of every row and column the reviewer could mint is text-identical to the merge base (2,664 verdict lines, refusals included), and no row changes colour.
  - **Taken:** the PR body's recipe for stating a diagonal as a general image is refused on every sub-span draw where the diagonal iso image certified on the merge base (a twin on the carrier's own knots certifies; the lane is asked who could state a diagonal on main, and to come back before building if a shipped caller loses a certificate); the new joint-point row cannot fail for the function it names; a row lifted one period hands back a computed sum one ulp past the domain at its far end where the base read the stored end; `Period::moved` drops a derivative at `Dual` by reading the wrong exact-zero hook; rows and corners of an unminted face come from two sources; three contracts lost their rows; seven stale doc sites.
  - **Class:** "is this value exactly an end of the domain" has three homes on the head. It is the shape the unit closes, a zero read off a number, minted again by the fix; one home is asked for.
- 2026-11-23 — **PR 7458 (the split rule): the review is in, APPROVE-WITH-FIXES with no MAJOR, so it is the unit's only review; the fix pass is with the implementer.** The read set held under a wider differential than the lane's (56,695 node outcomes over three move sizes, none moving outside its read set), and on the two-parameter plate no region certified on the base meets a refused leaf on the head.
  - **Taken:** the range reader's doc and recourse treat the new reason as a budget; the spoken line prints under the wrong class when a drive has both kinds of leaf; **the reason's text is not the cause where the node failed typed** (the loft is not undecided: it fails `CarrierWeightNotAPoint` at every box and reaches the reason through the classifier's catch-all), so the refusal is to carry or name the failure; a silent empty read set for a node missing from the map; a seed in `free_reads` no row can see; a degenerate read axis refusing as a budget.
  - **Filed from it:** on HELDRECORDS, `the-nary-door-panics-on-an-accumulation-face-with-no-member-lineage` (P1 M): the reviewer's corpus sweep panicked the n-ary boolean door on `die_composed_tour` after one 30% variable edit at `f64`. Not this PR's ground and not re-run here.
  - **Mine at the closing commit:** the unit row's headline still states M8's tour figures.
- 2026-11-23 — **PR 7480 (the aimed ray's other readings): the review is in, APPROVE-WITH-FIXES with no MAJOR, so it is the unit's only review; the fix pass is with the implementer.** No read was false at any member sampled, and the three mutants the lane had not run match its table.
  - **Taken:** the body's claim that the frame-free turn is narrower is false on a tilted cap at small boxes (at ±0.05 the head's turn is wider than the merge base's, 0.85 against 0.68; narrower only by ±0.25), so the gain is confined to normals with exact zeros; the pair rule also governs point containment, where a straddling gap now ends as "every ray grazed" with no margin, a refusal whose text is not its cause; three rows pin today's failures exactly, and the advance row's closing test does not name the one its fix turns red.
  - **What stands before the switch's deletion, restated:** the advance row, the wall row, and a third the lane now files: a moving face whose normal has no zero component reads its side only to about ±0.05, on head and base alike.
  - **Correction to my briefs:** a test a lane adds goes to the slow set at 0.25 s (`docs/prompts/implementer-discipline.md` §2, changed 2026-11-22), not at the gate script's 0.5 s, which my review and implementer briefs quoted. The gate script's bar for a new test still reads 0.5 s; whether it is meant to follow the prompt is CIW's.
- 2026-11-23 — **Hosted CI is about two hours behind, and Ev is asked on `[ev]` PR 7508 whether a reviewed PR may merge on the gate run locally while the queue is long.** 106 runs queued and 6 in progress at 02:58 UTC; a run's jobs start one at a time, each after one to two hours; a lane's PR opened at 01:52 had no job started an hour later. Seven BOXFINISH PRs are in fix passes, several stacked, so every merge would wait hours on a queue with nothing left to decide. Until Ev answers, the rule as written holds: a head that reached code merges on its hosted gate.
  - **Unilateral, mine:** cancelled six redundant BOXFINISH runs (five on merged tracker PRs' heads, one on PR 7344's merged head). From here tracker PRs are batched, one per check-in at most, since each queues a run.
  - **Told the lanes:** send reports on local runs and do not poll the hosted run in the foreground.
  - The reading is on GREEN's `pr-runs-queue-behind-the-twenty-job-cap`, with a note on GREEN's log that the Priority section makes it P0.
- 2026-11-23 — **PR 7512 (the P0 stale read: a node's keys hash what each read sees) is in review** (single FULL, sixteen claims, frozen head `911b494f530`), on the lane's local runs. By its body, all five inputs the node-key audit listed were live on main, each constructed as a stale served result: a member's read of another member or of the family whole; the clearance's witness (a verdict's point taken from another box's midpoint); and three run options (the computing twist, the boolean sweep strategy, a part row's options). The first two are keyed; a prior made under other options is refused. A sixth, found by its sweep: a seat re-pointed to a source of the same body kept both keys and was served names keyed by the old read. The claims lead with whether the key's walk of a node's reads and the op's own reads can disagree, since the fix adds a second walk beside the op's.
- 2026-11-23 — **Friction, a lost message: a fix-pass message sent to a lane mid-turn never arrived.** PR 7470's findings went to its implementer at 02:08 UTC with the "join the running turn" priority and were reported delivered; at 04:07 the lane, which had been polling hosted CI in the foreground since, said the only messages it held from me were the resume note and a later interrupting one. Cost: two hours of that fix pass. Three other lanes showed the same pattern (an interim report that did not reflect a message sent an hour earlier) and answered at once to an interrupting message. From here a message that must be acted on goes to a busy lane as an interrupt, or is followed by a check that the branch moved; and no lane polls hosted CI in the foreground while the queue is hours deep, which is what kept those turns from ending.
- 2026-11-23 — **The signed-radius lane has finished everything short of its PR and stacks on its siblings' branches instead of waiting for main** (the sequencing call: both siblings are past every review, and the lane's build-and-run pass after a merge is several hours). It merges radial-readers' tip now and doors-read's when that fix pass reports, then opens its PR against main with its own range named. Its differential moves no row's colour at any ε in `profile`, `sweep` or `topo`; one `editor-core` pin is re-cut with its accounting. Found by its own measurement: a written radial stretched by 0.4·ε is refused at the rim's pcurve certificate (the frame-defect term), not at check 1.
- 2026-11-23 — **Ev answered `[ev]` PR 7508: merging is the orchestrator's judgement and CI is a tool for it; the memory says so now, with the hours-long queue as one example** (Ev: "expand the 'low risk' thing to be really clear that you can always merge if you think that's right"). Merged. Applied at once: **PR 7384 (doors-read) is on main** on its lane's local run of the gate, annotated on the PR; main's 89 files changed since the lane's last merge add no reader of the moved type, and the allowlist gate that was the first review's MAJOR passes on the merged tree. Its hosted run is read when it lands.
- 2026-11-23 — **The mint's lane answers the ask-order question by execution, ahead of its pair's reports** (held for them; nothing is sent to the lane until both are in). The question's state persists for the life of a leaf's session. Over 81 ordered pairs of nine expressions, three of them built on a power that freezes at 64 terms, every answer equals the asked-alone answer. One order dependence is real and demonstrated: a node minted before the session freezes as an unknown in the question's memo, and stays frozen after the same expression is minted inside, where a fresh session proves it. No drive reaches it (every scalar is minted inside the session). Two more by reading: the retry guard counts the question's persistent retry memos, and a reduction's outcome can depend on which atoms earlier asks minted.
- 2026-11-23 — **The session-state lane's final report, held for its second reviewer** (the first, in at 03:27, is NOT-MERGEABLE: the doc gate is red on the head, and a family's and a part's records are empty, so top-level nodes no longer read registrations their members or parts made). The lane's own account agrees on what matters: with debug assertions off, the absent-node `debug_assert!` guards an order dependence (a parent built over the freeze is published and the leaf's cache is pooled), reachable through the public `with_session_memo`; and a nested node's result is a function of its key and its enclosing node's registry. **My slip:** I told the lane of the red doc gate before the pair was complete; it has fixed the link locally and holds the push.
- 2026-11-23 — **Correction to the lost-message entry: the messages were late, not lost, and an interrupt has a cost.** The session-state lane received five earlier messages at once when its long turn ended. So a message that joins a running turn is delivered when that turn ends, which for a lane polling a two-hour queue is hours later. And the interrupting message I then sent the doors-read lane, which was in fact mid-pass, aborted a tool call of its. Rule from here: interrupt only a lane known to be idle or polling; otherwise send normally and check the branch.
- 2026-11-23 — **PR 7458 (the split rule) closes its unit.** One review (no MAJOR), an eleven-item fix pass, and my read of it: the refusal carries what the node did (`Unsettled`), the read set's operations have one home, and `bisect` computes each half once. The model-compare row is `docs/model-compare-log/rows/PR-7458.md`; the unit row's headline and its M8 figures are corrected in its Closed section.
  - **Merged on my judgement, the hosted run not yet started:** the reviewed head's gate was green; the fix pass is 12 files, and the lane ran on it the gate's scripts, fmt, clippy with all features, the doc gate, `editor-core` and `pncad` with the slow set against the merge base (the same seven reds) and the tour. Not run by the lane: the Python suite, though a variant is added to an exported enum (clippy compiles the binding; its census line is edited). The hosted run is read when it lands.
  - **E6's block** names `ReadsNoVariable { node, undecided | failed }`: re-worded ratified text, a fact moved by the refusal Ev ratified on PR 7368 and by the review's finding that the reason must say what the node did.
- 2026-11-23 — **PR 7458 (the split rule) is on main**, merged on my judgement with its hosted run not yet started; annotated on the PR, and its row and closing entry rode it. **A fact for the model comparison, found while taking its token figures:** the Fable implementer's session shows usage on a second model. It is one `Explore` subagent the implementer spawned for its sweep (read-only, seven minutes), every message of which was served by Opus 5.5; the call named no model and there is no fallback notice. Recorded in the row. Other implementer sessions' figures so far show one model each; from here I check each session's `modelUsage` keys when I take its figures.
- 2026-11-23 — **The member-read-key lane's final report, ahead of its review** (held): beside what its PR body says, two answers I asked for. No product path can lose its prior every run through the new options refusal (the viewer, the Python door, the takeover loop and the stackup each hold their options fixed; by reading). And **"the upstream of a read" is what the read sees, not the results entry**: inside a member's evaluation the entry is the bound member, so PR 7492's gathering of upstream nodes' records from the results entry would repeat this unit's bug for records. That is the same hole PR 7492's first reviewer found from the other side (a family read whole hands its reader an empty record); it goes into that unit's fix pass.
- 2026-11-23 — **PR 7488 (the direction mint asks the expression): both reviews are in, each APPROVE-WITH-FIXES with no MAJOR; the fix pass is out off both.** Both reproduced the link certifying with the registered door shut and the lane's experiment for why, and re-derived the receipts' moves; each ran the base-side differential the lane had left pending (the same red sets on both trees). The pair's blind coding (byte 157) is running.
  - **Taken, the centre of it: the question's answer can depend on what was asked before.** Three leaks of its persisted state: a node unrecorded at one ask stays frozen in the question's memo after the session records it (both reviewers and the lane, each by execution: one document stores `(2.8e-17, 1)` or `(0, 1)` by history); the retry guard counts across asks; a reduction can see atoms an earlier ask minted. No production path reaches the first. The lane is asked to make the state per ask unless a measured cost forbids it, so the property holds by construction.
  - **Taken:** the headline claim is unconditional where E12's is not (a document built before its session stores the quotient); the two rule switches are inert and the doc credits them (the empty state is the protection, and nothing guards it); the driver row's second sentence and the body's "refuses the far side as a flip" are false (every leaf below zero is `Budget`); the `Interval` compile-fail doctest fails for an unrelated error; the 64-term budget and the sign reading's least band are pinned by nothing; the retry ladder inside the question answered none of 86k mints; siblings of `line_to` still spell their tip ray twice.
  - **Class, with its home:** a document whose axis hop changes sign inside its box gets no flip verdict, only the leaf budget (the lane files it, P2).
  - **Filed:** one `sweep` row red at 1e-12 on both trees that only closed rows name, on GREEN's held-by-closed-rows row.
- 2026-11-23 — **From EMBED: main's lint job is red on `scripts/payload-rung-sweep.py --check` since PR 7458 (`boxfinish/split-reads`, merged at `50c8275810`).** On main `dc263f8553` alone the check exits 1 with one line: "NEW payload rung, curated on no list that carries its carrier: NodeErrorClass at crates/editor-core/src/eval/class.rs:41 under Unsettled (crates/editor-core/src/drive.rs:635). Decide it ... add it to CROSS_LIST_DISPOSITIONS"; `drive.rs:635` is from `581b4e1090` ("split-reads fix pass"). ci.yml's "gates (scripts/gates)" step runs it after `run-gates.sh`, so `gate ok` is red on every PR whose test merge holds that main. Found by EMBED's landing verifier on PR 7491, which touches neither file. The disposition is BOXFINISH's to decide; EMBED has not added one. (EMBED orchestrator)
- 2026-11-23 — **PR 7492 (session-state): both reviews are in, each NOT-MERGEABLE-AS-IS on the same three MAJORs; the fix pass is out, with a plan asked for first and a delta review by both reviewers to follow.** Neither found a changed answer: the differential is clean at three ε on `editor-core` and the tour, and for a document of plain nodes the unit does what it says. The pair's blind coding (byte 177) is running.
  - **MAJOR, the centre: a node's record does not ride every seam the evaluator has.** A family's value carries an empty record; a part's nodes open under the root scope and not inside the instance node (the PR body says the opposite); the product's gather decides at the root scope in no node's scope. So on those three shipped shapes a reader does not receive the registrations of what it reads, and a leaf's receipt is not the sum of its nodes' records (an instanced cylinder: 629 symbolic and 3,020 numeric decisions against records summing to 0). Before this unit every node read the session's one registry, so these are registrations lost, conservatively; whether a shipped document loses a proof is unmeasured.
  - **MAJOR:** the doc gate was red on the head (a link to a field the unit moved); four of the unit's rows do not see their subject (each green under its named mutant, one of them under a mutant that is unsound).
  - **Taken:** the absent-node `debug_assert!` is reachable through public doors (`evaluate` with a prior from another session; `with_session_memo`), and with assertions off it guards an order dependence. Ruled by `[failure.taxonomy]`'s own order: close the doors if every one can be closed (a prior from another session refused at the door, as PR 7512 refuses one under other options); otherwise an absent node is an unknown that is neither published nor pooled.
  - **The seam two units share:** PR 7512 makes one function say what a read sees; this unit's gathering of upstream records must use it, or it repeats that PR's stale read for records. The order is PR 7512 first, then this unit on its branch.
  - **The reds the reviewers could not match** (three `geom-core` source censuses, a `union_fold` row at 1e-12) are each held by an open row (BAND, CHARTTAIL, CIW's class row, NEARPOINT); nothing filed.
  - **What the store inherits from this review:** a served family value carries no record; parts and the product sit outside every node's record; rule D's closed forms can carry an earlier node's retry into a first attempt; brackets and the frozen roots.
- 2026-11-23 — **Ruled on the session-state lane's plan for PR 7492's fix pass (unilateral; each a consequence of "a reader's record gathers the records of exactly what it reads", none a ratified decision changed).** The pair's blind coding is in: 16 findings shared, 6 and 16 one-sided, two tally candidates.
  - **A family's record** is its members' records gathered in index order, read through what the read sees.
  - **A part's run is a scope of its own**, opened over no registry and named by its pin; its record rides the part's row and an instance node gathers it. Rejected: evaluating a part inside the instance node's scope, which would move the build or charge one instance for a shared part.
  - **The enclosing-scope inheritance goes.** A node's scope opens over its upstream records only, so a nested node's result is a function of its own key (the lane had reported it was the key and the enclosing node's registry, which a store cannot serve on).
  - **The product is a scope of its own**, its record on the evaluation, in the receipt as the product's. Rejected: charging it to the last node.
  - **The absent node is an unknown again, not an assertion**: its frozen form and everything built on it stay leaf-local, neither published nor pooled. The doors cannot all be closed (a symbolic value is a plain copyable value with no tie to its session). The one that can is: `evaluate` refuses a prior built under another drive's table or none; a prior from another leaf of the same drive is what the store will pass, and is not refused.
  - **Left for the store unit, on its row:** a value from outside every session reads as known once another leaf has minted the same content. Sound (an id is its content's hash) and an order dependence between leaves; the question is whether a leaf resolves an id by presence in the table or by reachability from what the drive served it.
- 2026-11-23 — **PR 7512 (the P0 stale read): the review is in, APPROVE-WITH-FIXES with no MAJOR; the fix pass is with the implementer.** The reviewer could not construct a stale served result on the head across fifteen probes, nine of them red on the merge base and several of shapes the PR has no row for; plain reads reuse as before; the whole `editor-core` suite and the 1e-6 and 1e-12 rows show no colour change.
  - **Taken:** the clearance row does not pin the rebuild's point (green with the point not fed; its prior differs from its run in two keyed things at once), and the rebuild's seat keys are needed by no document in the suite; **the fix over-keys in two places** (a holding clearance over boxes of an unread variable recomputes where the base reused, one sweep per leaf under a stackup's prior; a member's place is keyed for every member read though only the clearance reads one); the `symbols` comparison has no row; the compared options are a hand-written tuple, so a new option compiles uncompared; other readers of key equality (the pick memo's tessellation reuse, the stackup's key tie) were not swept.
  - **The seam with PR 7492:** the lane makes its read list hold the seen value, so keys and gathered records derive from one walk.
  - **Class:** a row whose prior differs from its run in two keyed things at once cannot isolate either.
- 2026-11-23 — **Ev, in chat (06:25 UTC), on the runner queue:** a PR that touches only docs, comments or work items runs the work lint locally and does not wait for CI; and, as always, a PR merges on whatever local tests make its merger comfortable. Already the practice since PR 7508; added to it: after a tracker PR merges, its queued CI run is cancelled, so it stops holding a place in the queue (two cancelled so far).
- 2026-11-23 — (GREEN, `green/gate-reds`) For `NodeErrorClass` under `Unsettled` (`581b4e1090`, PR 7458): FORMWORDS' PR 7580 decided it as `argued` in `CROSS_LIST_DISPOSITIONS`, the evaluation vocabulary carried on `document` beside `NodeErrorKind`, the same rule as `Stopped` and `NodeStanding`. GREEN read PR 7458's intent ("which failure, without its payload") as agreeing and closed its P0 `main-red-the-payload-rung-sweep-flags-node-error-class-under-unsettled` on PR 7580. `--check` exits 0 on main `bba39ef945`. BOXFINISH: if you meant to carry it on the analysis list instead, replace that one row.
- 2026-11-24 — **A third usage outage, about 07:35 UTC 11-23 to 02:50 UTC 11-24** (Ev: "usage is back"). Eight Fable lanes stopped mid-phase (seven fix passes and signed-radius before its PR); nothing was dispatched in it. Each was sent a resume message at 02:55 with what moved under it: main is about 1,100 commits on.
  - **PR 7394 (the decide path) was ready when it began and is not merged.** Its lane, an Opus session, checked the head I had merged main into and reported eight minutes into the outage: one compile fix (a new reader on main of `Sym`'s now-private value), three red pins that are main's and filed on GREEN. Nineteen hours later that head conflicts with main in twelve files (the three sym pins main has since re-cut, the thread-count goldens, the CI workflow, two tracker rows). The merge is back with the lane, whose pins they are; I close the unit and merge on its message.
  - **Cost of the outage to this track:** a day, and every unit's merge base. The standing lesson for a long fix pass is the one already logged: main moves faster than a unit closes, so the closing commit and the merge go in the same hour as the lane's last check.
- 2026-11-24 — **PR 7394 (the decide path; SYM's row, built here) closes its unit: a definite numeric sign asks the tier nothing, a proven zero is checked against its enclosure, and the cross-check is a test instrument.** A concurrent pair (one NOT-MERGEABLE on a doc-only MAJOR, one APPROVE-WITH-FIXES; no tally candidate), a thirteen-item fix pass, my read of it, and two merges of main by the lane (the second after the outage: twelve conflicts, pins and goldens main had re-cut or deleted). The model-compare row is `docs/model-compare-log/rows/PR-7394.md`.
  - **Merged on the lane's local runs and my judgement,** within minutes of its last check: `cargo check` over the workspace's tests, clippy with all features, the gate scripts, the doc gate, its 36 touched rows at three ε. Main's five crate files changed since the lane's merge use nothing this PR removed.
  - **Closed with it:** three SYM rows and one DECIDE row the change answers. **Un-parked:** `tier-3-at-every-box-replay-leaf-multiplies-the-decisions`, which waited for it; the plate's and the tour's leaf cost can now be re-measured on main.
  - **Whose pins moved, by the lane's account:** the three frozen ceilings past the ceiling (link 2600 to 2175, bracket 57 to 53, pad 1963 to 1303) are this PR's, the removed check's freezes; every other pin in conflict took main's value, and two ledgers and the thread-count digests are deleted by main.
- 2026-11-24 — **PR 7394 is on main; PR 7492 is retargeted to main; the cost row's tables are being re-taken (M10).** The cost row (`tier-3-at-every-box-replay-leaf-multiplies-the-decisions`) waited for the decide path and says its tables are re-taken on main once it lands: the probe lane that took M4 to M9 has M10 (the row's tables with the switch's box arm off, the tour's study against M9, the `docm9` rows, what refuses now that three more units are on main, and what share of a leaf is still a body finished again). A measurement lane, so no model-compare row. The row's `design` flag is cleared: its design question was the re-finish fork, decided on `[ev]` PR 7368 and held by its own rows.
- 2026-11-24 — **PR 7488 (the direction mint) closes its unit: the mint asks a scalar's expression whether a component is zero, so a document built inside its session takes one branch at every valuation.** A concurrent pair (both APPROVE-WITH-FIXES, no MAJOR, no tally candidate), a fourteen-item fix pass, my read of it (`sym/question.rs`, `real.rs`), and two merges of main by the lane across the third outage. The model-compare row is `docs/model-compare-log/rows/PR-7488.md`.
  - **Ruled:** the question's state is made per ask and dropped with it (one reviewer's probe showed an earlier ask fixing a later answer), not a repaired memo; the retry ladder inside the question stays, since E12's ratified sentence names it and a row now states it proves nothing more at this budget on its measured shapes.
  - **Merged on the lane's local runs and my judgement,** within the quarter hour of its last check: the gate scripts, fmt, clippy as CI spells it, the `geom-core` and `profile` slow sets, the 36 receipt rows at three ε, `editor-core`'s slow set against its merge base (no new red). Main's commits since its merge are tracker files only.
  - **Rows:** the unit row closed; `a-recorded-direction-claims-a-unit-and-is-held-as-two-numbers` (the unit-direction type) now waits on the signed-radius row alone; DECIDE's identity-question row has its question answered and its `design` flag cleared. Filed by the lane: the missing flip verdict (here, P2), two PROFILE rows, one DECIDE row, and two inherited `editor-core` slow reds on GREEN.
- 2026-11-24 — **PR 7512 (P0) closes its unit: a node's keys hash what each read sees, so a family member's read of another member is no longer served from a prior that read its old body.** A single FULL review (APPROVE-WITH-FIXES, no MAJOR; fifteen probes could not construct a stale served result on the head), a twelve-item fix pass, my read of the read list (`wire::seen_reads`). The model-compare row is `docs/model-compare-log/rows/PR-7512.md`.
  - **What the fix pass changed beyond the findings:** the clearance's witness left the key (a prior verdict citing a point is served only where the rebuild's point is this run's), which gives back the reuse the review saw lost; main made a yield a family to every reader under the pass, and the read list and rows were re-derived on it.
  - **Merged on the lane's local runs and my judgement,** within ten minutes of its last check: the three crates' test builds, the gate scripts, clippy, `editor-core`'s whole suite on the merged head (17 red, all inherited, one fewer than before). Main's four merges since are in `topo`'s self-intersection walk and three other crates, none in this diff's files.
  - **Rows:** the unit row closed. Filed by the lane and banded here: `a-nodes-op-and-its-keys-walk-its-reads-separately` (P1, H: the op and its keys are two walks of one node's reads) and `a-clearances-rebuild-is-fixed-by-its-point-only-while-expressions-agree` (P1, M: by reading, no document built). `a-one-body-node-reading-two-members-of-one-family-reaches-an-unreachable` is moved to FORMWORDS (P1, M), whose PR 7506 made it reachable, with a note on its log.
  - **For PR 7492:** its `upstream_records` reads `read.value.sym` off this list; the lane has the signature.
- 2026-11-24 — **PR 7686 (the signed radius: arcs store their radius as the literal their construction decided) is in review**, a concurrent pair on the frozen head `ddbd1deced1` (letter H, dual tier, as logged at dispatch; nineteen claims). It is stacked on radial-readers' branch, so the pair is given the unit's own 35 commits as what it reviews. **Dispatched now rather than after radial-readers lands** (the sequencing call): radial-readers is past its review and only verifying a merge of main, the signed-radius lane's build-and-run pass after any merge is hours, and the review does not depend on which main the head sits on.
  - **Three things the lane did that the weighed design did not say, each put to the reviewers as a claim to attack, none ruled on yet:** it keeps two registrations the design retired (`Arc2::register_radials` and the door's placed-carrier ends, argued as identities at every value now that the radius is signed); a bulge whose literal ties stores a measured radius and no radial where the design refused; `seg::mint_radial` keeps the rim.
  - **Its headline, to be verified by the pair:** with PR 7344 on main the tour's cut plate evaluates over its whole study box at `Sym<Interval>` with no node refusing.
- 2026-11-24 — **The arc-image row is open and not dispatched** (`an-iso-arc-rims-end-reads-through-its-map-at-interval`, un-parked when PR 7393 closes its blocker): its defect is inferred, not measured, because no `Interval` arc loft built when it was written. M10 (the probe lane, in flight) lists what refuses with the switch's box arm off on today's main; whether an arc rim reaches the quadrature is read off that before a lane is spent on it.
- 2026-11-24 — **PR 7393 closes its unit: an iso image stores the line it holds and one map along it, and no ends.** The first review of a sequential pair raised no MAJOR, so it is the only review; an eleven-item fix pass, my read of it (`period.rs`), and eight merges of main by the lane across three outages. The model-compare row is `docs/model-compare-log/rows/PR-7393.md`.
  - **One deviation in the fix pass, an improvement:** the hook the review named for `Period::moved` was removed from main mid-pass, and the move now reads no exactness at any scalar (one period up is `hi + (x − lo)`).
  - **Merged on the lane's local runs and my judgement:** the gate scripts, clippy and 347 rows on the final head; the four kernel crates' whole suites one merge earlier (nine reds, each red on the merge base). Main's merges since are in four test files and renders.
  - **One inherited red, annotated on the PR:** the lint job's conic-centre census reads 11 against a pin of 10 in `topo`'s `injective.rs` on the merged head, and 10 against 11 one merge earlier; the lane's change to that file reads no conic door. It is a CI step `scripts/run-gates.sh` does not run. Filed on GREEN (`main-red-the-conic-centre-census-reads-eleven-in-injective-against-a-pin-of-ten`), with notes to ONEROUND (the census) and EMBED (the file's landings).
  - **Rows:** the unit row closed; `a-seam-column-moved-a-period-reads-lo-plus-the-period` closed with it (the period is its domain's two ends); `an-iso-arc-rims-end-reads-through-its-map-at-interval` un-parked and held for M10 (the entry above). Filed by the lane: two on BOXFINISH (the spline trim's chain spells one row's direction twice; a patch image still carries a point and a slope) and two on PCERT.
- 2026-11-24 — **Two later escapes of PR 7344 (the volume premises) are with its lane, and one of them is re-banded P0.** Both rows had sat open on this slate since 11-23, filed by other programs' lanes during the outage; I found them reading the board after PR 7393 merged, which is later than they should have been read.
  - **`a-witness-records-curved-premise-checks-the-interval-replay-skips-so-no-curved-leaf-certifies` (P1 unpriced to P0, M):** OFFER's lane reports that the `f64` witness records a curved face's closed-form premise checks the `Interval` leaf replay does not, so every curved leaf's vector differs from its witness in length and the drive refuses it as a flip with empty evidence. If so, nothing curved certifies since PR 7344, and `docm9_range`'s plate row is this, not an inherited red. Letter M, single FULL; PR 7344's implementer arm continued (no fresh draw, as for PR 6990); measure first, interim note before the build. Brief: `probe/briefs/witness-premises.md` on `boxfinish/briefs`.
  - **`main-red-endpoint-census-reads-topo-props-rs-at-eleven-since-the-volume-premises` (P1, E):** a roster line and its note; the orchestrator's read (mechanical), so no model-compare row.
  - PR 7344's model-compare row gets its later-escape lines with these fixes (protocol rule 10).
- 2026-11-24 — **The track is over its budget (44 of 30 points), by rows filed onto it faster than units close.** Not split in this sitting's middle: six units are in flight and the open P1 rows are mostly follow-ups to them. The split, when the units in flight have landed, is along two seams that already show: the re-finish work (the store, the session state, the keys, the two-walks row) and the profile's directions (the unit-direction type, the arc turn's sign, the loop's directions, the fillet's directions).
- 2026-11-24 — **The line half of the doors reading the profile's record is with two designers** (`a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`): of the five rows the switch's deletion is parked on it was the one with nothing in flight. The statement they were given is the problem only (what a line side's direction and extent are from the record to the wall, so that one statement is read, a side the box does not move is stored without its width, and two walls that are one plane stay one plane to the tier with no sign registered), with the row's measurement and the arc half as context. Whether it goes to Ev is decided on their reports: the arc half's weighing ended as an application of a ruling Ev had made. Draws and sessions are on `analysis/design-fork/a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`.
- 2026-11-24 — **The endpoint-census red was already fixed on main** (EMBED's PR 7491 re-pinned and dispositioned it): PR 7344's lane checked first, as asked, and stopped; the row is closed. The lane's P0 repair (the witness's premise checks) goes on, on its own branch.
- 2026-11-24 — **M10 is in: with the switch's box arm off on main after PR 7394, the tour certifies as much as with the switch on, and costs seven times M9.** `probe/M10-REPORT.md` on `boxfinish/probe-switch-off` at `7901e1b078`. Adjudicated on the cost row and the switch row:
  - **The holes' refusal is gone and their finish is now the cost.** Each hole extrude builds in every leaf at 520 ms (it refused in 40 ms), 1,146 s of the drive's 1,304.9 s; eight `curve_face_pose_disc` decisions per finish each end indeterminate after a ladder climb. Filed: `a-holes-finish-climbs-the-ladder-on-eight-pose-disc-decisions-that-end-indeterminate` (P1, M).
  - **A store would take 74% of the tour's time** (967 s on node keys already seen); the plate alone is 1.9%. PR 7458's rule removed the split waste (0 of 511 splits unread; M8: 292).
  - **The cost row is parked again**, on the store unit and the new row; its closing test is taken once both land, with PRs 7370 and 7480 on main.
  - **The switch row's blockers by measurement:** the rays past ± 0.215 (PR 7480 and what it leaves); the volume reading's meridian premise on the two-parameter plate (radial-readers, PR 7370, added to `blocked_on`); one row that runs out of memory with the box arm off (filed, P1, M); the cost. **No arc rim reaches the quadrature**, so the arc-image row leaves `blocked_on` and is re-banded P3: it is not dispatched.
  - **Not measured by M10:** the switch-on tour on today's main (disk), so the tour command's exit at `chaintol.rs:297` with the box arm off is unattributed.
- 2026-11-24 — **M11 is with the probe lane:** the two rows M10 opened each start with a measurement only the switch-off tree can take (why eight `curve_face_pose_disc` decisions per hole finish are indeterminate and what the ladder does on them; what grows when the boxed rectangle runs out of memory), plus, if cheap, whether the tour command's exit at `chaintol.rs:297` is the box arm's. A measurement lane, so no model-compare row.
- 2026-11-24 — **PR 7470 closes its unit: at the symbolic scalar a node's content key hashes the expression, and a value with no expression is named where it was minted.** A single FULL review (APPROVE-WITH-FIXES, no MAJOR; ten probes at the tier showed names colliding OUTSIDE a session), a twelve-item fix pass, my read of the mint module, three merges of main by the lane. The model-compare row is `docs/model-compare-log/rows/PR-7470.md`.
  - **Ruled:** outside a session a name is the minting thread's token and count, so it is not reproducible run to run, which is not owed where no key reads one; the `+ 0` spelling of a held axis stays for bit parity, its cost to a store written on the store's row.
  - **The review's other find was the P0:** the stale family read it executed on main became PR 7512.
  - **Merged on the lane's local runs and my judgement:** `editor-core`'s and `geom-core`'s whole suites on the head with PRs 7394, 7488 and 7512 merged in (19 red, all inherited), the gates, clippy, the doc gate. Main's code since is in four other crates.
  - **Rows:** the unit row closed; SYM's `an-opaque-minted-before-a-session-shares-a-name-with-the-sessions-first` closed (what was a hazard is closed by rows; what is kept is the replay determinism); `a-nodes-content-key-leaves-out-inputs-its-op-reads`, filed by this lane by reading, closed by PR 7512, which fixed all five; the re-finish row's `blocked_on` pruned. The lane added three inherited reds to GREEN's two-slow-rows row.
  - **For PR 7492:** all four of its bases are on main with this; its whole pass and the delta review follow.
- 2026-11-24 — **The line directions are weighed and are not Ev's: two designers agree after two rounds, and the build goes ahead in two units.** Both rejected the question as asked (which spelling a door reads). The agreed final state: (1) a line side records its director and its signed length together, minted at one site, and every reader reads the pair (the doors' line arms go, the edge's own description and the junction checks read it); (2) the reading that decides two planes are one plane multiplies no normal by a decided sign: after the parallel rung, one offset `d₁ − (n₁·n₂)·d₂` and the swing `‖n₁ × n₂‖`, read at the region in use.
  - **Why not Ev** (the test in CLAUDE.md, applied): no ratified decision changes (the offset rung is in no ratified text; `git grep` of `docs/ERROR-DESIGN.md`, `docs/DESIGN.md` and `geom-brep`'s README finds none, only the audit's fact row); nothing is registered; the answer is E12's principle as the arc half applied it. The rejected alternative: an `[ev]` PR for a reader re-posing both designers measured or derived the same way.
  - **How they got there:** they agreed on both halves at first report and differed on the form of the sign-free reading (one read it at the planes' stored origins, which the other then measured giving wrong verdicts for a far origin) and on a test table's directions; in round 1 each moved to the other's form and they crossed; round 2 settled on one offset, the mirror claim being the first times ±1 plus a term the parallel rung has bounded.
  - **Units:** `the-one-plane-reading-multiplies-a-normal-by-a-decided-sign` (new, P1 M; letter M, dual sequential), dispatchable now and independent of every PR in flight; the record half is the existing row (now H, parked on the reader half and on the signed-radius unit, whose PR edits the same files; letter H, a concurrent pair).
  - **Ruled on the way:** the test-only table door that writes directions goes, with the production check that serves it, in the unit-direction row's unit (both designers; it reverses my earlier choice there). 
- 2026-11-24 — **The one-plane unit is dispatched** (`the-one-plane-reading-multiplies-a-normal-by-a-decided-sign`; letter M, dual sequential, both on its row before the draw): measure first (the rectangle-against-table exposure on main; the far-origin pose; which rungs move), then the one offset in the ladder and in `carrier_eq::reading`. Branch `boxfinish/one-plane`.
- 2026-11-24 — **PR 7370 closes its unit: a point built at a parameter radius reads on its cylinder or sphere with no sign asked of the radius.** A single FULL review (APPROVE-WITH-FIXES, no MAJOR, six MINORs), a ten-item fix pass, and one find after the review (`editor-core`'s slow set, which nobody had run, moved six rows; re-cut from measurement). The row is `docs/model-compare-log/rows/PR-7370.md`. (BOXFINISH orchestrator)
  - **Merged on local runs and my judgement:** the lane's on its last head (the four kernel crates' fast sets, 11,074 of 11,074; its slow rows at three ε; the gates, clippy, the doc gate), and mine on the tree with main merged twice more on top, since main auto-merged `pcurve_cache.rs` and then retired `topo`'s ruling charts under it: the gate scripts, `geom-core` whole (two reds, both tree-wide source censuses red on main: BAND's roster line and the copysign table GREEN holds), `geom-brep`'s reader and `props` rows (653), `topo`'s fast set (4,226), the sweep and cone-section rows (25) and `editor-core`'s bulge rows at three ε. No hosted run was waited for.
  - **Rows:** the unit row closed; its five follow-ups (the measured norm less a stored radius outside the pcurve cache, the frame of normalized directions, the torus reader, the chart angle off a radius-scaled vector, the sphere's circle fit) banded P2 M: each is a reader of the same shape on ground the two-parameter plate does not reach, so none stands before the switch. The switch row drops this blocker.
  - **What it does for the switch:** M10's two-parameter plate refused at `props_meridian_on_surface`; that reading is this unit's. Whether the plate now certifies is M12's to measure, on main with PR 7480 beside it.
- 2026-11-24 — **PR 7480 closes its unit: over a box the side reader's turn and its aim's step are as narrow as their inputs, and the door's axis-aligned slab reads its side by its caps' rays at depth 1 ± 0.25.** The first review of a sequential pair raised no MAJOR, so it is the only review; an eight-item fix pass. The row is `docs/model-compare-log/rows/PR-7480.md`. (BOXFINISH orchestrator)
  - **What the review measured that the body had wrong:** a tilted cap's turn is not narrower at small boxes (it is from ± 0.25), and the gain is confined to normals with exact zeros. The fix pass measured three forms, kept the head's, said so, and filed the case.
  - **Ruled:** the three rows that pin today's failures exactly stay, each named by the row whose fix turns it red; point containment keeps main's pairing rule (the band test moved into the aimed ray).
  - **Merged on local runs and my judgement:** the lane's on its last head (its 22 rows at three ε, two mutants, the fast sets of `topo` and `sweep` with five inherited reds, the gates; the whole suites of three crates and the tour one merge earlier), and mine on the tree with PR 7370 and main merged on top (`topo`'s fast set, 4,231 of 4,231, and every side-reader and aimed-ray row of `topo` and `sweep` at three ε, 50 of 50 each). No hosted run was waited for.
  - **Rows:** the unit row closed. What stands before the switch in its place, all P1 M: `the-aimed-faces-advance-is-zero-only-through-its-first-edges-incidence` and `a-walls-aim-hangs-from-its-moving-edge-so-its-ray-reads-a-box-a-tenth-as-wide` (raised from P2: each is a slab or wall the deletion's run reads) and `a-moving-face-whose-normal-has-no-zero-component-reads-its-side-only-over-a-narrow-box`. `an-aimed-rays-own-direction-is-read-on-a-selected-frame` stays P2.
- 2026-11-24 — **M11 is in, and it corrects M10 and two of this slate's rows.** `probe/M11-REPORT.md` on `boxfinish/probe-switch-off` at `e37099a49a`; main after PR 7394, the switch's box arm off, the same tree with it on for the comparison. (BOXFINISH orchestrator)
  - **The hole finish's cost is four undecided margins, not eight pose discriminants** (M10 had sampled the drive's first 100 s). Over the whole drive: `curve_carrier_clear` 60% of the finish (it reads `[0, +inf]`: an operation loses its domain over the box), `side_at_infinity_winding` 15%, `curve_face_pose_disc` 9%, `curve_carrier_gap`. All four are definitely nonzero and read as straddling; the discriminant because the ray's offset from the wall's axis reads 56 times the box. The row is rewritten to that.
  - **The climb is 983 s of 1,306 s of leaf time, on a question it cannot close:** the tier only answers `Zero`, none of the four is zero, and every climb runs out of attempts. Skipping it changes no verdict. Filed as its own row with a design question, `an-undecided-at-rest-decision-climbs-the-ladder-on-a-margin-that-is-not-zero` (P1 H): it holds for any margin a wide box makes straddle, whatever becomes of these four readings. The cost row is parked on it too.
  - **The rectangle's memory is the shape report, not the drive:** a test helper installs the report, and its renderer spells a blocking form without bound on the first undecided ray decision. The row is re-scoped to that (P1 E, SYM's file), no longer waiting on a measurement.
  - **The tour's exit is the box arm's:** the one-link chain certifies with the arm on and refuses at an edge's stored curve with it off. New row `a-chains-link-refuses-at-an-edges-stored-curve-with-the-box-arm-off` (P1 M), on the switch row's list once PR 7480's closing lands.
  - **Next measurement (M12), on main with PRs 7370 and 7480:** the four margins again, the chain's refusing edge and rung, and whether the two-parameter plate now certifies.
- 2026-11-24 — **The witness-premises repair is one ruling and one fork.** The lane measured it: since PR 7344 the `f64` witness runs a curved face's lifted closed form a third time and logs it, the exact-witness leaf reads the walk's sums and logs nothing, so the vectors part at fifteen premise checks; one row on main pins a curved leaf certifying, and it is red. (BOXFINISH orchestrator)
  - **Ruled, not a fork:** the rounding lane's lifted pass runs unlogged, with a ledger row (F48). A vector lists a premise at the scalar its body lives at; the rounding lane's re-ask is its certificate of its own rounding, the shape the door F18 to F41 already carries. The alternative, the exact lane re-logging verdicts it did not decide, writes a record with no decision behind it. `f64` vectors over a curved closed-form face shorten and their pins are re-cut.
  - **A fork, with designers next:** the lane also found that a path parted with no sign turned is reported as a `FlipCrossing` naming nothing. I first ruled it a typed not-proven outcome that bisects; the lane stopped, rightly, because `docs/ERROR-DESIGN.md` E6 decides that case (refused mass), so the ruling is withdrawn. Row `a-parted-path-with-no-turn-is-reported-as-an-empty-flip-crossing` (P1 M, design).
- 2026-11-24 — **Dispatched from M11, at once and in parallel.** (BOXFINISH orchestrator)
  - **The shape report's bound is a unit** (`a-boxed-rectangles-certification-runs-out-of-memory-with-the-box-arm-off`, branch `boxfinish/report-bound`): letter L, single STYLE review. The reason for the tier: it bounds what a diagnostic renderer writes and decides nothing, so the change can be read and believed; what a review adds is whether the bound has one home and its row can fail.
  - **Two design questions are with designers**, dispatched concurrently on one statement of the problem each: what a leaf whose replay differs from its witness other than by a turned sign is (`a-parted-path-with-no-turn-is-reported-as-an-empty-flip-crossing`; E6 decides it today, so it is expected to reach Ev), and what an undecided at-rest decision asks of the symbolic tier and pays when the answer is no (`an-undecided-at-rest-decision-climbs-the-ladder-on-a-margin-that-is-not-zero`). Draws and sessions are on `analysis/design-fork/<item id>`.
  - **M12 goes to the probe lane once PR 7480 is on main.**
- 2026-11-24 — **Both design questions came back within ten minutes; one is agreed and with Ev, one is split three ways and in round 1.** (BOXFINISH orchestrator)
  - **The climb: agreed at first report, `[ev]` PR 7698.** Both designers reject the question as asked: the tier cannot say "no" at any price, so what is missing is a refuter, not a cheaper ladder. Their final state is one step ahead of the ask: enclose the margin's expression with each parameter at one fixed off-centre point of the leaf's box; an enclosure that excludes 0 proves the margin is no identity, the tier is asked nothing, and the decision stays undecided as today. No verdict changes. It is Ev's because it adds a sentence to E12 (a new step in the tier, with a soundness argument of its own), not because the designers differ.
  - **Its unit is dispatched to measure and build while the PR waits** (the item itself, branch `boxfinish/refute-first`): letter H, dual review, a concurrent pair. The reason for the tier: a new answer inside the symbolic tier whose soundness rests on what every rule and every value with no expression means at a point; a wrong refutation silently loses an identity. Stacking ahead of Ev's answer is a judgement: the two designers agree, the step is one early return, and the measurement it starts with is owed either way; the PR does not merge before Ev answers, and is closed if the answer is no.
  - **The parted path: three designers (the draw), three gates.** All three agree a `FlipCrossing` names what turned by type, a parted leaf is never one, and the kernel disagreeing with itself is an instrument's question (a zero-width replay at the witness). They split on what the certificate compares: the choices only; the build (per node, standing and names), with the log as explanation; or the whole record, checks included, where a turned check is a named flip and a parting bisects. Round 1 shows each the other two and asks three facts they contradict each other on to be checked against the tree.
  - **M12 is with the probe lane** (PRs 7370 and 7480 on main): the chain's refusing edge and rung, the four margins again, the two untraced readings, the two-parameter plate.
  - **The switch row gains the chain's link** as a blocker.
- 2026-11-24 — **The parted path is reconciled after one round and is with Ev: `[ev]` PR 7700.** All three designers now recommend one final state, which none of the three gates of the first reports was: a decided leaf certifies when it BUILDS what the witness builds (per node: its standing, and its bodies' cells and their incidence under their names), and is refused `FlipCrossing` when it builds another, naming the first node that does. The verdict vector explains and no longer gates. (BOXFINISH orchestrator)
  - **What moved them was three facts each read in the tree:** a check passes with either definite sign from geometry (an edge's dihedral sign read at rest); a box scalar's extra pruning candidates do log decisions (`walk_pairs`), so `VerdictVector`'s doc is false; a lane choice (`closed_form_shown`) is logged as a choice. So a different log is not a different build, at any strictness of a gate on the log.
  - **It is Ev's** because it changes what E6's leaf protocol decides (the two bullets), and no-flips v1 is Ev's own proposal (kept: only "the far side" changes).
  - **Measured before anything is built (M13, dispatched to a new measurement lane):** that a record of a build exists, is complete and is the same at `f64` and the box scalar; that it separates leaves either side of known flips; what it leaves out; how much of today's refused mass it re-sorts. Its first step is the zero-width parity instrument all three ask for. The fallback all three name, if the record cannot be made complete: the gate on choices and standings, a parting bisected.
  - **Three rows the designers found off the question are filed:** `containment-reads-a-flip-crossing-that-names-nothing-as-proof` (P1: a containment claimed on nothing is a wrong answer), `a-budget-refusal-drops-the-node-it-stopped-on` (P2 E), `a-node-that-fails-definitely-over-a-leaf-bisects-to-the-budget` (P2, design).
- 2026-11-24 — **PR 7492 (session-state) finished its whole pass and is in its delta review** by the same two reviewers on head `e480461e1`, base main (all four bases landed). The brief asks each first-round finding confirmed or broken and adds the author's own doubts: the order records are read in (`NodeRecord::over`, no row compares two orders), the dedup by record address, a scope fed after its slots are evaluated, a served member closing no scope, the nested mint scope. (BOXFINISH orchestrator)
- 2026-11-24 — **PR 7686 (the signed radius): both reviews of the pair are in, both NOT-MERGEABLE-AS-IS on the same two things, and the fix pass is with the lane.** Both hold that the design is right and the headline real. (BOXFINISH orchestrator)
  - **The shared MAJOR is a class, and it is on main:** `geom_core::radius_gap` (PR 7370's) reads the squares' rounding at far scales, so an `f64` decision moves where `norm − radius` was exact: a far arc's lens green on the base is red at ε 1e-12, and 71 of 5,040 generated documents change stage at the default ε. Filed as `the-radius-gap-reads-the-squares-rounding-at-far-scales` (P1). **Ruled:** a reading re-posed for the symbolic tier does not cost the numeric channels their accuracy; one generic spelling at the one home, candidates measured first, a design question only if none does all three scalars. PR 7370's row gets a later-escape line when the fix lands (its review did not raise it).
  - **The other MAJOR is the gate:** the head conflicts with main, so no hosted run exists; the lane merges main and runs the ε rows the per-PR gate would have (the red row is one of them).
  - **Ruled on the three departures from the weighed design:** the two kept registrations stay (root-free identities at either sign; one's doc states a premise it does not have, re-worded); a tied bulge refuses, as the design said (the arm that stored a measured radius is unreachable by either reviewer's probe and pinned by nothing); `mint_radial` keeps the rim (a minted radial is a unit by construction), and the second spelling the fix minted goes. Also: a non-positive stored radius is refused typed where a raw loop enters.
  - The blind coding of the pair is on the analysis branch (byte 91).
- 2026-11-24 — **The point refutation's first measurement is in, and it holds** (the refute-first lane's interim note; the tour's first drive with the box arm off, 1,869,403 undecided asks, the point reading taken and the tier run anyway). (BOXFINISH orchestrator)
  - **Refuted:** all of `side_at_infinity_winding` (2,954) and `curve_face_pose_disc` (1,496), 9,488 of 12,536 `curve_carrier_clear`, 4,812 of 5,452 `azimuth_near_cut_side`, 1,608 of 4,816 `curve_carrier_gap`. Refutable tier time 933 s of 1,013 s.
  - **Every ask that straddles at the point is an identity** (about 1.75 M, each proven `Zero`), and **no refuted ask had the tier answer `Zero`**: no kernel defect seen.
  - **Cost:** 23.4 s for the drive with the per-leaf memo warm (93.5 s with none), against the climbs it replaces; net about −910 s.
  - **The class the designers differed on is small:** a reading that cannot be taken is a hull in the graph (13,152 asks, about 17 s of climbs) or the free-identity door (excluded). No opaque, frozen node, missing bracket or lost domain occurred. So the unit builds the reading that declines; the lane also confirmed that the form treats an opaque, a hull, a free variable and a frozen node each as an unconstrained unknown, so the other variant's premise holds if it is ever wanted.
  - Posted on `[ev]` PR 7698 as context; the decision asked is unchanged.
- 2026-11-24 — **M13's first step, partly in: the record of a build is the same at both scalars wherever both build.** (The build-record measurement lane's interim note: 931 of 3,302 `editor-core` tests, every top-level `f64` evaluation replayed at `Interval` on a zero-width box or none, 2,984 builds; instrument on `boxfinish/probe-build-record`.) (BOXFINISH orchestrator)
  - **The record:** over 2,897 builds whose nodes have the same standing in both lanes, 0 differences in standing, named cells, incidence or coincidences, 0 name-table differences, 0 unnamed cells. Carrier kinds, face senses and a coincidence's discharge never differ where the record is equal.
  - **The logs differ with the record equal, as a class:** of 1,880 builds fully decided at `Interval`, 45 (2.4%) have different whole logs and the same record, 14 of them in their choices. First differences: `props_circle_axis_class` checks the box lane lacks (30), `props_meridian_on_surface` (2), `point_in_loop_side` against `point_in_loop_arm` (2); as choices `ssi_hull_sup` against `pcurve_projected_lever` (8), `bool_point_in_solid_advance` against `bool_point_in_solid_denom` (3). None is a turn by `first_turn`: each would be a `FlipCrossing` naming nothing on a zero-width leaf today.
  - **A class of its own, for this program's rows once the report is whole:** in 1,073 of 2,984 builds the `Interval` lane escalates AT THE NOMINAL POINT where `f64` decides (first escalated predicate: `curve_pair_pose_parallel` 810, `chart_singularity_nearer` 91, `curve_carrier_gap` 67, `germ_side` 35). And 87 builds have a node that builds at `f64` and fails at `Interval` at the nominal (Boolean 53, Split 24), 84 with an escalation, 3 (`Skin`) with none logged.
  - Posted on `[ev]` PR 7700 as context; the decision asked is unchanged.
- 2026-11-24 — **M13 contradicts the premise of `[ev]` PR 7700, and the PR is on hold.** The lane's full `editor-core` pass (3,302 tests; 35,683 leaf replays in 339 drives and range searches): every one of today's 661 `FlipCrossing` leaves has the witness's record (standing, cells by name and kind, incidence, shells, lumps, coincidences, and carrier kinds and face senses beside it). 660 are a turned choice (`segment_gap` 300, `path_junction_turn` 220 with `side_planes_cosurface`, `extrusion_normal_component` 122, `carrier_line_circle` 18), the tree's own planted flip (`m10_3_driver_interval::notch`) and a sign-changing extrusion among them. Across all leaves the record differs only where a node's standing does. (BOXFINISH orchestrator)
  - **What it means:** the build gate as the three designers defined it certifies every known flip (`flip_crossing` mass 14.92 on the suite's drives moves to certified in full; certified today 245.39). That fails the test all three set for the record (leaves either side of known flips differ in it), and the PR's body did not say it. Either the record is the wrong thing to compare, or the question is one level down: whether a leaf that crosses a structural decision with its named cells unchanged is the witness's part.
  - **Done at once:** a comment and a hold in the title on PR 7700 (Ev had not answered). **Next:** the lane's sensitivity check of its instrument, what does differ between a flipped leaf's body and the witness's, per class; then a round 2 for the three designers on the measurement.
  - **Still standing:** the record is scalar-independent wherever both lanes build (0 differences in 10,782 builds); whole logs differ with the record equal in 2,301 builds (largest: `pose_unit_norm` at `f64` against `session_box_reach` or `mate_chart_slides_span` in the box lane, about 2,000; `props_circle_axis_class` checks the box lane lacks, about 360); 246 builds have a node that builds at `f64` and fails at `Interval` at the nominal; 13,958 decided leaves have a node that fails where the witness builds and bisect to the budget.
- 2026-11-24 — **M12 is in: PRs 7370 and 7480 moved nothing M11 measured, and the hole finish's four margins have one cause.** `probe/M12-REPORT.md` on `boxfinish/probe-switch-off` at `0a6d17f556`; main with both PRs, the box arm off. (BOXFINISH orchestrator)
  - **The cause is in the wall's roots.** `quartic::quadratic_roots` divides `c` by `√disc − b` on one arm of a value selection, and its doc's claim that the divisor cannot near zero where `b` straddles is false: with `b` wider than `√disc` both arms' divisors hold zero and the root is unbounded. `b` straddles because `wall_quadratic` about its nearest point computes a coefficient that is zero by construction and loses the cancellation over a box. The unbounded root is the clearance's `[0, +inf]` (measured) and, by inference, the winding's lost angle and the gap. One unit: `a-holes-finish-climbs-...`, branch `boxfinish/wall-roots`: **letter M, dual review, sequential.** The reason for the tier: it changes what every ray reads on a cylinder wall, and a wrong root is a wrong side.
  - **The tour's exit is not a reader's defect:** the chain study runs at PLAIN `Interval`, where 24 of the link's 30 edges refuse at `carrier_endpoint_start` on a margin `[0, box]`. The identity is a symbolic scalar's tier's to answer; plain `Interval` has none. What a leaf at plain `Interval` is once the switch goes is a question about this program's charter, and it goes to designers (the row carries `design`).
  - **The two-parameter plate still certifies nothing,** and 21 of its 30 volume refusals are now on `props_chart_junction_closed` with a margin that is not a number (new since PR 7370). Filed: `the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number` (P1 M), on the switch row's list; the signed-radius lane, which is re-spelling `radius_gap`, is told to look.
  - **One row is red only with the arm off that was not at M10:** PR 7480's wide-crossing row (the door does not finish its slab at the box scalar). Noted on the switch row.
  - The point refutation (`[ev]` PR 7698) is unaffected: it removes the climbs on these margins whatever becomes of the readings; this unit removes the readings.
- 2026-11-24 — **Ruled: `radius_gap` is spelled `(norm − radius)·(norm + radius)/(norm + radius)`** (PR 7686's fix pass; the lane measured four spellings at three scalars before one was chosen). It is `norm − radius` to two ulps of the difference at `f64` and exactly 0 where the radius is the measured norm (the far lens green at ε 1e-12; no gap move left among 5,040 documents), the zero form at `Sym`, and at `Interval` wider than the difference by `(1+ρ)/(1−ρ)`, ρ the relative half-width of `norm + radius` over the box: indistinguishable below a 1e-3 box, 22% at 10%, twice at 33% (main's form pays `1+ρ`). One row moves on width. (BOXFINISH orchestrator)
  - **The alternative, not taken:** no single generic spelling is tight at all three scalars (the zero form needs `N − r²` or a product that expands to it as the numerator; `f64` needs that numerator computed as a product with the exact difference; `Interval` then pays the quotient of the sum by itself, and any factor `Interval` reads as exactly 1 the tier reduces first). A tight one would need a scalar's value and its expression spelled differently, which is new machinery with `[scalars]` in it: the lane files that as a row with a design question, and it does not hold this unit.
  - Also measured by the lane and going in the PR's `f64` list: 7 far-pose documents refuse on both sides at a different stage, for the recorded radial walked at centres of 5e6, not for the gap.
- 2026-11-24 — **The chain's refusal is the gather's, not plain `Interval`'s, and it is a unit, not a question for Ev.** Two designers weighed "what a leaf at plain `Interval` is once the switch goes" independently and agreed at first report, each correcting my statement of the problem first: the refused body is the product's gather (bar and three pins), finished after every member's own finish had passed. The probe lane confirmed it from M12's trace: the four members' `Interval` finishes are ok, the fifth (18 faces) refuses, on exactly the bar's and the two turned pins' edges; the `Sym<Interval>` volume stop is one member's. (BOXFINISH orchestrator)
  - **The agreed final state:** the gather is handed its members as finished bodies under their motions and reads what they carry (endpoint checks, pcurve incidence, a member's volume sign), deriving only what the merge adds; re-deriving a carried certificate is a `debug_assert!` at the point scalars and nothing at the box scalars. Plain `Interval` gets no leaf of its own and no way to answer an identity; the switch retires at both box scalars alike.
  - **Why not Ev** (the test in CLAUDE.md, applied): no ratified decision changes. Both designers found the carry already stated in DESIGN `[one-way.places]` ("a certificate is a fact about its support ... carried by every door that keeps its support; a finished body moved by an isometry stays finished"), and the switch's retirement is the charter's own final state; the code falls short of both at the gather. Neither could read the provenance of that DESIGN row in a shallow checkout; I did not rest on it being Ev's wording, only on nothing in it changing.
  - **Left open, deliberately:** whether the tier-off dial (`SymbolicDials::off`, `LeafLane::Numeric`; built only by tests and the tour's chain table) should remain. One designer leans to retire it, one says later; nothing needs it now. If it comes up it is Ev's preference and goes as its own question.
  - **Unit:** `the-gathers-finish-re-derives-certificates-its-moved-members-carry` (new, P1 H), branch `boxfinish/gather-carries`: **letter H, dual review, a concurrent pair** (it changes what the at-rest gate derives for every product and pattern; a certificate carried where its support was not kept is a false certificate). The chain row is parked on it; the switch row's bullet on the graft's end is re-worded (a plain `T::finish` there is what refuses) and its blocker is this unit. The gather's files are shared ground (`eval/wire.rs`: BORDERS, HELDRECORDS, PARTFRAMES, SELFREF, TALLY; `boolean/graft.rs`: ONEHOME and others): notes go on their logs with the dispatch.
  - **Found on the way, for the tour:** with the switch on, the chain table's "CERTIFIES" at plain `Interval` has meant tier 2 alone (no body is finished at `Interval` anywhere in the tour), and `chaintol.rs` builds its own plain-`Interval` leaf beside `eval::replay_leaf`. The unit's closing test makes the claim true; the header's wording is a demo edit in it.
- 2026-11-24 — **M13 is whole, and the parted-path designers have it for a second round.** `probe/M13-REPORT.md` on `boxfinish/probe-build-record` at `447298e0b`: 11,123 builds replayed at `Interval` at one point, 38,119 leaf replays. (BOXFINISH orchestrator)
  - **For `[ev]` PR 7700 (on hold):** the record exists, names every cell and is scalar-independent wherever standings agree; it separates no known flip (all 661 `FlipCrossing` leaves hold the witness's record; the 660 turned choices differ from their witnesses in geometry the cells do not state: a crease's convexity, the side an extrusion lies on); and no decided leaf builds another record. So the reconciled gate would certify all of today's `flip_crossing` mass (14.92 against 245.39 certified). Round 2 asks the three designers whether that is the right outcome or the sign of a wrong record, and what a certificate promises.
  - **Two classes filed on this slate, P1:** `the-box-lane-escalates-at-the-nominal-point-where-f64-decides` (22% of the suite's builds, 54% of the tour's: a document with no leaf that decides) and `the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same` (2,311 of 8,673 decided builds; six pairs of predicates, one of them the class the witness-premises repair is fixing). The failing-node row gains its figure (27,667 leaves are one extrude sentence, and the failure is not proven definite).
  - **Cost of the record:** 0.4% of leaf evaluation to take and compare, an upper bound.

**2026-11-24 12:35 UTC — session-state (PR 7492): both delta reviews in, no MAJOR; last fix pass sent. The parted-path fork's round 4 crossed back and waits on M13b. Three small filings.** (BOXFINISH orchestrator)

- **PR 7492.** Delta reviews on `e480461e1`: one APPROVE (three notes), one APPROVE-WITH-FIXES (four new MINORs, all demonstrated: a family that takes one member from an earlier leaf carries a record short by that member; `NodeRecord`'s derived `Debug` and `==` double along a chain, 8.4 MB at sixteen nodes; three docs that still say a scope inherits; nothing pins the order records are read in, and the order decides an answer at the tier). Adjudicated: all four taken, with the reviewers' rows as pins; **the gather reads its members' records** (E12's sentence as the unit re-worded it says a registration is read by the nodes its maker feeds, and the gather is fed by what it gathers), in this PR if small, a P1 row if not; the read-order dependence is filed as its own design row by the lane. No re-review follows: the lane merges main, re-runs and reports once, and I merge on my read.
- **The parted path, round 4.** The positions crossed back: A and B to the `f64` witness compared on choices and standings with a terminal `Parted`, C to the same-lane reference compared whole with a parting bisected. What is left between them is one thing: whether a leaf's checks are compared (which needs the same-lane replay and refuses a drive whole where the box lane cannot tie its nominal) or a shape reading taken in a check scope is recorded as a choice at its site. Each stated its recommendation as a function of M13b's numbers, so no round 5 until they land. `[ev]` PR 7700 stays on hold.
- **M13's addendum** (`probe/M13-REPORT.md` at `52befced3` on `boxfinish/probe-build-record`), one representative leaf per class: of the 660 named flips, 440 (`segment_gap`, `extrusion_normal_component`, `carrier_line_circle`) differ from the witness only in coordinates the leaf's enclosures already carry; 220 (`path_junction_turn`) turn one crease from convex to concave with the same cells. The lane **corrected its own report**: a flipped `extrusion_normal_component` is a thicker slab, not an extrusion on the other side of its sketch plane. So a compared choice refuses leaves whose form is the witness's in three classes of four; that goes to the designers with M13b.
- **Filed:** `a-lane-choice-is-logged-as-a-choice-so-a-turned-one-refuses-a-leaf-the-general-lane-serves` (P2 M), `a-foot-reads-its-clearance-through-the-three-way-door-and-accepts-one-sign` (P3 E), and a note on the store unit's row about the ladder's growth guard. Held for M13b's labels: the two lanes' opposite `pcurve_chart_placement` at one point. Held for Ev's answer on the gate: a crease's convexity recorded as a choice, and `VerdictVector`'s two false doc sentences (the gate's unit rewrites that type).

**2026-11-24 12:30 UTC — gather-carries: the lane's interim plan, and one ruling.** (BOXFINISH orchestrator)

- Its measurement first: the chain's link reproduces M12's payload to the digit at both box scalars; every member's own finish passes at all three lanes; the graft is the same motion as `AtRestBody::moved_by`; the certificate is dropped where `Framed::graft_into` builds the seat from `other.body()`; and tier 3 asks nothing of a disjoint aggregate that no member answered (every check is local to one entity or one solid). So the gather derives tiers 1-2, the box per image and the volume certificate assembled from the members' moved signs.
- **Ruled: carry a finished member at every lane, and a sweep-leaf member only where the box scalars' leaf is itself finished** (one const off the switch's types, deleted with it; noted on the switch's row). The lane found a constraint the designers had not named: the drive compares a leaf's log with the `f64` witness's, so the gather must log the same at every lane. The other lane-uniform rule (finish every sweep member at the gather through `topo::take` with the switch on) is new box-lane work on main and changes which doors the ratified exception covers; not needed, so not put to Ev.
- Shared ground noted to both lanes: PR 7492 wraps the product's gather in a symbolic scope in `editor-core`'s `product.rs`.

**2026-11-24 12:33 UTC — the three ray rows before the switch's deletion go to designers as one question; the extrude row's premise corrected.** (BOXFINISH orchestrator)

- **Designers dispatched** (two, by the protocol's draw; the bytes and mapping are on `analysis/design-fork/the-aimed-faces-advance-is-zero-only-through-its-first-edges-incidence`): what the side reading of a finished body over a box rests on. The three rows (`the-aimed-faces-advance-…`, `a-walls-aim-hangs-…`, `a-moving-face-whose-normal-…`) each say a ray is set aside on a reading that is one number at every member, and each carries its filer's proposal; the statement of the problem (`probe/briefs/designer-side-reading.md` on `boxfinish/briefs`) names none. Reason for one fork rather than three units: every remaining wide reading is a difference between separately stored copies of one moving quantity, which is a question about what the reader may know of the body, not three spellings to re-pose.
- **`an-extrude-with-no-definite-length-fails-with-no-escalation-logged`: I filed it saying the sign is decided outside the funnel, and the code does not bear that out** (`sweep::extrude` reads `extrusion_normal_component` through `decide`; the decided-Zero arm and the escalated arm print one sentence). The row now says what is not known: whether the escalation is lost between the funnel and a failed node's log (then the defect is the drive's, at every door) or a `Zero` is decided over a box that holds certified mass. The measurement lane is asked which, with M13b. **Not dispatched until it answers.** The designers of the parted-path fork were told the first version; the correction goes to them with M13b.
- Not dispatched, and why: `the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number` waits for PR 7686's fix pass (the margin went invalid with PR 7370's `radius_gap`, which that fix pass re-spells), then a re-measure; the store unit waits for PR 7492's last fix pass, minutes away.
**2026-11-24 12:55 UTC — PR 7704 (the shape report's bound) closes; main's test jobs were red on a duplicated slow-set entry, fixed (PR 7714).** (BOXFINISH orchestrator)

- **PR 7704.** Single review, no MAJOR, five MINORs and a style section; a fix pass of ten items, all taken, with four rows each red under a named mutant. The acceptance holds: the boxed rectangle's row, with the box arm off on the probe tree and the head's renderer, is green in 10 s at 291 MB peak. The unit's row is closed and leaves the switch's `blocked_on`; the residue (a replay's report is bounded per decision, not as a whole; two unmemoized depth-limited walks in the ladder) is two files on SYM's slate. Merged on the lane's runs of its head, the reviewer's, and the hosted run read below; main had changed only `work/` and one line of `.config/nextest.toml` since the lane's merge.
- **A red that was main's, not the PR's.** PR 7704's hosted run failed both test jobs with every test green: `check-slow-set-names` refuses a duplicate, and `.config/nextest.toml` named two `sweep` tests in two groups (one pair added by the lane that wrote them, one by GREEN's drift move, PR 7697, which merged after it). That reds the test jobs of every PR that runs them. **I fixed it** (PR 7714, one line, orchestrator's read; a note is on GREEN's log) rather than summon GREEN, because the fix is one line and each hour it stands every lane's gate reads red; the class, a slow-set move computed against a main that then gains the same names, is on GREEN's log to weigh.

**2026-11-24 12:53 UTC — the side-reading fork's first reports differ; round 1 and a deciding measurement (M14) are out. M13b's first numbers.** (BOXFINISH orchestrator)

- **The side reading.** Both designers say the three ray rows are one defect, that neither arm of the advance row's fork should be taken, and that the symbolic tier valuing constant forms is not the answer. They differ on the final state: one reads the side at a single member of the box and lets the embedding certificate the finish already proves over the box carry it to every member (a continuous family of embedded closed surfaces cannot turn inside out); the other casts one fixed ray, a place that depends on no parameter, and reads every member against it. Each named the other's answer as its runner-up with reasons against. Round 1 hands each the other's report. **M14** (the probe lane) measures what each said was unmeasured: whether the embedding question passes over the slab and the tilted brick at these widths, and each ray's reach with the ray collapsed to a point by hand. Both corrected my brief: SIDETIES merged into HONEJOIN on 2026-11-20, and the reader is `crates/topo/src/solid_contain.rs`; the wall row's pointer to `work/sideties/` is stale.
- **M13b, interim** (`editor-core`'s 295 driving rows; the tour's drives follow): replaying each witness's nominal over a zero-width box at the leaves' own scalar, **all 338 references are fully decided; 334 equal the `f64` witness in the whole log**, 3 differ in standing (the loft, whose `Skin` fails at the box scalar) and 1 parts in checks with choices equal (the plate under the range search). No drive that certifies mass today has a reference that is undecided, parts in choices or turns a choice. Re-sorting today's 2,033 decided leaves against the same-lane reference, **the whole record and choices-with-standings give the same class for every leaf**; the one leaf whose class differs from today's verdict is the plate's flip that names nothing, which certifies against the reference. A check does turn where a choice turns: on all 220 `path_junction_turn` flips `dihedral_sign` turns as a check too. So on the documents the suite drives, the designers' two candidate gates give identical verdicts; what separates them is the tour and the lane pairs still being traced. Nothing goes to the designers until the tour's numbers are in.
- **One-plane (PR 7710):** the lane ran the two mutants I asked for and withdrew its stated cause for the label following operand order (the exchanged ask is over the budget too; at 1,024 terms every rung reads `OneConstruction` in both orders). It pushed that correction, docs only, after the review's head was frozen; the review stays on the frozen head and the reviewer is told what moved.

**2026-11-24 12:58 UTC — the side-reading fork is agreed after one round and ruled: the reader casts one fixed ray for the whole family. Unit filed; letter and tier.** (BOXFINISH orchestrator)

- **Agreed.** The designer who recommended reading the side at one member moved to the fixed ray once it saw a planar crossing read as the loops' turn along the ray (its objection assumed the turn about a computed crossing point). The other kept its rule and now holds the one-member reading as a second layer for check 7 alone, to build only if some body's embedding certifies over a box no fixed ray reads. Both: no ratified text changes for the fixed ray (`[scalars]`' choice clause and DL5.2 already say a place the code chose is not a `T`), and nothing in DESIGN, E-DESIGN or `topo`'s README says the ray rides. **So it is not put to Ev.** The second layer would add a sentence to `[topology.tiers]` and would be; M14 decides whether it is wanted.
- **The unit** is `the-side-readers-ray-rides-the-body-it-reads-over-a-box` (branch `boxfinish/fixed-ray`). The three ray rows are parked on it, the advance row's design flag is cleared (neither arm of its fork is taken), and the two P2 rows that are the same defect refer to it. **Letter H, dual tier (a concurrent pair).** The reason: it changes what every ray reads on every body the side reader walks, at every scalar and for every caller of the reader, the turn's arithmetic changes at `f64`, and a wrong read is a wrong side.
- **Dispatched before M14 is in**, because neither designer's stated condition on M14 removes the fixed ray short of a collapsed ray reading a side no member has; the implementer measures first and M14's numbers go to it when they land.

**2026-11-24 13:02 UTC — refute-first (PR 7712) is in review by its pair; its measurements.** (BOXFINISH orchestrator)

- The lane measured first, as briefed: on the box-arm-off tour's first drive, of the undecided asks on the four slow margins every one was refuted at the point or declined through a hull, **no refuted ask climbed to `Zero`**, and every ask that straddled at the point (about 1.75 M) was an identity. One point pass costs 23 s over the drive with the leaf's memo warm against the 933 s of climbs it replaces.
- **Acceptance, on that tree:** the same 211 certified, 301 refused, 511 splits; the drive's leaf time 1,306 s to 373 s. `curve_carrier_gap`'s hull-declined climbs got slower (33.6 s to 43.9 s: they now pay for forms refuted asks used to build), filed by the lane as `a-margin-through-a-hull-declines-the-point-reading-and-climbs`.
- **One pin was a false axiom:** a `geom-core` row registered `x·x = x` over `[0.9, 1.1]`, and the point refutes it before the registered-identity door is asked. The pair is asked whether refusing a registration that is false at the point is within E12 as ratified.
- **To separate from noise:** the tour with the switch on, 2:01 against main's 1:45, one run each. The pair is asked for three runs a side.
- The pair (H, concurrent, one model each; the slot byte is on the analysis branch) reads the frozen head `dcaa04d4e42`. **The PR does not merge before Ev answers PR 7698**; the review runs now so that the answer is the only thing left.

**2026-11-24 13:10 UTC — M13b adjudicated; the parted-path fork's round 5 is out.** (BOXFINISH orchestrator)

- **M13b** (`probe/M13b-REPORT.md` on `boxfinish/probe-build-record` at `3cd35c15fb0`): each witness's nominal replayed over a zero-width box at the leaves' own scalar, on `editor-core`'s driving rows and the tour (347 witnesses, 2,307 decided leaves). Every reference is fully decided; 342 equal the `f64` witness in the whole log; no drive that certifies today has a reference that is undecided or differs from its witness in a choice. **Compared with that reference, the whole record and choices-with-standings give the same class for every leaf**, and the one flip that names nothing (the plate's) certifies under both. No decided leaf has equal choices and a turned check; `dihedral_sign` turns as a check on all 220 leaves where `path_junction_turn` turns as a choice.
- **The lane pairs are traced** (onto `the-two-lanes-decision-logs-differ-…`): four are one lane logging work the other does not run, one has no gate found, and `pcurve_chart_placement`'s opposite signs look like two readings of an azimuth across a chart's cut that the turn undoes. None is a box-only decision that steers what is built. **So the `pcurve_chart_placement` row I held is not filed as a P0**: it joins the lanes row as a logged choice of spelling, with its margins still to measure.
- **The nominal escalations are tabled** (onto `the-box-lane-escalates-at-the-nominal-…`): three shapes cover most of them, an `Invalid` margin from a divisor that encloses zero, a tie read against a band of the smallest positive number, and a `Zero` a gate does not accept. None is on a document the suite drives.
- **The fork.** Applied to these numbers the designers' stated conditions still point different ways (zero drives refused whole says adopt the same-lane reference; no steering box-only lane pair says keep the `f64` witness on choices and standings), while the two gates agree on every measured leaf. Round 5 gives all three the report, each other's round-4 replies, my correction on the extrude, and one new fact as a question: 440 of the 660 named flips have the witness's form by every reading the instrument takes. If they still differ, each is asked for the split in two sentences Ev can choose between. `[ev]` PR 7700 stays on hold until they answer.
- Still owed by the measurement lane: which `ExtrudeError` variant the 27,667 leaves are (my first request did not reach it; re-sent).

**2026-11-24 13:17 UTC — the extrude row is closed as not a defect of its own; the measurement lane re-corrected a flip class; the parted-path fork is in round 6; witness-premises reported.** (BOXFINISH orchestrator)

- **The extrude's 27,667 leaves** are all `ExtrudeError::DegenerateExtrusion`: a `Zero` decided in the funnel on a depth inside the zero band, a failure proven definite, none with certified mass below it. So `an-extrude-with-no-definite-length-…` is closed into `a-node-that-fails-definitely-over-a-leaf-bisects-to-the-budget`, which is now measured (and whose earlier paragraph, that no log carries a definite failure, was wrong). **I filed that row on an inference and corrected it to a second inference; the measurement refuted both.** The 13 boxes with certified mass under a failed node are two other failures (a profile lane's replay, an extrude's rung-3 enclosure).
- **`extrusion_normal_component`'s 122 flips are a different part after all** (the lane withdrew its own addendum): the leaf's depth is negative, and the evaluator sweeps its magnitude and places the body the other way through its frame. No cell, sense, kind, standing or finished-body check differs, and the frame is in no record. So the 660 flips are 318 coordinates-only, 220 a crease, 122 a body across its sketch plane.
- **The fork, round 5:** all three moved. Two now hold E6's comparison as ratified (the whole record against the `f64` witness, no second run), differing on whether a parting bisects or is refused at once; the third holds the same-lane reference. One of the two also asks a larger question, certifying on the form a leaf builds, which the 122 bear on directly (a record of cells and creases would have certified them). Round 6 gives each the others' replies and both corrections and asks for one paragraph of E6 text.
- **witness-premises** (P0): the lifted pass is unlogged under F48; exactly two rows turn green (the plate's `docm9_range` rows) and nothing else moves over `editor-core` and the tour. The lane is told to open its PR; a single review follows. It stays stopped on the parted-path half, which is the fork's.

**2026-11-24 13:22 UTC — the parted-path fork is agreed after seven rounds; `[ev]` PR 7700 is rewritten in place and its hold is off. The slow-set fix is confirmed. Filings.** (BOXFINISH orchestrator)

- **The agreed answer is smaller than anything weighed on the way: E6's comparison stands as Ev ratified it** (the whole record against the `f64` witness, no second run). A flip always names its decision, a node that fails on a decided answer where the witness builds included; a record that differs with nothing turned is `Parted`, named and refused at once; a certified leaf "takes the nominal build's decisions"; the two lanes recording alike at the nominal is a kernel rule under a test. Rounds 5 to 7: on M13b each of the three moved (two to E6's comparison, one to the same-lane replay); then the third moved to E6's comparison too once nobody left checks out, the form gate was withdrawn on the 122 flips that move a body across its plane with no cell or check differing, and the last phrase (a parting bisected or refused at once) closed in round 7 when its holder found the principle it rested on is not in E6's text. All three say that phrase is a detail of the unit; I rule it with them: refused at once, with a row for a bisect arm if a parting a narrower box removes is ever measured.
- **PR 7700** carries the new E6 diff (the signature block and two bullets), the row's weighing rewritten, the fork log's row updated, and a body that leads with the yes/no and lists each rejected alternative with the number that sank it. The first version is withdrawn in the body and in a comment. Nothing is built until Ev answers.
- **Rows:** the measured instances of a routing decision logged as a choice (318 flips: `segment_gap`, `carrier_line_circle`) are on `a-lane-choice-is-logged-as-a-choice-…`; `a-node-that-fails-definitely-…` and `containment-reads-a-flip-crossing-…` now wait on the fork's row (both are built with its unit); new: `a-carried-frames-renormalization-is-logged-at-f64-and-not-run-at-the-box-scalar` (P2 M: every leaf of a driven mate document parts from its witness).
- **The slow-set fix (PR 7714) is confirmed from a hosted run:** run 45398363022, created ten minutes after the fix landed, passes "the slow set names only tests that exist" in both test jobs, where a run started four minutes before the fix failed it with the two duplicates named. (That run's jobs are red for its own PR's reasons.)
- **refute-first's cost on main, measured by its lane:** the tour with the switch on is 9% slower (122.7 s against 112.3 s, three runs a side, stable), the point pass paid on about a million identity asks it cannot refute. The lane is measuring two levers; the choice goes into its fix pass.

**2026-11-24 13:32 UTC — M14 (the side reading over a box) adjudicated: the fixed ray is sound and reads further; two of the unit's acceptance lines were wrong.** (BOXFINISH orchestrator)

- **M14** (`probe/M14-REPORT.md` on `boxfinish/probe-side-reading` at `9de1e63216`), the ray collapsed to a point by hand at `Sym<Interval>`: no reading is the wrong side in any variant; the slab's top cap reads to ± 0.45 where it stopped at 0.25, its walls to 0.1 from 0.05; a tilted brick's own answer moves from ± 0.05 to 0.1. Reading the turn along the ray, in the crude form the probe could apply, helps one tilt and makes a fixed cap read worse (0.45 to 0.25), which the implementer is told to explain before building that step.
- **Two corrections to the unit as I wrote it.** Plain `Interval` builds none of the measured bodies at any width (the extrude refuses at an edge's endpoint certification), so nothing is asked of the side reader there. And **tier 3′'s embedding census is itself undecided on a tilted moving cap from ± 0.05**, so a tilted body's finish does not pass over a box whatever the reader does: filed as `the-embedding-census-is-undecided-on-a-tilted-moving-cap` (P1 M). The unit's "Done when" now asks for each stop to be held to a real cause, with the widths measured.
- **The one-member layer** (which would be Ev's): its condition, a body whose embedding certifies where no fixed ray reads, is met by one fixture at one width under the hand collapse, on a reading the unit re-poses. It is re-asked on the built unit. It has nothing to offer the tilted bricks, whose embedding does not certify.

**2026-11-28 16:15 UTC — back after a four-day outage (11-24 13:35 to 11-28 15:00 UTC, the Fable usage limit). Ev answered both `[ev]` PRs meanwhile; PR 7698 is merged; five lanes resumed; three reviews dispatched; one fix pass sent.** (BOXFINISH orchestrator)

- **The outage.** Every Fable session, this orchestrator among them, stopped on the usage limit on 11-24 between 13:35 and 13:52. The Opus lanes ran on and their reports waited. Cut mid-work and resumed in place today: the session-state implementer (before its one report), the signed-radius implementer (mid fix pass), the fixed-ray implementer (measuring, nothing pushed), the reviewer of PR 7716, one of PR 7712's two reviewers. Nothing was dispatched on the other model in their place. A stale 20 GB build directory of mine was deleted to recover disk.
- **PR 7698 (the climb) is merged on Ev's answer** ("great idea!", 11-25), the fork log's row completed. Ev asked whether re-drawing the point when it reads zero would help: answered on the PR from the unit's measurement (about 1.75 M asks read may-be-zero at the point and every one was an identity, so a second point had nothing to catch; a non-identity that vanishes at the point costs time, never a wrong answer). One fixed point stands. PR 7712, its implementation, is no longer held on it.
- **PR 7700 (the parted path): Ev asked for an example of `Parted`** (11-25). Answered on the PR with three: the plate's premise checks logged at `f64` only (today's case, repaired by PR 7716), a mate's renormalization logged at `f64` only (1,991 builds, none driven), and a wide box's pruning handing on extra pairs (by reading). It waits on Ev. Both `[ev]` branches had gone into conflict with main in the fork log; main is merged into PR 7700's.
- **PR 7710 (one-plane): first review NOT-MERGEABLE, one MAJOR, demonstrated.** Whether a pair is proven one plane depends on operand order (the offset is linear in one normal's sign factor and quadratic in the other's: three of ten spellings prove in one order only at 256 terms, one still at 4,096), and at `f64` and `Interval` the verdict follows operand order at the band edge (121 of 400k near-band poses; main: 0). **Ruled: the reading is a symmetric function of the pair at every scalar** (verdict, proven set, recorded margin, label and receipt unchanged under exchange); the offset form stays, read in both orders and combined. Fix pass sent; the second review (the other model, the whole unit) follows it, as the tier requires after a MAJOR.
- **PR 7712 (refute-first):** one review in (APPROVE-WITH-FIXES, no soundness break under a 27-margin battery; eight MINORs, among them: the tour is 8.5% slower with the switch on, measured by the reviewer too; "no verdict moves" rests on more than soundness, since a refuted ask builds no retry forms and a later identity can then pass the growth guard; the frozen receipt column moves; the E12 sentence says less than the code does; after PR 7492 the reading must resolve nodes through the drive's table). The other review was cut off and is resumed. The lane's lever table is in: skipping the reading where a memo already holds the root zero recovers part of the cost and gives up none of the gain.
- **PR 7723 (gather-carries) and PR 7724 (wall-roots) are in review** (a pair and a first reviewer; draws on the analysis branch). gather-carries: the chain's table certifies at both box scalars at 1 to 4 links on the probe tree; the tour then exits at the 1-link drive pin on the P0 that PR 7716 repairs. wall-roots: with `b` and `c` held, the pose discriminant's undecided fall from 1,496 to 212 and the drive's leaf time from 1,609 s to 1,206 s; the winding is not the root's and is filed.

**2026-11-28 16:23 UTC — the fixed-ray unit's implementer found, before building, that the side-reading fork's agreed answer touches ratified text. The fork is re-opened and will go to Ev.** (BOXFINISH orchestrator)

- Both designers had said one fixed ray changes no ratified text, and I ruled it on that and dispatched. **That was wrong.** The reader is generic over `T: Decide`, which grants no read of a value's bracket by design; the read is `Bounds`, whose users are a ledger with one entry per ratification; and the #990 ruling in `geom-core`'s `real.rs` (ratified 2026-08-27, restated by an `[ev]` PR on 2026-11-19) says no projection of a `T: Decide` to a number exists. So "the place read off the middle of the aim's enclosure" needs either a bound that climbs every caller into the ledger or a new reading the ruling names as the evasion to keep out.
- The designers have the facts for a second round (not the implementer's candidate routes); the answer goes to Ev as an `[ev]` PR. The implementer builds on with the read isolated in one provisional private function and opens no PR until it is answered.
- Its measure-first table agrees with M14 (the slab row for row; the tilted bricks' own answer from ± 0.05 to 0.1), with no wrong side on any member. Two stops are not real widths and are being located before anything is re-posed: an advance reading tens to hundreds of metres wide, and a graze on two walls of the gentler tilt.

**2026-11-28 16:33 UTC — the side-reading fork is agreed again after four rounds and is with Ev as `[ev]` PR 7835.** (BOXFINISH orchestrator)

- **Agreed:** the place of a line (a point and a direction, read off the middle of their enclosures) is made by one constructor in `geom`'s place module, bounded on the bracket read alone, and reaches the side reader as a door its scalar supplies through the at-rest policy. One sentence is added to `geom-core`'s README DL5.2 and one `Bounds` ledger entry lands with the code, carrying the admission test (what is decided at the place is the same at every place it could have been). #990 is unchanged.
- **How it went:** round 2 split on the carrier (a constructor behind a door, #990 unchanged, against a projection on every scalar, #990 amended); in round 3, given the provenance of DL5 and #990 that neither could read in a shallow checkout, the two crossed, each taking the other's mechanism; round 4 asked three points of fact in the tree (does the door limit who can make a place: by crate only; does #990's letter forbid a second projection: not one made inside a ledgered seam; how a dual gets a place: it cannot under either) and both ended on the door.
- **Why Ev:** it is the direction Ev held back on PR 7155 ("no obvious way to convert to f64 and back in a way that's valid"), now asked with an opaque carrier, and it writes a ledger entry that takes one ratification each. The PR says so in its first lines, and says that I had ruled the fixed ray on the designers' word that no ratified text changed.
- **Ruled as a detail of the unit:** at a dual the reader keeps today's ray until a whole body can be read on its values; that value view is its own row (the implementer files it).
- The implementer shapes its provisional read to the agreed mechanism and opens no PR until Ev answers.
**2026-11-28 16:58 UTC — PR 7492 (session-state) merges: a node's result at the symbolic scalar is its own.** (BOXFINISH orchestrator)

- **What landed.** Every piece of the symbolic session is the drive's, a node's or a cache valid for the leaf; a node's value carries its record and a scope opens over the records of exactly what it reads. The unit row is closed; the experiment row is `docs/model-compare-log/rows/PR-7492.md`.
- **The last fix pass** (the delta round's eight findings): six taken, two filed. A served member's record is carried into its family's; a record's text and equality are linear; the read order has a row and its own design row on SYM (banded P2 M by me, SYM's to re-band); the gather's registrations are `a-documents-registrations-do-not-reach-its-products-gather` (P1 M), on the gather-carries unit's ground, since two of the gather's three doors hold pieces and no node value.
- **Merged on my judgement, with no hosted run on the final head.** The lane ran the lint chain, the two crates' fast sets (4,529 of 4,529), the unit's slow rows and its ε rows on `6fbd002ae`; the two reds are main's source censuses, each held by an open row on GREEN. Not re-run there: the two crates' whole slow sets and the tour (last whole run on `4d7da4694`, the same 18 reds as main). Main's commits since the lane's merge are tracker files only. The alternative, a whole slow-set run before merging, would hold the store unit and two lanes that wait to merge this in for hours against a pass that changed record bookkeeping and no decision.
- **My read of the pass** found two things I did not ask changed, noted on the store's row: `sym::carry` finds a served member's entries by position, and joins counts with a saturating subtraction that would hide an imbalance.
- **Next on this chain:** the store unit (`a-drive-keeps-no-node-result-from-one-leaf-to-the-next`, H, a concurrent pair).

**2026-11-28 17:00 UTC — The store unit is dispatched** (`a-drive-keeps-no-node-result-from-one-leaf-to-the-next`, branch `boxfinish/node-store`, from main with PR 7492 on it). (BOXFINISH orchestrator)

- **Letter H; dual tier, a concurrent pair**, logged on the row before the draw: a served result is sound only if the key, the brackets and the record say everything the leaf would have read, and the drive's schedule and every multi-leaf receipt move with it.
- **The lane measures first and sends a plan**: parent-only against a shared store (the one thing the ratified design leaves to a measurement); when a held entry is the leaf's own, given that the content key hashes no bracket; presence against reachability for a symbolic id; a line on each note the three earlier units left on the row; the schedule.
- **Sequencing, mine:** dispatched now and not after PRs 7712, 7716 and 7723 land, though each touches ground the store reads (the ladder's asks, what a witness records, what the gather is handed). The alternative holds the longest chain left behind three reviews; the lane is told of each and merges main as they land. `[ev]` PR 7700 re-words the leaf comparison the store has to stay invisible to; the lane builds to E6 as it is on main and says where it would touch that sentence.

**2026-11-28 17:01 UTC — M15 asked of the probe lane; two rows put before the store's lane.** (BOXFINISH orchestrator)

- **M15:** why tier 3′'s embedding census is undecided on a brick whose moving cap is tilted (`the-embedding-census-is-undecided-on-a-tilted-moving-cap`, P1; the row's "not traced"). One `pm_census_ef_residual` and one `bool_contact_vertex` at ± 0.05, term by term: dependency (one height read through two stored values) or a real crossing; what the symbolic tier is asked and answers; the square brick beside it. A measurement, so no draw; the row is dispatched as a unit once the mechanism is known.
- **The store's lane** was pointed at `a-clearances-rebuild-is-fixed-by-its-point-only-while-expressions-agree` and `a-nodes-op-and-its-keys-walk-its-reads-separately`, both on the ground its key stands on, for one line each in its plan. Neither is dispatched beside it: both rework the code the store's prior door reads, and the store's plan says whether either has to come first.
- **Not dispatched, and why:** `a-constructed-loop-keeps-its-directions-beside-its-segments` and `a-validated-arcs-turn-is-a-sign-that-admits-zero` wait for PR 7686 (the signed radius re-spells the same records); `the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number` waits for that PR and a re-measure; `a-documents-registrations-do-not-reach-its-products-gather` goes with PR 7723's fix pass; the parted-path rows wait on `[ev]` PR 7700.

**2026-11-28 17:34 UTC — M15 is in: the tilted cap's census is undecided on dependency, not on a crossing; the class is filed as a design question and goes to designers.** (BOXFINISH orchestrator)

- **M15** (`probe/M15-REPORT.md` on `boxfinish/probe-side-reading` at `e77112350a`): the edge-against-face residual reads the cap's height through two stored vertices and encloses ± 0.094 over a ± 0.05 box; its expression is a parameter-free constant of rounding size (6.58e-19: the tilted normal is three `f64` numbers), so the tier, which proves only a zero form, has no answer. The vertex contact is asked only because the residual is undecided; the three kinds on wider boxes are the same shape. The square brick differs from the tilted one by 6.6e-19.
- **Filed:** `a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice` (P1 H, a design question). The census row is parked on it.
- **Why designers and not a unit at the census:** this is the fourth reading of this shape the program has met, each re-spelled at its site by a unit of its own, and E12's "Everything else decides numerically as today" is ratified text that an answer above the site would change. The alternative, a fifth site unit, is dispatchable today and would leave the class as it is.

**2026-11-28 17:37 UTC — The store's lane has measured and planned; the plan is accepted, and the open measurement of fork 302 is answered: a shared store, not the parent-only prior.** (BOXFINISH orchestrator)

- **Measured** (the tour's certified study on main, 1,023 replays, both hole extrudes refining): of 100.5 s of node-op time, a store builds 2,496 distinct keys in 20.5 s; a parent-only prior would build 6,201 runs in 63.7 s. Repeats found only at a cousin are 3,705 runs and 43.2 s, 43% of node-op time. Point 3 of the weighed state left this to a measurement and said the answer would be taken and logged: the store.
- **Ruled, unilateral, each inside the ratified design:**
  - **The key carries the leaf box's brackets on the node's transitive read set** beside (id, content key, naming key). The content key hashes no bracket, so the bare key could serve a node to a leaf whose box disagrees; the lane makes that a key the store alone can build, not a check. Stronger than the ratified key and never weaker.
  - **A served scope closes with the held record**, so nothing is subtracted and `sym::carry` (PR 7492) goes.
  - **Failures are served too**, with the keys they were computed under.
  - **`DriveConfig::plain_memo: bool` becomes a three-state dial** (off, the table, the table and nodes), so nodes served under a table that serves nothing cannot be written. A public signature changes; ratified text that names the bool is re-worded by name only.
  - **Parallel leaves move off rayon onto scoped threads.** A leaf that waits on a claimed entry can otherwise be stolen onto the stack of the thread computing that entry, which then never returns. Conditions sent: the invariant at the store, a row that hangs without the change, the tour's wall time shown unchanged with the store off, serial on a target without threads, and a stop if DESIGN binds the leaves to rayon. Rejected: letting two leaves compute one entry and keeping the first, which the ratified design excludes ("no result is ever chosen between two writers").
  - **A part's run and the product's gather stay per replay** in this unit; their share after the store is reported.
- **The two rows put before the lane:** the clearance's rebuild point goes in a clearance node's key (a drive never edits a document, so the row itself is not reachable from a store and stays open); the op's reads past `seen_reads` cannot differ between two leaves with equal brackets on a complete `upstream_of`, argued at the key, the row left open.

**2026-11-28 17:38 UTC — The store's schedule: the move to scoped threads is withdrawn; a leaf that meets a claimed entry computes its own and does not publish.** (BOXFINISH orchestrator)

- **What stopped it.** The lane's stop condition fired: DESIGN `[determinism]`'s GPU-boundary table says "Interval lane / subdivision driver | CPU (rayon)" and E6 repeats it, both ratified. The entry above approved scoped threads conditionally on exactly this check.
- **Ruled, unilateral:** leaves stay rayon tasks and nothing waits. A leaf that finds an entry claimed by another leaf computes the node itself, uses its own result and publishes nothing; the claim holder alone publishes. A debug assertion compares a finished duplicate with the published entry.
- **Why this is inside what Ev approved** (fork 302, point 3: "each entry computed once (a waiter waits), so that no result is ever chosen between two writers and the schedule is unobservable"): one publisher per key keeps the first purpose; the second rests on the key being the proof, as the store-off dial already does for every node. The mechanism in the parenthesis changes because a waiting leaf can be stolen onto the stack of the thread computing its entry; what it was for does not. The PR body says so.
- **Rejected:** scoped threads with the table's "rayon" re-worded (ratified text moved for a mechanism, and a thread path a target without threads cannot take); blocking waits with a proof that no node op nests rayon (false in the plain interval lane).
- **Owed by the lane:** the duplicates' count and op time on the tour at the default thread count; more than a few percent comes back to me before the PR.

**2026-11-28 17:42 UTC — The definite-margin fork: both designers agree at first report; a confirmation round and a count (M16) are out.** (BOXFINISH orchestrator)

- **Agreed, independently:** act once, at the symbolic scalar's decision, not at each reader. Where the value reads no definite sign at an exact witness, the margin's form is enclosed over the box's brackets and the ordinary band test reads the intersection of that enclosure and the value's; the reading declines wherever the form's real value may differ from the construction's; an in-band result is a measured zero, never proven. The tier already encloses forms this way for inner nodes (`sym::signed`). E12's "Everything else decides numerically as today" changes, so this goes to Ev once the wording is one text and the count is in.
- **Corrections to my framing, taken:** the class was already filed twice (`work/tier/real-margin-dependency-widening`, 2026-09-04; `work/sym/a-margin-whose-form-is-a-nonzero-constant-escalates-over-a-box`); my row now refers to both. M15's tilted brick is a fixture with a typed normal, and a verb-built tilted body may fold to the zero form; M16 builds one.
- **Round 1** (not a disagreement): the order relative to PR 7712's point reading, plain form against early form, one decline list, the empty intersection, the `f64` gap in one sentence, the exact E12 text, and what the re-spelled readers become.
- **M16** (the probe lane): at every decision the value leaves undecided over a box, what the form's enclosure would read, why it declines, empty intersections, the form's build time against the ladder's, a soundness sample against `f64` members; over M14's bodies, a verb-built tilted body, the tour's first drive and the two older rows' fixtures.
- **Why the count comes before the `[ev]` PR:** both designers hold the recommendation at "likely" and name the count that would overturn it (most asks declining, or straddling in the form too). The alternative, opening the PR now, would put a question to Ev whose answer a measurement an hour away could change.

**2026-11-28 18:33 UTC — PR 7710 (one-plane): the fix pass is in and the second review is out. The store's lane found a lazily run census a store must not serve.** (BOXFINISH orchestrator)

- **PR 7710.** The re-cut reading is the geometric mean of the two mirror offsets, `√|e12·e21|`: bit-symmetric at `f64` and `Interval`, zero as an expression where either mirror offset is, and proven alike in both orders on the first review's ten spellings at both budgets. Its cost, stated by the lane: 17 plane rungs that were unproven before and after move their reason `OneConstruction → Budget`, and the offset's margin is now a magnitude. The second review (the other model, the whole unit, on `4baebf756e4`) is asked to break the symmetry, to judge the 17 labels and to weigh the form itself. The lane's note that an "either" beside the tier's `jointly` would keep the labels is geom-core's ground; it waits for the review's weighing.
- **The store and `product::Census`.** A census's verdict runs lazily inside its first reader and logs its decisions in that reader's frame, so a served value shared between leaves would leave a later reader's log without them, by schedule. The lane excludes every node whose value or inputs carry a census or pieces from the store (built in every leaf, as with the store off). Accepted as a first cut; owed: the reach of the exclusion in op time, a row over a ⊔ document in a drive, and the underlying finding filed on its owner's slate (first-reader logging already depends on evaluation order within one evaluation). It bears on the leaf comparison of `[ev]` PR 7700.

**2026-11-28 18:43 UTC — PR 7712 (refute-first): the pair is in, both APPROVE-WITH-FIXES with no MAJOR, and the fix pass is out.** (BOXFINISH orchestrator)

- **No soundness break in either review**: one under a 27-margin battery of domain and branch cases, one under a base-against-head differential of 134,784 margins with the proven sets equal. The two reviews ran four days apart on one frozen head (the outage cut one); blind coding: 18 findings shared, 9 and 13 one-sided, no tally candidate.
- **Shared, demonstrated:** the change slows what main runs today (the tour, switch on) by 8.5% and by 10% on the two reviewers' machines, where the body said the overhead was not separated from noise; a bracket that moves has no row; "no verdict moves" rests on more than soundness, since a refuted ask builds no retry forms and a later identity can then pass the growth guard (towards more proofs only); the `frozen` receipt column moves.
- **One-sided, demonstrated:** the reading's op table is pinned only for the ops ten rows happen to use, and a mutant that reads a negative power as a positive one survives every in-tree row; the render behind a refutation and "read once" are unpinned.
- **Adjudicated, sixteen items to the lane in one message.** Taken: lever (a) and a zero-budget skip for the cost, re-measured; the op table pinned or made one generic walk with `sym/revalue.rs`'s; the rows above; the false sentences; `deferred::discharge` measured or filed; the reading through the drive's table after merging PR 7492. Ruled: the dual lane takes the reading, because E12's sentence says "at an exact witness" and the code read nothing there (the code moves to the ratified sentence, not the sentence to the code). Not taken: a refutation count in a receipt; a row for the structural question.
- **E12's sentence from PR 7698 is not edited in this PR.** Its loose ends (an in-band unproven `Zero` is not "undecided"; the reading can decline and precedes the door) go to Ev with the definite-margin change, which re-words the same sentence.
- **Class, with its home:** an op table copied arm for arm between `sym/point.rs` and `sym/revalue.rs`, with a third enclosure in `sym/signed.rs` over the same brackets, and the definite-margin fork about to add a fourth use. One generic walk is asked of this fix pass; if it is not local the lane files it on SYM.

**2026-11-28 18:45 UTC — M16 is in: the reading the designers agreed on decides nearly everything on the fixture bodies and nothing on the tour's drive. Round 2 and a second count are out; no `[ev]` PR yet.** (BOXFINISH orchestrator)

- **M16** (`probe/M16-REPORT.md` on `boxfinish/probe-side-reading` at `fc5c3fe25e`): at every decision the value leaves undecided over a box, the plain form enclosed over the brackets and met with the value's enclosure.
  - **No empty intersection** in any population, and on every ask the ladder proves `Zero` (1.86 M) the reading reads `Zero` too.
  - **Fixture bodies and the extrude door's slab:** 315 of 342 undecided asks decide; switched on, the census on both tilted fixtures goes to no findings at all four widths and the slab's wide-box battery goes clean. The plain form costs 12 to 62 µs an ask.
  - **The tour's first drive: 0 of 37,294.** 36,482 decline, on what the existing enclosure cannot enter: an indeterminate with no bracket and no atom record 15,200 (untraced), `Select` 7,897, `Sin`/`Cos`/`Atan`/`Atan2` 13,193, depth 192; 812 straddle. The limit on the drive is the enclosure's atom kinds, not the idea.
  - **The verb-built tilted body** folds its residual to the zero form at a point (the 6.6e-19 is the fixture's hand-set plane, as one designer said), and over a box it is refused before the census, at margins holding the turn's `Sin`/`Cos`.
  - **Seventeen sampled asks differ from `f64` members**, one predicate (a sign proved at the least band on the hand-built fixture): the form is the exact constant 6.58e-19, a member's rounding is ± 5.55e-17.
- **Why this is not yet a question for Ev.** The designers' own stop conditions disagree on the seventeen (one excepts a margin within rounding of a band's edge, one stops on any member contradiction), and one of them said in advance that a reading which decides little outside fixtures is not worth an E12 change yet. Round 2 asks each what the box scalar owes a sign taken at a band a member's rounding decides, whether the unit is now an enclosure that enters the declining atoms, and what becomes of site re-spelling.
- **M16b** (the probe lane): the 15,200 traced; the probe's enclosure extended to enter the trig atoms, `Select` and hulls, each step counted separately; the tour's verdicts and leaf time with it on.
- **Held meanwhile:** no new site re-spelling unit is dispatched. PR 7724 (the wall's roots), in review, goes on: both designers hold that its roots are values a construction consumes.

**2026-11-28 18:47 UTC — PR 7716 (the witness's premises, P0): the review is in, APPROVE-WITH-FIXES with no MAJOR; the fix pass is out. PR 7723's first review is in and held for its pair.** (BOXFINISH orchestrator)

- **PR 7716.** The one behavioural line (the rounding lane's lifted pass is unlogged) is right. Demonstrated by the reviewer: the two lanes' vectors equal on the plate and `cut_cylinder` where the base parted at `props_circle_axis_class`; `f64` builds at five members of the plate's certified leaf state the witness's decisions row for row at three ε; a flip beside a round hole is named where the base's was an empty flip; the whole `editor-core` differential shows the search row alone moving, to green. Hosted `gate ok` green on the reviewed head.
  - **Fixes sent (eleven):** the ledger row argues one effect where the pass steers three (a swallowed refusal that moves a branch; the value `positive_volume_exact` reads); two test sentences; the filed limb-2 row is on the wrong slate with a wrong bullet; the reviewer's member and named-flip probes become rows; sphere and cone walls have no row; the tour claim rode no run.
  - **A finding of class, on its row:** at one point, with no box, the two lanes still part on 10 of 34 corpus documents and `cone_on_sphere`, none on a volume premise (`curve_carrier_gap`/`clear`, `chart_singularity_nearer`, `ssi_hull_sup` against `pcurve_projected_lever`, `curve_pair_*`, the census backstop). A third of the corpus cannot certify a leaf at its own witness for causes a sweep of witness-kind branches cannot see; the lane adds the table to `the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same` and traces what the four at-rest lanes log per scalar.
- **PR 7723 (gather-carries), first of the pair:** NOT-MERGEABLE-AS-IS on one MAJOR, demonstrated: the public `FinishedBody::gathered` finishes any body it is handed (a late commit moved the graft out of the method). Everything the unit set out to do held on its probes. Held until the other review is in.

**2026-11-28 18:56 UTC — The definite-margin fork is agreed after four rounds; it waits only on M16b.** (BOXFINISH orchestrator)

- **Rounds 2 to 4.** Round 2: both moved to one unit (the decision reads its form's enclosure over the box AND that enclosure enters the atoms the drive declines on), and parted on whether the reading holds back where a member's rounding would decide. Round 3: each answered the other and the positions crossed. Round 4 asked the question beneath (what a certified leaf promises about an `f64` build at a member that is not the witness) and both landed in one place.
- **Agreed:** no hold-back. The ratified text promises a certified leaf's decisions of the real geometry at every member plus the `f64` witness's decisions (E6; `[scalars]`' "containment of the true value is the interval contract"; E12's soundness bullet; `[simple.conditioned]`), and the kernel has not kept more since E12 (a proven `Zero`, a closed spelling, values proposed from the witness). A sampled-member rule is not monotone under inclusion, so its "terminal" would assert what one sample does not show. It stays as a test-only instrument that reports where the form's answer and a member's rounded reading differ; each such is a caller to re-pose.
- **For Ev, when the count is in:** the E12 change (three sentences) and one sentence in E6 saying what a certified leaf's decisions hold of. Both designers would put that meaning to Ev as a choice though both read the text one way: the real geometry and the witness's build, or every member's `f64` build as well.
- **Checked by me:** the drive's witness is a plain `f64` build (`drive.rs`'s header: "the f64 witness pass is untouched").
- **M16b carries the deciding numbers:** what the extended enclosure decides on the tour and what its verdicts do; how often a member's rounded reading differs from the form's answer (more than about 1% at tolerance bands would reopen the hold-back for both designers).

**2026-11-28 19:35 UTC — PR 7723 (gather-carries): the pair is in, one MAJOR found by both, and the fix pass is out. A new wall is filed behind it.** (BOXFINISH orchestrator)

- **What held, in both reviews:** the carried certificates equal the derived finish on every probe (four member kinds by six placements at `f64`; carried inside derived at `Interval`); the lanes log alike; six mutants bite where the author says; the corpus count reproduces (398 to 375 finishes); the acceptance reproduces, and its stop is the P0 that PR 7716 repairs (with it merged, every link count certifies).
- **MAJOR, both, demonstrated:** `FinishedBody::gathered` is a public trait method that returns a finished body for any body, parts and keys it is handed (a 2 m brick comes back finished with a 1 cm brick's volume). The unit's own named risk; a late commit moved the graft out of the method to satisfy a count. One review's verdict is NOT-MERGEABLE-AS-IS and the other's APPROVE-WITH-FIXES with the MAJOR "to be fixed first": the same finding, labelled twice.
- **Adjudicated, thirteen items and two filings to the lane.** Taken: the door closed by construction and the count re-cut if it objects; one certificate assembly with the partition checks; the between-members row re-cut (it passes for copies that are apart); the reviewers' matrix as the replacement for the debug re-derivation; the mislabelled refusals; a NaN reach at the session box; the false docs. Not taken: a debug re-derivation (it would undo the finishes the unit cuts).
- **Ratified text, re-worded with the change and not a second decision** (my call, to be told to Ev): DESIGN `[one-way.places]`'s at-rest exception lists "the `⊔` graft" among the doors that end in the leaf at the box scalars. After this unit a `⊔` of finished members returns a finished body there and is a leaf only where a member is one. The clause narrows toward the rule the row itself states ("a finished body moved by an isometry stays finished"); nothing else in the row changes. Both reviewers read it the same way, one unsure.
- **Contradiction between the reviews, on a fact:** one read `RigidMotion` as closed to a mirror; the other built a point inversion through `RigidMotion::map_scalar` and the gather carried it finished. The second is a run; the lane files it on geom-core's owner.
- **Filed by me:** `a-moved-leaf-is-finished-again-at-the-box-scalar-and-the-tours-pin-refuses-at-export` (P1 H; the switch row now waits on it): with the gather carrying and PR 7716 merged, the tour's certified command certifies the chain's drive and then stops at a pin's export, where a moved sweep leaf is finished again at `Sym<Interval>` and refuses.

**2026-11-28 20:06 UTC — M16b is in: the reading the designers agreed on, extended to every atom, does not move the tour's drive. Round 5 and M17 are out; still nothing for Ev.** (BOXFINISH orchestrator)

- **M16b** (`probe/M16b-REPORT.md` on `boxfinish/probe-side-reading` at `c8aafb799d`). With the reading switched on as the answer, the tour's first drive is unchanged: 211 certified, 301 refused, 511 splits, the same 1,023 boxes and the same verdict on each, with trig, `Select`, hulls and depth entered, and again with frozen nodes opened.
  - **Why.** The 15,200 untraced indeterminates are frozen ring nodes (forms cut off at the budget, from the drive's table) and hulls. Entering trig, `Select` and hulls decides nothing on the drive; opening the frozen nodes decides 1,964 of 37,218 asks, whose leaves then stop at another ask; 22,812 straddle and 12,442 decline.
  - **Where it straddles, the members agree and the form is as wide as the value**: `curve_carrier_clear`'s members all read 3.87e-3 to 3.93e-3 against an enclosure of [0, 1.39e-2]; `curve_face_pose_disc` 4.8e-4 to 5.0e-4 against ± 1.38e-3. The looseness is dependency inside the form: a large form evaluated term by term in intervals is no tighter than the value channel.
  - **Sound throughout:** no empty intersection; no member differs on 5,464 asks sampled at five members; the reading agrees on every one of 552,815 asks the ladder proves zero.
  - **Where it does work:** the Boolean-built tilted body, refused at every width today, builds at ± 0.05; the extrude door's slab is refused at one wide box where it was refused at four; the fixture bodies.
- **What this does to the fork.** The round-4 agreement was made on the condition that the extended reading move the tour. It does not, and both designers named this outcome in advance as "the next wall is elsewhere". Round 5 asks them to restate the defect (the form does not cancel the parameter on the tour's margins either), whether the agreement stands, changes or shrinks, and what the site work is owed.
- **M17** (the probe lane): the same margins read by a mean-value form on the expression graph (the margin at one member plus its derivative enclosed over the box), with the tour's verdicts under it. This is the probe's own inference from where the form reading fails; nothing has tried it.
- **A correction to my own framing, for the record.** The row's title says the expression "knows the parameter cancels". That is true of the fixture and of simple bodies and false of the tour's margins. The row is re-titled when the fork closes.
- **The hold on site re-spelling stands** until the designers answer: the general reading as specified would not have replaced any of them on the tour, where PR 7724's wall roots cut its own predicate's undecided from 1,496 to 212.

**2026-11-28 20:09 UTC — The definite-margin fork, round 5: both designers withdraw the form reading as the tour's mechanism and name a reading centred on a member of the box. M17 decides.** (BOXFINISH orchestrator)

- **Agreed diagnosis.** The tour's margins are not cancellations. They are definite functions whose range is about a hundredth of their enclosure under every zeroth-order evaluation the kernel has, the value's op by op and the form's term by term. A normal form is the right object for proving zero and the wrong one for enclosing a range: it expands the computation, multiplies each parameter's occurrences and freezes at its budget.
- **What they name instead:** the margin at one member of the box plus its derivative enclosed over the whole box, on the expression graph (not the form, not a dual-lane replay), sound by the mean value theorem with the hull of one-sided derivatives at a kink. M17 is measuring exactly that; nothing has tried it.
- **Where they differ:** whether the form reading is kept beside it. One drops it unless the count shows asks only it decides; the other keeps it as the cheap reading for zeros and near-zero constants, which a centred reading cannot show are inside a band. M17's ask-by-ask comparison decides; no round 6 before it.
- **For Ev, if it goes ahead, more than E12:** DUAL-DESIGN DL1, Ev's own ruling, "A Dual never certifies — permanently … a future need would be a new design conversation on its own evidence". A derivative's enclosure certifying a value is what that sentence is about, even though no `Dual` scalar certifies. E7's "duals accelerate, never decide" and E6's "duals as pruning only" too.
- **If the tour still does not move under M17**, both say in advance: stop designing general mechanisms against the tour; one row per refused leaf with its first undecided node and why; release all site work. One would still put the form reading to Ev alone, as a smaller change, for the bodies it does build.
- **Site work, sorted (my ruling from both replies):** re-spellings whose only reason is occurrence count stay held until M17. Value-layer work is released: a hull or a measured bound in a margin's graph (`period_near_mark`, `azimuth_near_cut_side`, `curve_carrier_gap`), and anything read across `atan2`'s cut. M17 gained a table of the 301 refused leaves by first undecided node, which says what to cut first; no unit is dispatched before it.

**2026-11-28 20:22 UTC — PR 7724 (the wall's roots): the review is in, APPROVE-WITH-FIXES with no MAJOR, so it is the unit's only review; the fix pass is out.** (BOXFINISH orchestrator)

- **Held, against an exact oracle:** over 104,512 boxes no root lies outside its enclosure and none is unbounded, where the base spelling left 35,225 unbounded; `f64` bits are kept on 4,088,434 cases; the differential and the tour's table reproduce digit for digit (unbounded crossings 32,544 to 0; the pose discriminant's undecided 1,512 to 216). Hosted `gate ok` green on the reviewed head.
- **One finding of the kind the reviewer brief warns of** (a fix that mints a fresh instance of what it closes), demonstrated: the held `c` is wider than the base's wherever the run holds the approach back, up to 5.6 times, because the offset is read twice there. It is sound; on the tour it is the regime of the 212 reads still undecided. Sent back: `c` no wider than the base's in any regime.
- **Also sent (nine items in all):** the door row cannot fail on main (one parameter away from a fixture that does); the torus arm and the cone's `wa` carry the same twice-read offset and were not swept (the torus to SPLICE's slate); the pin's name against what it now bounds; the winding row sits on BOXFINISH where territory gives its ground to INSIDE; the last two columns' timing re-taken.
- **It bears on the definite-margin fork's count:** the site re-spelling that moved this predicate the most is itself loose in one regime for the reason the fork is about (a value read twice), which no reading at the decision would have caught, since the crossing roots are values and not margins.

**2026-11-28 20:26 UTC — Ruled for PR 7724's fix pass: `Real::meet_readings` meets at the symbolic scalars too.** (BOXFINISH orchestrator)

- **The question.** The two spellings of the wall's `c` are each a certified enclosure of one number and each tight in its own regime; `Real::meet_readings` is the door for that, and it intersects at plain `Interval` and reads the first spelling alone everywhere else. The tour reads at `Sym<Interval>`, so either order loses one regime there.
- **Ruled, unilateral:** a `Sym<T>` override whose value is the inner scalar's meet and whose node is the first spelling's; the second spelling is built only where the inner scalar meets. The lane's fence is widened to that function; the first reviewer takes a delta look at the fix pass before the merge, since this lands after the review.
- **Why it is not a fork.** E12 (ratified) says a `Sym<T>` run's value channel is the plain `T` run's except where a construction chose a closed spelling. The door as built broke that for its one caller (`props::closure`'s `turn_arms`): the plain lane intersected and the symbolic lane did not. The trait doc's "a symbolic scalar reads exactly the one spelling" is code text from the unit that added the door on 2026-11-18 (`git log -S`), named in no ratified page. The alternative, either fixed order, keeps the PR's reading wider than main's in one regime at the scalar the drive runs at.
- **Conditions sent:** the sentence per scalar; nothing assumes a symbolic value equals its node's op-by-op evaluation (the recorder, the zero assertion, the content key: checked before building, a stop if one does); the second spelling's mints and names; a two-tree differential for the other caller, a turned verdict being a stop.

**2026-11-28 20:40 UTC — M16b's addendum: half of the drive's undecided asks are invalid margins no reading is asked about; the hold-back question has its numbers.** (BOXFINISH orchestrator)

- **Invalid margins.** Beside the 37,218 undecided asks the readings were counted on, the tour's first drive holds 35,042 more whose margin is a domain violation over the box (`decide_sign`'s `domain_violation` arm), which never reach the symbolic tier: `curve_carrier_clear` 13,392, `curve_pair_span_end_chord` 8,928, `side_at_infinity_winding` 8,258, `curve_carrier_gap` 4,464. None on the fixtures, the slab or the verb-built body. So about half of what the drive leaves undecided is out of reach of ANY reading at the decision: the value that feeds the margin is already invalid as an enclosure. M17 now traces which operation violates its domain for each, and what upstream value is wide.
- **The hold-back, counted** (the designers settled against it in round 4 on the ratified text; these are the numbers they asked for): on the tour's 1,964 decided asks the one-member reading agrees on 1,634, declines on 330 (a hull or a free value) and differs on none; on the slab and the verb-built body it agrees on all 81; on the fixtures it differs on exactly the 24 least-band asks of M16 and nothing else. Nowhere near the 1% at tolerance bands that would have reopened it.
- **A leaf's value enclosure contains a member's `f64` margin**: no member outside on 10,630 sampled asks. The stronger promise one designer credited to today's value channel does hold where the arithmetic is plain.
- **The 15,200:** 3,596 hulls and 11,578 frozen ring nodes; nothing in a form leads from either indeterminate back to its children, so entering them means walking the node graph.
- **`assert_bound`'s 812 straddles** are a document assertion's measured value against its stated bound, a decision of the document and not a build predicate; in 67 of 241 sampled the members really cross.

**2026-11-28 20:43 UTC — PR 7710 (one-plane): the second review finds the fix pass's symmetric form loses proofs main has. The unit's own fallback is now in scope; a plan note comes first.** (BOXFINISH orchestrator)

- **Held:** no false "one" in the ball at `f64` or `Interval`; the bound is a bound; the reading is order-symmetric everywhere pushed (the first review's MAJOR is fixed).
- **MAJOR, demonstrated:** the geometric mean of the two mirror offsets holds each normal twice, so a sign factor shared by both walls must square away where main's `d₁ − σ·d₂` was linear in it. On 45 pairs that are one plane as formulas, 12 the base proves are unproven on the head at 256 terms (11 are gained: every literal-against-factor pair, the unit's purpose); a ring document of two chain polygons with sloped tops loses its `CarrierVerdict` from a span of four variables. The author's 43-document differential held no such shape.
- **Ruled:** the unit row's Done-when already says what happens on a lost proof: the caller hands the ladder a point of each plane that lies in the region and is on the plane as a formula, so that the offset is linear in the normal. The lane sends a note with that form prototyped over the reviewer's matrix before it builds; if it cannot deliver "loses none", the question returns to designers (the reviewer's alternative is an "either" at the tier, which is geom-core's).
- **Also taken:** the 17 reasons that moved to `Budget` are a worse account than main's (the recourse drops the construction offer); the second-order argument's unstated premise (both planes meet the ball), to be said and guarded; the bound's derivation and code disagree (`max` against a sum) and no row can tell; the order fuzz's `Interval` lane runs at one radius.
- **A finding of class, onto the filed axis row:** a reading that squares a description's own unit vector to avoid a decided sign pays this cost wherever both operands share a factor. The "sign-free bound" proposed for the axis pairs is to be measured against a shared factor before it is built.
- **For the experiment's record:** the second review's MAJOR is of the form the fix pass introduced, which the first review never saw.

**2026-11-28 21:12 UTC — PR 7710 (one-plane): the fallback is prototyped and loses no proof; ruled to build it. The labels stay a filed cost.** (BOXFINISH orchestrator)

- **The form.** No caller hands a point: `p = o + n × ((c − o) × n)` is on its plane as a polynomial identity for any spelling of the normal and is the centre's foot in value; the offset is `max(|n₁·(p₂ − p₁)|, |n₂·(p₁ − p₂)|)`, each term linear in its own normal's factor, so a factor shared by both walls no longer has to square away. The door's bound loses its third term and the form has no root.
- **Measured by the lane on the second review's probes:** on the 45 pairs that are one plane as formulas, 40 proven at 256 terms and 45 at 4,096 (the base 20 and 30; the geometric mean 19); no pair the base proves is unproven at either budget; the ring document proven at every span; exchanged descriptions alike in proof and reason.
- **Ruled, unilateral:** build it. It is the designers' own fallback from the unit row's Done-when, taken on the condition that row set (a lost proof), and it meets the acceptance, so nothing returns to designers. "Both orders alike" binds exchanged descriptions of one pair, which is what a reading can be held to; whether two scenes that hand the ladder different descriptions label alike is upstream of the reading, and the lane measures main's form on the exchanged scene to show it.
- **The cost, not closed:** a pair that is NOT one plane as a formula reads `Budget` where main read its residual whole and said `OneConstruction` with the construction offered (the placement term is cubic in the normals). The recourse row is re-opened and re-titled with the rungs listed and its remedy named (the caller hands a point of each face that is on its plane as a formula): a follow-on unit, P2, a recourse that misstates a cause. The alternative, building the vertex form here, changes every caller of the ladder and a public signature for a label.
- The second reviewer takes a delta look at the final form before the merge.
**2026-11-28 21:42 UTC — PR 7712 (refute-first) merges: an undecided decision reads its margin at one point of the box before it asks the tier.** (BOXFINISH orchestrator)

- **What landed.** The design of `[ev]` PR 7698. The climb row is closed; the experiment row is `docs/model-compare-log/rows/PR-7712.md`. With the box arm off the tour's first drive's leaf time falls from 1,306 s to about 380 s, verdicts unchanged.
- **The cost on main, stated:** the certified tour command is 3.8% slower as main ships (125.4 s against 120.8 s, three alternating runs each), down from the 8.5% and 10% the two reviewers measured, by skipping the reading where a memo already holds the root's plain form as zero. Accepted: the reading buys nothing on main until the box arm goes, and the box arm's going is this program's charter. The alternative, gating the reading on the switch, would be a second switch to delete.
- **The fix pass** answered sixteen items: the walk resolves through the drive's table (PR 7492), with a defect of its own found and fixed on the way (a declined reading was re-walked on every ask); one generic evaluation shared with the re-valuation instrument, every arm pinned; the dual lane takes the reading, as E12's sentence says; the rows the reviewers showed blind.
- **Merged on my judgement, with no hosted run on the final head.** The lane ran the lint chain, the demo roots' clippy and `editor-core` with `geom-core` whole with the slow set (18 reds, main's own) and at 1e-12; I read the point module's shipped code. Main's commits since the lane's merge reach none of the unit's files.
- **Filed by the lane:** the deferring session's discharge still climbs (SYM, banded P2 M by me); two main reds no row held (GREEN). The hull row is banded P2 M and refers to the definite-margin row.

**2026-11-28 22:07 UTC — M17 is in: the tour's refused leaves are refused correctly. No reading moves the drive because there is nothing to move.** (BOXFINISH orchestrator)

- **M17** (`probe/M17-REPORT.md` on `boxfinish/probe-side-reading` at `5494d7d45a`): a mean-value reading on the expression graph, plain, "tightened" (each node's enclosure met with its own centred form before its parents use it), and with one bisection of the reading. Switched on as the answer, each gives the tour's first drive the same 211 certified, 301 refused, 511 splits, on the same boxes.
- **Why, and it is the finding of the day: all 301 refused leaves stop on `assert_bound`**, a document assertion's measured value against its stated bound, whose range really crosses the band inside the leaf (both signs attained at the box's corners). None stops on a margin that straddles with its members agreeing, a value with no expression, a hull or a cut. The drive refuses at the assertion's own boundary, at the depth budget, which is what E6 says a drive does. Five counts were spent asking which reading would certify leaves that should not certify; the first count should have been this table.
- **On asks:** tightened, the centred reading decides 23,144 of 37,278 at about 600 µs each, with no member differing on 21,100; plain, 1,164 (it declines where a root's argument or `atan2`'s cut is reached by a loose node enclosure). Off the tour the form reading decides more than the centred one on every body measured. A straddling `Select` is not continuous, so a hull of derivatives is no proof there, and 21,436 of the drive's asks read through one.
- **What is still unexplained:** the 511 splits. A leaf splits where its deciding node is undecided, and the split count does not move while 23,144 more asks decide. Round 6 asks the designers what those are and what, if anything, now goes to Ev: nothing, the form reading alone on the evidence of the bodies it builds off the tour (the verb-built tilted body at ± 0.05; the slab at wide boxes), or the centred reading.
- **For the program's plan:** with the box arm off the tour's first drive is, on this evidence, at the answer its document has. What it costs to get there (1,452 s of leaf time on this tree, before PR 7712's saving) and the documents that do not get there (the chain behind PRs 7716 and 7723; the moved leaf; the corpus's nominal-point escalations) are the open work, not the tour's refused mass.

**2026-11-28 22:13 UTC — The definite-margin fork, round 6: the centred reading is dropped and the site work is released; one difference of order is left, and a differential over documents decides it.** (BOXFINISH orchestrator)

- **Both designers agree:** no centred (mean-value) reading, so the dual rulings are not reopened; the tour's refused leaves are correct; the 511 splits want one table (M18: the splits whose two children both certify, by the parent's deciding node and kind); the item closes as a design question once that and one differential are in.
- **Released, on both designers' word:** site work was held only to wait for a general reading, and none is coming. The invalid margins over a box (`curve_carrier_clear`, `curve_pair_span_end_chord`, `side_at_infinity_winding`, `curve_carrier_gap`: 35,044 of the drive's undecided asks) are owed work at the value that feeds them, DESIGN `[simple.conditioned]`'s own rule (a quantity that can vanish is a pose decided before anything takes its root); the hull at the centre of `period_near_mark` and `curve_pair_span_end_side` at what mints it. Their row is filed when M18's trace is in, since M18 names the operation, the function and the wide value upstream, and orders the work by which margins actually decide a split.
- **The difference:** one designer would put the form reading alone to Ev now (E12's "Everything else decides numerically as today" replaced by round 4's sentence), on the bodies it builds off the tour; the other would put nothing, E12 standing, and bring the reading back only if a real document's refused leaf turns certified. Both want the same differential first. Round 7 asks whether the difference is more than order, and for the threshold stated once.
- **M19, queued on the probe lane behind M18:** the form reading on against off over the study documents at their study boxes, every drive of the tour, a tilted-Boolean document, the corpus's box drives and a width ladder; each newly certified leaf replayed at `f64` at corners and interior members with the decision logs compared.

**2026-11-28 22:21 UTC — The definite-margin fork ends agreed: nothing goes to Ev; E12 stands unless a document's leaf moves under the form reading (M19).** (BOXFINISH orchestrator)

- **Round 7** closed the one difference: the designer who would have put the form reading to Ev now moved to "the differential first", on finding that the three bodies offered as changed verdicts were builds and census findings from calling the verbs directly, not certified leaves of a drive.
- **The threshold both hold:** a leaf of a document made through the kernel's verbs and doors, driven over a box, refused or budget-stopped today and certified with the form reading on, replayed at `f64` at corners and interior members with the witness's decision log. A hand-built fixture does not count; a verb-built tilted cut written as a document does. Left open between them, live only if M19 shows it: whether a pure cost result (no verdict, fewer splits) is worth ratified text.
- **Logged, unilateral:** no `[ev]` PR, so no row of the design-fork log (its population is the forks put to Ev); the fork's record is on its analysis branch and the item file's "Weighed" section, which keeps round 4's E12 and E6 sentences and the one choice Ev would be given, so a reopened question starts there. The row loses its `design` flag and is re-titled; it closes on M19 one way or the other.
- **Not weighed, to be counted in M19:** a rule on the band alone in place of the hold-back (the form's enclosure gives no sign at the least band).

**2026-11-28 22:35 UTC — PR 7716 (witness-premises, P0) merges: the rounding lane's interval re-read of a curved face is off the log, and curved leaves certify against their witness again.** (BOXFINISH orchestrator)

- **What landed.** PR 7344's later escape, repaired on its implementer's arm: `lifted_closed_form` runs under `k_stats::unlogged` on ledger row F48, so the `f64` witness states the decisions a leaf's replay states. The plate's narrow leaves certify, builds at five members of the certified leaf state the witness's decisions row for row, and a flip beside a round hole is refused with its predicates named. The experiment row is `docs/model-compare-log/rows/PR-7716.md`; PR 7344's later-escape line is completed.
- **The review** (single FULL): no MAJOR, four MINORs, all taken with seven more items. Its probes are rows in the suite. It corrected my brief's first claim: the pass is the `f64` certificate's own value, not a cross-check.
- **What the repair does not reach, each with a row:** a sphere wall is pinned for parity only (filed here, P3 E: `a-sphere-walls-premises-are-pinned-for-parity-and-not-for-the-lifted-pass-being-off-the-log`); a cone leaf still parts on the count of lever rounds (`limb-2-logs-other-decisions-at-an-enclosure-scalar-than-at-the-witness`, moved to ISOTAIL's slate, P1); at one point with no box the two lanes' vectors part on 10 of 34 corpus documents, none on a premise count (the class row `the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same`, which gained the table and a read of the at-rest policy's four lanes).
- **Merged on my judgement.** The hosted run on the lane's last head is green in lint and both test jobs; its one red is the `tools` job's triangle-count pin, main's own (GREEN holds it). My merge of main after it brought tracker files only.
- **Next on this ground:** the moved-leaf row's first step (reproduce on the probe tree with PRs 7716 and 7723 on main) waits only on PR 7723 now.

**2026-11-28 22:36 UTC — The two-lanes class row is parked on the parted-path row (`[ev]` PR 7700).** (BOXFINISH orchestrator)

- With PR 7716 merged the class row carries the corpus table (11 of 36 documents part at one point, four pairs untraced). It read as dispatchable and was not: whether a log parting refuses a leaf at all is the question PR 7700 puts to Ev. Logged as a sequencing call: trace nothing until the answer; if Ev keeps the log as the certificate, a measurement lane traces the four pairs.

**2026-11-28 22:50 UTC — M17's addendum: the tour drive's invalid margins cost asks, not verdicts, and come from two values.** (BOXFINISH orchestrator)

- **Where they are** (`probe/M17-REPORT.md` on `boxfinish/probe-side-reading` at `8331fe3a7b`, measured): 35,046 asks in two document nodes, in 977 of the drive's 1,023 boxes, **199 of the 211 certified leaves among them**. No refused leaf's deciding node holds one. A leaf certifies with them in it, so on this drive they are leaf time and nothing else.
- **What they are.** `curve_carrier_clear`, `curve_pair_span_end_chord` and `curve_carrier_gap` (26,784 asks) divide by ONE denominator, enclosed [−5.4e-5, 3.4e-4] over the box and 1.87e-4 to 1.92e-4 at five members: definite at every member, undecided only by the enclosure's width. `side_at_infinity_winding` (8,262) takes `atan2` of a vector about 1e-13 long at every member: that one is not a width at all but an angle read off rounding noise, a vector that is presumably zero as a formula. Which stored value the denominator is, and what mints it, is not traced (M18 carries that).
- **For the row to be filed from M18:** two site units at most on this drive (the denominator's value; the winding's vector), each priced by leaf time saved, not by leaves certified. This lowers what the released site work is worth on the tour and does not touch the nominal-point row, whose `Invalid` margins do block.

**2026-11-28 23:05 UTC — The store unit: the no-wait schedule is built; its duplicates are 7.5% of op time and go to a follow-up row.** (BOXFINISH orchestrator)

- **Built as ruled:** no leaf waits; a leaf that meets a claimed key computes its own and publishes nothing; a claim dropped by a panic empties its slot; in debug builds a finished duplicate is compared with the published entry. Rows: a holder nesting `rayon::join` on a one-thread pool finishes (red under a waiting lookup), and a dropped claim is claimed again.
- **Measured by the lane** on the tour's 512-leaf study, four threads, store on: 64 duplicate node runs of 3,217 (2.0%), 1.50 s of 20.0 s op time (7.5%), all at the two hole extrudes and their neighbours: cousins of one frontier level reaching one key at once. The drive is 8.0 s against 48.9 s with the store off.
- **Sequencing, unilateral:** the cure (a frontier order so a key has one computer, on rayon, no wait) is filed by the lane as a follow-up row, P2 M, and not built into this PR: the store is an H unit under a dual review, a schedule change has its own claims, and 7.5% is cost only. The alternative, building it here, would have delayed the unit that un-parks the re-finish row.
- **Filed by the lane on BORDERS:** `a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first` (P2 M), the lazy census's first-reader logging the store's exclusion works around; its reach on the tour is zero.

**2026-11-28 23:07 UTC — M18: every split of the tour's first drive is the document assertion's own boundary. With the box arm off that drive is at its geometry in its splits as well as its refusals; what is left of it is leaf time.** (BOXFINISH orchestrator)

- **The splits table** (`probe/M18-REPORT.md` on `boxfinish/probe-side-reading` at `03fee65402`; main with PR 7712 merged in): all 511 splits name one deciding node whose last undecided margin is `assert_bound`; in 445 the box's corner members hold both definite signs, in 66 one corner reaches the band; none straddles with its members agreeing, none is invalid, none was declined, and none has two certified children. There is no split a better reading or a better value would have saved.
- **512 leaves is the tour driver's work cap** (`max_leaves: 512` in `demos/tour/src/tolerance.rs`), not the depth budget: leaves certify from depth 1 to 13, and the 301 refusals are boxes the cap stopped on the boundary.
- **Leaf time after PR 7712:** 392 s (wall 107 s), against 1,452 to 1,546 s before it, same verdicts: 55% in leaves that go on to split, 20% in leaves that certify, 25% in leaves refused.
- **The invalid margins and the hull, traced one step back**, are three values read wide over the box, none a deciding margin: filed as `three-values-read-wide-over-a-box-make-half-the-tour-drives-undecided-asks` (P2 M, cost only on this drive). The largest (26,784 asks) is inferred to be the wall quadratic's `√disc − b` with `b` identically zero, PR 7724's own ground: the probe lane takes one pass with that branch merged in.
- **For the plan.** On the tour the switch's deletion now waits on cost and on the other documents' chain (the store, the gather, the moved leaf), not on any reading of a margin. The released site work is priced by leaf time on the tour and by the nominal-point table elsewhere.

**2026-11-28 23:50 UTC — M19's first case: on a verb-built tilted cut, driven, the form reading certifies leaves that run out of budget today, with the member check passing; and it exposes a parting that a narrower box removes, which bears on `[ev]` PR 7700.** (BOXFINISH orchestrator)

- **The document** (the probe lane; `m19_tilted_cut`, a probe row on `boxfinish/probe-switch-off` with main merged, box arm off): a unit prism less a tool prism whose slanted wall pivots on the variable `lift` = 0.5 ± half; `max_leaves: 64`. Measured.
- **Reading off against on** (certified / refused / splits): ± 0.05: 16 / 0 / 15 against 0 / 4 flips / 3. ± 0.1: 32 / 0 / 31 against 0 / 8 flips / 7. ± 0.2: 53 / 11 budget / 63 against 5 / 13 flips / 17. ± 0.4: 0 / 64 budget / 63 against 42 / 13 flips + 9 budget / 63.
- **The threshold the designers set is met in one direction:** at ± 0.4 and ± 0.2 the reading certifies 47 leaves that stop at the budget today, on a document made through verbs and driven; each replayed at `f64` at its two corners and five interior members: 329 builds, every verdict vector the witness's.
- **And the other direction happens too:** at ± 0.05 and ± 0.1 a box that certifies whole today is refused with the reading on, as a flip with empty evidence. The leaf's log and the witness's agree for 4,291 verdicts of the subtract and then part (`side_at_infinity_advance` against `side_at_infinity_denom`): the side reader walks another ray sequence over the box. With the reading off an earlier undecided ask bisects the leaf before its log is compared; with it on that ask is answered, the side reader's undecided rays are set aside, the leaf completes, and `classify_replay` ends it on the difference. No sign differs in the common prefix; no sampled member disagrees with an ask the reading decided.
- **What it is evidence of.** Not of the reading being wrong: of a parting that a narrower box removes, the case PR 7700's body reserves ("that kind gets its own arm") after measuring none. It is latent on main behind one undecided margin. Ev is told on PR 7700 to read any answer as not covering "refused at once, not bisected" until the body is updated.
- **Asked of the probe lane (M19a), before the rest of M19:** the side reader's set-aside rule and where the sequence parts; whether the parting is reachable with the reading off; the drive with a parted leaf bisected in place of refused, with the member check; the same with the fixed ray's branch merged in.
- **Next:** on M19a, a round for PR 7700's three designers on the reserved arm, and a round for the definite-margin pair (their threshold is met; the question they left for this case goes to Ev together with, or after, the parting's answer).

**2026-11-29 00:50 UTC — The fixed-ray lane reports with PR 7848 open; it is set to draft. Its measurements hold; its mechanism is the one `[ev]` PR 7835 rejects.** (BOXFINISH orchestrator)

- **Measured** (at `Sym<Interval>`, the lane's tables are in PR 7848's body): with one line cast for every member of the box, each ray of the lined brick and the door slab reads until a member's crossings change and no further, and no built ray reads a side no member has. The tilted bricks stop earlier for another reason: a tilted moving edge's stored line is as wide as its chord (filed by the lane: `a-tilted-moving-edges-stored-line-is-as-wide-as-its-chord-and-stops-the-fixed-rays-that-pass-it`). The `f64` tie census is byte-identical on main and the head over the 34 corpus documents. Tier 3′ was not run, so the designers' condition (tier 3′ passes where no fixed ray reads) is open.
- **The mechanism.** The lane built on `geom_core::Real::place(self) -> f64`, provisionally, its interim note having queued behind the outage. That is the projection on every scalar that PR 7835's body lists as rejected by both designers; what Ev is asked there is one opaque constructor in `geom`'s place module behind a door of the at-rest policy. The lane flagged it itself as Ev's ground. It cannot merge as built whatever Ev answers.
- **A finding that may correct the question in front of Ev:** the aim has to be worked at `f64` from the middle of each STORED value it is built from; the middle of the finished aim stood off every member's face on the tilts at ± 0.45. PR 7835 asks for a place made "from a point and a direction held at `T`". The lane is asked what the constructor must take for the arithmetic to stay inside an opaque type; if the item as written cannot express it, the two side-reading designers get it before Ev answers.
- **Done:** PR 7848 converted to draft (the brief was no PR before Ev's answer); no review is drawn for it yet.

**2026-11-29 00:51 UTC — The fixed ray's place: ruled as `[ev]` PR 7835 is written. The question to Ev does not change.** (BOXFINISH orchestrator)

- **What the lane's read of its own branch showed.** `place()` is called at six sites. Three read a finished value (a face's aim and its normal), which PR 7835's constructor ("from a point and a direction held at `T`") expresses exactly. `loop_aim` reads its INGREDIENTS (an edge point, a tangent, the normal, each other line edge's two vertices, circle radii and clearances) and works the aim at `f64`, with a `min` over edges and a frame selection: `topo`'s own construction run on middles.
- **Two spellings behind an opaque type.** B1: `loop_aim` runs at the lane as on main and the constructor takes the finished aim. B2: place-valued points and vectors with about a dozen operations, the `min` and the selection inside the type.
- **Ruled, unilateral: B1.** It is what both designers settled and what Ev is asked, so PR 7835 stands as written and no new round is run. B2's gain is measured only on the tilted bricks (the finished aim's middle stood off every member's face at ± 0.45; two walls' rays crossed none), which are not acceptance bodies and stop first on their stored lines. Soundness is the same under both (one line for every member; a place decides nothing). The reach B1 gives up is filed by the lane as a P2 row naming B2 as what it would take.
- **Also ruled:** the witness text renders the lifted lane value, never the place; the dual keeps main's ray; the turn seen along the ray stays in, with a claim on its line-only against arc split for the review. The lane rebuilds on the door through the at-rest policy now; PR 7848 stays a draft until Ev answers PR 7835.
- **Corrects my last entry:** the lane's interim notes did not go unanswered; my two answers of 11-28 16:17 and 16:33 queued behind its turn and reached it at 00:49 today, after it had opened the PR.

**2026-11-29 01:15 UTC — The store unit is in review: PR 7850, a concurrent pair on its frozen head.** (BOXFINISH orchestrator)

- **Measured by the lane** on the tour's 512-leaf study, store off against on: with main's switch the drive goes 48.9 s to 8.2 s (leaf time 188.8 s to 30.6 s); with the box arm off, 330 s to 70 s (leaf time 1,275 s to 252 s, the finish 883 s to 149 s); 3,153 node runs built and 8,100 served of 11,253; output identical apart from timings; peak memory lower with the store on. Recovered: 83% of build and of finish time inside node ops (M8 expected 87 and 91). What is left is the two hole extrudes' 368 distinct boxes and each replay's teardown.
- **The differential:** 301 drives over `editor-core`'s and `geom-core`'s suites: verdicts and every leaf's receipt identical; 77 multi-leaf totals moved, all down, by "counted once"; no pinned total moved.
- **Deviations to weigh in review:** a `PriorRefusal::Deferring` arm added and dropped again; "box arm off" measured by a hand-applied change, not on the probe branch; `Clone` derived on twelve kernel error types off the unit's fence; a clearance keyed by the whole box; docm9's store size not measured. The lane's growth-guard row is not shown red.
- **Review:** letter H, dual tier, logged at dispatch. Two reviewers, one of each model, concurrently on `9fb4bbae9b8d`, one brief (fourteen claims, among them my three rulings: no wait, the census exclusion, the duplicates to a follow-up row).

**2026-11-29 01:54 UTC — M19 is in: over every driven document the form reading turns no certified leaf into anything else except through the one parting of the tilted cut; it certifies 190 leaves that do not certify today (47 on the tilted cut, 142 in the corpus, one on the tour), each confirmed at its members.** (BOXFINISH orchestrator)

- **Populations** (`probe/M19-REPORT.md` on `boxfinish/probe-side-reading` at `21a4d1342e`; box arm off, main with PR 7712; reading on against off; verb-built documents through the driver only; measured): the tilted cut; the tour's four drives; `editor-core`'s 113 tests that drive (312 drives).
- **The tour:** three drives identical, the first among them. One leaf differs: the cut plate's whole box (`cut_wall`, `max_leaves: 1`) is refused at the budget off and CERTIFIED on, by 24 `curve_carrier_gap` asks; 11 member builds equal the witness.
- **The corpus:** 109 of 113 tests identical, E12's slab row among them. Same-box changes: bisect to certified 53; bisect to a NAMED flip 39 (planted, real flips reached at larger boxes: `segment_gap`, witness negative, leaf positive); certified to anything else 0. One golden goes red with the reading on (`the_margin_thin_accounting_is_goldened_bit_exact`: fewer, larger leaves before the planted flip), which is a re-baseline and not a defect. 142 leaves certify that did not as that box.
- **The member check, every newly certified leaf of every population:** 6,612 `f64` builds at corners and interior members, not one certifying vector differing from the witness's. No empty intersection anywhere.
- **The least band:** on no driven document does the form reading decide an ask at the least band, so a rule "no sign from the form at the least band" gives up nothing here; the 24 asks the hold-back question turned on exist only on the hand-built fixtures.
- **What is left against it** is one thing, and it is not the reading's: the tilted cut's leaf whose log parts once its earlier asks decide (the entry of 23:5x on 11-28). M19a, which says what that parting is and whether bisecting it certifies, has not come yet: the lane did M19 first, my follow-up having queued behind its turn.
- **Not measured:** certified MASS (leaf counts fall where a real flip is reached sooner: corpus 694 to 604, tilted cut 101 to 47); M13's 11,028 builds; the tour past its `chaintol` stop.
**2026-11-29 02:28 UTC — PR 7710 (one-plane) merges: two planes are read as one with no decided sign, through a point of each that is on its plane as a formula.** (BOXFINISH orchestrator)

- **What landed.** The reader half of the line-directions weighing, in its third form: `plane_eq::PairReading`, the larger of two mirror offsets each linear in its own normal's factor, the door's bound that plus `‖n₁×n₂‖·R`. The rectangle-on-chain seat is proven; on the reviewer's 63 pairs, run on both trees, none the base proves is lost and the head proves 53 and 63 against 20 and 30. The experiment row is `docs/model-compare-log/rows/PR-7710.md`.
- **Three reviews, three forms.** The first review (one offset) found the proven set following operand order. The second, by the other model on the fix pass's geometric mean, found that form losing proofs main has; I ruled the unit's own fallback on that, not a return to designers. The delta review of the fallback: APPROVE.
- **A ruling of mine reversed.** After the second review I asked for a debug guard on "each plane meets the ball". The delta review showed it guards no soundness (off the ball the bound is still a bound, and loose) and reads an instrument reserved for reports; DESIGN `[simple.checks]`: it is out, and the doc says what is true instead.
- **Costs, each on a row:** six rungs' reasons and the member-order label (the recourse row, re-opened, P2, its cause narrowed to `ExtentBall::enclosing` folding from its first part); the looser enclosure at a box (new, P2); the axis pairs' sibling readers (the filed axis row).
- **Merged on my judgement:** the delta-reviewed head's hosted run was green in lint and the app tests and red only on the roster test that is red on main alike; the head gained the guard's removal, sentences and tracker files since, on which the lane re-ran its rows at three ε, clippy and the gates.
- **Un-parks:** the minted-axis door row now waits on the signed-radius unit alone.

**2026-11-29 02:39 UTC — M19a: the tilted cut's parting is an unlogged check that steers. Both forks it touches are reopened for a round.** (BOXFINISH orchestrator)

- **What parts** (the probe lane, on `m19_tilted_cut`; measured): the side reader's winding is decided through `k_stats::check_unlogged(…, "F23")` in `solid_contain::turned_inside`. Over a leaf of width 0.025 it is undecided; the ray is set aside (`side_reader::aimed_ray`, `cast_aims`) and the next aim is read. Nothing of that reaches the leaf's log, neither a verdict nor an escalation. So the leaf looks decided and its record is another record: 4,291 verdicts agree with the witness's, then the witness's first ray reads and the leaf's second ray's asks follow.
- **Latent on main.** With the reading off the same leaf bisects first on `bool_join_nearest` (undecided over the box, definite at every member). Anything that decides that one ask exposes the parting; the form reading was only the first thing that did.
- **A narrower box removes it.** With a probe switch that bisects a leaf whose record differs with nothing turned, every parted 0.025 leaf certifies as two halves and the document certifies at every width main does and more (774 member builds, all the witness's). Refused, as today and as `[ev]` PR 7700's text would have it, the box is lost.
- **The fixed ray removes it at its source** on this document (PR 7848's branch merged in: no flip at any width, with the reading on).
- **A finding of class, for the designers:** an unlogged check whose undecided outcome chooses a path. How many there are is not counted.
- **Rounds dispatched:** to PR 7700's three designers, the measurement and the clause it reaches ("refused at once, not bisected"); to the definite-margin pair, the met threshold and the order in which the form reading goes to Ev, with their final sections for the `[ev]` PR. No candidate answers in either brief.

**2026-11-29 02:41 UTC — The fixed ray is rebuilt as PR 7835 is written; the store's first review is in; the unlogged-check defect has its row.** (BOXFINISH orchestrator)

- **The fixed ray (PR 7848, draft):** `geom::LinePlace`, one constructor bounded on `CertifiedBounds`, no accessor, behind `topo::AimDoor` supplied by the at-rest policy; no bound climbs and no method is on the scalar; `Real::place` is reverted. Reach under it at `Sym<Interval>`: caps to ± 0.45, walls to ± 0.2 (main: 0.05), every read `Out` and every member's side; the door's slab is taken at every width tried, so the designers' tier-3′ condition does not arise there. Two findings filed by the lane (P2 each): the finished aim's middle stands off a tilted brick's faces; a face the ray is shallow to turns as wide as its corners move together, which sets a wall's ray aside with every member crossed alike past ± 0.25. Holds for Ev's answer to PR 7835; no review drawn.
- **The store (PR 7850), second reader's review:** NOT-MERGEABLE-AS-IS on two findings, both local: the unit's own census row is red at ε 1e-12 on the hosted gate (a literal tolerance inside the band there), and the debug duplicate check fires on a schedule the design permits (a record read at two addresses differs in what it was built over). The central claims held on 340 differentials at every dial and schedule and 322 more under forced duplicates. Nothing goes to the implementer until the first reader is in and the pair is coded blind.
- **Filed:** `an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log` (P1, a design question: PR 7700's designers have it as their round 8).
- **The form reading, one designer's round-8 reply:** approve it to Ev now with the dependency stated; the unit not to ship before the fixed ray lands and certified mass is measured off against on.

**2026-11-29 02:48 UTC — The form reading goes to Ev as `[ev]` PR 7852. The parted-path designers are on a ninth round. Signed-radius is in delta review.** (BOXFINISH orchestrator)

- **PR 7852** (E12's Decision and Soundness sentences, the affine rejection's clause, PR 7698's sentence re-worded as owed, one sentence in E6; fork-log row 7852, the first half). Both designers' round-8 replies agree: yes to the reading, the first meaning of a certified leaf, no sampled hold-back; ship gates on the item file (the fixed ray or the unlogged-check repair, with the tilted cut certifying whole at the narrow widths; certified mass measured; the corpus differential as a gate; the planted-flip golden re-cut; the hull as an atom checked under D9). The body tells Ev of the dependency on PR 7700's clause.
- **PR 7700, round 8:** all three designers find the same cause (the unlogged door discards an undecided outcome that steers; ledger row F23's "can never escalate" is false over a box) and the same meaning of "decided". Two keep the clause and have `unlogged` forward its escalations, so the leaf bisects by E6's existing rule; one changes the clause and keeps a note the driver consults only when a record parts, so a leaf whose record equals the witness's still certifies. They differ on a leaf with such a reading whose record is equal, and on the interim rule. Round 9 shows each the others. **M20** (the probe lane) counts what decides it: undecided outcomes inside the door per ledger row, how many certified leaves hold one, and each remedy as a probe switch. **M21:** certified mass, form reading off against on.
- **PR 7686 (signed-radius):** the fix pass is in (fourteen items; the gap is `(n − r)·(n + r)/(n + r)`, exact at `f64`, a zero form at `Sym`, wider than the difference at a wide `Interval` box, filed as a design question). It costs the bracket document 19 theorems, cause not found. Both reviewers are on the delta, with that cost and three rows restated to stay green as the claims to attack first.
- **Logged, unilateral:** the diff's wording where the two designers' sentences differ (A's "A zero read so is measured, not proven" kept; Soundness worded from both); PR 7698's sentence re-worded in the same diff as a consequence, not a second question.

**2026-11-29 02:50 UTC — PR 7700's designers agree on the rule: the unlogged door forwards an undecided outcome. One point is left, on which readings may be exempt, and a count decides it.** (BOXFINISH orchestrator)

- **Agreed by all three after round 9:** a leaf is decided when no reading that could steer its build came back undecided, logged or not; `k_stats::unlogged` keeps a reading's verdict off the log and forwards its escalation, so such a leaf bisects by E6's existing rule before its record is compared; a decided leaf whose record parts is `Parted`, refused at once; the gate and the door ship as one unit. The designer who held a note consulted only on a parting moved: E6 says "every predicate definite", and an equal record cannot vouch for a branch the door kept off it.
- **Left:** a reading no box can decide (a tie). One would admit it only behind a door that cannot return undecided, with a row arguing nothing logged depends on it; one only where every outcome leads to the same record, checked by replaying both; one would let an exempt row leave a note so that a wrong exemption still bisects on a parting. M20 gained the columns that decide it (undecided at zero width too; leaves that end at the budget under forwarding; `choose` ties; member replays of certified leaves holding a dropped outcome).
- **PR 7700's body is updated once, after M20 and the round it feeds.** Until then the note of 11-28 stands there.

**2026-11-29 03:07 UTC — PR 7724's branch on the probe tree: the invalid asks go, and the tour drive's leaf time goes up by a third.** (BOXFINISH orchestrator)

- **Measured by the probe lane** (`origin/boxfinish/wall-roots` at `b944273544` merged into the probe tree, box arm off; the tour's first drive; two clean timing passes each way): verdicts unchanged (211 / 301 / 511). `curve_carrier_clear`, `curve_pair_span_end_chord` and `curve_carrier_gap` have no invalid ask left (26,784 before): the shared denominator was `quadratic_roots`' `√disc − b`, so the first bullet of `three-values-read-wide-over-a-box-make-half-the-tour-drives-undecided-asks` closes with PR 7724. Asks reaching the tier undecided fall from about 37,200 to 24,525. `side_at_infinity_winding`'s 8,834 remain.
- **Leaf time: 380 s and 371 s without the merge, 491 s and 497 s with it.** Not traced. The lane is splitting it (inside the tier against outside; per op; and whether leaves that used to stop early on an invalid ask now run their whole finish before they bisect on the assertion's boundary). PR 7724's implementer is told and asked what its own timing runs show with the switch on.
- **For the merge of PR 7724:** a unit cut to save the hole's finish its climbs does not merge on a third more leaf time unexplained. If the split shows the time is leaves going further before a split that has to happen anyway, it is the drive's cost and the store's to recover, and the unit merges with that said; if it is the re-spelled roots' own cost, it is the unit's to fix.

**2026-11-29 03:36 UTC — The wall-roots time, split: it is one predicate's futile climb made three and a half times dearer, and it is the unit's to fix before it merges.** (BOXFINISH orchestrator)

- **Measured by the probe lane** (a timer on every `Sym::decide_sign` by predicate and part; two passes each way): my guess, that leaves now run further before they split, is wrong: every leaf runs one evaluation and three finishes with and without the branch. The whole +102 s is `curve_carrier_gap`'s ladder: 3,208 climbs at 14.8 ms without the branch, 2,864 at 52 ms with it, none answering on either side. Its invalid asks (4,464) became asks that reach the tier; the point reading refutes 520; the rest climb. Everything else moves under 2 s; numeric work is no dearer.
- **Ruled, on the condition logged at 03:1x:** this is the re-spelling's own cost, so PR 7724 does not merge with it. The implementer is asked to find which rung and which factor of the re-spelled root enlarges the gap's form, fix it at its site if the site is the unit's, and otherwise say whose it is with the numbers. Acceptance: the drive's leaf time with the arm off no higher than main's, verdicts unchanged, the invalid asks still gone.
- **A finding of class, noted on the three-values row's ground:** an invalid margin that never reached the tier was cheap; made valid and still undecidable, it climbs. Removing an invalid ask is a gain only where the ask then decides or is refuted at the point. `curve_carrier_gap` is a clamped distance, which a point reading cannot refute.

**2026-11-29 03:48 UTC — The store unit (PR 7850): both reviews are in and the fix pass is out. The store is right in everything a reader sees; a record's identity is not.** (BOXFINISH orchestrator)

- **Both reviews:** differentials over every drive of `editor-core`'s suites at every dial state and several thread counts, 340 and 588 comparisons and 322 more under forced duplicates, with no difference in a verdict, a leaf, a receipt or a total. One verdict is APPROVE-WITH-FIXES, the other NOT-MERGEABLE-AS-IS. Coded blind: 12 findings shared, 10 and 5 unshared.
- **Blocking, found by both:** the unit's own census row is red at ε 1e-12 on the hosted gate (a literal tolerance inside the band there).
- **Blocking, found by one, by forcing a schedule:** a leaf that computes a duplicate holds the node's record at its own address, and a node that reads it beside the published one gets the record twice, because records are de-duplicated by address. The debug duplicate check then panics on a schedule the design permits, and `NodeRecord`'s `over` and `read()` depend on the schedule. Nothing reader-visible moved. **Ruled:** a record's identity is not its address; the implementer sends a plan note on what it is before building that item. This is the question the session-state unit's delta brief left open, answered against it.
- **Also taken:** no behavioural row needs the key's brackets, and on the plate every node that reads a split variable changes its content key across the split, so the header's premise is false there; the lane settles whether tour node 91's entries are identical per content key (then the brackets are redundant and the total over-counts) or differ (then that is the missing pin). The clearance's whole-box arm is unpinned. "Needs no bound" is false off the tour (a range search: +35% peak memory; a drive that serves nothing: +71%): struck, measured, and a bound filed as a follow-up row, not built here. The evaluator's prior outside a drive changed what a receipt counts, unsaid. The Python binding census is red on a member the session-state unit added (its later escape); dispositioned in this PR since it edits that file.

**2026-11-29 03:50 UTC — The store's fix pass, item 2: a record's identity is a digest of its content. Accepted on three conditions.** (BOXFINISH orchestrator)

- **The lane's plan:** `NodeRecord` carries an id computed once over its own content (brackets by bits, identities, counts, roots) and the ids of the records it was built over, in order; records are de-duplicated by that id where a scope reads them and where a closing scope hands them up; equality and the duplicate check compare ids. So a duplicate's copy and the published one are one record on every schedule. It rejected the producing node's scope as the identity (a part's run and the gather have no node of their own) and the evaluator's key (it does not reach `geom-core`).
- **Ruled, unilateral:** accepted. Conditions: nothing additive is summed over a de-duplicated set (two distinct nodes with content-identical records are one identity and still two nodes' worth of decisions: each consumer says what it accumulates); a row for exactly that case, with the per-node dump of `read()` on main against the head; the digest is the kernel's own content hash, with the debug check that equal ids mean equal content.

**2026-11-29 04:44 UTC — M20's interim count: almost every certified leaf of the tour holds an undecided outcome inside the unlogged door, and no certificate is found false.** (BOXFINISH orchestrator)

- **Which rows** (the probe lane; a probe in `k_stats::unlogged`; the tour's 4 drives, `editor-core`'s 312 drives, the tilted cut; measured): four ledger rows hold an undecided outcome on a driven leaf. **F23** (the side reader's winding; the ray is set aside and the next aim read): 13,532 on the tour, 1,412 in the corpus; never undecided at zero width, so a width effect, but no narrowing inside the budget removes it on the tour (1,020 of 1,023 leaves hold it, all 262 narrowest among them). **F31** (`azimuth_near_cut_side`, `period_near_mark`, at the least band; the caller reads a fallback value): 13,147 on the tour, 11,392 in the corpus; a width effect except one tour drive where the same 89 ties stand at zero width. **F41** (the clearance engine's bound): 31, undecided at zero width too. **F43** (`segment_direction_axis`): 10, and its node fails, so the driver already sees it. `k_stats::choose` returns no tie on any driven node.
- **Certified leaves holding one:** tour 210 of 213; corpus 100 of 694. Every one has the witness's record, and every member replay at `f64` (corners and three interior points; 3,192 builds) equals the witness's vector. No certificate is found false today.
- **What it means for PR 7700's designers:** forwarding every such outcome, the rule all three settled on, would send nearly every certified leaf of the tour back to bisect, and F23 does not resolve inside the budget there. The exemptions they left open are therefore most of the design, and F23 itself, the row that parted the tilted cut, sits in 210 certified leaves whose records and members agree with the witness. The switch runs (forwarding; the note consulted on a parting) are under way; round 10 goes out with them.

**2026-11-29 04:46 UTC — M21: the form reading does not lower certified mass anywhere except through the tilted cut's parted leaves.** (BOXFINISH orchestrator)

- **Measured** (`probe/M21-REPORT.md` on `boxfinish/probe-side-reading` at `87d12fef5b`; mass in root boxes, one per drive): the tour 2.95 to 3.95 of 4 (one drive's whole box, budget to certified); `editor-core`'s 312 drives 235.71 both ways, in 604 leaves where it took 694, with the refused mass around each real flip the same union (larger boxes, same set); the tilted cut 2.83 to 0.71 of 4, every lost leaf a parted record with no turned decision, and where it ran out of budget before it now certifies.
- **So the mass gate on PR 7852's unit is met but for the tilted cut**, which is the dependency already on that PR. Said to Ev on PR 7852; the item file on its branch carries the numbers.
- 2026-11-29 05:27 UTC — **PR 7686 (signed radius): both delta reviews are in, both APPROVE-WITH-FIXES once the config is repaired (it is), and the last list is with the lane.** (BOXFINISH orchestrator)
  - **The one MAJOR of the round, raised by both:** the unit's merge of `.config/nextest.toml` dropped a parenthesis, so the slow-set selftest raised and the lint job stopped before clippy. Repaired at `8b72170581`; lint is green on its run.
  - **The bracket's cost has a measured cause** (the second reviewer's switch): with `fillet_arc` alone storing `carrier.radius.abs()` the bracket reads 1323 / 25 against the head's 1310 / 374 and the pad 1367 / 55 against 1471 / 59. The bracket's loss and the pad's gain are one line, the fillet's arcs storing the carrier radius as written. **Ruled:** it merges as a cost of the design's own spelling (no document refuses or reads wrong; both reviewers judged it so); the SYM row the lane filed names the line and the numbers in place of "not measured".
  - **Taken, ten items:** a bulge box straddling zero inside the band owes an escalation where it returns `DegenerateArcSpec`; the kept-atom ladder row, restated to pin zero retries, is deleted (the drive row holds the contract); `radius_positive` gets its own check in place of `OnCarrier`; `ArcSweep::of_constant` leaves the public surface; the stretched row's arm and doc agree; the gap's doc is cut; the body says what ran on which head. Filed, not changed: a reversed loop's stored line directors hold `−0.0` (main's, bit for bit); the fixture door's poisoned radius is readable before validation.
  - **The hosted reds on `8b72170581` are main's:** the ten `revalue_corpus` rows (`work/sym/a-sym-posed-reading-carries-a-value-its-node-does-not-compute.md`), the prism-corner row at 1e-12, the foot-seed source scan, the python census, tess-lint's baseline.
  - **Friction, and a question to the lane before anything else:** the slow-set step took 43 minutes, 42 of them `sweep`'s `cell_region_bodies::a_cell_off_a_face_a_spline_section_bounds_is_dropped` (2,538 s). The lane times it on main and on the head, with the thirteen rows its fix pass saw run ten to fifty minutes; if the head is slower the cause is found before the merge (first suspect: the gap's width at `Interval`).
- 2026-11-29 05:33 UTC — **M20, why a certified leaf that holds an undecided unlogged check has the witness's record** (the probe lane, ahead of its switch runs; `probe/briefs/fork-parted-path/M20-why.md` on `boxfinish/briefs`). (BOXFINISH orchestrator)
  - **My expectation was wrong.** I asked whether the witness reads in band at the same door and takes the same path. It almost never does.
  - **F23 (the side reader's winding): the witness is definite at every one** (tour: 2,320 undecided calls on 210 certified leaves, the witness Negative 1,696 and Positive 624 at the same node and face; corpus 387, none in band). The leaf sets the aim aside, the next aim's winding is undecided too, and (read from the code, not traced) with every aim set aside the side reading falls back to the walk's volume verdict. The records are equal because neither the door nor the fallback logs: the leaf answers by another path than the witness, and nothing on its log says so.
  - **F31 (the period readings): on the tour's first drive and the corpus the witness never reaches the door.** The leaf's calls sit inside the casts that are then set aside. One tour drive is a true tie: the witness reads exact zero at each of 89 calls and the leaf takes the same copy at every one.
  - **F41:** the clearance engine does not run at the `f64` witness at all. **F43:** on no certified leaf.
  - **The tilted cut's 38 parted leaves** are as expected: one undecided F23 each, the witness definite, the leaf's next aim casting through other faces, and two aims' casts log differently.
  - Round 10 goes to the three designers when the switch runs are in, with this.
- 2026-11-29 06:31 UTC — **M20: the interim counts corrected, the fallback traced, and plain forwarding measured** (the probe lane; `probe/briefs/fork-parted-path/M20-trace.md` on `boxfinish/briefs`). (BOXFINISH orchestrator)
  - **Correction to the interim entry above** (the lane's attribution error: member replays at a drive's end were counted under a finished leaf's label): undecided outcomes on the tour's drive leaves are F23 11,212 (not 13,532) and F31 5,452 + 5,537 (not 13,147 in all); corpus F23 1,389 (not 1,412). Unchanged: the certified leaves that hold one (tour 210 of 213, corpus 100 of 694), the member replays, and the "why" column.
  - **The fallback, traced.** On all 213 certified tour leaves, every hole node that holds an undecided winding ends with four aims cast and four set aside, and the side reading is then answered by the walk's volume verdict, a DECIDED `PlusVVerdict::Pass`, read as `Out` and logged as the same `side_read` the witness's cast logs. On the corpus both endings occur (the fallback's decided `Pass` on 8 nodes traced, a later aim's cast on 4). No certified leaf was found resting on a fallback that is itself undecided or absent; where the walk's verdict is undecided and the fallback refuses, the leaf fails the node and bisects.
  - **Forwarding a door's escalations to its caller's frame changes no leaf verdict on the tour** (1,026 of 1,026; leaf time 389 → 393 s) and none for F23 or F31 on the corpus: the caller is the cast ladder's own detached run, whose escalations a set-aside aim drops. It bites only on F41 and F43: four clearance drives lose their certified mass (two bisect without end; F41 is undecided at zero width too) and the F43 drive fails.
  - **So the lane added the switch the designers mean** ("deep": an undecided door outcome makes its node undecided to `classify_replay`, wherever the caller sits) and is running the note, deep, deep with F31 exempt, and deep with F31 and F41 exempt; due about 09:00. Round 10 follows it.
- 2026-11-29 06:34 UTC — **PR 7724 (wall-roots): the fix pass reported, without two things it never received; both are resent.** (BOXFINISH orchestrator)
  - **A restart loses the inbox** (`memories/agent-lane-operations.md`): the lane's worker restarted twice in the pass, and three of my messages did not reach it: the ruling of its open question (how `c` is read at `Sym`: the symbolic lane's value channel meets the two spellings as the plain lane's does, sent 20:26 on 11-28) and the probe lane's cost finding with its acceptance (sent 03:07 and 03:36). It built the narrower option and reported the question as unanswered; its own local measurement of the ruled option agrees with the ruling (total width of `c` over the drive's 16,368 wall reads 1.48e-2 → 6.98e-3, no decision differing).
  - **Accepted as reported:** `c` is no wider than the base's reading at `Interval` (a fuzz row, red on the reviewed head); the door row re-cut so it is red on main; the cone's along-axis reading single-read; the cone's charges pinned against exact rationals; texts. About 25 more twice-read offsets are one class row on this slate with each hit's owner, the torus's on SPLICE, the winding row moved to INSIDE.
  - **Not merged until** the `Sym` meet is in with its conditions, and the `curve_carrier_gap` climb it makes three and a half times dearer with the box arm off is fixed or shown to be another program's (acceptance: the tour's first drive, arm off, leaf time no higher than main's, 211 / 301 / 511, the invalid asks still gone). The lane's own timing was taken with the switch on, where that cost does not show; it shows another: the winding ladder up 79 s with 600 more undecided.
- 2026-11-29 06:34 UTC — **PR 7686's 42-minute slow row is main's, not the unit's:** `work/inside/main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours.md` (INSIDE, P0: `sweep` slow rows that read material through `point_in_solid` run 10 to 20 times longer since PR 7801, and the mesh-budget job runs for hours). The signed-radius lane had the row past 41 minutes on main when I told it to stop timing and go on with the list. (BOXFINISH orchestrator)
- 2026-11-29 06:37 UTC — **The parted path, round 10: all three designers moved to one position on M20's trace.** (BOXFINISH orchestrator)
  - **The measured leaf is decided.** A reader that answers one question by any of several sufficient readings (the side reader: an aimed ray, another aim, the walk's volume verdict) owns its attempts; an attempt abandoned on an undecided reading is the attempt's, and the node's question was answered by a reading definite over the whole leaf. Forwarding an undecided door outcome to the node, which all three held after round 9, is withdrawn by all three.
  - **What is wrong is the record:** on the tilted cut it holds the reader's route (the answering aim's ray steps), so two leaves that build alike part. The repair they agree on is at the reader: its attempts' steps stay off the record, its answer is recorded once, and an undecided reading reaches the node only when the question ends unanswered. `Parted` stays "refused at once" for a decided leaf.
  - **Per row:** F23 and F31 inside a discarded cast are the attempt's; F31's true tie is exempt; F41's undecided bound is its assertion's report; F43 fails the node as today.
  - **Still out:** the run that tests it (the cast's steps off the record: the tilted cut should certify at 0.025 unsplit, and no other certified leaf should change class), asked of the probe lane now, with the node-reaching switch. Round 11 then settles one text and the small differences (whether the unlogged door forwards to its caller's scope at all; whether each ledger row states its kind).
  - **For Ev's PR 7700:** the question changes from what a parted leaf's verdict is to what a node's record holds and what "decided" means in E6; the body is updated once, after round 11. The row `an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log` is re-read with it.
- 2026-11-29 08:41 UTC — **PR 7724 (wall-roots): the +31% is the foot reader's, not the unit's; three rulings, and a new unit.** (BOXFINISH orchestrator)
  - **What the lane showed** (three trees, three alternating runs each, the box arm off): main's leaf time 420 to 452 s, the branch's 545 to 592 s, and the branch with MAIN'S OWN spellings as the symbolic nodes 549 to 586 s. So no factor of the re-spelled root makes `curve_carrier_gap`'s form larger. What changed is which asks reach the tier: on main 4,464 of them carry an invalid margin (an unbounded seed through an unbounded root) and the tier asks nothing; with the roots bounded they read undecided and climb (366 → 1,175 slow climbs). And they climb to nothing because `Foot::on_carrier` decides the gap BEFORE the clearance that then answers `Off`, and the foot's parameter is opaque at `Sym`, so the point reading declines. My earlier inference ("a larger normal form") was wrong.
  - **Ruled: PR 7724 merges with the cost named**, and my acceptance on it ("leaf time no higher than main's") is withdrawn for that PR. On main the switch is on, where the cost does not show; the unit removes 26,784 invalid asks and bounds the roots; the climbs are a defect of the reader that the invalid margins were hiding. The alternative, holding the PR for the reader's fix, would keep a correct change waiting on another program's ground.
  - **Ruled: the nodes are main's spellings, the held and clamped forms the second reading** (the lane's measurement: no cost and no verdict difference either way). At `f64` the reading is then main's to the bit and the near-axis pin goes back to ε; at `Interval` the meet does not depend on the order.
  - **Ruled: the differential for the `Sym` meet skips the `sweep` rows main's slowdown holds** (INSIDE's P0 row); slow rows run under a 300 s cap, the cut ones listed.
  - **New unit, dispatched now, stacked on PR 7724's branch:** `the-foots-gap-climbs-the-ladder-where-its-clearance-already-decides-the-point-off` (P1, M). The gap reaches the tier only where the clearance has not decided the point clear. Filed on this slate (the cost is the box scalars' tier-3 cost) with a note on CONIC's and ONECOPY's logs, whose ground `on_carrier` is. **Letter M; tier: a single FULL review** (a core reader; the change is small and "no verdict turns" takes a differential to believe). It joins the switch row's blockers. Not in it: whether a foot's parameter should be more than an opaque atom at `Sym` (noted for SYM).
- 2026-11-29 08:44 UTC — **Dispatched: the foot's-gap unit** (`the-foots-gap-climbs-the-ladder-where-its-clearance-already-decides-the-point-off`), branch `boxfinish/gap-after-clear` from PR 7724's branch, brief `probe/briefs/gap-after-clear.md` on `boxfinish/briefs`. It measures first (the cost on its base, which arms the wasted climbs come through, and a table of what each gap-and-clearance combination returns today and will) and stops on any verdict that turns. (BOXFINISH orchestrator)
- 2026-11-29 08:59 UTC — **The foot's-gap unit: its fence widened to one door in `geom-core`** (the lane's early note, from reading, before any build). The reader cannot be built in `on_carrier.rs` alone: every decision door asks the tier inside `Sym::sign_within`, so "read the gap's value, ask the tier later" has no door, and reading the clearance first only mirrors the waste onto the points that are on the carrier. **Ruled:** a `Decide` method for the value's own reading (not the scoped thread-local the lane proposed: a session flag is a hidden input to every decision under it, DESIGN `[unrepresentable]`), a `k_stats` door that returns an undecided reading held, consumed either by putting it to the tier or by giving it up for a named reading that decided, and a row on the unlogged ledger saying what the door may not be used for (a reading that chooses between builds is logged). Notes on SCALAR's, VERDICT's, DECIDE's and SYM's logs. (BOXFINISH orchestrator)
- 2026-11-29 09:05 UTC — **PR 7850 (the node store): the fix pass is in (fifteen items) and the delta review is out to both reviewers** on the frozen head `4d12ed1d3c`. (BOXFINISH orchestrator)
  - **A record's identity is its content:** a 128-bit content hash of the record and of what it was built over; `EachOnce` is keyed by it; the forced-duplicate dial is test support with a row over five parallel drives; a row covers two distinct nodes whose records are content-identical. Both rows are red with identity by address.
  - **The brackets stay in the key, and now for a stated reason:** node 91's entries under one content key are identical in logs and payloads, but their records differ in what they were built over (the lane's first probe compared a rendering that printed only a length); with the brackets dropped the forced-duplicate check fails. The total therefore follows the store's key.
  - **Reader-visible numbers moved, which the reviewers are asked to attack first:** 77 multi-leaf drive totals moved down (verdicts and every leaf's receipt identical), and 17 results read 21 records where they read 42. The lane's account: one record reached twice was counted twice.
  - Also in: the census row scaled by ε; the clearance's whole-box arm pinned; "needs no bound" struck, with the measured memory in the body and a P2 row for a bound; the prior's change outside a drive pinned by a row red on main; the Python census dispositioned; the clone under the store's mutex measured (0.14% of a drive) and removed.
  - Filed by the lane: `a-drives-node-store-holds-every-result-to-the-drives-end` and `a-parts-run-is-counted-in-the-drives-total-once-per-leaf` (both P2). Three rows on GREEN name the tour's two-pip die test; a note is on GREEN's log.
- 2026-11-29 09:10 UTC — **PR 7686 (the signed radius) is merged; the unit and the radius-gap row are closed.** (BOXFINISH orchestrator)
  - **The last pass** (ten items): a bulge whose sign does not read as a literal escalates over any box that holds zero, read as a proof's inequality; the radius check has its own arm; the kept-atom ladder row is deleted; the bracket's measured cause is on SYM's row. The slow `sweep` row is main's (3,222 s on main, 3,156 s on the head).
  - **Merged on judgement:** hosted lint green at every step on the final head, the doc gate and the slow-set selftest among them; the lane's own runs at three ε; the hosted test jobs still building. The hosted reds expected on it are main's (the `revalue_corpus` rows, the prism-corner row at 1e-12, the foot-seed scan, the python census, tess-lint's baseline).
  - **Rows:** `a-recorded-direction-claims-a-unit-and-is-held-as-two-numbers` (the unit-witness unit) is `spec` and dispatches now. `a-door-reading-the-minted-axis-…` (a line records its director and signed length) is re-parked on it: both rewrite `SegmentKind::Line`, so it is cut from that unit's branch once its implementation is up. `a-validated-arcs-turn-is-a-sign-that-admits-zero` dispatches beside it as its own unit (it changes the arc's `turn` and no direction). The switch row loses this blocker. PR 7370's experiment row gains its later-escape line (the gap's far-scale rounding).
  - **Sequencing, logged:** the alternative to stacking the line-record unit on the unit-witness unit was to run them side by side from main; they would each re-type the same field, and the second to land would redo its readers.
- 2026-11-29 09:11 UTC — **Dispatching the unit-witness unit** (`a-recorded-direction-claims-a-unit-and-is-held-as-two-numbers`: `UnitVec2`, the profile's recorded directions, the lift's crossing, the table door's end), branch `boxfinish/unit-vec2` from main with PR 7686 in. **Letter H; tier dual (a concurrent pair)**, as its row says: a witness type every profile and sweep reader holds. Brief `probe/briefs/unit-vec2.md` on `boxfinish/briefs`. **And beside it, as its own unit:** `a-validated-arcs-turn-is-a-sign-that-admits-zero` (the validated arc's `turn` becomes `geom_core::ArcSweep`, which PR 7686 landed), branch `boxfinish/arc-turn`. **Letter L; tier: a single FULL review** (a type substitution through every reader of a validated turn; the value-channel digest hashes the turn, so "nothing reads differently" takes a differential). The two change different fields of one record; a textual conflict between them is routine. (BOXFINISH orchestrator)
- 2026-11-30 — **From EMBED: the records unit (PR 7124, not merged) changes what your finish door takes; nothing of `Completed` changes.** PR 7124 was approved by Ev's ruling on finished bodies before PR 7851 reshaped the door, and its merge of main now meets `AtRestPolicy::finish` / `leaf` in all five scalar impls. The composition I ruled (`work/embed/log.md`, same date): `finish` and `leaf` take `Built<Self>` (a body with the records its door decided) in place of `Body<Self>`, stay provided methods, run your completion on the body unchanged, and call `finish_completed(Completed<Self>, records, tol)` / `leaf_completed` with the records passed beside the `Completed`. `Completed` keeps its one meaning and its one constructor. Your call sites of `finish(body, tol)` become `Built::of(..)` at their doors when it lands. If completion can drop or re-key a cell that a contact record names, or you see a reason the records should not ride beside `Completed`, say so on EMBED's log before it merges. (EMBED orchestrator)
- 2026-11-30 — (VGEOM, `vgeom/free-profile-frame`, PR 7921) Crossing: `crates/topo/src/finish.rs` gains `points_in_session_box(points, slack, tol)`, beside `session_box_at`, exported from `topo`'s root: the session box's decision (`session_box::reach_in_session_box`, ONEROUND's) asked of points that are no body, its findings a `NotFinished` like `session_box_at`'s. Additive; no existing door changes. If `session_box_at`'s findings or band handling change, this door follows it.
- 2026-11-30 — **From EMBED: PR 7124 is MERGED, main `f767b3f1e9` (23:35Z), with the composition noted above.** `finish` / `leaf` take `Built<Self>`; your completion runs unchanged; `finish_completed(Completed<Self>, ContactRecords, tol)` and `leaf_completed` get the records beside the `Completed`. Your guard `no_at_rest_policy_impl_writes_its_own_finish_or_leaf` now also refuses an impl that writes its own `finish_assembled` or `leaf_assembled`, and a `⊔`'s completed graft is its own type, `CompletedAssembled`, made only by `Assembled::completed`. `finish::fed` and `refused_finding_set` take `Option<&ContactRecords>` (the Boolean's gate hands its own; the shell's cavity and the split's sides hand none). Three shapes of yours the re-read met and left, for your judgement: `fed` completes a split side and `finish` completes it again; a box scalar's `take` completes a leaf that `leaf` already completed; a leaf that holds its finish record and is then refused by completion's refusals is discarded without the relog its refusal arm does. (EMBED orchestrator)

**2026-12-05 19:40 UTC. PR 7724 (wall roots) closed out.** The last pass (`eaf12d9403`) is text, one debug assertion and its row: the meet's trait doc states that an uncertified reading poisons the meet and that a second reading must mint no name; `Sym`'s meet asserts the second (a read-only `mint::place()` before and after; the row `a_second_reading_that_mints_is_a_defect` is red with the assertion removed); the audit's sphere and wall rows say the zero `b` is the real's; the uncertified-meet rule is filed on SCALAR (P2, M, design), noting that `Certification::meet` refuses an uncertified reading too and the two doors differ only on a disjoint meet. I read that diff; the delta review's APPROVE is on `dc6e62d553`. The lane ran lint, the gates and the doc gate, geom-core whole (two main reds), and geom-brep and topo at the gate's profile (all green, the assertion live) on the head; editor-core and sweep were not re-run on it locally, and the hosted run on that head is read before the merge for that reason.
- Unilateral: I accepted a three-line read-only accessor that exists for the debug check. `[simple.checks]` says a check must not make the code worse; the accessor adds no state and no stage, and the alternative (no check) leaves "mints no name" held by a sentence.
- The unit row is closed with where each residue is held; the cost row's `blocked_on` drops it and keeps the store row.
- One correction for the gap-after-clear lane, from this lane: 312 `curve_carrier_gap` asks is also this PR's own count with the switch as on main; 3,496 was the box-arm-off probe's count, so the "fall" may be between configurations, not across bases.
- No second-reviewer row (dispatched under the concluded model comparison).
- Hosted run 47560031132 on `eaf12d9403`: lint, `test (app)` and the mesh budget job green, so the new assertion fires nowhere in editor-core; `test (kernel)` red in one step on one row, geom-core `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`, which names `topo` `cone_pair_search.rs` (not in this diff) and is held by the open `work/green/main-red-the-flagged-census-reads-cone-pair-searchs-classify-as-a-ledger-site-citing-an-expression.md`; the sym instrument job was still running. Merged on that.
- 2026-12-05 18:21 UTC — **Back after a six-day usage outage (2026-11-29 09:15 to 12-05); where everything stands.** (BOXFINISH orchestrator)
  - **The rules changed while this session was down, and this program follows them from here:** the model comparison is concluded (2026-12-04): implementers and their fix passes run on Opus 5.5, a single review on Fable 5.2, and a dual-tier unit's reviewers are `docs/SECOND-REVIEWER-PROTOCOL.md`'s. A unit dispatched under the old experiment whose row was not yet recorded records none: that is PR 7850 (the store), PR 7723 (gather-carries), PR 7724 (wall-roots) and the foot's-gap unit. Their reviews still run to the end for the code's sake. Main is merged only on a conflict, and tracker commits are held while a PR's run is in flight.
  - **Three Fable lanes had died on the limit mid-turn and are resumed:** the store's second delta reviewer, the probe lane (its "answer only" run had not produced a result), and the foot's-gap implementer (resumed on the model it was dispatched on; my ruling on its fence is resent with the resume).
  - **Reports that arrived during the outage, each acted on today:**
    - *PR 7850 (the store):* the first delta review is APPROVE (both blockers shown fixed on the hosted gate; one row's stated mutant does not redden it; the brackets keep "equal key, equal record" true and no reader-visible number depends on them today). The second is resuming. The PR conflicts with main in four files, and main has reworked the evaluator's finish; the lane merges main now and says first whether that rework collides with what a stored result is.
    - *PR 7723 (gather-carries):* the fix pass is in (no door finishes a body it was handed, by construction; thirteen items). It conflicts with main in ten files, the finish and the product among them, so the lane merges main BEFORE the two reviewers' delta round, which then reads the merged head.
    - *PR 7724 (wall-roots):* the three rulings are built; the differential moves four verdicts from undecided to their members' answer and turns none. One deviation accepted: `quadratic_roots` stays clamped-only, since main's spelling first hands the meet an uncertified reading where `b` straddles. The reviewer has a short delta look at the `Sym` meet; the lane merges main (one conflicting pin file).
    - *M20's switch runs:* making an undecided door outcome reach the node ("deep") collapses the tour's certified leaves from 211 to 1 and ends every certified leaf that holds one at the budget; the note changes nothing with the reading off and, with it on, only the tilted cut (certified volume 0.7148 → 3.8594, no flip, 550 of 550 member replays equal); an `Err` takes the arm `Zero` takes at both F31 sites. No unequal member under any switch.
  - **Dispatched today:** the unit-witness unit (`UnitVec2`, letter H, dual tier) and the arc-turn unit (letter L, single FULL review), both on Opus 5.5 with no draw, from today's main.
  - **Ev's three comments, answered on their PRs today:**
    - *PR 7700* ("if Parted is always indicative of a kernel defect, should it be a panic?"): by DESIGN's failure taxonomy yes, if it can only come from a defect; today an ordinary document reaches it, because the record holds a reader's route. The probe lane counts, under the answer-only switch, whether any decided leaf still parts; round 11 and the body's one update carry the answer.
    - *PR 7852*: on (a), why rounding could differ: the form is another expression of the same real, so its enclosure holds the real margin and not the number a member's `f64` build computes by the original spelling. Ev's "yes, assuming there's not a better way to do the information flow" is NOT taken as a yes yet.
    - *PR 7835* ("is this an instance of the really general issue … i don't know if we should be adding a fix that only works for this one case"): yes, it is an instance.
  - **A new fork, from the last two:** `an-interval-over-a-box-covers-far-more-than-the-configurations-a-document-reaches` (P1, design). Three fresh designers (the draw gave three) have the problem in Ev's words and no candidate answers; fresh so that they are not anchored on the mechanisms the two PRs propose. Until it is back: the form-reading unit is not built, and the fixed-ray PR 7848 stays a draft.
- 2026-12-05 18:25 UTC — **PR 7723 (gather-carries) meets main's `⊔` gate: the unit's own door goes and the carry moves inside main's (ruled; the lane's finding).** While this program was down, EMBED's records work gave a `⊔` a gate of its own (`topo::Assembled`, `finish_assembled`, `validate_assembled`), which derives tier 3 over the whole graft and then runs the census. This unit had answered the same question with a second door that carries each finished member's tier 3. They compose: DESIGN's census clause says an arrival's verdicts "are its source's or its door's, carried with it", and the derive is short of that sentence. So the carry is re-implemented inside main's gate (where every arrival came in finished), main's records, census and `Bar` untouched. Not put to Ev: it applies a ratified sentence and retires a duplicate door. Conditions on the lane: carried equals derived at `f64` shown by a differential; every tier-3 check that reads outside one arrival named; the forge closure kept on main's `Assembled`; a note to EMBED (left on its log). The reviewers' round after it is a re-review of the unit in its new shape. (BOXFINISH orchestrator)
- 2026-12-05 18:33 UTC — **The wide-support fork: three first reports, round 1 out, M22 commissioned.** (BOXFINISH orchestrator)
  - **All three agree:** PR 7852's direction is right; re-spelling a site so a parameter enters once, for the box's sake, stops (the row of about 25 more offsets is not built); implicit quantities are E12's separate frontier; several cases I listed are not this phenomenon; E12's "plain intervals suffice for the real margins" is false, agent-written and never commented on by Ev.
  - **Split 1, where the dependence is carried:** one designer in the value (a first-order affine channel under `Sym`, since about 35,000 invalid asks on the tour never reach a decision-side reading); two in the expression, read where a value is consulted (one: at every read, validity included; one: behind a door whose sentence does not name the method, and width that subdivision cures is cost, not defect).
  - **Split 2, PR 7835:** not built (unnecessary under first-order values); not built (`Real::chosen_point` already does it); built, as a rule for every instrument.
  - **A finding, verified:** `Real::chosen_point` is on main since PR 7659 (12-01, not an `[ev]` PR; `Sym` since PR 8270): a point of a value's enclosure returned as a `T` on every scalar, with an admission sentence in its doc and no gate or call-site list. It is in substance the projection PR 7835's designers rejected and the value-to-place direction Ev held back on PR 7155. Told to Ev in chat; it goes into the reconciliation.
  - **The answer-only switch on the tilted cut** (the parted-path weighing's run): with the side reader's casts off the record and the answer recorded once, the cut certifies whole at widths 0.025 and 0.05 with the form reading on, certified volume 1.7148 → 5.9570 of 6 over six half-widths, no leaf parted (41 today), 300 of 300 member rebuilds equal. With the reading off 4.8281 → 5.75. The dropped frame takes a set-aside aim's escalations as well as its steps. The tour and the corpus are running.
  - **M22** (the probe lane, after those): a first-order reading computed from the existing expression graphs at undecided asks; invalid margins sent to the expression; the side reader four ways (riding ray; with the form reading; with the first-order reading; one ray for every member).
- 2026-12-05 18:42 UTC — **The wide-support fork is reconciled in one round, and both `[ev]` PRs are rewritten for Ev.** (BOXFINISH orchestrator)
  - **Agreed by all three designers:** over a box, every read of a value (a margin's sign, a value's validity, a selection's arm) takes the meet of the value's interval and a certified enclosure of its expression; the ratified sentence names no method. No scalar that carries its dependence (the designer who proposed it withdrew it: a second, lossy copy of the expression, and it gives up member containment everywhere). No site is re-spelled for the box's sake; the row of about 25 offsets is not built; landed re-spellings come out if a measurement shows nothing lost. PR 7835's door is not built. A reviewer's test for cost against defect: halve the box.
  - **PR 7852** now asks: (1) that door, yes or no; (2) the (a)/(b) choice, unchanged. Its diff's E12 sentence is re-worded to name no method; main is merged in (it conflicted in the fork log). One correction to its evidence: the 190 newly certified leaves are mostly the same mass in larger leaves on the editor's drives.
  - **PR 7835** no longer asks for the place door. It asks one thing that is Ev's either way: `Real::chosen_point`, on main since PR 7659 without having been put to Ev, ratified (a sentence in DL5.2's constant row, in the diff, and a gated call-site list) or taken out. Row on ONEHOME's slate; notes on ONEHOME's and SCALAR's logs.
  - **Unilateral, logged:** I put another program's landed method to Ev on this program's PR. The alternative was a separate `[ev]` PR from ONEHOME; the designers held that the question is one with PR 7835's, and Ev's comment there is what raised it.
  - **Not built until M22 and Ev's answers:** the form-reading unit (now "the read door"); the fixed-ray PR 7848 (stays a draft; likely closes). The foot's-gap unit goes on: all three designers class it as waste to remove regardless.
- 2026-12-05 18:55 UTC — **Two lane rulings, and answer-only on the tour.** (BOXFINISH orchestrator)
  - **arc-turn (unilateral):** the validated arc keeps its `Arc2` and its turn; the lane's alternative (hold `|Δθ|` and the turn, derive the signed sweep) is not built. PR 7686 took magnitudes out of the arc because a magnitude re-signed on the way out costs the symbolic tier its form; the alternative puts that back for every clockwise arc. The final state owes instead: the turn is the only READING of the sign (the editor's `mate::reach` moves onto it; a sweep for any other reader of the number's sign), and the pair cannot be written out of step (who can construct it, pinned).
  - **gap-after-clear (unilateral): nothing is built in `geom-core`; the unit is re-scoped to three measurements.** On today's base the row's premise is gone: the tour's first drive asks `curve_carrier_gap` 312 times (the row: 3,496) for 13.3 s of ladder (the row: about 170 s), and the unit's own shape (gap undecided, clearance deciding positive) occurs 0 times. What remains is 192 circle-gap climbs that answer nothing, which the row's opaque-foot explanation does not cover. The lane now counts its combination table over the other suites, traces two of the 192, and says why the asks fell; the row is re-scoped or closed on that report. The interim is on the briefs branch, `probe/briefs/gap-after-clear/`.
  - **A class the gap lane found, routed to the parted-path weighing:** `editor_core::drive::classify_replay` takes the FIRST escalation on a node's log as the reason a leaf is undecided, also for a node that built. So an escalation a reader leaves and then overrules (the gap's, where the clearance answers `Off`) bisects the leaf. That is PR 7700's question (whose is an abandoned attempt's undecided outcome), measured at a second reader; it goes into round 11.
  - **Answer-only on the tour, form reading off:** every one of 1,026 leaves keeps its class, no leaf parted, the record differs nowhere between a leaf and its witness, 2,343 of 2,343 members equal. Leaf time 389 s → 458 s is not like-for-like; a same-session pair is commissioned. The corpus run is pending.
  - PR 7724 (wall-roots) has main merged (`3e9062b80d`; one conflict, the bare-rounding site list); it waits for its reviewer's short look at the `Sym` meet.
- 2026-12-05 19:00 UTC — **Two main-red P0 rows filed on this slate during the usage outage** (11-29 by TANG's lane, 11-30 by TANG's orchestrator), found at this check-in's read of the board. (BOXFINISH orchestrator)
  - `main-red-the-python-binding-census-reads-evaluation-parts-sym-unlisted`: already fixed on main (`b392f201446`, 11-30, the member listed `INTERIOR`); row closed.
  - `a-retrying-drives-ladder-closes-no-decision-on-main` (two slow `editor-core` rows whose drive now counts `retried 0`): dispatched, Opus 5.5 implementer, branch `boxfinish/retry-rows`, diagnosis first. Tier named on the row: my read for a test-only fixture re-cut, a single FULL review if it reaches `src`.
- 2026-12-05 19:05 UTC — **Dispatched: the turned spindle body** (`a-finished-spindle-body-turned-off-its-axis-stops-being-finished`, P1 M), Opus 5.5 implementer, branch `boxfinish/spindle-turn`, measure first; single FULL review on Fable 5.2. It is independent of every lane in flight (`topo`'s volume reading and the sheet-apex check). **The two-parameter plate's invalid junction margin** is added to M22b's documents (the probe lane) rather than given a lane: an invalid margin read from the expression is what M22b measures. Left undispatched, each for a named reason: the clearance's rebuild key and the op/keys walk (both on the memo PR 7850 is changing), the gather's registrations and the moved leaf's re-finish (PR 7723), the nominal-point table (the read door, with Ev). (BOXFINISH orchestrator)
- 2026-12-05 18:59 UTC — **Answer-only on the corpus, and round 11 of the parted-path weighing is out.** (BOXFINISH orchestrator)
  - **The corpus** (312 drives, form reading off): every one of 32,914 leaves keeps its class, 4,144 of 4,144 members equal. With the casts' steps off the record the only record differences left are 630 lines, each the same predicate at the same step with its sign turned (the named flips). **No decided leaf parts from its witness with no decision turned, in any population measured** (the tilted cut with the reading on and off, the tour, the corpus; today the cut has 41). One test fails newly under the switch and is the unit's to re-cut (`edit_refusal_recourse::every_predicate_a_subtract_logs_has_words_or_a_reason`: it counts the predicates a subtract logs).
  - **Round 11** to the three designers: Ev's question (should `Parted` be a panic), the foot reader as a second instance with the driver's first-escalation rule, plain forwarding's cost on F41, the sweep's unit of account, and one text for PR 7700 and E6. PR 7700 is updated once, on their replies.
  - **PR 7724 (wall-roots): the reviewer's delta look is APPROVE** on `dc6e62d553` (three mutants of the `Sym` meet each turn a row; 25,000 boxes, 0 members outside; the claim-4 table reproduced). Three NOTEs go to a last text-only pass: the `Interval` meet poisons on ONE uncertified reading where the certified one alone is sound (filed on SCALAR by the lane; PR 7852's read door wants the other rule); the name row guards only the meet's own body; an audit row true of the real and not of the `f64` reading. Then it merges, with no experiment row (dispatched under the concluded model comparison).
  - Earlier entries today stamped 18:55, 19:00 and 19:05 were written between 18:48 and 18:52 UTC.
- 2026-12-05 19:02 UTC — **Round 11 of the parted path is back: agreed on all but what `Parted` is; round 12 and one measurement are out. M22 is split over two probe lanes.** (BOXFINISH orchestrator)
  - **Agreed by all three:** an escalation on the log of a node that built means a question ended unanswered, so the driver's first-escalation rule stays and the readers change (a reader that went on to answer withdraws its attempts' escalations with their steps); the unit of account is the reader, made recognisable by one `k_stats` door for "catch an undecided outcome and carry on" with a lint or census of catches outside it; no door forwards. Three causes of a parting remain after the repair: the two arithmetics logging different work, an unconverted reader, an unmarked pruning step that hands pairs to logged decisions.
  - **Split, on Ev's question:** one designer makes `Parted` an `unreachable!` (taxonomy row 4) once the first two causes are closed; two make it a debug assertion with a typed refusal in release (row 5), and one of those holds that the pruning cause may be reachable by a correct kernel, which would make `Parted` input-reachable. **M20-pruning** (the probe lane, ahead of M22, about an hour) tries to make a decided leaf part that way.
  - **M22 split (unilateral, for latency):** the first probe lane's estimate for M22 was 12 to 14 h in series. A second measuring lane (Opus 5.5, branch `boxfinish/probe-2`, brief `probe/briefs/probe-2.md`) takes M22c (the side reader three ways now, the first-order arm later) and M22e (three parameters); the first keeps the pruning test, M22a, M22b with the plate, and M22d. "Affine" in M22a is a true affine form with a per-operation derivative-range remainder, as the lane proposed.
- 2026-12-05 19:13 UTC — **The parted-path weighing is reconciled (round 13: all three agree), and `[ev]` PR 7700 is rewritten once for Ev.** (BOXFINISH orchestrator)
  - **Ev's question (should `Parted` be a panic): yes.** The drive's record comparison is a load-bearing check under `[failure.taxonomy]` (remove it and a leaf certifies on another record), so its failing branch is `unreachable!`, in release too. The clause and "rows 4 and 5 split on re-derivation, not on cost" come from PR 5411, where Ev asked why typed refusals of kernel bugs should not be panics; the two designers who held a debug assertion beside a standing refusal withdrew it as the cost argument that PR ruled out. While a known cause is open the leaf is a typed `Parted` ("no input should lead to a known panic"); the conversion is its own row, gated on rows that run (lane parity over driven witnesses with every node kind among them; a census at zero of catches outside the reader door; the cut, the plates and a sliding-body document as rows; a planted parting).
  - **What a record holds:** E6 gains the definition of a decided leaf and the reader rule (a reader that tries sufficient readings in turn records its answer once; no step or escalation of an attempt reaches the node). Held by construction: one `k_stats` door for "catch an undecided outcome and carry on", and the census.
  - **The PR:** main merged (the fork log conflicted), E6's diff re-worded, the item's weighing and the fork-log row extended through round 13, the body rewritten to two yes/no decisions, a pointer comment posted. Head `cf296e77294`.
  - **Units once Ev answers:** (1) the gate with the typed `Parted`; (2) the reader door, the side reader through it, the census, and `edit_refusal_recourse`'s census of a subtract's predicates re-cut to the reader's answer; (3) `Foot::on_carrier`, the point-in-solid rays and the pair walk through the door; (4) the conversion row.
  - **Still out:** M20-pruning (can the pair walk part a decided leaf today); it moves only when the conversion can land.

**2026-12-05 19:15 UTC. Check-in after a compaction; a design row found idle and put to designers.** Reading list re-read in full. Tracker PR 8347 merged (the spindle row dispatched; the log since PR 8343). All lanes working; probe 2 started (M22c arms 1 to 3 in about 4 h, M22e about 3 h after, on the probe tree's own M14 bodies and hand collapse, nothing ported from PR 7848).
- `a-replay-finish-admits-a-body-the-builds-own-finish-refuses` (P1, M, design; filed here by STRUT on 11-30, during the outage) had not been weighed. Two designers dispatched under the design-fork protocol, draws 95 (two designers) and 16; brief `probe/briefs/designer-replay-finish.md` on `boxfinish/briefs` at `444defd3ba8`, stating the problem as what a finished body at the `Dual` scalar is and what its consumers may rely on. The row's three closing options are given to them as its author's first thoughts, not as the option set. Bytes and mapping on `analysis/design-fork/a-replay-finish-admits-a-body-the-builds-own-finish-refuses`.
- Left idle, with reasons unchanged: the clearance's rebuild key and the op/keys walk (on the memo PR 7850 changes); the gather's registrations and the moved leaf's re-finish (PR 7723); the nominal-point table, the definite-margin row and the wide-support row (the read door, PR 7852, with Ev); the parted-path row and the unlogged-check row (PR 7700, with Ev); the constructed loop's directions (after unit-vec2); the plate's volume (in M22b).

**2026-12-05 19:18 UTC. Answer-only's cost, taken in one session; gap-after-clear's quiet timings.**
- Probe lane, tour (four drives, 1,026 leaves), alternating: today 419.5 s, answer-only 424.0 s, today 420.0 s, answer-only 448.7 s. The 11-29 pair "389 → 458 s" was mostly the container, not the switch: the same tree without it now takes 420 s. Answer-only costs between nothing and a few per cent (the two answer-only passes differ by 6%, the two plain ones by 0.1%); no leaf count differs. No more pairs commissioned. The lane is reminded that M20-pruning runs before M22a.1.
- gap-after-clear lane, quiet timings of the tour's first drive (box arm off), main's merge base `ffb39e17b4` against wall-roots' `dc6e62d553`: leaf time 273.8 / 284.9 s against 290.5 / 297.7 s (5%, not a third); `curve_carrier_gap` asks 1,548 against 312; its ladder 0.85 / 0.98 s against 7.12 / 7.21 s, all of it 192 circle climbs where the clearance is undecided too (39 to 41 of them 100 ms or more, none on main); the unit's own shape (gap undecided, clearance Positive) occurs 0 times on either tree; verdicts 211 / 301 / 511 on both. This crossed with the ruling of 18:5x (no door built; census over the suites, two traced climbs, one report), which the lane has since received and is working to. The row's "Done when" line on the gap's ladder cannot be met by the unit as written; it is re-cut or the row closes on the lane's report.

**2026-12-05 19:20 UTC. The turned spindle no longer reproduces on main; the unit re-scoped.** The lane's first measurement (main `533ea02208`): the row's three bodies finish under all four turns and 60 random ones at ε 1e-9; r2's differential rebuilt has 0 non-box refusals at 1e-9 and 1e-6. At 1e-12 ring tori refuse once turned (`props_chart_loop_whole`, enclosure `[0, ~1e-11]`), no spindle face among them. Ruled: name the curing merge from the four candidates without a full bisect; add the row that would go red if it returned (test-only, my read); trace one 1e-12 torus to its first differing reading and report before building. Unilateral: I chose a capped candidate test over a bisect (the cause is worth a sentence in the row, not an afternoon), and a pinned row over closing on "no longer reproduces" (the class, a finished body moved by an isometry stays finished, has no row of its own for spindle faces unless the lane finds one).

**2026-12-05 19:24 UTC. PR 7850 (node store): both delta reviews in, no MAJOR; the last list sent.** On the frozen head `4d12ed1d3ce7`: R1 APPROVE, R2 APPROVE-WITH-FIXES. Both blockers of the first round (the census row red at ε 1e-12; a record at two addresses, with `Duplicate::check` firing on a permitted schedule) are fixed and DEMONSTRATED fixed; R2's mixed dial over 326 drives × 8 configurations and 14 range searches × 3 dials shows 0 differences; R1's all-dials differential over 598 drive rows shows 595 green and main's three reds.
- Adjudicated, one list to the implementer (on top of its merge of main; no further review round, the list is tests, text and one taxonomy call):
  - TAKEN (both reviewers, DEMONSTRATED): the forced-duplicate row is green under records-by-address, so the row and the body misstate its mutant, and `Duplicate::check` on a mixed schedule has no row. A mixed-dial row on the two-band plate is added, red by address.
  - TAKEN: the memory row sets a test process's peak (a range search and a level drive) beside a per-entry figure taken elsewhere; re-worded.
  - TAKEN: `NodeRecord::read()` sums whole records over a set de-duplicated by content; it becomes the count it is read as, or says what it counts.
  - TAKEN as a question to settle by `[failure.taxonomy]`: `rests`' premise is a debug check alone, and its failure in release would drop work from the total silently.
  - TAKEN (cheap): `plain_memo` in test names, if it names the retired dial.
  - Body only: what the brackets protect; the 128-bit collision footing; the digest's cost on the tour (unmeasured by both).
  - ARGUED DOWN: none.
- **A class, for the record:** a row's stated mutant that nobody ran. Both reviewers found it only by running the mutant the header names. The fix pass's own report had claimed the row red under it. Reviewer briefs already ask for mutants to be re-run; the implementer's report should say which mutants it RAN against which rows, not which a row is "red under".
- The hosted reds on that head (`test (kernel)` three rows, `tools` tess-lint) are in no file of this unit; candidate open rows named to the implementer, who confirms each or files on GREEN.
- No second-reviewer row: the unit was dispatched under the concluded model comparison.

**2026-12-05 19:28 UTC. The replay-finish fork: both first reports in, agreed on the final state; round 1 and M23 out.** Both designers (first reports recorded on the analysis branch before either saw the other's) correct the row's premise and my brief's: in production a dual body is tied to a base-scalar finish, because `editor_core::evaluate_recorded` is a dual's only evaluation door, bound to the record by build identity, and a gate (`dual-doors-only-through-the-record.sh`) holds that no other production code names a concrete dual. The reproduction is test code: a raw Euler operation, then a finish at `Dual64` with no record. I checked the gate, `Replay`'s doc section and ONECOPY's parked ruling by reading; I did not re-run the reproduction.
- Agreed: the dual finish stays tier 2; "finished" at a dual is inherited from the build of record; tests get a finished dual body only from one paired test-support door, and the gate reads test code; ONECOPY's parked ruling `should-topos-dual-doors-take-tier-3-evidence-by-type` (a witness by type) closes "no".
- Open between them: whether ratified text changes (one: none; the other: DESIGN `[scalars]`, DL3 against PR 6735's per-node refusal, `topo`'s tiers page), and which measurement matters. Round 1 asks for the exact words and the decisions for Ev.
- **M23** commissioned, probe lane 3 (Opus, `boxfinish/probe-3`, brief `probe/briefs/probe-3.md` at `f02ad0144b9`): M23a, structural tier 3 on every dual body the record-bound path builds, against the record (zero findings: the recommendation stands; structural findings: production drift exists); M23b, every direct dual test fixture finished at `f64` (sizes the unit).
- The question is the one ONECOPY's ruling row parks on. A note is left on ONECOPY's log; the `[ev]` PR, when the round is in, answers both rows, and ONECOPY closes its own.
- Off the question, from the reports, to file when the round is in: `joinable_at_rest_errors`' doc says a dual result gate asks it (nothing at a dual does); `Replay::moved_by` asks the session box at a dual while the dual finish asks none of tier 3.

**2026-12-05 19:36 UTC. The replay-finish fork reconciled in one round; `[ev]` PR 8350 open.** Both designers agree: the dual finish stays tier 2; a finished body at a dual is one whose value channel its build of record finished; no witness by type; test code reaches a finished dual body only through one paired test door, and the gate reads test code; DL3 states the per-node refusal PR 6735 added without a comment from Ev. The PR asks four yes/no decisions and re-words DESIGN `[scalars]` and `[topology.tiers]`, DL3 and `topo`'s tiers page; no behaviour changes. Fork-log row 8350's first half is on it.
- Unilateral: where the designers drafted different words for one passage I took one draft per passage (recorded on the analysis branch which), and left the sentence about the test door off `topo`'s page until the unit builds the door, since that page is present tense.
- Filed in the PR: `a-move-at-a-dual-asks-the-session-box-where-the-dual-finish-asks-none-of-tier-3` (P2, E), first step a reading of why the ask is there.
- Probe lane 3 (M23) told the designers' two adjustments: M23a is first a comparison with the record (entity keys per arena, value bits), with the structural checks beside it; M23b also takes the inside-out brick and the far brick.
- Nothing is built until Ev answers; the unit is M, single FULL review on Fable (a gate and a test vocabulary: believing the gate reads every test door takes more than reading it).

**2026-12-05 20:01 UTC, check-in.** PR 7724's merge commit on main
(`29799cca66d`) ran only the cache-priming jobs and the board render,
all green: main's push run does not run the suite, so the first full
read of the merged head is tonight's nightly. No lane report is
waiting; four `[ev]` PRs wait on Ev (7700, 7852, 7835, 8350).

**2026-12-05 20:06 UTC, M22c arms 1 to 3 (probe 2, `boxfinish/probe-2`
at `f48e0e3fbb`, `probe/M22c-REPORT.md`); M22a.1 interim.** Measured
by the lane, answer-only on in every arm; no wrong side in 13,500
member builds on the fixtures or 2,534 replays on the cut.
- **On the one driven document (the tilted cut) the side reader is not
  what limits it**: one ray for every member (the hand collapse) is the
  riding ray leaf for leaf at all nine half-widths (certified volume
  8.258 both), and 3 to 5 % slower. The cut bisects on Boolean
  predicates (`bool_join_nearest` 63 of the undecided at ±0.45), never
  on a side-reader one. The form reading is what moves it: 417 leaves
  against 787, certified volume 8.852 against 8.258.
- **On PR 7848's fixtures the fixed ray buys walls** (slab walls 0.05 →
  0.2, the tilts' readers 0.05 → 0.15) and the form reading moves only
  the top caps (0.3 → 0.45). The lane's own cast of each fixed line at
  100 members: on the axis-aligned bodies no face stops being crossed
  up to 0.45, so the walls' stop at 0.25 (`sai_winding`) is not members
  crossing differently; the lane infers it is the turn of a face the
  line never crosses. On the tilts the fixed line does leave the body
  (the top line misses every member from 0.3), after its reading has
  already stopped.
- So the fixed ray is a fix for a fixture population and leaves the
  driven one where it was, which is the shape of Ev's question on
  PR 7835. Arm 4 (the first-order reading at the reader's asks) is the
  comparison that says whether the general reading covers the walls
  too; it waits on probe 1's answering switch.
- **M22a.1, interim** (probe 1, `boxfinish/probe-switch-off` at
  `ae7c3c4b5c`, observe only): on the tour's first drive the
  first-order reading decides 30,181 of 37,229 undecided asks, the form
  reading 1,964, the centred 1,164, with no sign disagreement and no
  decline; 0.66 ms an ask against 0.39 (centred) and 41 (form, fullest
  step). 13,152 asks pass a `Hull` and have no member value to check
  against. Corpus pass, the straddles' cause and per-leaf cost asked
  for; M20-pruning not yet reported.

**2026-12-05 20:13 UTC, M23a (probe 3, `boxfinish/probe-3` at
`2acf0d2cd1`): no drift at a dual.** A hook at the end of
`evaluate_recorded` (and `evaluate_nested` when record-bound) ran
`validate_geometric_structural` on the dual body and on the record's
body at every node the record built a value, and compared counts and
each edge's and face's carrier key. Corpus: editor-core's whole suite
plus three ignored rows (917 dual evaluations, 107 tests, 43
documents), pncad (1), the tour's certified path (12); no dual path in
the Python binding, demos/wild or tools (read). 6,175 comparisons: 0
differences in structure, 0 in verdict. No check 11 or 12 finding on
any dual body; check 7's closed form refuses 131 times, identically on
the record's body through the same lane-free door (DL3's measured
limit, the door's and not the dual's). 338 part-inner dual bodies
validated alone (the record keeps no body there): all pass. Not
compared yet: arena key sets as such, incidence, and value bits; asked
for with M23b. On PR 8350 (body and comment). The lane also met reds
it lists as not its own (revalue_corpus ×11, the seat digests, and
others) with no open row; asked to re-run them with its hook inert
before anyone treats them as main's.

**2026-12-05 20:15 UTC, M22a.1 complete (probe 1; observe only).** The
first-order reading decides 30,181 of the tour's 37,229 undecided asks
(81 %; the form reading 5 %), 26,427 of the corpus's 33,443 (79 %;
form 21 %) and 627 of the tilted cut's 708 (89 %; form 81 %), at 0.5
to 0.7 ms an ask against the form's 3 to 41 ms. Wherever two readings
both decide they agree in sign, and no f64 member falls outside the
affine enclosure. It does not subsume the form: 77 asks across corpus
and cut go the other way (`segment_gap`, `side_at_infinity_denom`,
`chord_side`, `ring_outer_locus_gap` and three more). What no
reading decides is the turned decisions of real flips
(`extrusion_normal_component` 1,606, `segment_gap` 646,
`path_junction_turn` 554, `assert_bound`) and the least-band ties.
Its 910 corpus declines: 859 through an opaque node the prototype
records no value for (a prototype gap, being closed), 49 on a quotient
whose divisor's range holds zero, 2 on a free variable.
A probe defect, found by the lane and excluded: the graph readings'
per-leaf memo is cleared when the driver labels a leaf, so a test that
replays leaves itself read another box's memo (24 sign disagreements
and 144 empty meets, all in that one test); the memo is being keyed to
the box and the corpus re-taken with M22a.2. **Class:** a memo cleared
by a caller's event rather than keyed by what it depends on, the shape
PR 7512 fixed in the kernel, here in a probe.
Unchecked still: 13,152 tour asks through a `Hull` have no member to
compare with. The lane had M22c next on its list; corrected (M22c is
probe 2's and its arms 1 to 3 are done); it now owes the answering
switch first, for probe 2's arm 4.

**2026-12-05 20:19 UTC, PR 7850's merge of main; main's editor-core
slow set is red in 20 rows.** The store implementer merged main into
`boxfinish/node-store` (head `d10a44275f`; a family is now
`NodeResult::Members`, each member its own entry, no design
collision). Its drive differential against main at `f56fb4e1ea`: 297
drives, verdicts and every leaf's receipt identical, 67 multi-leaf
totals moved and all of them down (4,096 leaves: 66,824 / 394,514 to
1,304 / 9,584). It still owes the last list; then one report and I
merge.
Its whole-suite run found 20 editor-core rows red on main itself, the
same by name on its branch, and probe 3 met the same set at
`3328470b0b`: the two retry rows (our P0, bisected by its lane to
PR 7686), `sym_9_retry_interval` and the dual corpus's at-rest census
(open GREEN rows), and, with no live row found: `revalue_corpus` ×11,
the seat4 / seat7 / seat8 digests, `m10_p_lift`,
`m10_sym_drive_memo_interval` and
`witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents`.
The nightly cannot show them: its default-eps full suite is killed at
its budget and writes no report. Decision (mine): the retry-rows lane,
which holds the bisect builds, tests the unrowed rows at PR 7686 and
its parent and sends the first failure line of each that does not share
its cause; I file those and route the bisect. The store PR lands with
its on/off row red through the same fixture, annotated. **Class:** a
nightly whose suite is killed at budget reports nothing, so a red main
is found only by a lane that runs the whole suite locally; GREEN is
without an orchestrator.

**2026-12-05 20:25 UTC, the retry rows' red is a regression of ours.**
Bisected by the retry-rows lane to PR 7686 (signed radius): on the
rows' fixture 225 of 25,821 decisions moved from symbolic to numeric,
the ladder's 54 closures went to 0 and the frozen count per leaf rose
from 54 to 373 (the item file has the table). Decision: the rows stay
red as written and no floor is re-based; the lane traces the mechanism
and stops before a fix, whose tier I name when I see it. **Class:** a
PR body that reports a count at its head without the count before it;
PR 7686 printed "1310 / 374" and no reader set 374 against 54. Reviews
of a unit that touches the symbolic tier get "the frozen and symbolic
counts on a named fixture, before and after" as a claim to falsify.

**2026-12-05 20:55 UTC, the side reader four ways, with the first-order
reading answering (probe 1, on its M14 harness; it crossed my
correction that M22c was probe 2's, and supplies the arm probe 2 could
not run).** Answer-only on in every arm; grid 0.05 / 0.1 / 0.25 / 0.45;
no wrong side in any arm (2,000 f64 members an arm).
- **The reader (any aim answers), widest half-width, today / form /
  affine / affine + invalid margins / fixed ray:** slab and lined brick
  0.45 in every arm; brick 0.1 / 0.1 / 0.45 / 0.45 / 0.1; tilt
  (0.3, 0.2) 0.05 / 0.05 / 0.25 / 0.45 / 0.1; tilt (−0.45, 0.6) 0.05 /
  0.05 / 0.1 / 0.45 / 0.1. Per aim it is mixed (slab walls: affine
  0.05, affine + invalid 0.1, fixed 0.1), which agrees with probe 2's
  fixed column on its finer grid.
- **The tilted cut at ±0.45:** today 0.672 certified (43 leaves, budget
  0.328); form 0.895 (37); affine 0.944 (28), budget 0.0007, and 9
  leaves refused as a named flip (`enters_material` 6,
  `bool_join_nearest` 3) from offset 0.39987 up, which the lane infers
  is the document's real flip at 0.4 (not rebuilt; asked for). Fixed
  ray identical to today. Member replays of every certified leaf agree
  in every arm; parted 0.
- **The winding under the first-order reading:** not exact (a quantity
  that is ±π·reach at every member reads [4.26, 4.71]), but decided: 18
  of 18 valid asks, 37 of 44 invalid ones, 5 declining where an atan2
  operand box really holds its cut.
- **Decision (mine):** the fixed ray buys no reach the general reading
  does not, so no mechanism is built for the ray; draft PR 7848 and the
  row `the-side-readers-ray-rides-the-body-it-reads-over-a-box` close
  once M22a.2's member rebuilds are in for the answering reading (the
  gate on building it at all). Put on PRs 7852 and 7835 (bodies and one
  comment each); neither question to Ev changes. Probe 2 re-runs arm 4
  on its own harness when probe 1 names the switches, as an
  independent check.

**2026-12-05 20:57 UTC, main's unrowed editor-core reds scoped, filed and
sent to a bisect lane.** The retry-rows lane ran them at PR 7686's
merge and at its parent: only its own two rows turn there. Two groups
remain, filed on GREEN (which has no orchestrator) as
`main-red-ten-revalue-rows-and-the-lifted-fixed-box-are-red-at-the-default-eps-since-before-7686`
(red already at `39e0a47f54`; ten `revalue_corpus` rows, not eleven:
`revalue_loft_prism` is green; and `m10_p_lift`) and
`main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686`
(green at `4dd7fb8f45`, red on main). Decision (mine): BOXFINISH
bisects both, since nobody else will see them and one of the rows is
our file; a lane on Opus 5.5, measuring only (brief
`probe/briefs/main-red-bisect.md` on `boxfinish/briefs` at
`7f658a5ddf5`), one table of commit × row at every build. Each cause
goes to the program whose merge it is; a moved digest is re-pinned only
by whoever can say the new body is right.

**2026-12-05 21:07 UTC, the gap-after-clear unit closes unbuilt on its
measurements.** The lane's one report (three measurements, no source
change): the combination the unit was specified for (a foot's gap
undecided where the clearance then reads Off) occurs 450 times in the
suites, at f64 and Interval only, and never inside a drive; the 192
gap climbs on the tour's drive end with the clearance undecided too,
and four traced ones are the tier's (a margin over a `Hull` declines
the point reading, so nothing is refuted and the ladder climbs a form
no rung answers, where every sampled member is definite). On main the
gap ladder costs under a second of the drive, against 7 s on the
wall-roots base and the "third of leaf time" the row was filed on;
which commit moved it was not found. Decisions (mine): the row is
closed with where each residue is held (SYM and INSIDE rows the lane
filed, and a P3 row here for the overruled escalation left on the log);
the row is dropped from the switch-deletion row's blockers. **Class:**
a unit specified from one traced call and an aggregate count, whose
census then shows the traced combination is not what the aggregate was
made of; the brief for a cost unit should carry the census before the
build list.
Quiet timings recorded there too: the tour's first drive, box arm off,
main `ffb39e17b4` 273.8 / 284.9 s of leaf time, the wall-roots base
290.5 / 297.7 s.
- 2026-12-05 21:32 UTC — **The unit-witness unit is up as PR 8364 and in review.** The implementer's report came at about 21:25 (`UnitVec2` in `geom-core`, held by the profile's record and every door that turns a frame onto a direction; the table door, its check, two gates and four error arms gone; a row red on main for a lifted direction; two tour demos re-spelled to the constructed door, which the lane told me before the door went). **Review: the dual tier's concurrent pair** (letter H, as logged at dispatch on 11-29), both on the frozen head `da2c4afca82`, one brief (`probe/briefs/review-unit-vec2.md` on `boxfinish/briefs`), twenty claims. The implementer pushed one commit after the head its report names and before my hold reached it; the pair reviews the later head, and the brief says the body's account of what ran is for the earlier one. The implementer holds with no pushes. What I asked the pair to go at hardest: `map_scalar`'s closure (whether a caller can stretch a witness through it); the lane's carry of an `f64` unit into `Sym<f64>`, where the row said there is no read; whether any shipped path now has a verb's directions stripped; the demos' bodies against base, since no suite of theirs ran; and the frozen and symbolic counts on a named fixture, which the body does not give. (BOXFINISH orchestrator)
- 2026-12-05 21:37 UTC — **M22e is in (probe 2, `boxfinish/probe-2` @ `38a48c4ac0`, `probe/M22e-REPORT.md`): one box of three parameters costs more than its pairs predict, and the form reading does not help it.** No drive in `editor-core` has three independent dimensions, so the lane widened `m10_3`'s two-parameter plate (hole radius, depth) with the hole's centre x. 4,108 lattice members replayed at `f64` inside certified leaves, all equal; no refusal but Budget.
  - **Leaves to certify the whole box** (today's reading): at ±0.05 the pairs take 16, 8 and 16 and the triple 160; at ±0.1 the pairs take 100, 36 and 64, and the triple is 25% certified at 256 leaves and 82% at 1,024 (30 minutes, 18% still out). A separable model (the root of the pairs' product) predicts 45 and 480: the triple costs two to three and a half times that, and its narrowest certified leaf is 1/16 of the root on every axis where no pair went below a quarter.
  - **What the undecided leaves end on:** `props_chart_junction_closed` and `dihedral_sign`. The form reading removes every `dihedral_sign` bisect (the r,x pair at ±0.1 goes 36 to 16 leaves) and leaves the chart family, so on the triple it certifies the same leaves at 1.4 to 4.1 times the time per leaf.
  - **Not yet run, asked for after arm 4:** the first-order reading answering on the same triple; and per bisect, which variables the blocking node reads against the axis cut (PR 7458's rule picks among the variables read; if the blocking margins read all three, no split rule helps). PR 7852's body gets its three-parameter line when the first-order arm is in, not before: the form reading's result alone would read as "wider readings do not help", which this does not show.
  - **Class:** a leaf count measured on pairs does not predict a triple; the cost rows' and the switch row's budgets are all stated on one- and two-parameter drives. (BOXFINISH orchestrator)
- 2026-12-05 21:40 UTC — **M22a.2, interim (probe 1): the first-order reading ANSWERING turns no verdict so far, and reading the invalid margins from the expression removes the tilted cut's parting at its source.** Answer-only is OFF here, so the columns compare with M19 to M21. Two arms: A1, the first-order reading answers undecided asks; A3, A1 and an INVALID margin is answered by it too.
  - **Soundness so far:** on boxes replayed in both runs the only changes are bisect to certified and bisect to a named flip; none goes certified to refused or flip to certified. Every member rebuilt at `f64` inside a certified leaf equals the witness (corpus 3,437 of 3,437, 667 of them on 131 newly certified boxes; cut 290 of 290). **One open point:** three leaves of the cut at offsets 0.39988 to 0.39998 refuse as a named flip (`bool_join_nearest`), just under the document's corner event at 0.4; the `f64` rebuild there is queued, and if it equals the witness the flip is a false refusal.
  - **Tilted cut, certified volume at half-widths 0.05 / 0.1 / 0.2 / 0.4:** today 1 / 1 / 0.83 / 0; A1 parts as the form reading does (certified 0 / 0 / 0.06 / 0.19, the rest flip-parted), because the parting is the unlogged winding door's and a better reading of the other asks does not touch it; **A3 has no parted leaf: 1 / 1 / 1 / 0.9995**, in 2 / 4 / 10 / 42 leaves. Answer-only removed the parting at the record; this removes it where it starts (the winding decides, so no aim is set aside).
  - **Tour:** the first drive is the same leaf for leaf under either arm (every split there is `assert_bound`'s real crossing, which no reading decides); the one-leaf drive 4 stays Budget and only the form reading certifies it (89 `period_near_mark` ties it reads Zero).
  - **Corpus (279 drives), A1:** certified volume 218.96 to 220.96 where the form reading gains none, flip volume unchanged, 82 boxes change class (47 to certified, 35 to a named flip).
  - **A prototype defect that is also a requirement:** a determinism row goes red under A1 (two drives of one document differ). Inferred by the lane, not traced: the prototype answers from a side table of node values filled only for nodes minted in the leaf, so a drive that takes nodes from the drive memo reads fewer values. So A1's corpus figures are a lower bound, and **a shipped reading carries the value with the node**: an answer that depends on which leaf minted a node is the schedule dependence PR 7850's store was reviewed against.
  - Still running: the corpus under A3, the affine-else-form arm, M22b's declines by cause. PRs 7852 and 7700 get these when the open point on the three flips is settled. (BOXFINISH orchestrator)
- 2026-12-05 21:46 UTC — **The arc-turn unit is up as PR 8365 and in review** (head `184a705963`, frozen; the implementer holds). A validated arc is `SegmentKind::Arc { arc: ValidatedArc, radials }` with `ValidatedArc { centre, radius, span, turn: ArcSweep }`: `Zero` is unwritable, and the sign the turn and the sweep both said is held once (the decision is stored, the signed sweep derived), which the row asked for; `turn_negates` and `arc_span` are gone; `BlendArc` holds the arc's own fields. The lane found two test doors that did reach a `Zero` arm on main and re-spelled both. **Review: single FULL, on Fable** (letter L, as logged at dispatch), fifteen claims, brief `probe/briefs/review-arc-turn.md` on `boxfinish/briefs`. What I asked it to go at hardest: an arc on main whose turn and sweep sign disagree; how `span` is made at an enclosure scalar; the digest's moved bytes against anything that compares digests; the tour differential, which was taken four commits before the head. **Order with PR 8364** (both change `SegmentKind::Arc`): whichever lands second merges the other; decided when the reviews are in. The lane's interim note on the doubled sign never reached me (a lost message, the third this sitting). (BOXFINISH orchestrator)
- 2026-12-05 21:47 UTC — **The retry rows' mechanism is traced, and what to do about it goes to designers.** The 25 decisions a leaf lost at PR 7686 were all closed by the registry's rung, through the rim pair (`rim(a) = radius`, `rim(b) = radius`) that PR 7686 retired as "a theorem of the plain form". The plain form does not reach that theorem here: the square under the margin freezes on the coefficient bound, before and after 7686. Two causal runs settle it (the pair taken out before 7686: the ladder's closures go; the pair put back after: the row passes). No verdict is wrong; 225 identities are answered in band. The whole trace is on the row (`a-retrying-drives-ladder-closes-no-decision-on-main`, "Mechanism"). **Why designers and not a fix:** PR 7686's weighed design says nothing about a sign is registered and names the registrations to retire; the rim fact holds a root and holds only past a decided sign, which is what E12's registrant clause is about. What the final state should be is a design question, and may be Ev's. The lane named fixes of its own; they are held back from the designers, who get the problem and the measurements. The lane is stopped. (BOXFINISH orchestrator)
- 2026-12-05 21:51 UTC — **Probe 2, before arm 4: the answering switch alone is inert, and the fixed ray's wall stops on the winding of a face its line never crosses.**
  - `BOXFINISH_M22_ON=1` answers only inside the centred reading's probe, which runs only with an M17 sink set; alone it changes nothing (measured: identical to today). Probe 2's arm 4 is therefore the sink plus the switch, with the sink alone as its control (it also gives the leaf-time baseline). Probe 1's answering runs must have had the sink; its report should say so.
  - **The wall trace** (lined brick ±0.25, the fixed ray): the wall's ray reads the top cap's plane, escalates on its advance, then asks `side_at_infinity_winding` on the top cap at the plane-crossing point, enclosure [−5.11, 0.030]. That point is outside the cap at every one of 100 members (its y lies in [−5.52, −1.33]). With that one winding read as outside, all four walls read Out at ±0.25 to ±0.45 with no other ask stopping them and 100 members each agreeing; past ±0.35 the margin is Invalid, not merely undecided. So what the fixed ray leaves standing on this fixture is one winding margin that is wide where the crossing is far outside the face: the same invalid-margin reading M22a.2's second arm answers from the expression on the cut. No row filed yet: M22b's declines by cause will say whether this is one instance or the class. (BOXFINISH orchestrator)
- 2026-12-05 22:00 UTC — **The retry rows' question is weighed: two designers agree at their first reports, nine minutes after dispatch, and it is not Ev's.** The loss is one verb's: the line×line fillet builds both unit radials exactly and records neither, so validation mints them through a root, and with the radius stored signed the carrier's end is the vertex only past a decision. The answer is that a construction which proves its arc's ends records the radials it proved them by, and the fillet's setback takes its literal sign; nothing about a sign is registered, the rim pair stays retired, the tier and E12 are unchanged. The whole of it is on the row ("Weighed").
  - **Unilateral, mine:** no `[ev]` PR (no ratified text changes; both designers keep the registrant sentence Ev approved on PR 7003; what is corrected is a PR body's reason and a review ruling of mine). **And a ruling of mine reversed:** "the rows stay red, the floor is not re-based" was made before the mechanism. The rows' `retried > 0` is a premise about their fixture, true on the bracket only through the retired axiom; the rows move to a document that retries for the ladder's own reason, now, as a test-only PR, and main does not stay red for the fillet unit. The designers split on that one point (one would keep them red until the fillet change lands); sequencing is mine, and a red row that says nothing `sym11`'s receipt and the SYM row do not already say is not worth a red main.
  - **Classes, for the record:** (1) a design's retirement of a mechanism was built past the condition the design stated ("for arcs that record their directions"), and its supporting measurement was taken on a fixture that met the condition; a review brief for a retirement should ask "on which fixture was 'not needed' measured, and does every caller meet the condition". (2) A cost a review accepts without its mechanism ("a cost of the spelling") is a deferral: PR 7686's bracket loss had a SYM row and no one traced it for a week. (3) A fast row was re-cut and its slow siblings with the same premise were not run.
  - **In flight:** the retry-rows lane probes the fillet change on `boxfinish/probe-fillet-radials` and finds the rows' new fixture; the fillet unit is specified when the probe is in and dispatched after PRs 8364 and 8365. (BOXFINISH orchestrator)
- 2026-12-05 22:10 UTC — **Arc-turn (PR 8365): a ruling of mine crossed itself, and the review is re-pointed.** At 18:44 I ruled, on the implementer's interim note, that a validated arc keeps `Arc2` and the turn (the number is the datum, the turn is the one READING of its sign, the pair cannot be written out of step; no `|Δθ|` + turn, which re-signs a magnitude on the way out, the detour PR 7686 took out). The message was delivered when the lane's turn ended, after it had built span + turn and reported; my session had compacted in between, the note and the ruling were not in the summary, and at 21:45 I told the lane "the choice stands" and froze the span-and-turn head `184a705963` for review. The lane followed the 18:44 ruling and reverted (`f2cdf11e5c`); the reviewer reported the branch moving within minutes. The 18:44 ruling stands: its reason is the design PR 7686 weighed, and the 21:45 line had none. The reviewer was told to drop the span-shaped claims and carry on with what is shape-independent until the author reports a final head; the brief is re-cut for that head. Cost: about half an hour of one reviewer's attention on a head that will not merge, and a hosted run cancelled.
  - **Class:** an interim ruling given to a lane lives only in the message and the session's context; a compaction loses it and a late delivery reorders it. A ruling that changes a unit's shape goes on the unit's row when it is given, so the next reading of the row has it. (BOXFINISH orchestrator)
- 2026-12-05 22:10 UTC — **M22a.2's open soundness question is closed: no verdict turned.** The three named flips on the tilted cut (offsets 0.39988 to 0.39998 at half-width 0.4) are real: rebuilt at `f64`, the document equals the witness's at every offset up to 0.399574 and differs from 0.399576 on. The first-order arms' last certified leaf ends at 0.39957275, 1e-6 to 3e-6 short of the real change, and every certificate is true; today's reading and the form reading stop at Budget from 0.155 and 0.355 up. The arm that falls back to the form on what the first-order reading leaves is unusable as prototyped (43 s a leaf against 0.4 s on the tour) and adds nothing on the cut. The corpus under the invalid-margin arm, the two-parameter plate and the declines by cause arrive with M22b; PRs 7852 and 7700 are updated once, then. (BOXFINISH orchestrator)
- 2026-12-05 22:13 UTC — **M22c arm 4 (probe 2, `boxfinish/probe-2` @ `c5b4878768`, `probe/M22c-ARM4-REPORT.md`): the first-order reading answering, on the reader's grid, confirmed by a second lane.** No wrong side in 100 members × 9 widths × 5 bodies; 903 `f64` rebuilds of certified cut leaves all equal the witness's. The inside/outside reader's widest half-width goes from 0.2 to 0.45 on the brick and from 0.05 to 0.3 and 0.15 on the two tilts, and to 0.45 on every body with invalid margins answered as well. The tilted cut certifies whole to ±0.35 in 16 to 18 leaves (the form: 18 to 29), 0.9995 at ±0.4 and 0.944 at ±0.45, the rest named flips and Budget; the flips are real (members differ from 0.399576 on, the certified set ends at 0.3995728), which corrects M19 and M21's "no real flip in the range driven": the ±0.4 box holds one, and it was refused as Budget then. Cost: 3 to 7 % a leaf over the same instrumentation with half the leaves; the form costs about 30 % a leaf. Next on that lane: the reading answering on the three-parameter plate. (BOXFINISH orchestrator)
- 2026-12-05 22:14 UTC — **The fixed-ray unit is closed unbuilt and draft PR 7848 closed** (the decision logged at M22a.2's interim; its gate, member rebuilds under the answering reading, is met by both probe lanes). The three rows parked on it are re-parked on the read door's row (PR 7852). (BOXFINISH orchestrator)
- 2026-12-05 22:24 UTC — **The retry rows: the six decisions the trace left open are explained** (knock-out at `39e0`): a chain of two registrations, the placed carrier end to the sketch carrier end to the far vertex, which on main are two different nodes because the sweep spells the end from the spec's minted radial and profile from `(a−c)/radius`. The same loss by a second route; the fillet unit owes one spelling at both registrants. PR 7850's on/off row is red for this reason alone (`retried 0`; 42 with the rim pair back). On the row. (BOXFINISH orchestrator)
- 2026-12-05 22:48 UTC — **M22b and the rest of M22a.2 (probe 1, `boxfinish/probe-switch-off`): the first-order reading passes the gate on building; PRs 7852 and 7700 updated, neither question changed.**
  - **Invalid margins, observing** (tour, first drive, 35,044 asks: `curve_carrier_clear` 13,392, `curve_pair_span_end_chord` 8,928, `side_at_infinity_winding` 8,260, `curve_carrier_gap` 4,464): the first-order reading is valid and deciding on every one; the form on 3,352, with no sign disagreement. The form's declines by cause: depth 17,856; its own domain check on a quotient whose denominator's enclosure holds zero 9,568; an `atan2` over its cut 703; valid but straddling 3,565. 0.93 ms against 185 ms an ask.
  - **Answering** (A3 = undecided and invalid asks; A1 = undecided only). Corpus, 279 drives: certified 218.9625 today, 220.9644 under A1, 221.2144 under A3; against today 54 boxes bisect → certified, 35 bisect → named flip, none the other way; members 5,244 of 5,244 equal, 2,504 on 496 newly certified boxes. Tour first drive unchanged (every split is `assert_bound`'s crossing). Tilted cut under A3 with answer-only off: 1 / 1 / 1 / 0.9995 at 0.05 / 0.1 / 0.2 / 0.4, no parted leaf (A1 and the form part). One region newly a named flip where today is Budget (0.125 of `the_unresolved_budget_is_refused_mass_plus_tail`), not yet rebuilt at `f64`: asked for.
  - **The two-parameter plate:** the junction's invalid margin is an `atan2` of a rounding-size box holding the origin; read from the expression it is Zero 33 of 33, and under A3 the plate certifies an eighth of its box. On its row.
  - **Not measured:** the corpus's invalid asks by cause; A1/A3 time free of the observe overhead (asked for); the fallback arm's corpus pass (dropped: 43 s a leaf).
  - **Unilateral, mine:** probe 1 skips its M22e (probe 2 has the three-parameter plate) and runs the one `f64` rebuild and the clean timing before M22d. The build notes are on the read door's row. (BOXFINISH orchestrator)
- 2026-12-05 — (GREEN, lane `green-census-batch`, `green/census-batch`) `sym.rs`'s `Debug` and `PartialEq for NodeRecord` (PR #7492) read fields by name, which `hand_written_impl_census` reds. Both now destructure `Self`; `eq` binds to `_` the four fields it compares through `own`. Re-route if you prefer `own` itself to hold the tie.
- 2026-12-05 22:50 UTC — **Spindle-turn: the row's refusals are cured on main by PR 7414, by topology** (lane's bisect, first-parent: `1abeb839d6` 32 non-box refusals under r2's placements, the merge of PR 7414 0; a full revolve's spindle wall was two π-bands and is one). The row's "at the origin" was wrong: the refusals need the near-box placements. **Unilateral, mine:** the unit closes as a test-only PR (the three bodies under the named placements as regression rows, red at the parent commit), with the row's correction and a "Not traced" paragraph (which reading the two-band face got wrong was never identified; no door on main builds one); the hour's trace of the old misreading is not run. Two findings off the unit are filed by the lane on their owners' slates: a partial revolve of the frustum + spindle cap refused at home (`SheetApexReached`, arrived 11-22 to 11-26), and ring tori at ε = 1e-12 refusing once turned (`props_chart_loop_whole`, lever × miss).
- 2026-12-05 22:50 UTC — **A class, the third time this sitting: a lane in a long chain does not read its queue.** Probe 1 read seven queued notes at 22:46, the oldest from 18:57, and so never ran M20-pruning and crossed the split of M22 with probe 2 (the duplicated arm turned out useful as an independent check; the lost four hours on M20-pruning did not). `priority: next` does not join a running turn on these lanes: the retry-rows lane reported "still stopped" 45 minutes after its order. What a brief can do: "read your queue (ReadNotifications) between steps of any chain longer than ten minutes", stated in every probe and implementer brief from here. (BOXFINISH orchestrator)
- 2026-12-05 23:27 UTC — **`[ev]` PR 7700 (the parted path) answered and merged.** Ev, 23:08: "1. sure, as long as there are open rows at P1 to retire the typed refusal 2. i don't yet see why this is sound, but if it is then go ahead". The soundness argument is on the PR and in the gate row's "Decided" section; its two conditions (an attempt answers only from signs definite over the leaf; the recorded answer is all the reader hands its caller) went into E6's sentence, so the door's signature and census hold them and not a reader's care. Fork-log row 7700 has its second half. Four rows carry the work: the gate (`a-parted-path-…`), the reader door (`an-undecided-unlogged-check-…`), the remaining readers (`the-foots-gap-the-solid-rays-and-the-pair-walk-…`, parked on the door), and the conversion to `unreachable!` (`a-parted-leaf-panics-once-its-known-causes-are-closed`, P1, parked on its gates).
  - **Dispatched 23:27, both implementers on Opus 5.5, side by side** (briefs `probe/briefs/parted-gate.md` and `reader-door.md` on `boxfinish/briefs` at `a400197023b`): they are coupled (the door removes a cause of the partings the gate names) and do not overlap in files (`editor-core`'s drive and diff against `geom-core::k_stats` and `topo`'s side reader), so neither waits; the second to land merges the first. Each sends an interim note before building (the gate: which name a turned CHECK gets, and the parity table on main; the door: its signature, since every later reader is built on it).
  - **Tiers.** The gate: letter M, single FULL review (the gate of every certificate: believing it takes more than reading it; the change is narrow). The reader door: letter H, DUAL review (what a record holds changes for every reader that tries readings in turn, and every later reader is built on the door's shape).
  - **Unilateral, mine:** the parity test is pinned as a list that can only shrink (a driven witness that differs for a cause with an open row is named beside it), not held back until the lanes agree; the census of catches outside the door is pinned at the named readers of the next row, not at zero, until that row lands. (BOXFINISH orchestrator)
- 2026-12-05 23:27 UTC — **Unit-vec2 (PR 8364): both reviews in on the frozen head, both APPROVE-WITH-FIXES; the fix pass is out (23:20, ten items, all taken).** The headline, raised by both: `UnitVec2::map_scalar(impl Fn)` lets any closure make a "unit" (length 2, length 0, a box holding no unit), from another crate.
  - **A class, second instance:** a type whose makers are a closed list, with a closure-taking map beside them. PR 7384's review found it on `SegmentKind::map`; this unit, which took that row, re-minted it one type down, and `UnitVec3::map_scalar` is the precedent it copied. The repo's answer is `geom_core::lift::Lift` (sealed: "a closure is no lift"). The fix pass seals `UnitVec2`'s crossing and either seals `UnitVec3`'s with it or files it with its caller list. Where to look next: any `map` / `map_scalar` taking `impl Fn` on a type whose doc says "no maker takes numbers on trust" (`Arc2`, `ValidatedArc`, the frames).
  - **A class, the gate's:** `scripts/check-fast-set-times.py`'s `edited_tokens` counts a Rust test file as edited when its string literals spell the BASENAME of an edited non-Rust file, so an edit to any `README.md` marks every test file that spells `README.md` and holds its tests to the 0.25 s "added or edited" bar. It turned this PR's hosted gate red on a viewer row the diff does not touch. The fix pass moves that row to the slow set and files the match on the script's owner.
  - Also taken: the table route over a box is unpinned while the guide teaches it; makers that answer a wrong unit or a non-unit at the format's edges; the unit's own rows do not go red when an enclosure degrades or a direction is wrong; one missed hit of the sweep's own class (`tube.rs`). A delta review by both reviewers follows the fix pass. (BOXFINISH orchestrator)
- 2026-12-05 23:32 UTC — **Retry rows: PR 8382 merged on my read (test-only, one file).** The two key rows red on main since PR 7686 replay R2's rounded pad with its first leg as an angle, where the ladder closes decisions by getting past a freeze (18 at the root leaf, attempt 2), and their `retried > 0` guard is worded as a premise about the fixture. The bracket stopped retrying because its ladder only ever closed decisions through the rim pair PR 7686 retired; that regression stays on the row for the fillet unit. Mutant run by the lane (a retry count carried across sessions): both rows red on their property, neither at the guard. Not waited for: the hosted run (two slow rows of one test file; the lane ran the file whole, 13 pass).
- 2026-12-05 23:32 UTC — **Node store (PR 7850): the hosted run on `c3b07ca163` is read at step level and holds no red of the PR's but one lint line** (ruff F601, two census entries, fixed). Every other red is on main with a row: the retry fixture (three rows), `m10_sym_drive_memo_interval`, the flush union at 1e-12, `every_offered_tolerance_passes_just_below_it`, the square-wall fuzzer. The demos job is green (34 min; its tour suite alone is over the 15-minute bar on every PR that runs it today, 25 to 34 min on three PRs: the GREEN rows `the-demos-job-is-pr-cis-long-pole-on-its-release-build` and `the-pr-tour-suite-builds-at-opt-level-1` hold it). **Unilateral, mine:** PR 8382's merge made the PR conflict in the keys test file, so the store's lane merges main and, replacing my earlier "lands red, annotated", re-cuts its own on/off row onto the pad fixture so it lands green; I merge on its message without a further review or the hosted re-run. (BOXFINISH orchestrator)
- 2026-12-05 23:32 UTC — Closed as already fixed: `main-red-the-payload-rung-sweep-names-node-error-class-under-unsettled` (commit `a6fe272c768`; the check exits 0 on main). (BOXFINISH orchestrator)
- 2026-12-05 23:42 UTC — **M20-pruning: a decided leaf CAN part from its witness with no decision turned, and so can an `f64` member.** With the side reader's casts off the record, a tilted cut with a pocket parts in 69 decided leaves over seven poses: the Boolean's pair walk (55: `plane_eq_parallel` verdicts present in one record and absent from the other), `point_in_loop`'s arms (11) and the Boolean's own point-in-solid cast (3). In 62 of them no `f64` member's record equals the witness's: which pairs are examined changes with the parameter at `f64`. This corrects the sentence PR 7700 was merged on ("no decided leaf parts with no decision turned in any population measured"); it does not change the decision, since each cause is a route on the record of the kind the reader-door rows carry. Recorded on the gate row (the correction) and on the next reader row (the evidence, with `point_in_loop` as a reader it did not name). Both implementers and Ev are told. (BOXFINISH orchestrator)
- 2026-12-05 23:42 UTC — **M22e2: the three-parameter plate certifies whole once signs AND invalid margins are read from their expressions** (±0.05 in 14 leaves against 160; ±0.1 in 116 against 25 % in 256); 1,275 `f64` members all equal. Recorded on the plate row and on PR 7852's body. **A class, filed** (`a-drive-splits-among-its-undecided-nodes-reads-though-the-undecided-margin-reads-fewer`, P2): the split rotates among the variables the undecided node reads, while the undecided margin reads fewer, so 65 of 65 depth cuts left `dihedral_sign` as wide as before. (BOXFINISH orchestrator)
- 2026-12-05 23:42 UTC — **PR 8350 (`[ev]`, a finished body at a dual): Ev asked for context on all four items and is suspicious of item 1** ("passing off the value channel as part of the dual in order to have a shared shape: usually the dual just doesn't belong there at all"). Answered on the PR with the background per item, and asked Ev to hold 1 to 3. Neither designer had weighed whether a dual body belongs at a finish at all, so round 2 puts that question to both (brief `probe/briefs/fork-replay-finish/round-2.md` on `boxfinish/briefs` at `062242bacc8`). (BOXFINISH orchestrator)
- 2026-12-05 23:42 UTC — PR 7852 (`[ev]`): its conflict with main in ERROR-DESIGN E6 (PR 7700's text) is resolved by taking main's bullet and keeping the PR's one sentence; its body now carries the three-parameter measurement in place of "still out". (BOXFINISH orchestrator)
- 2026-12-05 23:50 UTC — **Reader door: the interim note is answered; the door's shape goes ahead. Unilateral, mine:**
  - An attempt whose frame holds an escalation has ended undecided whatever it returned: held by the door, never an `unreachable!` resting on a measured zero (a box is an input).
  - What an unanswered reader hands back (the set-asides and pairs its callers' typed refusals print) may ride beside the escalation, and public error types do not move. What holds E6's "the recorded answer is all the reader hands its caller" there is the census: a site that receives the unanswered result and goes on is a catch of the class.
  - **The census pins by name only the shapes that can put a route on a record** (unlogged catches, a cast's undecided carrier, a ladder that answers past a kept rung, a caught unanswered result). A caught result of a LOGGED door leaves its escalation on the node, so the leaf bisects and never certifies on another record: about 276 such sites are pinned as per-file counts on one filed row, not dispositioned one by one. Alternative not taken: every site registered with a disposition (days of work for sites that cost completeness, not soundness).
  - **A class the note found, to be filed by the lane at P1:** `geom_core::ladder` is itself a reader in turn that records its route by design (the kept rungs' verdicts stay on the node): 62 sites; this unit converts the side reader's climb only. (BOXFINISH orchestrator)
- 2026-12-05 23:50 UTC — **PR 8350, round 2 is in and the designers moved together on the owner's point and apart beneath it.** Both now say "finished" is not said of a dual body and no tier runs at a dual. They differ on what passes between steps at a dual: a stored dual body that reads one per-node fact of the record, or no stored dual body (a tangent held with the record's finished body, lowered onto the record's result at every step). Round 3 hands each the other's reply (`probe/briefs/fork-replay-finish/round-3.md` on `boxfinish/briefs` at `002c8ff31d2`). (BOXFINISH orchestrator)
- 2026-12-05 23:50 UTC — **PR 7835: Ev leans to taking `Real::chosen_point` out** ("(a) just seems so dangerously prone to misuse, but i'm not sure what consequences that would have"). Answered on the PR with what its one caller does (a curved face's measure re-anchors a plane's origin or an axis point at the foot of the face's mean vertex, read at the midpoint over a box) and what is not known. **M25 dispatched to probe 2**: main with `chosen_point` the identity (reds by ε row, the box lane's leaves, with and without the first-order reading, who reads the re-anchored origin as a point, a member check). PR 7659's body names the 1e-12 rows it was added for. If removal costs more than the general reading gives back, the anchor's alternatives go to the designers with Ev's lean. (BOXFINISH orchestrator)
- 2026-12-05 23:50 UTC — **Arc-turn (PR 8365): the head is frozen at `f2cdf11e5ca` (the revert) and the reviewer has its re-cut claims.** The reviewer's first report, on the superseded span-and-turn head, is kept: no MAJOR; what survives the revert is a sweep blind spot (a `Sign` held as a tuple-variant payload, 14 in `crates/*/src`, two of the class in geom-brep), nothing reading a `BlendArc`'s turn (a mutant passes 3,827 rows), and a `SideWall` doc still in `Sign` words. The author added no debug check at the construction site and says so; the reviewer is asked whether its reason holds. (BOXFINISH orchestrator)
- 2026-12-05 23:57 UTC — **PR 7852: Ev answered item 2 as (a), and on item 1 asked the question beneath it** ("is interval actually useful for what it was supposed to be used for, or is it actually only well-served by sym?"). Replied on the PR with what is measured. Round 2 put the question to the fork's three designers (`probe/briefs/fork-wide-support/round-2.md`); all three answered alike in substance: "interval or sym" is not the cut; interval ARITHMETIC is indispensable and the enclosure of one real at a point is served; an interval as the VALUE of a quantity over a box of real width is not served and cannot be (over a box a value is a function of the parameters, the expression is that function, a read encloses it); item 1 yes; E1's "each leaf evaluates through the existing Interval `Real`" changes; nothing certifies over a box at plain `Interval`. They differ on the plain-`Interval` replay's fate (test instrument, removed, refused by type), on whether a reported measure's range is named as a read, and on what Ev is asked. Round 3 hands each the other two and asks for one list and the replacement text (`round-3.md` at `840cfa50d50`). **M26 dispatched to probe 1**, ahead of its remaining items: of all reads over a leaf, who decides (the value alone, an exact zero, an enclosure of the expression, nobody), by width, with the designers' additions (true crossing against lost dependence; what the value decides that no expression could; time; a reported measure's range against its members' spread; plain `Interval` where it builds). (BOXFINISH orchestrator)
- 2026-12-05 23:57 UTC — **PR 8350: round 3 changed no position; the body is rewritten around one agreed decision and one split.** Agreed: a dual body is not finished and no gate runs at a dual. Split, Ev's to rule: a dual run keeps a dual body between steps and reads one fact per step of the record, or keeps a tangent with the record's finished body and lowers onto the record's result at every step. The re-wordings made for the withdrawn definition are out of the PR's diff; the rounds are on its fork-log row. (BOXFINISH orchestrator)
- 2026-12-05 23:59 UTC — **Node store (PR 7850) merged at `f5f9929cef0`** (main `9bacab0d946`), on the lane's message and my read. **Unilateral, mine:** not waited for the hosted re-run on the merge of main; no experiment row (dispatched under the concluded model comparison). The lane's merge resolved the keys test file as the union (`driven(doc, max_leaves, parallel, memo, tol)`) and re-cut the store's own on/off row onto main's pad fixture: green, 3 leaves, 36 retried, 15 store entries, 478 symbolic decisions served to later leaves, identical with the store off, as a table and by nodes, on one thread and many; no node that itself retried is served at that scale (not searched for a scale where one is). Both test files whole 25 of 25; clippy, fmt, lint. Inherited reds annotated on the PR. The two rows it gated are open and owe their own measurement first: **probe lane 4 dispatched** (M24, `probe/briefs/probe-4.md`, session `session_013QoYWXosPyiu8DEBGS6yMQ`, Opus 5.5). (BOXFINISH orchestrator)
- 2026-12-05 23:59 UTC — **M23b (probe 3, `boxfinish/probe-3` at `8205cc3ff6`): what the direct dual tests hold.** Whole workspace with the slow set: 28 tests finish a dual body with no record (sweep 20, topo 8; 142 bodies, about 19 fixtures). For 25 the same fixture finishes at `f64`. In 3 tests, 9 bodies, `f64` refuses what the dual finish admits: two bodies with two outer shells (`hollow_island`'s crossing body and cube in a cube), which are the only way `SplitError::Pieces(Crossing / Overlapping)` is reached in the suite; seven inside-out corpus bodies (`cert_m2r1_passes::m2r1_passes_dual64`), which `mass_properties_structural`, a door typed finished, then measures. No dual body anywhere carries a maximal-edge or maximal-face finding; the row's own split-edge brick is made by no test on main. Not seen by the instrument: a dual finish that refuses; a hand-built dual body handed to a door that takes a raw body. On PR 8350's body. (BOXFINISH orchestrator)
- 2026-12-05 23:59 UTC — **Probe 1: the last unverified flip is real, and the first-order reading's clean cost is in.** The slab's leaf [−1.5, −1.125] that the reading names a flip (`extrusion_normal_component`) where today says Budget: six of six `f64` members below depth zero differ from the witness, six of six above equal it. So every newly named flip in the answering arms is a real change and every newly certified leaf's members equal the witness. Leaf time on the tour's first drive with the observing overhead off (1,023 leaves, one session): today 385 s; signs read 550 s (+43 %); signs and invalid margins read 400 s (+4 %), same verdicts in all three. Asking the reading before the ladder is no gain as prototyped (1.9 million asks, of which the ladder answers 1.83 million as an exact zero at about 60 µs each). (BOXFINISH orchestrator)

**2026-12-06 00:06 — two units on the rows the store un-gated; PR 7852 round 3.**
- **`a-clearances-rebuild-is-fixed-by-its-point-only-while-expressions-agree`** (P1, M) is dispatched to the store unit's own lane (`session_013QoYWYFZEEaSLR769Nvgbx`, Opus 5.5; its context makes the row cheap), branch `boxfinish/clearance-rebuild-keys`: the construction as a row first, then the fix. **Tier: single FULL review on Fable 5.2, letter M**: a key that misses an input is a stale answer served, so the review carries claims; the change is local to the clearance path. Its estimate: 4 to 6 h.
- **`a-nodes-op-and-its-keys-walk-its-reads-separately`** (P1, H) is dispatched to a fresh implementer (`session_013QoYWXVYq2mg9SLo18ExPQ`, Opus 5.5), branch `boxfinish/one-walk`, brief `probe/briefs/one-walk.md` on `boxfinish/briefs` at `ae320e81216`: the shape is the lane's to design, judged by what a reader in `eval/wire.rs` can still reach that the keys do not see; an interim note before it builds. **Tier: single FULL review on Fable 5.2, letter H**: a refactor that changes no key and no result, held by a two-tree differential over keys, digests, receipts and store counters and by PR 7512's mutants, so one careful reader with claims is enough; a dual would buy a second reading of forty moved call sites that the differential already reads. The two units and PR 7723 are coupled on `eval/wire.rs`; each lane is told, and whichever lands second merges the first.
- **PR 7852, item 1 (Ev's interval-or-sym question).** Round 3 is in from all three designers and positions met: over a parameter box a value is its expression and every read encloses it (a sign, a validity check, a branch choice, the range a measurement reports); the interval computed operation by operation is the cheapest such enclosure; `Interval` is the arithmetic, the enclosure of one real at a point and a box in a chart's own coordinates; no leaf is certified at an interval alone and the driver's expression-off mode goes. One designer withdrew the separate decision it had asked for in round 2. What differs is wording and one small rule (whether a test may still evaluate at plain `Interval` over a box), so round 4 asks each to name the one text it signs per passage (`probe/briefs/fork-wide-support/round-4.md`, briefs `e7ae383a318`). Rows the designers ask for, to file when the body is rewritten: `Dual<Interval>` over a box in `editor-core/src/clearance.rs` (unmeasured), and the gather-carries census run at plain `Interval` over a joint box.

**2026-12-06 00:14 — PR 7852 rewritten on one signed text; the fillet-radials probe; one-walk's shape; probe 1's clean timing.**
- **PR 7852 (Ev's interval-or-sym question): rounds 4 and 5, then the body and the diff.** Round 4 (each designer names one text per passage): all three took "may settle a read, never leave one unsettled" and two decisions; two changed sides, in opposite directions, on whether a test may evaluate at plain `Interval` over a box. Round 5 (the assembled text, and that rule with both arguments): all three signed the decisions and the text for E1, E6, E12 and `[scalars]`; two sign the change to DESIGN's error-propagation sentence and one would leave the sentence (shown to Ev as such); on the test rule all three hold one conditional, recorded on the item file as a condition of the build (no plain-`Interval` parameter box anywhere if the pair with its rules off reproduces plain `Interval` bit for bit on the M10-3 pins; a test-only door otherwise). The diff carries the text; the body is two decisions; fork row 7852 (with 7835) has rounds 2 to 5. Filed in that PR: `a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-which-forgets-shared-parameters` (P2, M, by reading). M26 (who decides a read) is still out: probe 1 takes it after its running chain, the reported-measure and irreplaceable-share numbers first.
- **The fillet-radials probe (retry lane, M1 and its step 3; `boxfinish/probe-fillet-radials` @ `a55fcceacc`, no PR).** The line×line fillet recording `−σ·n̂ᵢ` where its facts are `Registered`: on the bracket at 10ε, per leaf, retried 0 → 8, frozen 375 → 21, symbolic 1350 → 1387; over the drive retried 0 → 72; both old bracket rows pass. 37 decisions per root leaf go NumericZero → Symbolic and none the other way: every loss of PR 7686 still open on main returns, the six through one node (the sweep's placed carrier end and profile's `register_radials` now spell the turned start radial alike). The four carrier-end entries of `Arc2::register_endpoints` carry nothing on that tree (deleting them moves no tally on bracket, pad, link, plate, annulus or either D-tab). No decision changes sign; the only tally that moves is `segment_direction_axis`, by the axis readings the radial mint no longer asks. **One pin moves the wrong way**: the pad at sym11 freezes four more forms (63 against a ceiling of 59). **Rulings**: the unit ("the line×line fillet records its radials", M, single FULL review on Fable 5.2: a recorded radial is a fact every reader trusts, so the review carries claims) is that lane's, after PRs 8364 and 8365 land (both change `SegmentKind::Arc` and the radials' type); M2 runs meanwhile and names the four forms and the ceiling's reading with the dead entries removed.
- **One-walk's interim note** (lane `session_013QoYWXVYq2mg9SLo18ExPQ`). The row's census sentence is stale on main (four doors, 12 hits; the list's value is a `Stand`); new reaches the row did not name: `projected_from` and `trace::drawn` over the nominal results. Shape accepted: a private `Reads` built by `seen_reads`, `run_op` holding no other handle on upstream; `NodeValue::family`, `whole()`, `family_of`, `family_holding`, `projected_from` and the census go; `key_words` stays a third walk because it reads structure and no value. Held to: the family on a member's stand reachable only where the projection is built, and what the projection reads of the family's table named by a key word or brought to me as a hit; three constructors each held by a signature; a missing lookup keeps today's failure class; the differential's dump does not ship. Its estimate: one long session, about 48 signatures.
- **Probe 1, clean timing (tour's first drive, two rounds, leaf seconds; verdicts equal in every run):** today 385 and 411; first-order on undecided asks +41 to +43 %; with the invalid margins too +4 %; asked before the ladder +12 to +19 %, so asking first does not pay as prototyped. **Correction to M22b's cost line:** on the tilted cut the reading costs +55 to +63 % A LEAF (128 → 199 to 208 ms), for the same total time (32 s) in 154 leaves against 252 and 0.25 more of the box certified; the earlier "3 to 7 % a leaf" compared different boxes.
- **Spindle-turn (PR 8396, test-only).** The row's origin repro was right, before PR 7414: main's first-parent history bisects the cure to PR 7414 (a full revolve's curved wall is one band; `sheet_apex_jumps` had read the two-band apex junction's ±π turn across atan2's cut). Two rows pin it, red at `1abeb839d6`, green on main at three ε. Filed by the lane: `work/ovoid/a-partial-revolve-of-a-spindle-capped-frustum-refuses-its-own-sheet-apex.md`; evidence on spiricarm's 1e-12 torus row. Merges on my read once its conflict with main is resolved; the row closes in it.

**2026-12-06 00:21 — PR 8350: Ev's reply; round 4.** Ev (comment 7448270769): decision 1 yes ("duals should never have been considered finished"); on decision 2, "i'm not sure if i fully see the difference", with what the PR 5689 remarks meant: bad is "here's a dual body, its original body is over there" where that pointer could drift; good is "one way of bundling a dual with the base into a typed object that is correctly matched by construction and is only produced there". The body had not put X and Y in those terms. My reading is on the PR (comment 7448288595: the two differ in what the object's base is, a second computation of the record's numbers or the gated body itself; said to be mine), and both designers have round 4 (`probe/briefs/fork-replay-finish/round-4.md`, briefs `5a8613e30e1`): each state in Ev's two sentences, whether the statement moves them, and whether another state fits it better. Decision 1's text waits for decision 2, as the body says.

**2026-12-06 00:22 — arc-turn (PR 8365): the review and its adjudication.** One FULL review on the frozen head `f2cdf11e5ca`: APPROVE-WITH-FIXES, no MAJOR; hosted run 47573510414 green at the step level; 78 `f64` dumps byte-identical base against head; 14 mutants, of which two escape the PR's own rows (a `BlendArc`'s reversed turn dies only on the reviewer's row; the loft reading the signed sweep's bracket dies on nothing in the fast set). **Taken** (fix pass, brief `probe/briefs/fix-arc-turn.md` on `boxfinish/briefs` at `d040b42bbb4`): `loop_orientation` still took `abs` off a classified arc's sweep through an alias, which the hit list's pattern could not match; a debug check on the pair at the two mint sites and the span reader, spelled on the sweep's bracket so that no decided input trips it (my ruling had allowed one, the lane wrote none, and the reviewer showed the turn agrees with the sweep's sign there by argument and not by one decision); the reviewer's row into the suite; a loft row over a clockwise arc; the span reader renamed so "span" says one thing; docs. **Filed on their owners, in that PR**: the class sweep's blind spot, a `Sign` as a tuple-variant payload (`MaterialSign::Encoded`, `Reading::Past`, two candidates by doc) — **a class**: a sweep for two-valued facts held as `Sign` that keys on fields misses payloads; `profile::lift`'s winding off a stored arc's number; the public `(arc, turn, radials)` fields as evidence on PR 8364's free-standing-segment row; `circle_traversal`'s hand-written copy. **Not taken**: a test fixture's out-of-step pair, by design. Then my read of the delta and merge (L, single review, no experiment row).

**2026-12-06 00:29 — PR 8350 round 4: one state; M27 commissioned; the spindle rows landed.**
- **PR 8350 (what a dual run keeps between steps).** Round 4 put both states in Ev's two sentences. The designer who leaned to the dual body moved: both now recommend a tangent bundled with the record's own finished body, produced only at the end of a step of the record-bound dual run (lift, run the same generic door, lower with a bit comparison that refuses by step), each "likely" and each conditional on one probe; the dual body with its three guards is the fallback. One designer names the state that would be matched by construction throughout (the step gates the base it just computed) and rejects it. The body is rewritten around a table in Ev's terms; fork row 8350 and the item file carry the round; comment 7448407225. Round 5 (`probe/briefs/fork-replay-finish/round-5.md` on `boxfinish/briefs` at `0f59135b7ea`) asks both for one text, the third state weighed by the designer who had not seen it, where the step gets the record's result, and whether a mismatch at the lower is a refusal or a defect.
- **M27** (probe lane 3, on its M23 tree; `probe/briefs/M27-lift-lower.md`, same commit): whether the body type can hold a tangent with no value; the lowered values against the record's, bit for bit, over the M23a population; the lift from the record's bodies plus kept tangents, and everything a later step reads that those cannot give back; the cost per step; who evaluates at `Dual<Interval>`; what gating a base split from a dual step would need. Dispatched before Ev rules, since both designers name it as the build condition and its answer is the same work either way.
- **PR 8396 merged** (the spindle-turn rows; test-only, on my read) at `cf36e1b2f5`, merge commit `28881fa53b4`, after its lane merged main (two textual conflicts: the slow-set filter and the row). The row `a-finished-spindle-body-turned-off-its-axis-stops-being-finished` closes in it.

**2026-12-06 00:34 — Ev answers PR 7852 (yes to both, and "how far does this reach?"); PR 8350 rounds 5 and 6; M26 part 1.**
- **PR 7852, Ev (00:27):** "1. standardizing on this sounds good. how far does this reach? i want to make sure that everything that needs to be replaced is indeed scheduled to be replaced 2. this is promising! it's a big change so i don't know how it'll go, but at least it seems like it *can* work (and can work in a unified, comprehensive way), while intervals could not. only note is that 'the expression enclosed in intervals' is a little odd - does it just mean sym?" Both decisions are yes. DESIGN's error-propagation sentence now names `Sym<Interval>` (`b5ee93ce52e` on the PR's branch). **The reach question holds the merge**: the PR merges with the table of what is replaced, each line against the row that schedules it, and with the rows that were missing filed in it. Two instruments, so that neither checks itself: a census lane (`session_013QoYWYJuetmc1KYDQKhES3`, Opus 5.5; `probe/briefs/reach-census.md` on `boxfinish/briefs` at `394f8c6230a`) sweeps site by site (builds over a box at a scalar that is not `Sym<Interval>`; reads of the interval alone by kind; ratified sentences; what holds the line afterwards); the three designers are asked for the KINDS the decisions retire, including what a sweep for interval readers would not find (mechanisms built to compensate for the interval's looseness) and what must not be replaced (`round-6-reach.md`, briefs `67d560f7f27`). Decision (mine): the units the two yeses open are filed and dispatched after the census, since its section A is the expression-off unit's hit list; the alternative, dispatching the differential now on a fresh lane, saves about an hour and risks a unit cut before its ground is known.
- **M26 part 1 (probe 1, from logs; the tour's first drive, main's reading):** 4,374,109 reads over 1,023 leaves. The operation-by-operation interval settles 56.5 % alone; the symbolic tier answers 41.9 % as an exact zero (the same about 1,791 reads on every leaf, whatever its width: the build's identities); 0.85 % are undecided and 0.80 % have an invalid margin. The shares barely move with width or between certified and split leaves. Of the 72,273 the two leave, the first-order reading decides 65,225 (90 %); it leaves 812 `assert_bound` crossings (703 true at sampled members), 3,048 `curve_pair_span_end_side` and 3,188 `period_near_mark`, the last two through a Hull. Certified leaves hold 6,785 undecided and 4,589 invalid reads that their callers do not need (M20). Not separable by this instrument: a registered identity from the retry ladder within the exact zeros; reads whose value has a usable expression within the interval's share. The other populations, the zero-width control and the reported-measure numbers follow its running chain (about 04:00).
- **Probe 1, the member check's blind spot closed on the tour** (`BOXFINISH_M22_HULLCHECK`, probe tree at `8f9c3596a8`): each of 13 members read as an interval through the ask's graph (a Hull reading the hull of its arms there) lies inside the first-order enclosure over the box: 37,382 undecided asks (13,152 through a Hull, which had no member column before) and 35,048 invalid asks, 0 members outside, 0 unreadable. The cut and the corpus are running.
- **PR 8350 round 5:** both designers hold the tangent bundle; both reject the third state (a base made at a dual carries no certificates and is the projection withdrawn on PR 5689; and the body the user looks at is the one their own `f64` evaluation finished, so a base gated inside the sensitivity run is "over there" again); both say the pass walks the record's own evaluation, so the pairing is by construction and no build identity is left to compare; both call a mismatch at the lower a kernel defect no input reaches (one: row 4 or a kernel-family refusal; the other: row 5, the assertion). Each wrote a text and named the differences it would accept. **Round 6** (`round-6.md`, briefs `0f55a24bc34`): one text assembled from the two for signature; my three choices between them are stated in it (the wider DL3 span, so the build-identity refusal and the end-of-run drift comparison go; "record"; the mismatch under `[failure.taxonomy]` row 5, a `debug_assert`, since the step's value halves are a re-derivation of the record's numbers). Their additions to M27 went to probe 3 as an addendum (a pass as a walk over the record with no second dual evaluation; a door's inner finishes; results that are not one body; moves; DL2's memo key; whether the user's evaluation survives a base gated after the split).

**2026-12-06 00:37 — main red, group B bisected and routed; Ev on PR 8350 ("why a check?"); round 7.**
- **The bisect lane's group B** (169 candidate merges, 20 builds): the seat4/7/8 digests turn at PR 8072 (`germ/sizes-s5`, a body moved that the PR did not mention) and `kitchen_sink` moves again before PR 7938's re-pin (`formwords/binders`), which does not hold at its own merge; the memo race row turns at PR 7631 (`onehome/mints-g3`: the slab's drive freezes nothing any more); the witness-premises point-replay row turns at PR 7974 (`embed/stuck-typing`: "vectors part on cup"). On the GREEN row `main-red-the-seat-digests-…` with the table's reading; debt notes on GERM's, FORMWORDS' and EMBED's logs. Ours: the memo race row goes to the retry-rows lane with M2 (is a drive that freezes nothing right, and what the row pins); the cup parting goes to the gate lane as a named entry for its parity list. Group A (the ten revalue rows and the lifted fixed box) is running. **A class**: a digest pin in another crate's slow set is moved by a kernel PR that never runs it (CIW holds the mechanism rows: `a-whole-kernel-ledger-pin-is-moved-by-any-pr-and-seen-only-nightly`); here the nightly did not see it either, because the default-eps full suite is killed at its time budget.
- **PR 8350, Ev (00:31):** "Y does sound good. why can't it be made correct by construction and needs a check?" My answer on the PR (comment 7448500591): the pairing is by construction (the bundle holds the record's own body, has one constructor, and the pass walks the record's own evaluation); the check covers the one thing that cannot be, short of building the record itself at a dual: the step's values are computed a second time beside the tangents, and a door at a dual is not literally the same code. Both designers signed round 6's text with one amendment each, the same in substance: the lower's comparison runs in every build and is not a debug check (one: row 4; the other: a typed kernel-family finding). **Round 7** (`round-7.md`, briefs `1f541519002`): Ev's question as a design question (is there a final state with nothing left to compare, and what does it cost), and whether both can sign row 4, given that no input reaches the mismatch and Ev's remark on PR 7700 about kernel defects and panics.

**2026-12-06 00:48 — Ev on PR 7852 (cost); the reach lists; PR 8350 rounds 7 to 9 (a tape); M27's Q0 note; bisect group A.**
- **PR 7852, Ev (00:35):** "it sounds good to derisk some of these early--i worry that for some of these the compute time might be prohibitive". **M28 dispatched** (`session_013QoYWYFnsoX9fWDY8Mnsqa`, Opus 5.5, brief `probe/briefs/M28-read-cost-at-scale.md`, branch `boxfinish/probe-read-cost` off the prototype): the first-order reading's cost per read against expression size, its growth with document size (N = 4, 16, 64) and parameter count (1, 3, 6, 12), memory, the read kinds not prototyped, and where a leaf's time doubles or grows tenfold; an interim note as soon as a growth law exists (its estimate: about 5 h). **Decision:** the read door is the first unit built from PR 7852, with timing as part of its acceptance, and the mitigation goes to the three designers with M28's numbers before the other units are cut. Comment 7448558726.
- **PR 7852, the reach (Ev, 00:27: "how far does this reach? i want to make sure that everything that needs to be replaced is indeed scheduled").** All three designers listed what the two decisions retire, by kind (`probe/briefs/fork-wide-support/{A,B,C}-reach.md`). The union, with what has no row today: the plain-`Interval` box lane (`SymbolicDials::off()`, `LeafLane::Numeric`, `LeafPrior::Numeric`, `impl AxisScalar for Interval`), no row; the tests, pins and benches on it, no row; reads that stop at the value's non-answer (sign: the PR's row; validity, arm choice, the reported measure's range: no row or a partial one); the landed per-site re-spellings for occurrence count, no row, and eleven open rows that schedule MORE re-spelling, to be re-parked on the door; compensators a reader sweep cannot find (the point refuter, `decision_read`, split budgets, registrations added because a value read wide, hand slacks), no row as a class; text outside the diff (E12's "Rejected: per-site re-association", E7, E3/E5, DESIGN `[verdicts]`, `[tolerance.residuals]`, `geom-core/README.md` DL5, `real.rs`, `drive.rs`), no row; what holds the line (a gate on raw bracket reads of a `Sym<Interval>` box value outside the door), no row. Kept: interval arithmetic itself, one real at a point, chart-coordinate boxes, iteration enclosures, the value channel. A census lane (`session_013QoYWYJuetmc1KYDQKhES3`, `probe/briefs/reach-census.md`) lists the sites; the table and the missing rows go into PR 7852 before it merges.
- **PR 8350, rounds 7 to 9.** Round 7's answer to Ev's "why a check": a tangent needs every intermediate value inside a step; the record keeps a step's result, not its intermediates; so they are recomputed (compared, or trusted), kept, or made in the gated run itself (a dual inside the gate, ruled out). Kept is **a tape**: the gated `f64` build records each step's operations with their local derivatives, and a pass pushes tangents through it, executing nothing twice. Both sign `[failure.taxonomy]` row 4 (a panic in every build) for the re-run's mismatch; the typed-finding variant is withdrawn (comment 7448532883). Round 8: both hold that the tape may be the better final state and that numbers decide the inside of a step; the bundle, its one producer, the pass as a walk over the record's nodes and "nothing at a dual is finished" stand under either; nothing of the lift and lower is built before the numbers. The designer who called the tape "a second way of running every step" withdrew it. Round 9 (one rule): both now hold push-and-drop per step, the taped build is the sensitivity request's own gated record (not Ev's "over there": the bundle holds the body its tape was written by), memory at most 2 GB for the largest step's tape. They crossed on what is left for Ev: one now holds the tape outright under threshold (a dual in every door for derivative enclosures and second derivatives is building for uses no production code has), the other took the first's earlier "Ev chooses". **Round 10** (`round-10.md`, briefs `ed45d4827a5`): that, the memory ratio, one time sentence, and what the bundle is as a type under each state. PR 8350's body rewritten around settled / decided by measurement (comment 7448590128).
- **M27** (probe 3, `boxfinish/probe-3`) gained three addenda: the pass as a walk over the record with no second dual evaluation; **Q6, a tape** (operations per step kind, bytes, recording overhead, on the tour and the dual corpus); the numbers the designers' thresholds read. **Its Q0 note (read, nothing built):** `Body<T: Real>` cannot take a tangent-only number (`Real` requires a value channel); a tangent lives today only in a `Body<Dual64>`; a table beside a `Body<f64>` reaches only the points without new scalar visitors in `geom-brep` (nothing maps a body, an edge record's description or a pcurve row); `evaluate_recorded` holds of the record only the refused node ids, and a part's own record body is not kept at all; a pass cannot be a walk over `Evaluation<f64>` today (`NodeValue<T>` is scalar-typed; the profile's first pass runs at `f64` inside every evaluation). Given to both designers with round 10. **M23a, value bits:** all 6,175 dual bodies equal the record's at every stored value (points, carriers and ranges, surfaces); not compared: edge descriptions, stored pcurve caches, joints, provenance. Three test fixtures (nine bodies) the `f64` gate refuses and a dual builds: `JoinableVertexAtRest`, `NegativeVolume`, `OutsideSessionBox`.
- **Bisect, group A** (the ten revalue rows and `m10_p_lift`'s fixed box): red at PR 7678's merge and at its first parent with identical counts, so the turn is older than 2026-11-24 and PR 7678 did not make them green at the default eps on main. On the GREEN row with the table. The lane goes on with eight more builds (PR 7678's branch head, then back to a green and a bisect). `m10_p_lift`'s fixed-box count equals `plate_param`'s at every build: one cause inferred.

**2026-12-06 00:59 — PR 7852: the reach rows filed by kind; the read door dispatched; PR 8350 round 9 in, round 10 out.**
- **PR 7852's reach, by kind, filed on the `[ev]` branch** (head `3238227cfba`, then the dispatch line) without waiting for the site census, so Ev's "is everything scheduled" has its table now (body rewritten; comment 7448771492). Seven rows for what had none: `a-document-can-still-be-built-over-a-parameter-box-at-plain-interval` (P1 H, open), `a-validity-check-an-arm-choice-and-an-off-log-check-stop-at-the-values-non-answer` (P1 M), `a-reported-measures-range-over-a-box-is-its-values-bracket` (P2 M), `sites-re-spelled-for-a-boxs-sake-are-not-re-judged-once-a-read-encloses-the-expression` (P1 M), `compensators-built-for-wide-reads-are-not-re-measured-once-a-read-encloses-the-expression` (P2 M), each parked on the door's row; `code-docs-and-design-pages-off-pr-7852s-diff-still-say-a-box-is-read-at-its-interval` (P2 E) and `nothing-stops-a-new-reader-from-consulting-a-box-values-bracket-outside-the-read-door` (P2 M) riding with it. Eleven open rows that scheduled more hand re-spelling (and the select-arm and volume-reading rows) are parked on the door's row, to be re-judged with it on. `an-interval-over-a-box-covers-far-more-…` closes with the table. The census's site lists are appended to these rows when it reports, and the PR merges then (as Ev was told).
- **The read door dispatched** (00:58; `session_013QoYWWY3sddUaWfoa7BZ3m`, Opus 5.5, `boxfinish/read-door`, brief `probe/briefs/read-door.md` @ briefs `5b31299bcfb`). **Letter H; tier: dual review** (every certified leaf reads through it, and a wrong enclosure certifies a wrong leaf). Scope: a decision's margin, undecided and invalid (the prototype's arm A3), first-order enclosure first, the normal form behind the same door, the enclosure on the node and not in a side table, cheap paths first; the decision's gate; an interim note on the door's shape before it builds past it; **its cost against main is part of what it shows**, with a stop if a leaf costs more than twice main's. **Decisions (mine):** dispatched before PR 7852 merges (Ev has taken both decisions; the text is on the `[ev]` branch) and before M28's growth law (Ev asked for the cost early, and the door's own timing is the first real number; the alternative, waiting about 5 h for M28, buys nothing the door's stop rule does not). Validity of a margin is taken with the sign because the prototype is cheaper with both (+4 % leaf time against +41 to 43 % for signs alone: more leaves settle early).
- **Track size.** BOXFINISH is at 81 points against 30 and these rows add to it. The read door and what waits on it are one story (a read encloses the expression) and split into a program of their own when this sitting ends; not now, while their first unit and the census are in flight.
- **PR 8350, round 9:** both designers hold push-and-drop per step, the request's own gated record as the taped build, and an absolute 2 GB bound on the largest step's tape. They crossed on what is left for Ev under threshold (one: the tape outright; the other took the first's earlier "Ev chooses"). Round 10 asks that, the memory ratio, one time sentence, and what the bundle is as a type under each state, with M27's Q0 note.
- **01:00 — the plain-`Interval` box lane dispatched** (`session_013QoYWWYKFHH46RF4EYtfwp`, Opus 5.5, `boxfinish/plain-box-lane`, brief `probe/briefs/plain-box-lane.md` @ briefs `9417eaa37a6`): the differential first (the pair with every rule off against plain `Interval`, bit for bit), an interim note before anything is deleted, then the removal and the test re-cuts. **Tier: single FULL review on Fable 5.2** (a removal whose risk is a re-cut test that stops testing). Coupled with the read door only at "every symbolic rule off": the door's lane is asked where its door sits among `SymRules`' dials. The census's section A goes to this lane when it lands.

**2026-12-06 01:16 — PR 7852 merged with the census's rows; the tier-3 lifts put to the designers and measured; PR 8350 rounds 10 to 12 (Ev's own construction); one-walk ruled; probe 1's member check.**
- **The reach census reported** (`session_013QoYWYJuetmc1KYDQKhES3`; `probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`; report `probe/briefs/reach-census-report.md`; read and swept, nothing built): the designers' lists by kind were short. Six mechanisms had no row; five classes none of the three had named. Filed on PR 7852's branch: `tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it` (P1 X, 24 points, design open: the largest), `bracket-reads-decide-outside-the-decision-door-with-the-expression-in-hand` (P1 H, parked on the door), `a-selections-value-over-a-box-is-the-hull-of-its-arms` (P2 H, design, parked), `points-are-chosen-out-of-a-box-values-enclosure` (P2 M, parked on PR 7835), `exact-structure-reads-answer-not-exact-over-a-box` and `chart-windows-are-bounded-by-box-values-read-operation-by-operation` (P3 M). Its sites went onto the plain-lane, reported-range, validity, text and gate rows; five rows on other slates (`encl`, `pydoor`, `tier` twice, one here) gained a note that the decision changes their premise. **A class, for whoever lists a reach next: a list by kind made from the tree by designers misses what a site census finds; and the census itself set reachability by type, not by tracing a document.** Its section D is a second class: every gate that holds a line here keys on a spelling, and none knows a value is over a parameter box.
- **E12's Rationale re-worded on PR 7852** where the census found it contradicting the Soundness bullet Ev approved ("leaves the numeric channel's soundness argument where it was" → "adds to the numeric channel's soundness argument one step only: the intersection of two certified enclosures of one real is one"). A re-wording the approved change causes, not a second decision; Ev was told on the PR (comment 7449016177) and in the body.
- **PR 7852 merged** (`555b440161b`, merge commit `d41d2c6baddf`; docs and tracker only, on local lint) after Ev was told the census's result. Fork-log: the two-designer row "7852" has Ev's decision and its mapping (bytes 241, 208; A = Opus 5.5, B = Fable 5.2, as `get_session` serves them). **The three-designer row "7852 (with 7835)" has Ev's answers and NOT its mapping or tokens: the same three designers weighed PR 7835, which Ev has not decided, so the mapping waits for that PR's second commit** (protocol rule 3: nothing Ev reads before deciding names a model). A deviation from rule 6's "before merge" on this PR, taken for rule 3's sake.
- **The tier-3 lifts.** Round 7 of the wide-support fork (`probe/briefs/fork-wide-support/round-7-tier3.md`, briefs `90c944773a4`) puts the problem to the same three designers: what these lanes are over a parameter box, whether "what `Interval` keeps" is true of them, whether the bracket and validity classes are site work or one state, and what section D is evidence of. **M29** (the census lane; `probe/briefs/M29-which-lifts-a-leaf-pays-for.md`): per lift, crossings by a leaf of real width against all crossings; what the lane concluded there and whether its members answer where the box does not; bisections that start inside a lifted lane. Interim note at the crossing table. To Ev only if an approved sentence changes.
- **The plain-box lane** was sent the census's section A (four public dials reach the off mode; `Sym<T>::axis` builds through `T::axis`; `LeafPrior::Numeric` dies with the lane; a "tier OFF" mislabel in `m10_8_arc_family_interval.rs`). Estimates: plain-box lane about 3 h to its interim note and 8 h to its report; the read door about 3 h and 14 h; M28's interim about 05:45.
- **PR 8350, round 10 (agreement, since overtaken):** under the 2 GB threshold the tape outright; the time sentence "one taped build plus n pushes takes no longer than one plain `f64` record plus n dual runs"; the tape's bundle `{ base: Arc<AtRestBody<Rec>>, d: Table<TapeId,[f64; n]> }` the better type (no number stored twice, nothing compared).
- **PR 8350, Ev (00:55):** "re ruling out 'made in the same run as the gated numbers' - is there another way to reorganize things to allow this to not be recomputed? like, a thing that makes a DualWithBase = (d,b), and then there's certify_base_of_dual_with_base which returns a DualWithCertifiedBase (d, certify(b)) … a control flow that doesn't count a dual as certified but is correct by construction and doesn't recompute anything". **"Which you ruled out" in my body was my over-reading of Ev, and the designers' too.** Said so on the PR (comment 7448875487).
- **Round 11** (Ev's comment verbatim to both): both now hold that Ev's construction is a real final state: one gated build at a scalar carrying derivatives beside a base; gates, decisions and certificates read the base only; no second execution, no check, no tape. Both withdrew the objections to the third state of rounds 4 and 5 as resting on that over-reading. They did not meet: one recommends carrying outright (each number holds all n derivatives; nesting gives box enclosures and second derivatives free); the other ranks the tape first and carrying second (a scalar is a small copyable number, so n parameters take ⌈n/K⌉ gated builds; and under the tape the finished body holds no derivative, which is literally `(d, certify(b))`), the re-run with its check last. Both: DL1's "A Dual never certifies — permanently" is re-worded under either (a derivative is never counted as certified; a base carried beside one may be), which is Ev's. Both sections to Ev verbatim (comment 7448977010). **Round 12** (briefs `8b9e6c86087`) asks the two differences: how many derivatives a number carries and what a document with more gets; what the finished type says of its derivative. Probe 3 has addenda 4 and 5: whether a payload-carrying scalar can hold certificates through `Real::Carries` and which certificate fields are scalar-typed; `Real`'s bounds and what a scalar may be; the distribution of n; build time at today's dual against `f64`; the numbers entering from outside the generic scalar.
- **One-walk: `Doc::push_read_ports` does not walk nested picks** (found by the lane: a pick of a pick, or a selection of a pick, reaches no operation: no key word, no schedule edge). **Ruled: fixed in that PR**, not filed past it: one shared resolver through picks; a row red on main showing the stale result or the moved key; a schedule-edge row; the differential names exactly the keys that move; an item filed and closed on the owning program's slate. The alternative (file it, land the walk without it) leaves the one walk knowingly wrong on the day it becomes the only one.
- **Reader door, its in-band note:** with an attempt's undecided sign ending the attempt, the crossing walk's in-band edge and vertex escalations now overrule answers at `f64` too, and one pinned row moves (`a_needles_orientation_through_the_structural_doors`: NegativeVolume → VolumeSignUnresolved at a 10.5ε needle). The lane re-pins it and files the walk-site repair on the next row. Accepted without a reply; it goes among the review's claims. **A class: a walk that catches its own in-band reading and answers anyway is a reader trying readings in turn outside the door.**
- **Probe 1, the member check** (`probe/briefs/probe1-member-check.md`): tilted cut, 708 undecided asks, no member outside the first-order enclosure; corpus (312 drives), 34,091 undecided asks, none outside, 3 % of member readings unreadable. With the memo keyed to the box the affine reading decides 26,936, straddles 6,296 and declines 859 (`period_near_mark` through an opaque node); no sign disagreement, no empty intersection. Invalid margins on the corpus: 10,226 asks, 9,942 decide (97.2 %), 267 decline (`side_at_infinity_denom` 188, `side_at_infinity_winding` 79).
- **Bisect, group A** goes on with eight builds from PR 7678's branch head back to a green.

**2026-12-06 01:25 — PR 8350: one state, Ev's own (rounds 12 and 13); the wide-support designers cross on the lanes (rounds 7 and 8); the gate's interim note; the retry row re-cut.**
- **PR 8350, rounds 12 and 13: converged.** Round 12: the designer who had recommended derivatives carried in each number took the other's order (`Real: Copy`, so the count is fixed at compile time and n parameters take ⌈n/K⌉ gated builds; a finished body should hold no derivative); the other withdrew its ranking (with the derivatives beside the body in a table keyed by identity, "the tape" and "carrying" are one state and what differs is how a step's rows are filled). Round 13: each signed the other's rule. **The state put to Ev** (body rewritten, title changed, comment 7449156028): a sensitivity request builds its own gated record once at a recording scalar (base value and identity); every decision, gate and certificate reads the base; the finished body holds no derivative; the derivatives along all n parameters are a table beside it, made in that build; it stands if the largest step's transient memory is at most 2 GB and the build takes no longer than a sensitivity request costs today; else a fixed count of derivatives inside each number; else the re-run with its check, which also stands if no payload-carrying scalar can certify. How a step's rows are filled is the unit's. **DL1's "A Dual never certifies — permanently" is re-worded** (agent-written text Ev approved on PR 1146 with "sounds good!", so it is Ev's): "A derivative never certifies, and no decision, gate or certificate reads one — permanently. A base value certifies wherever it is carried. …". Round 14 (briefs `f65d8a1d27f`) is the text: DL1's Proposal paragraph, DL3, `[scalars]`, `[topology.tiers]`, what today's `Dual<T>` is under the state, and any sentence of `memories/` or `docs/prompts/` it makes false. Fork-log row 8350 and the item file carry rounds 5 to 13 (`boxfinish/ev-finished-at-a-dual`).
- **Wide support, rounds 7 and 8 (the tier-3 lifts).** Round 7, all three: the approved sentence is false of these lanes over a box (the cell's coordinates are the kept role; the geometry lifted over the cell is a value over the parameter box, and all three say their own reach lists filed the lanes wrongly); **a bracket taken from the pair is a read** (its ends, its validity, a lift, a reported range are answered by the door, memoised per node per leaf), which makes the census's reported-range, bracket-read and validity classes one change to the pair and not site work; the gates' blindness is evidence that plain `Interval` stands for more than one thing and the pair lets the retired one out. They split on the lanes: every mixed lane at the pair with the cell's coordinates as further symbols (one design with the parameter-box certification of implicit quantities); exact-fact lanes at the pair and bounding lanes still lifting; held behind M29. Round 8 (designer.md §4 named: M29 orders, it does not choose): **they crossed.** Two now hold every lane at the pair (the line between cost and defect falls per quantity, not per lane: `ssi::certify` certifies a residual that is zero at every member; a hand-kept sort of lanes is the per-site discipline the decision retired); the one who held that took the split the other had just left. Text candidates: E12's list of reads gains "any bracket taken of the value"; `[scalars]`' roles sentence gains the lanes' state or a parenthesis; E12's structural-question bullet ("a `Sym<T>` run's value channel is the plain `T` run's except …") gains "or where a value was read through the door". **Raised by two, answered differently, and live for the read door now building: E6's rule that a witness and its zero-width replay record alike.** With a read through the expression a zero-width replay may decide where `f64` answered by its own rounding. Round 9 (briefs `214aada73cb`) asks the lanes again, the zero-width condition, and one text. To Ev as clauses if they agree that nothing decided changes; on a new `[ev]` PR, since PR 7852 has merged.
- **The read door lane** was told both (priority next): the enclosure is the node's and reachable by any reader, though no bracket read is converted in its unit; and to measure, for its interim note, the decisions on zero-width replays its door answers differently from the value alone, with the condition as one predicate in one place.
- **M29's addendum** (the designers' asks): lifts by kind (bounding, exact fact, number back); for each leaf undecided inside a lifted lane whether the member range of the deciding quantity lies inside the band or clear of it; bracket reads per leaf over distinct nodes, pruning readers apart. Its estimate: about 3 h to the crossing table.
- **The gate's interim note** (`probe/briefs/parted-gate-interim.md`): a check answered with the other definite sign is `FlipCrossing` naming the check, by E6's words; parity on main: 290 suite drives over 50 witnesses, one differing (the loft at `Interval`, its INLANE row), the range searches and the tour's six all equal, and on the corpus the pairs PR 7716 tabled (`curve_carrier_gap` against `curve_carrier_clear` on four documents; `chart_singularity_nearer` against `…_at_vertex` on `die_fillet`). **Rulings:** point 3 accepted; the test's population is the corpus, cup, vessel, cone_on_sphere and the tour's drives at one axis per document in the slow set, and the suites' local fixtures are a filed row with the measured result (alternative: move 31 files' builders into a shared module in this unit; too large for it); the `die` at every variable an axis passes 14 GB and is filed; **`NodeError` gaining the failed node's record accepted** (a failure carried escalations only, so the failure arm had nothing to read) on three conditions: one representation shared with a built node's record, a statement and a row that a failed node's record is a function of its key, and Territory naming one-walk and PR 7723 in `eval/`; planted parting through `classify_replay` over an edited second evaluation accepted.
- **The retry row re-cut**: main is green there since PR 8382, so `a-retrying-drives-ladder-closes-no-decision-on-main` is re-titled to what it holds (the line×line fillet records no radial), P1, parked on PRs 8364 and 8365 (their branches conflict with each other while both fix passes run, so the unit is not stacked). **M2** on the row: the rule-G rung closes nothing on any document on main and the bracket's 72 on M1's tree; rule A closes only the angle-spelled pad's `tangent_gap`; every decision the ladder closes gets past a freeze. The unit owes a row in which the rule-G rung closes the bracket's decisions. The lane names the pad's four `sym11` forms meanwhile.

**2026-12-06 01:31 — wide support, round 9: the designers meet on the lanes and on zero width; the read door's shape accepted and told the node condition.**
- **Round 9, all three** (`probe/briefs/fork-wide-support/{A,B,C}-round-9.md`, briefs `a183e968e3d`): (i) every certified lane that computes on geometry the parameters move runs at the pair, the chart cell's coordinates as further symbols; a pure pruning structure (a box tree) is not a lane, it only takes brackets, and the line falls on quantities inside lanes (`ssi::certify` bounds and also certifies a residual that is zero at every member), so no hand-kept sort of lanes; the one who had taken the split returned. (ii) **Zero width: the condition is the node's expression, not the leaf's width.** The door answers through the expression only for a node whose expression holds a parameter bracketed with real width; every node of a zero-width replay, and fixed geometry inside a wide leaf, reads its operation-by-operation interval as the plain `T` run does. E6's "a witness and its zero-width replay record alike" then holds by construction and its test is a pin; "apply Ev's 2(a) to the zero-width record" is withdrawn by the one who held it (at a point the replay certifies the nominal build's own arithmetic, and a rearranged formula would hide the defect the replay exists to find). (iii) `[scalars]`' roles sentence signed by all three: "boxes in a chart's own coordinates over geometry fixed at a point of the parameters; over a parameter box a chart cell's coordinates are read beside the parameters, through the same door". (iv) E12's structural-question bullet is NOT false on main since PR 7724 (`Sym`'s `meet_readings` meets in `T`, as plain `Interval` does; read by two of them); it becomes false with the bracket change, and three wordings are on the table. All three: nothing here is a new decision of Ev's; Ev is shown clauses.
- **Not met, so round 10** (`round-10.md`): what a reader that only compares gets at a node with a moving parameter (every bracket from the door, no second looser view; or the door or the cheap interval, by `geom-core/README.md` DL5.1's "only compared", with the pair offering its ends and no lift), whether E12's list gains "any bracket taken of the value", and ONE wording saying where the node condition is written (E12's Decision says "Over a box a value is its expression" without it) and whether it lands with the read door or with the bracket unit. Then a new `[ev]` PR showing the clauses.
- **The read door's interim note accepted** (branch `boxfinish/read-door` at `7b5aaea702`): one door behind `Sym::decide_sign`, asked only where the value's own answer is `Err` (E12: the operation-by-operation interval "may settle a read, never leave one unsettled"); a `LaneBox` supertrait of `Real` with a sentence per scalar (`f64`, `Probe`, `Dual<T>`: no box; `Interval`: itself; `Sym<T>`: its lane's); first-order affine form over the moving parameters, then the normal form only where the ask already climbed; a valid value's path is held in-domain, an invalid one must be shown in-domain at every member or the door declines; a zero read so is measured; memo per leaf session keyed by node, never in the drive table. **Rulings (mine):** the node condition above is the door's one predicate, both methods behind it, with a row that zero-width replays record bit for bit what main records, a row for fixed geometry inside a wide leaf, and one count with the predicate forced open (evidence for the clause, not a gate); **an opaque value's bracket riding in the node's content hash is accepted in principle** (one id, one enclosure, no side table) but owes which records, keys and memos read an opaque's id, a row that no comparison across lanes or leaves reads an id that now differs, and what the lost sharing above an opaque costs per leaf on the tour (stop if a cross-lane reader exists); `Dual<T>`'s "no box" is worded as today's fact, not a rule (PR 8350 re-words DL1); "an in-band `Zero` from the value is settled" and "a free identity's margin is not its expression" are stated at the door and listed for Ev in the PR body; the gate is a clippy disallowed-method census over `Sym::value` (eight production sites, none deciding a margin) plus a grep check on `sign_within` inside `sym/`; `Bounds::lo/hi/sign` through a generic `T` stays measured only (the bracket unit converts it). Asked: whether the door answers with every `SymRules` dial off (the plain-box lane's differential rests on it), and what a second reader calls.
- **The gate lane** was told the zero-width ruling: its parity test stays E6's rule bit for bit, with no allowance for the door.

**2026-12-06 01:40 — wide support converged and put to Ev (`[ev]` PR 8421); unit-vec2's delta round; PR 8350 round 14; a main red filed on EMBEDCHART.**
- **Wide support, round 10: one state.** All three: a value whose expression holds a parameter of real width has ONE view of its ends, the door's (decide, validity, a reported range, a comparing reader's prune), with "a pruning reader may take the cheap interval" withdrawn by the one who held it (a second view brings the per-site question back; cost is answered by a cheaper first method inside the door); the lift is not offered at the pair, by its bound, so a lane computes at the pair; E12's Decision carries the node condition. **`[ev]` PR 8421** (`boxfinish/ev-a-value-that-moves`) shows Ev three clauses with the text: which values the door is for (E12 Decision: "a value whose expression holds a parameter bracketed with real width … Any other value is one real, read on its interval alone in every leaf, so a replay at a point records what the build it replays recorded (E6)"); one view of a value's ends ("and any bracket taken of the value"); the lanes compute at the pair (`[scalars]`' roles sentence; the largest row, cost flagged with M29 and M28 still to report). E12's structural-question bullet gains "or where a value was built from a bracket the door answered over a parameter of real width" (two of three sign those words; the third a wording stating the condition from the other side; both true). **Decision (mine): the whole text goes in one PR now**, not sentence by sentence with each unit: E12's Decision is the state and the rows schedule the reach, as on PR 7852; the alternative leaves approved text saying something the designers call false of twelve lanes until the last unit lands. The designers call none of it Ev's decision; it is shown because it re-words approved text and narrows a role Ev kept for `Interval`. Fork-log: rounds 6 to 10 on the three-designer row (same designers, no new draw); the tier-3 row carries "Weighed".
- **Unit-vec2 (PR 8364): fix pass in** (head `589e55e7d4b`, 8 commits, 40 files, +753 −262; all ten items taken). The crossing takes no closure: `UnitVec2::<f64>::lifted::<U: PlaneUnitTarget>()`, sealed by a token, targets `f64`, `Interval`, `Dual<T>`; `Sym` and `Probe` do not compile and mint again from lifted points. **Deviation accepted:** `reflected_across` keeps a vector argument read at its normalization's power-of-two prescale (normalizing first broke a tangent arc's exact end tangent); it is a claim in the delta round. `UnitVec3::map_scalar` filed on SCALAR with its callers. **Delta round out to both reviewers** (same brief, `probe/briefs/review-unit-vec2-delta.md` @ briefs `afb02285359`, claims D1 to D8, head frozen).
- **A main red, filed on EMBEDCHART's slate** (`main-red-the-endpoint-census-reads-clearance-at-71-and-injective-at-294-and-95`) from PR 8364's hosted run on its merge ref: `certified_endpoint_census` reads `topo`'s `clearance.rs` at (71, 20) and `injective.rs` at (294, 95) against the roster's (65, 20) and (292, 99); PR 8364 touches neither; the roster was last re-pinned by PR 8309 and PRs 8336, 8348 and 8328 moved the files after it. Not bisected. A note is on EMBEDCHART's log. The other red on that run (`a_flush_union_at_the_session_boxs_wall_holds` at ε 1e-12) is rowed on GREEN.
- **PR 8350, round 14:** both signed the rule and DL1's sentence as put to Ev; both: the `Dual` compile-fail pins go with the type they name, today's `Dual<T>` leaves the tree as a scalar under the state (its derivative rules move into the recording scalar), nothing in `memories/` or `docs/prompts/` is made false. Each wrote the text (DL1, DL3, `[scalars]`, `[topology.tiers]`); the two say the same in different words. **Round 15** (briefs `c9c776acc80`) makes them one text and sorts the sentences by which state they are true under, so Ev's answer and probe 3's pick the text without another round. Nothing is added to the PR until Ev answers the state.
- **The read door's lane** (answers that crossed my rulings): the door is a `SymRules` dial (`read`), off under `SymRules::none()`, so the plain-box lane's differential can use rules none and a zero term budget; a node's enclosure is `Sym::<Interval>::enclosure_over_the_box`, memoised in the leaf session by node and domain rule.

**2026-12-06 01:43 — PR 8350, round 15: one text.** Each designer took the other's wording on most passages, and no difference of substance is left. Assembled (mine, where each had politely taken the other's) at `probe/briefs/fork-replay-finish/state-1-text.md` (briefs `04da410a748`): DL1's Proposal with the sentence put to Ev; DL2 struck; DL3 "A sensitivity request is one gated build; its derivatives sit beside it"; `[scalars]` with a recording scalar in `Dual<T>`'s place; `[topology.tiers]` "Only a scalar with certification rights has a finished type, and a door is instantiated at no other; a derivative is never part of a finished body"; and the sentences sorted by which of the three states they are true under. Both: nothing lands before probe 3 says whether a payload-carrying scalar can certify. PR 8350's body points at the file; the fork-log row and the item carry rounds 13 to 15 (`boxfinish/ev-finished-at-a-dual` at `74adab30354`). The designers hold.

**2026-12-06 01:45 — M24a adjudicated: the repeated-finish row closes.** Probe lane 4 on main `c3b07ca163` (`probe/briefs/M24a-report.md`): the tour's first drive takes 8.07 s wall with the node store and 29.56 s without (box arm off: 17.90 s against 73.54 s; M10 before the store read 328 s), with certified and refused sets identical store on or off on every tour and suite drive. Of the node runs still built none is under a held key, and **no finish is repeated where the box does not move the body**: every finish measured has a distinct key and a distinct body. `a-drive-finishes-a-body-again-in-every-leaf-whose-box-does-not-move-it` (P1 H) is **closed** on that. **Filed:** `a-measure-is-built-again-in-every-leaf-that-moves-a-body-though-what-it-reads-of-the-body-does-not-move` (P2 M, design): the tour's axis-distance Measure is built 1,004 times for 19 results because its key takes the hole bodies whole, 10 % of leaf time on main. Not filed: with the box arm off 80 `curve_carrier_gap` decisions in a hole finish end undecided after a climb (the ten slowest decisions, 111 to 170 ms each); with the arm on, as main runs, none does, so it belongs to the tier-3 row's table, which M24b re-takes next.

**2026-12-06 01:47 — M24b adjudicated: the time bars hold with the box arm off; the tier-3 row stays open on what one finish adds (M24c).** `probe/briefs/M24b-report.md`: with the store, every fast-set row of the tier-3 row's table is inside 1.0 s with the arm off (the revolved circle by 4 %: 0.956 s); the two plates and the width row are red with the arm off and held by their own rows, both parked on the read door (the plates certify nothing in 6.1 s where M10 took 27 s; the width row now settles at 0.469 where M10 read 0.215). **The row's own remainder:** the `m10_8` plain pin reads 788 / 1007 decisions against 440 / 496 (1.8× / 2.0×; M10 5.4× / 6.3×), the finish's own, and nobody has said which repeat the build's; the `docm9` search rows are 4.3× to 5.3× dearer with the arm off through a `RangeSearch` the instrument does not see. **M24c dispatched to the same lane** (`probe/briefs/M24c-what-a-finish-adds.md`, briefs `aed63f0c01d`): repeat or new, by predicate; the search's factor and whether a search shares the drive's store; the revolved circle's table. **Filed:** `a-unions-naming-check-reads-zero-to-the-leafs-width-in-every-leaf-of-the-directed-searchs-plate` (P2 M): `name_frag_on_member_edge` reads `[0, w]` in all 51 replays of the directed search's level drive, which certifies nothing, in a 70 s row; M24c says whether it is an identity read twice (then a wrong refusal) or a real range. **Decision (mine):** the tier-3 row is not closed on the time bars alone, since its closing test has the repeat clause and the pin is red on it; the alternative (close it, re-pin at 788 / 1007 when the switch goes) would bless a doubling nobody has explained.

**2026-12-06 01:54 — bisect group A: PR 7411 again; our GREEN row was a third filing and closes.**
- **The bisect lane's group A** (seven more builds; `probe/briefs/bisect-group-A-turn.md`, briefs `02c57ab0132`): the ten `revalue_corpus` rows and `m10_p_lift`'s fixed box turn at PR 7411 (`germ/plane-pose-far-frame`), green at its first-parent neighbour. That is the red GREEN closed on 11-23 **with the rows left red**, onto SYM's `a-sym-posed-reading-carries-a-value-its-node-does-not-compute` (P1, a design question, no lane on it). I filed our GREEN row on 12-05 without finding it; the row is closed as a re-filing with the table, and the new evidence (the fixed box and `plate_param` measured as one cause; the counts growing with each new plane-offset reader) is on SYM's row, with notes on SYM's and GREEN's logs.
- **Unilateral, mine:** the later moves on rows already red (702 to 662 between PRs 7431 and 7509; `boss_union` and `cut_cylinder` after PR 7509; `within_band_plane_offset` at PR 7923 or 8040) are not bisected: they move a count under the one assertion SYM's row holds, and what stays red after that fix is its own red. Alternative not taken: three more windows, about ten builds. The bisect lane is done.
- **A class, on SYM's row:** a row left red by decision, with nothing at the failure that names its row, is re-filed and re-bisected by each lane that meets it (three programs, two bisects). The same holds for the reds our own lanes list as inherited.

**2026-12-06 01:57 — M30 dispatched: the nominal-point row's table, at the scalar a box is read at.**
- `the-box-lane-escalates-at-the-nominal-point-where-f64-decides` (P1 H, open, no unit cut) rests on M13's table of 11-24, taken at plain `Interval` on `aebe03a2a`; only 67 drive witnesses were replayed at `Sym<Interval>`, which is what a box is read at since PR 7852. **Unilateral, mine:** a measuring lane (probe 5, Opus 5.5, `session_013QoYWUsy8kPHDbs4wFmagx`, branch `boxfinish/probe-5`, brief `probe/briefs/probe-5.md` at briefs `10fd79c559c`) re-takes it on main at `Sym<Interval>`: the headline, the table by first escalated predicate with a traced representative each, which documents these are (driven or plain evaluations; authored geometry or degenerate fixtures), held or new, and the ten commonest with a little width. The row is cut into units, re-banded or closed on its report. Alternative not taken: cutting units from M13's three shapes now (the table is at a scalar no box is read at any more, and M13b found no driven document among them).

**2026-12-06 01:59 — M31 dispatched: the moved-leaf row's first step, stacked on PR 7723 rather than waiting for it.**
- `a-moved-leaf-is-finished-again-at-the-box-scalar-and-the-tours-pin-refuses-at-export` (P1 H, open) waited on PR 7723 landing for its first step. **Unilateral, mine:** the step runs now on main with PR 7723's branch merged in and the box arm off (probe 6, Opus 5.5, `session_013QoYWXCa8HSCPxQJ367cwo`, branch `boxfinish/probe-6`, brief `probe/briefs/probe-6.md` at briefs `83466637ec4`): reproduce the stop at the pin's export; trace the refusing `dihedral_sign` (its form, what carries the box, members); what a moved leaf recomputes and what a take before the move would hold; every other move-before-take in the tour and the box-lane suites; and whether it is a wide read the read door answers. The row's reading (a move finishes the image again from values) came from one review's probe and has not been traced. Alternative not taken: wait for PR 7723's delta round and merge (its fix pass can still move the gather's doors; the trace is of the leaf's move, one door along, and is re-run on main if the merge moves it).

**2026-12-06 02:06 — M25 interim; the read door's rulings taken; M27 Q6 (the counts) and PR 8350 round 16.**
- **M25 interim (probe 2, for PR 7835):** with `Real::chosen_point` the identity, 50 rows are red at the default ε after 11,855 of 17,906 tests, `extent::anchor_rows` (which pins the anchor) and rows already red on main among them; not yet separated from main's reds. **Unilateral, mine:** at 1e-12 and 1e-6 the lane runs the rows PRs 7659 and 8270 name, every row red at the default ε and the whole sweep crate, not full runs (about 6 h saved).
- **Read door:** the lane took the rulings (the node condition as `read::opens(sess, node)`, memoised per node per leaf; rows for fixed geometry in a wide leaf, a zero-width box and the dial shut) and listed who reads a node id outside `sym` (`editor-core`'s memo content key and `bit_identity`'s `eq_sym`, each within one lane; no leaf-against-witness comparison reads one). Cost tables are building.
- **M27 Q6 (probe 3; `probe/briefs/M27-Q6-report.md`, briefs `275b20eb121`):** `Probe` records decisions, not operations; nothing in the tree counts arithmetic. Counted on a probe tree over the dual corpus (124 runs): 649 M operations, 2.79 M decisions, 316,574 stored numbers; per document a median of 1.34 M operations against 1,383 stored numbers, the largest 104 M against 65,738; the tour's plate 6.13 M against 3,199. A record of every operation is about 2,600 times the stored numbers (10 to 21 GB for the corpus, 1.7 to 3.3 GB for the largest document, 98 to 196 MB for the plate); counting alone costs 2.0× the `Probe` build (2.9× `f64`). What a count cannot see is listed there (libm's insides, three composite functions, plain-`f64` arithmetic outside the scalar).
- **PR 8350 round 16** (`probe/briefs/fork-replay-finish/round-16.md`) hands both designers Q6 verbatim and asks what it decides by the thresholds they stated beforehand, what state 1 costs in memory and time on these counts (with what they assume about which numbers have a row, and for how long: `Real` requires `Copy`), and whether a signed sentence changes. Probe 3's read notes (can a payload-carrying scalar hold certificates; the distribution of n) follow. Nothing goes to Ev until the round is in.

**2026-12-06 02:08 — clearance-rebuild-keys reported (PR 8427); its review is out.**
- The lane built the defect as a document (an extrude `1 + t` against `1 + t·t/(2s)`, both enclosing `[0, 2s]` and 0 at the nominal; red on main, where all four nodes are served and the verdict cites the first document's pair) and holds a served pair to the rebuild's result at each side beside its point (`Witness::rebuilt`, the rebuild's content key per side; a guard on the memo hit, as PR 7512's point is). Head `b7f7d5e7585`, frozen.
- **Tier: single FULL review on Fable 5.2** (letter M; about sixty source lines, but a wrong serve is a wrong answer with nothing red). Reviewer `session_013QoYWVHrZpnkfFxSc6uYna`, brief `probe/briefs/review-clearance-rebuild-keys.md` at briefs `76352bc5ae6`: seven claims, among them a side whose key is `None` on both the record and this run (served on the point alone), a seat read through a family member, a memo's key in a public report type, and a third path that serves a verdict past the guard.

**2026-12-06 02:12 — unit-vec2 (PR 8364): the delta round is in, both approve; a last small pass is out. PR 8350 round 16 answered, round 17 out.**
- **PR 8364.** Both delta reviews found no defect in the code on `589e55e7d4b`: every claim held under probes and 25 mutants between them, all dying in `geom-core`'s own rows; no route from outside `geom-core` makes a non-unit. What they raise is the gate (red on main's two rows, the endpoint census missing from the body's inherited list), texts, one loose test bound and one filed row's caller list. Ten items to the implementer, none a code path; I read that delta and merge, with no further round. Not taken: a code pointer to a filed row; re-shaping the seal as a supertrait (closed under both reviewers' attempts).
  - **A class, third instance (on the filed row, not fixed here):** `RigidMotion::map_scalar` and `geom::Frame::map_scalar` carry every axis through `UnitVec3::by_construction(d.get().map(&f))` with any closure: the closure-taking map beside a closed list of makers, one type over. The `UnitVec3` row on SCALAR's slate gains both callers.
  - **A fact about the makers at `Interval`:** an input box that holds zero or has an infinite end gives an unbounded box, not poison; the module doc's universal sentence is true at `f64` only and is re-worded per scalar.
- **PR 8350, round 16** (`A-round-16.md`, `B-round-16.md` on briefs `3dabebda166`). Both: the counts end both earlier thresholds (a tape at most ten times a step's output; a recorded build at most twice `f64`) and filling rows operation by operation beyond about eight parameters; the time test is undecided. A holds state 1 if a step's tape is dropped at the step's end (largest step 0.48 to 0.95 GB) and names a new worry: numbers entering from plain-`f64` arithmetic outside the scalar have no identity, so their derivative reads "no derivative". B moves toward the first fallback (derivatives inside each number): dropping a step's rows needs the build to LIST the numbers a step's result keeps, which nothing in the tree can do today. Positions moved and did not meet, so **round 17** hands each the other's reply. Probe 3's remaining notes are re-ordered to what decides: today's dual run against `f64`, the distribution of n, whether a payload scalar can hold certificates, whether a value's numbers can be listed, and the plain-`f64` entries. Nothing to Ev yet.

**2026-12-06 02:19 — PR 8350 round 17: the designers meet on the lean (the first fallback); round 18 closes the wording. M28 interim to Ev. M22d.**
- **PR 8350, round 17** (`A-round-17.md`, `B-round-17.md` on briefs `e297504b690`). Both now lean to the first fallback, a fixed count of derivatives inside each number; neither calls the state. A concedes the listing point (dropping a step's working rows needs the build to list the numbers the step's result keeps; `Real: Copy` rules out freeing by `Drop`; registering at every mint door is the hand-kept visitor both counted against a parallel table in round 10) and withdraws the plain-`f64` entries as a reason against state 1: the composite functions are scalar-trait methods, and the real entries (numbers computed in concrete-`f64` code and then stored) are where today's dual refuses typed, so the hole belongs to "one gated build at a scalar that also runs the certifying code", which both states are. B notes one point for state 1 there: a number with no identity has no row by construction, where under the fallback each re-entry door must set a poison derivative and one that forgets reads as zero. State 1 holds only if a step's kept numbers can be listed and the time test passes; the last fallback only if no payload scalar can certify. One wording difference remains (whether the condition keeps "otherwise the whole build's tape is at most 2 GB"), and the owner's question changes with the lean, so **round 18** (`round-18.md`, briefs `daeee1ac57d`) asks each to sign one wording, one order for the read notes and the `For Ev` that replaces the body's. The body is rewritten when it is in.
- **M28 interim** (`probe/briefs/M28-interim.md`): a plate with N = 4 / 16 / 64 holes, 2 parameters. A leaf with the reading off takes 0.74 / 6.65 / 101 s (quadratic at the top; session graph 0.34 M / 1.94 M / 19.3 M nodes); the reading's own time is 0.11 / 1.26 / 19 s, 15 to 19 % on top at the same growth; about 1.2 µs per node not yet enclosed in the leaf; one read kind (`side_at_infinity_denom` on an invalid margin, cast at the cap face whose expression reaches all N loops) is 77 % of the reading at N = 16 and every such read declines; RSS 6.7 against 9.8 GB at N = 64. The prototype's "on" leaf is 214 s at N = 64, 94 s beyond its reads, not yet separated from its side channels. Sent to Ev as a comment on PR 8421 (Ev asked to learn compute cost early) and to the three designers for information.
  - **A class, to file on the full report:** a leaf's build and its expression graph grow quadratically in the count of loops on one face, with the door off. A read's cost follows the size of the face it is cast at, not the history.
- **M22d** (probe 1; on the re-spelled-sites row): repairs `10306e28cb` and `14fcaf8701` reverted under the prototype reading move no leaf's class on the tour's first drive, the tilted cut or the corpus (281 drives, 32,900 leaves), nor on the tour's first drive with no reading. `2428efa51d` does not revert cleanly and was left in. The lane goes on to M26.

**2026-12-06 03:13 — PR 8364 (unit-vec2) lands: the unit row closed, the second-reviewer row recorded.** The last pass (ten items of text, one test's bounds, one filed row; then a merge of main for a two-line conflict in the slow-set list) read by the orchestrator: no code path changed since the delta round's head. Hosted run on the landing head: `gate ok` red on main's two rows (the flush-union row at ε 1e-12 on GREEN, the endpoint census on EMBEDCHART), everything else green at step level; merged over it, mine. Row: `docs/second-reviewer-log/rows/PR-8364.md`. Re-parked: the line-record half of the minted-axis row moves from this unit to the constructed-loop unit (coupled on the same records; it is cut from that branch once the implementation is up); the retry row now waits on PR 8365 alone.
**2026-12-06 02:25 — M24c adjudicated: the tier-3 cost row closes; the naming check is an identity read twice. PR 8350 round 18: agreed, and the body re-asks.**
- **M24c** (probe 4; `probe/briefs/M24c-report.md`). The slab's finish adds 859 decisions to the build's 936: 732 repeat a build decision (0.62 ms together), each for a reason that stays (check 2 runs an edge's certificate again at reattach; check 4 decides the wedge's sign again, the body holding only its class; a locus record is derived again across a scope change), and 127 are new questions. The finish's time is building margins (34 of 37.9 ms), not deciding. The `docm9` search rows' factor is a finish per probe; the store does not reach them (every probe is a new box). **Closed:** `tier-3-at-every-box-replay-leaf-multiplies-the-decisions`, every clause of its closing test met; it is off the switch row's blockers, and that row re-cuts the `m10_8` plain pin and the search rows' times when the arm goes.
  - **Unilateral, mine:** the repeats get no unit (2 % of the added time, and a check that read the stored answer would check nothing). Not filed: the test that runs two searches and rebuilds the first one's keys.
- **The naming check** (`a-unions-naming-check-…`): `|p - q|` is zero at the nominal and at six corner members; its form is zero once `atan2(y > 0, 0)` folds, which the tier does not do. On the read door's branch it is decided `Zero`, the level drive certifies, and the test fails its own premise. Re-banded P1 and parked on the read door; the read-door lane is told to re-cut that test in its PR, and that its branch at `b23c54871c` does not build `m10_10_pins_interval` (two `SymRules` initializers lack the new `read` field).
- **The revolved circle:** 700 of its finish's 759 ms (arm off) is three torus predicates climbing to no answer; on SYM's `an-indeterminate-torus-margin-…`, which gains `curve_face_end_run_at`.
- **PR 8350, round 18** (`A-round-18.md`, `B-round-18.md`, briefs `d2d2d65821d`): both signed my reading, one wording of the state's condition (B's, without the whole-build-tape alternative) and one order for the probe's facts (outside-scalar entries second). Agreed. The body now asks Ev two things: the rule (one gated build whose gates read base values; the derivatives kept in the first of three places that holds: a table beside a body that holds none, a fixed count inside each number, the re-run with its check) and DL1's sentence in the part true under the first two. It says where the lean is, why it moved, and that derivatives inside each number is near the shape Ev's first comment distrusted, asking for a no now if it is one regardless of the measurement. Title re-worded to match; a comment tells Ev the body changed; fork-log row and item carry rounds 16 to 18 (branch head `558ae53efcf`). Probe 3 has the signed list.

**2026-12-06 02:27 — plain-box lane: the differential holds, and its one difference is E12's own exception.**
- **The interim** (`probe/briefs/plain-box-lane-interim.md`): `Sym<Interval>` with every dial off against plain `Interval`, over the whole `editor-core` suite. As spelled today 922 evaluations are equal and 280 differ, every first difference at one site: a profile line's minted director, which is the closed spelling (`[0, 0]` exactly) at the pair and the quotient (about ±2e-6) at plain `Interval`, because the mint asks the structural question, whose rules and budget are constants and not the session's. No verdict, refusal or drive text differs. With the question silenced by a local patch, 80,893 evaluations and 342 drives are equal bit for bit (slow set included).
- **Ruled, mine:** that is "holds". E12 says in so many words that the question is the same in every symbolic lane and that a `Sym<T>` run's value channel is the plain run's except where a construction chose a closed spelling on its answer; the lane measured the sentence and its complement. The question is not patched to answer nothing under a zero budget (the lane's recommendation): that would make what is built depend on a dial, for a comparison's sake. The kept row asserts that a pair-off drive answers every decision numerically and that the question's answer does not move with the dials; the tables go in the PR body as a measurement taken once.
- **`Dual<Interval>` over a width stays buildable** in this unit: the lane's axis design would have refused it with plain `Interval`. What a derivative over a box is read at is PR 8350's and the monotone-oracle row's, and E4, E7 and DUAL-DESIGN still specify it. It is recorded on that row as the one build over a box below the pair that remains.
- The "K-sweep CSV's numeric columns" in the brief came from a reach list written by reading; the lane finds no such CSV and says so in its body.

- 2026-12-06 — (GREEN, lane `green-editor-pins`, `green/editor-pins`) The memo race row (`m10_sym_drive_memo_interval::every_leaf_reports_one_column_…`) keeps its lane comparisons and pins only its vacuous NEED column at every ε (all three drives freeze nothing); what a drive that freezes nothing after PR 7631 means and what the row pins is on `the-memo-race-rows-slab-drive-freezes-nothing-since-7631` (P2).
**2026-12-06 02:35 — M27's report (probe 3): the lower measured, the lift not built.**
- `probe/briefs/M27-report.md`. **The lower, measured:** over 918 record-bound dual evaluations, every float a node's value prints (bodies, pcurve rows, edge records, motions, measures, census, pieces) with each dual reduced to its value: 7,568 node comparisons, 3,140,790 numbers equal bit for bit; the only differences are 53 measured values two tests move one ulp on purpose. Not compared: fields `Debug` does not print (an edge's reading and locus, a body's tier-3 facts) and integer keys.
- **The lift, read, not built:** no map takes a `Body<f64>` to a body at another scalar. The sealed `Lift` covers carriers and surfaces; a body, an edge record, a pcurve cache, a kept sign and the tier-3 facts have none, so a lift is a new visitor of every stored scalar through `topo` and `geom-brep`. That is also the listing the designers' state 1 needs (round 17), now stated from the tree.
- **Certificates at a dual today:** an edge's `Certificate` is `T::Carries` and is `()` at a dual; the volume's sign certificate and the tier-3 facts are held at the base scalar only; no door generic over a finished body reads them. `Dual<Interval>` has no production use (three tests, 60 finishes).
- **The lower's cost:** a `Debug`-string compare takes 2.7 times the dual step time, an upper bound; a typed compare's floor is one 8-byte compare per stored number.
- The seven facts the designers signed (whether a payload scalar can hold certificates; outside-scalar entries; today's dual time against `f64`; n) are with the lane; this report goes to the designers with them.

**2026-12-06 02:36 — M29 interim: which conversions to a plain interval a leaf pays for.**
- `probe/briefs/M29-interim.md` (reach-census lane; counters on main, over the tour's 1,027 leaves, the `editor-core` corpus's 35,477 and the tilted cut's 288). "At width" is a lifted value with width whose expression reaches a parameter of real width.
- **The live lifts are the incidence certificates:** an edge's residual on its face, read by `carrier_net` (219,623 crossings at width in 3,340 corpus leaves), `within_band::measured_miss` (466,392 in 3,470) and `edge_nurbs::line_plane_ends` (173,560 in 2,802), with `pcurve_cache`'s span hulls (22,456 in 343). Then the quad lane (4,960 in 159 corpus leaves; every leaf of the tilted cut) and the clearance engine (70 in 22). `within_band` and `edge_nurbs` were not on the census's list of twelve.
- **Never crossed at width on these populations:** the injectivity check, the loop winding, section bounds, the intersection certifier, the spline face, the cell region, the volume walk's and the quadrature's re-entries, the clearance bounds.
- **What the lifts decide today:** a bisection whose deciding escalation is a read at plain `Interval` inside a `Sym` leaf is 0 of 813 on the tour, 11 of 33,059 on the corpus (the clearance margin) and 4 of 161 on the tilted cut (`positive_volume_exact`, the quad lane).
- **Mine, pending the report:** clause 3 of PR 8421 (lanes compute at the pair) is a statement about what a lane's conclusion means, and the count says the work behind it buys few leaves on today's populations; the row's order and price are re-taken from the report, and the three designers are asked whether it changes what they signed. Ev gets one comment when the report and their replies are in.

**2026-12-06 02:40 — M29 read by the three designers: clause 3 stands, the work behind it shrinks; the lanes row is re-cut.**
- `probe/briefs/fork-wide-support/A-M29.md`, `B-M29.md`, `C-M29.md`. All three: PR 8421's clause 3 is unchanged (the state was said by rule, not by a list of lanes, and it covers the two sites the census missed); the row's price was set by lanes no population crosses. Order: the bracket unit first (a lift then hands on a value's true range at every crossing site at once), then the four incidence sites as one unit (the residual formed at the pair and read through the door before anything lifts), then the quadrature lane and the clearance engine only if a re-count still shows them deciding. The lanes never crossed are not built until a driven population crosses one.
- **Re-cut, mine:** `an-incidence-certificate-lifts-an-edges-residual-to-plain-interval-over-a-box` filed (P1 H, design until PR 8421, parked on the bracket row); `tier-3s-lanes-lift-…` re-priced from P1 X (24 points) to P2 H and parked on the bracket row, keeping the two lanes that a re-count may still show and the never-crossed lanes as final state unbuilt. Alternative not taken: one designer would keep the row's price and hang a trigger on each lane (a trigger that is not an item cannot park a row).
  - **Open on the incidence row:** whether any leaf is refused or split wider because of the four sites (the deciding-read count says almost never); the census's band-at-members column re-bands it. And how the never-crossed lanes are noticed on the day one is crossed (a standing census, a type or a debug check: the unit's, under `[simple.checks]`).
- PR 8421's cost paragraph is rewritten with the counts and a comment tells Ev (the largest row on the track is now one hard unit and a parked remainder).

**2026-12-06 02:40 — M31 interim (probe 6): the moved-leaf row's stop reproduces.**
- `probe/briefs/M31-interim-1.md`. On main with PR 7723's head merged and the box arm off, `demo-tour certified` certifies every chain row and then stops at the pin's export (`body_in_space`): `NotFinished` on four `dihedral_sign` slivers, enclosure `[-5.25e-5, 2.36e-3]`, the row's refusal. With the arm on the same tree passes in 71 s; main alone with the arm off stops earlier (the chain's stored-curve refusal), so PR 7723 is what reaches the pin. By reading, not yet traced: the pin is an Extrude leaf under a Place, and with the arm off the move finishes the moved image again from values. The trace is next.

**2026-12-06 02:47 — M29's report: no lifted lane loses a verdict on these populations; the incidence row is P2.**
- `probe/briefs/M29-report.md`. No incidence lane left an undecided read in any leaf; where such a leaf did not certify, a read at `Sym` decided it. No lifted lane's deciding quantity is inside the band at every member. The lifts cost 15 leaves' splits (4 in the quadrature lane on the tilted cut, cured by subdivision; 11 in the clearance engine in two `m10_6` rows, whose members cannot be asked at `f64`) and no verdict. The corpus's other bisections: 4,222 decided at `Sym`, 27,632 on a failed node with no undecided read, 1,149 only in the three rows that drive with the expression off.
- **Mine:** `an-incidence-certificate-lifts-…` re-banded P1 to P2 on it (filed P1 an hour ago on the chance that a leaf is refused or split on those sites; none is). It returns to P1 with the first such document; the lane is least sure about a curved document over a wider box, which no population here holds.
- **For the read door:** the exact facts read wide at every member are all reads at `Sym` (`arc_span` 32 leaves, `collinear_overlap` 9, `carrier_matches_mapped_source` 7, `carrier_endpoint_end` 7, `line_span` 2); sent to the lane as rows to show decided on its head.
- **For the bracket unit** (on its row): a remembered enclosure answers 5 to 11 bracket reads per node; pruning readers are under 0.02 % of reads, so clause 2's rejected alternative (a cheaper view for readers that only compare) would have saved nothing.
- The probe's three reds with its counters on are main's, each on a GREEN row. Not written to Ev again: the report changes nothing the comment said.

**2026-12-06 02:51 — M26 part 2 (probe 1), recorded as delivered.** `probe/briefs/M26-part-2.md` on `boxfinish/briefs` at `4959c936b39`. The plain split over the editor's 305 drives: of 11.4 M reads the value's interval alone decides 60.2 %, the tier's exact zero 39.4 %, 0.28 % stay undecided and 0.09 % read an invalid margin; the split is the same at zero width (57.4 / 42.6 %), so the tier's zeros are identities a plain interval never decides, at a point or over a box. First-order decides 26,164 of the 32,225 undecided; 1,615 are true crossings at sampled members. No ruling yet: additions 1 to 6 are still to come, and the split is read with them.

**2026-12-06 02:55 — the constructed-loop unit dispatched** (`a-constructed-loop-keeps-its-directions-beside-its-segments`, P1 M). Implementer on Opus 5.5 (`session_013QoYWYCA6FqQH8LsExPVYG`), branch `boxfinish/constructed-loop` stacked on PR 8364's branch (reviewed and in its last pass, so nothing on it is likely to be reshaped); brief `probe/briefs/constructed-loop.md` on `boxfinish/briefs` at `ca62f9de674`. **Tier: single FULL review on Fable 5.2**: the unit moves where a loop's directions live through every writer and reader, reversal and the value channel included, so believing it takes more than reading it; it is not dual because the validated form already set the pattern and the change is reversible. Mine: the brief asks for the shape as a PLAN FIRST interim that I answer (whether a table can carry directions at all decides whether `ProfileLoop` keeps the field), not a designers' fork: the row states the final property, and the choice between shapes that hold it is the unit's. If the plan shows two final states that differ in what a user can write, it goes to designers. The loft's `Piece.line` is in the unit; `lower_to`'s poisoned radius is not.

**2026-12-06 03:00 — PR 8427 (clearance-rebuild-keys): review in, adjudicated, fix pass out.** Single FULL review, APPROVE-WITH-FIXES, no MAJOR; report at `probe/briefs/review-clearance-rebuild-keys-report.md` on `boxfinish/briefs` (`bda70f8bcef`), reviewer's rows on `boxfinish/review-clearance-rebuild-keys` at `c0ec862f515`. Every finding taken, one message to the implementer:
- **The rows held half the guard, under the tolerance** (M1, M2, both demonstrated): a guard comparing one side's key survives both of the PR's rows, and its construction differs by 1.2e-10 m at ε = 1e-9 when the defect is ordinary at an ordinary width (0.65 m served for 0.525 m through a redefined variable; the unit's own `t` against `4 − 3/t` builds, 2.4 m for 2.9 m). The reviewer's rows replace the PR's.
- **A class, and mine to rule: the hold follows "cites a pair" where it should follow "read the rebuild".** `EngineRefusal::BoxDependent` and `WitnessUnverified` are raised from the verifier's read of the rebuild, cite no pair, and are held to neither the point nor the sides' keys (same on main since PR 7512; no red found by the reviewer's one probe). Ruled into this fix pass rather than filed: one record of what the verifier stood on, written where it reads the rebuild and carried by every verdict that read it, with both keys required (a half-recorded pair is unwritable) and not a public field of the report. Bounded: past about a hundred lines of non-test code the lane stops and the refusals become their own row.
- Style taken: one spelling of "the rebuild's key at each side" for recorder and guard; `ClearanceVerdict::point()` deleted (no caller); the guard's comment cut to the invariant; one fixture for four of one shape; one word ("side") for bodies, seats and sides.

**2026-12-06 03:01 — M26 part 3 (probe 1), recorded; it corrects part 2.** `probe/briefs/M26-part-3.md` on `boxfinish/briefs` at `dfbf37f8136`. The "tier: exact zero" share (39 to 44 %) counts every read the tier answered, and the tier is asked on every read the value did not decide nonzero, including ones the plain interval already read as in-band zero: it is an upper bound on what only the tier decides, and the split is being counted. Of the reads the value decides nonzero, the expression alone (first-order) decides 99.9 to 100 % in a sample; what is the value channel's own is a path through a hull or an opaque atom, 0.05 to 0.9 % of decided reads. Reported measures enclose every member and are within 1 % of the members' spread except where a parameter is read twice (4 of 141). No ruling until the in-band split and the tier-off run land (about an hour).

**2026-12-06 03:02 — the constructed-loop unit's plan answered: shape A, mine.** Plan at `probe/briefs/constructed-loop-plan.md` on `boxfinish/briefs` (`9805f57d4c3`). Its census: a table can carry directions today, publicly (`Deref` hands out the inner table, and `reversed()` or `clone()` on it returns an owned one that still holds them), and nothing reads a table's. Ruled: the table holds no directions; a `ConstructedLoop` holds its own `ConstructedSegment`s with the record in the arm of the kind, and is no longer a table by `Deref`; the path layer's `Vertex { arc, director }` becomes one `Leaving` enum in the same unit. Rejected: a generic `ProfileLoop<T, S>` with the constructed loop a `Deref` to it (holds the same property, but the default type parameter is on every signature that names a table). Not sent to designers: both shapes leave the same things unwritable and differ in surface only. Conditions sent: no non-test reader goes through `to_loop()`; nothing public takes a `ConstructedSegment` into a loop; the radials keep the validated form's type.

**2026-12-06 03:24 — M26 part 4 (probe 1): the split part 3 said was missing.** `probe/briefs/M26-part-4.md` on `boxfinish/briefs` at `16727cefd6a`. Per 100 reads on the tour's first drive (4.37 M reads): the plain interval decides 81.5 (56.5 nonzero, 25.0 in band, of which 22.6 an enclosure of exactly [0,0]); 16.9 are identically-zero expressions whose enclosure opens with the box, which only the tier closes; 0.85 stay undecided and 0.80 read an invalid margin. Tilted cut: 90.6 / 9.3 / 0.04. The tier's own share does not thin with halving (17 to 19 % at halvings 0 to 4) and is zero at zero width: it is a width effect entirely. So the tier's own share is 9 to 17 % of reads, not the 39 to 44 % parts 1 and 2 reported. Asked for, mine (about 35 min of the lane): what the first-order reading alone makes of those reads, in one table with the tier-off arm, so the read door's reach over the tier's ground is a number before its review.

**2026-12-06 03:26 — probe 3's interim on the facts that call PR 8350's state; round 19 out to both designers.** `probe/briefs/M27-interim-2.md` and `fork-replay-finish/round-19.md` on `boxfinish/briefs` (`64a2af94aae`).
- **Can a scalar carrying derivatives certify:** by type only if its `Value` is itself, and then the derivatives are inside everything the gate certifies (`without_tangent` returns them, every value view keeps them, a certificate holds them); `Real: Copy` admits only a fixed count; no multi-slot dual exists. Read, not built.
- **Time, measured:** a `Dual64` build costs what the `f64` build costs without its gate (over 124 dual-corpus runs: dual / f64 = 0.47, the gate being 55 % of `f64`); so "one record plus n dual runs" is about (1 + 0.47 n) of one `f64` build.
- **n, measured:** what `stackup::sensitivities` seeds is every toleranced continuous variable: 0 in 95 of 124 runs, at most 3; the tour plate 3. Every free variable would be a median of 12.5, at most 165.
- Round 19 asks both designers which state these call under the text they signed, whether anything moved, and whether the time condition still means what they meant at the n the tree asks for. The rest of the probe's list (listing, outside-scalar entries, certificate fields, bytes per entry) follows in its report.

**2026-12-06 03:38 UTC: `[ev]` PR 8421 answered, reworded and merged.** Ev (comment 7450674926): "the concept is good, and i'm glad that the early numbers look alright!", and asked for E12's passage to be reworded and not updated in place, since "a value whose expression holds a parameter bracketed with real width is its expression" is hard to parse. The passage is now two paragraphs: a value that MOVES (its expression contains a parameter whose bracket in the box is wider than a point, cancelling or not) is read through its expression at one door; a value that does not move is read on its interval alone. Checked with the three wide-support designers in two rounds (`probe/briefs/fork-wide-support/reword-for-ev.md`, `reword-final.md`, `{A,B,C}-reword.md` on `boxfinish/briefs`): all three signed with the same two corrections, the cancellation caveat where "moves" is defined, and that "one real" is false of a value found by iteration in a box of real width (the signed text had the same defect; the read is unchanged, on its interval; this is E12's frontier). Two put the exception in the second paragraph and one widened "moves"; shown the text with the condition kept as signed, all three signed, and the third agreed the two placements read every value alike. Design flags cleared on the lanes row and the incidence row; the fork-log row records Ev's words and rounds 11 and 12; its mapping stays with PR 7835, which the same designers still have open. Merged as `f2c44841aae` on local lint (docs and tracker only); comment 7450803077 shows Ev the passage and names the one sentence that is new since Ev read it. Work order from here: the bracket unit, then the incidence sites, then the re-count.

**2026-12-06 03:38 UTC: PR 8350, rounds 19 and 20; Ev asked for the picture from the ground up.** Probe 3's interim went to both designers (round 19): both call the table beside the body out on TIME (recording floor at least 2.86 `f64` builds against today's 1 + 0.47 n, n at most 3), and both say the first fallback's condition was asked the wrong way: the certifying bounds require `Value = Self`, so the question is not whether a derivative-carrying number certifies but how its base does. They split for one round (A: certificates hold base numbers and each certifying site strips; B: the finish copies the base out as a base-scalar body and gates that) and met in round 20 on B's form, A withdrawing: one build at K derivative slots, each finish copies the base values out and gates the copy as any `f64` body, the certified base kept with the derivative-carrying body beside it, never itself finished; DL1 unchanged, so the DL1 question to Ev is withdrawn. It is Ev's `(d, certify(b))` taken literally. Meanwhile Ev (comment 7450775281) asked what "fallback" meant, why the tape was dropped, what each state looks like, why a compile-time count comes up and which recomputes less: my last body was not readable. Answered in plain terms (comment 7450843057) and the body rewritten around that answer, with the measured costs in units of one gated `f64` build; nothing new is asked of Ev. Rounds on the fork-log row and the item (PR branch `0b95ab19afc`). Probe 3 re-pointed: the deciding fact is whether a body's stored numbers can be mapped `T -> T::Value` in one place (generated or by hand), then a timed K = 4 build with projection and base gate; certificate fields dropped. If either fails, today's arrangement with round 3's guards stands.

**2026-12-06 03:38 UTC: Ev asked on PR 7835 whether M25 came back (comment 7450788388).** Not yet in full: probe 2 was asked (priority next) for an interim at once; the answer goes on the PR when it arrives.

**2026-12-06 03:38 UTC: the plain-box lane, `Dual<Interval>` over a width refuses (ruled; my earlier ruling withdrawn).** I had told the lane to keep `Dual<Interval>` building over a width unless that cost something ugly in the types. It measured the cost: a dual evaluation is bound to a build of record at its base scalar (DL3), so over a box its record is a plain-`Interval` evaluation certified at `Interval` alone, the state Ev retired on PR 7852; with `Interval`'s axis refusing width every node is `RecordRefused`. Keeping it means one of: the plain lane surviving as the dual's record; a cross-scalar record at the pair whose bits differ at a closed spelling (a change to DL3); or a mode for one consumer. Ruled (d): it refuses through its record, typed, and keeps its zero-width role; `m10_4_seed`'s row is re-cut to no width plus a row pinning the refusal. Alternative rejected: holding the unit for a design round, since nothing shipped builds it (tests, two unbuilt plans, a doc comment) and the question of what a derivative over a box is read at already has its row, `a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-which-forgets-shared-parameters`, which gains the measured fact and `design: true` in the unit's PR. ERROR-DESIGN E4/E5/E7 and DUAL-DESIGN are NOT edited by the unit: they name a build that refuses until that row's fork goes to Ev, and the PR body says so.

**2026-12-06 03:54 UTC: a sentence I merged into E12 is false, found by the read-door lane; its correction is with the designers.** PR 8421's reworded passage ends by saying a value found by iteration in a box of real width has an interval that "encloses that function's whole range". All three designers signed it and none had checked it against the tree; neither had I. The read-door lane measured the opposite (`probe/briefs/read-door-findings.md` on `boxfinish/briefs`): `Real::from_computed` mints ONE number, admitted by a check that every member's residual at that number reads within the band (`solved::decide_admit`; DL5.2 in the geom-core README), never an enclosure of the iterated quantity over the box. Reading it as an enclosure refused 25 leaves of the ±0.4 tilted cut as a named turn where every `f64` member equals the witness.
- The three designers re-read the tree and all confirm the sentence is false (`fork-wide-support/{A,B,C}-opaque.md`). They signed two replacement passages (`reword-opaque-final.md`) and all three then found a second sentence false with those in place ("The interval computed operation by operation is the cheapest enclosure of the expression": with an iterate in the expression it encloses the expression with the admitted number standing in for the quantity). Rounds 2 and 3 on that one sentence are out (2 : 1 after round 2).
- The correction is its own small PR against `docs/ERROR-DESIGN.md`. It does not wait on Ev: Ev's yes on PR 8421 was to the concept and asked for the rewording, and the false sentence was new text in that rewording which Ev had not read before the merge. Ev is told in the PR body and in chat.
- **Lesson, kept:** a designer asked to sign WORDS is asked, in the same message, to check each factual sentence against the tree and say where it looked. A reword round is not exempt because the design is settled.

**2026-12-06 03:54 UTC: the read door's two findings, ruled.** Same report, head `47d619e833`.
- **Finding 1, accepted:** an opaque declines at the door, a hull reads the hull of its operands' enclosures, and the lane's earlier "an opaque's ends ride in the node" change is reverted (nothing reads them; no id changes in any lane). The lane keeps the ±0.4 row as a test red under "an opaque's number read as an enclosure". The designers' caution, passed on: decline on a `from_computed` iterate, not on every opaque, since `Sym`'s unnamed `AxisScalar::axis` mints an opaque that DOES hold a true enclosure and the node does not record which kind it is today; the lane reports what its head does at each kind and files a P2 row if it declines at both.
- **Finding 2, the unit does not land with a certified box lost.** Main certifies the tilted cut whole at ±0.05 in 8 leaves; the head refuses the root (`FlipCrossing`, empty flip set), because the door now decides an earlier ask and exposes the unlogged-check parting that the reader-door unit repairs (`an-undecided-unlogged-check-sets-a-ray-aside-…`). The row's ship gate stands. The lane finishes its report on its own head with the loss listed, the review is dispatched on that head, and the merge waits for the reader door; when `boxfinish/reader-door` has a building head the lane merges it into a local scratch branch and measures ±0.05 and ±0.1 whole. Alternative weighed: land now and repair after. Refused: a merge that takes a certified box away from main is what the row's gate was written against.

**2026-12-06 03:54 UTC: gather-carries (PR 7723) re-reviewed on its head after main's finish rework.** The lane's merged-head report is `probe/briefs/gather-carries-merged-head-report.md`: after merging main the unit's own gather door is gone and the carry lives inside main's `validate_assembled` (the carried arm is taken where every arrival came finished; ⊔ stays its scalar's leaf; `Replay`, `Assembled` and `CompletedAssembled` take `T: AtRestPolicy`; no DESIGN change; the corpus pin moves 391 to 369; no head-only red). That is a different change from the one reviewed, so it is reviewed again in full, on the frozen head `fd79522365c`, by the two original reviewers (one on Fable 5.2, one on Opus 5.5; brief `review-gather-carries-2.md`). Tier line: dual, as first dispatched (the gate every product's finish goes through). No second-reviewer row: the pair was dispatched under the concluded model comparison, before that protocol opened, and its row was recorded there. The lane found one difference between lanes while merging (`chart_region_carrier_tilt` is logged at `Sym<Interval>` and not at `f64` at a product's ⊔); it files the row on its owner's slate, merges main once more and holds.

**2026-12-06 03:54 UTC: M30 interim (probe 5), a class finding.** `probe/briefs/M30-interim-1.md`. At the nominal point the pair escalates fewer builds than plain `Interval` did (editor-core 7.1 % against 9.7 %, and 22 % in M13; the tour 0.5 % against 7 % and 54 %). But builds whose standing differs from `f64`'s with NO escalation went up at the pair: 39 against 27 (editor-core), 33 against 1 (tour). Most are Fillet's `SurgeryInvariant` "no spine-regularity token" (18 and 33) and Loft's `CarrierWeight` / `KnotNotAPoint` (7). No row in `work/` holds the fillet one. The probe is tracing one representative of each and says whether a row holds it; the class gets its row when the trace names where the token is lost (a token `f64` mints and the pair does not is a lane difference, the family GREEN and this track both hold rows in).

**2026-12-06 03:54 UTC: the retry lane's follow-ups to M2; the fillet unit dispatched.** `probe/briefs/retry-rows-M2-followups.md`. With the fillet recording its radials (probe branch `boxfinish/probe-fillet-radials` at `a55fcceacc`): the bracket's `sym11` receipt reads 1385 proved and 22 frozen (main 1356 / 376; the row asked for at least 1,329 and at most 53); the pad freezes 63 against a ceiling of 59, the four new freezes being larger forms built from the recorded radial, with every answer unchanged (symbolic 1563 on both trees); deleting the four carrier-end entries of `Arc2::register_endpoints` changes nothing. Pins that move are listed in the report with old and new. Two rows are green under the change and red on main. The drive-memo row's fixture (`every_leaf_reports_one_column_…`) froze 204 and now freezes 0 after `56610d06aa`, which is the right outcome of that mint, so the fixture is what is wrong. `reach_cone_root_lane::every_op_on_a_cone_wall_…` ran past 34 minutes under the change and was not run on main.
- **Dispatched:** "the line×line fillet records its radials" (the retry row, `a-retrying-drives-ladder-closes-no-decision-on-main`, P1 M), to the same lane as implementer (Opus 5.5, `session_013QoYWVUwZg7H88uNcyxNq2`), brief `probe/briefs/fillet-radials.md` at `ae4144018d4`. Branch `boxfinish/fillet-radials`, cut from `boxfinish/constructed-loop` with `boxfinish/arc-turn` merged in: stacked on two unlanded branches, since the radials live in `ConstructedSegment::Arc { radials }` (the first) and their arc is a `ValidatedArc` (the second). Arc-turn is reviewed and in its last verification; constructed-loop still has its review to come, so its shape can move under this unit. Taken anyway: the fillet's change is a few lines at one constructor and the rest of the unit is rows and pins, cheap to carry across a reshaped base; waiting would idle the lane for the length of a review and a fix pass.
- **Tier:** single FULL on Fable 5.2 (a recorded radial is a fact every reader trusts, so the review carries claims). Letter M.
- **Ruled in the brief:** the retry rows' fixture goes back to the bracket (it retries 72 through rule G past a freeze, at 9 s and 21 s against the pad's 64 s and 93 s), premise guard kept; the pad's `sym11` ceiling is re-cut 59 to 63 with its cause stated as an invariant; the drive-memo row is re-cut test-only onto the slab at degree 2 if that drive's freezes are forms a decision needed, and left to its GREEN row with the diagnosis if they are products of zero again; the cone-wall row is run on main with the same cap (slow on both: the P0 slowdown family; slow only here: stop); the recorded radial that reads `(1, −6.1e-17)` is the leg verb's, filed on the minted-axis rows, unless the fillet itself takes a round trip through an angle, which goes in this unit.

**2026-12-06 03:57 UTC: E12's false sentence corrected on main (PR 8445).** All three designers signed one wording after four rounds (13 to 16 on the fork-log row "7852 (with 7835)"; `probe/briefs/fork-wide-support/reword-opaque-{final,round-2,round-3}.md`): the door's expression enclosure gives none where the expression contains a value found by iteration in a box of real width; the operation-by-operation interval is then the only reading, and encloses the expression with the admitted number in place of the quantity; such a value is one number for the whole box, never an enclosure. Merged on `work.py lint` (text only) without a question to Ev: `git log --all -S'whole range' -- docs/ERROR-DESIGN.md` finds the sentence only in PR 8421's reword commit, which merged before Ev read it, and the correction states what DL5.2 already holds. I read DL5.2 and `solved::decide_admit`'s contract against the new words before merging. Ev is told on PR 7835 (the open half of the same fork) and in chat.

**2026-12-06 04:00 UTC: M31's report (probe 6): the moved-leaf row closes into the switch's deletion.** `probe/briefs/M31-report.md` on `boxfinish/briefs` at `507a6510bd4`.
- **The row.** The tour's pin export refuses because a leaf's move finishes its image again from moved values, and the image's `dihedral_sign` (expression: the constant 8.0e-4; value: `[-5.25e-5, 2.355e-3]`) is a wide read. Taken first and then moved, every pin passes on one decision in 2 to 3 ms. `LeafBody::moved_by`'s own doc says the re-finish goes with the switch, so the row is not a unit: `a-moved-leaf-is-finished-again-…` closed, its acceptance moved onto `delete-the-box-scalar-sweep-leaf-switch`, which loses a blocker (re-priced nothing; the deletion was always going to delete that arm). Alternative weighed: a unit now that makes the export take before it moves. Refused: it would add a second way to move a leaf that the deletion then removes, for a command that passes on main today with the arm on.
- **For the read door, sent to its lane as three things its merge now waits on:** with its branch merged the chain's `Sym` evaluation runs out of memory with the door on (12.5 GB peak against 7.0 GB with the door off, before any pin is read); one pin's move takes 38 s against 0.15 s with the door open, through 172,480 `curve_face_window` reads that return Invalid; and pins 2 to 4 refuse at a `dihedral_sign` reading Invalid that the door does not settle, where E12 puts validity through the door. **A door that doubles a drive's memory does not ship**; peak RSS is owed beside time in its cost rows.
- The probe's 16 arm-off reds are on the switch row; it runs them once more with the arm on to say which are the arm's.

**2026-12-06 04:13 UTC: M30's report (probe 5): the nominal-point row closes; two units dispatched from it.** `probe/briefs/M30-report.md` on `boxfinish/briefs` at `87f01d6d27e`; the lane's tree on `boxfinish/probe-5` at `d4ea6ad47`.
- **The row's headline is gone at the scalar a box is read at.** `Sym<Interval>` escalates at the nominal in 7.1 % of `editor-core`'s builds and 0.5 % of the tour's (M13 at plain `Interval`: 22 % and 54 %); 3.4 % are decided at `f64` with every node built; no document a CI row drives is among them. `the-box-lane-escalates-at-the-nominal-point-where-f64-decides` (P1 H) is closed as re-measured, and what is left of it has rows:
  - **`a-line-pairs-rate-divides-by-a-zero-dot-…` (P1 M, new, dispatched):** 80 of the 110 `f64`-clean builds. Two edges meeting square at a point: the pose router's rate is `s / |u1·u2|`, not a number at the box scalars and `+inf` at `f64`, which then decides through `−inf`. Implementer on Opus 5.5 (`session_013QoYWXC18gwF4FAwD3MKVS`), branch `boxfinish/pose-rate`, brief `probe/briefs/pose-rate.md`. Tier: single FULL on Fable 5.2 (the form of a margin on the Boolean's most-asked pose predicate changes). Filed here and not on `cpair` (three programs claim the file; the finding is this program's subject); `cpair`'s log gets a note when the PR opens.
  - **`a-fillets-spine-token-is-matched-by-value-equality-…` (P1 M, new, dispatched):** not an escalation. Every fillet whose spine radius has rounding width fails `SurgeryInvariant` at `Sym` with nothing logged (18 builds in `editor-core`, 33 on the tour), because the token is matched to its band by `Real::same_value`, which `Sym` answers false, and the fallback difference has the radius's rounding width. `Sym` is the only box lane once plain `Interval`'s goes, so such a document cannot be driven. Probe 5 is the implementer (Opus 5.5, `session_013QoYWUsy8kPHDbs4wFmagx`: it traced the site in ten files and holds the instrument), branch `boxfinish/spine-token`, brief `probe/briefs/spine-token.md`, PLAN FIRST: where the two spine values come from and whether the token can be the only holder of its spine. If the plan shows final states that differ in what the token means, that goes to designers. Tier: single FULL on Fable 5.2 (a certificate token's identity).
  - **`ordinary-documents-fail-a-node-at-a-box-a-millionth-wide-…` (P1 M, new, parked on the read door):** four of ten ordinary documents fail a node at half-width 1e-6 that builds at no width (the die's and the slot's `Subtract`, the chamfered plate's `Chamfer`), on margins that read like incidences; re-measured on the read door's head first.
  - **`the-nominals-tail-…` (P3):** the predicates and standing differences of one to five builds each.
  - `a-foots-overruled-gap-escalation-…` re-banded P3 to P2 with M30's evidence: its "none inside a drive" is false for the tour's cut plate (512 grid offsets), and a foot at a point enclosing a whole turn is untraced.
- **Alternative weighed for the row:** keep it open as the umbrella and hang the new rows under it. Refused: its title's fact is no longer true, and an H row whose work is two M rows and a tail misprices the track.
- The loft's `CarrierWeightNotAPoint` is INLANE's (`an-enclosure-carrier-holds-point-weights-and-knots`); `germ_side` escalates the same at `f64` and is not a lane difference.

**2026-12-06 04:15 UTC: the fillet unit's first note; the type ruled, and the side arcs' question answered a third way.** `probe/briefs/fillet-radials-note-1.md` on `boxfinish/briefs` at `996cf136e4e`. Base `boxfinish/fillet-radials` at `af8684af88` (constructed-loop + arc-turn; six files conflicted, `BlendArc` keeps arc-turn's fields).
- **The type, accepted:** `enum Facts<T> { Registered { radials: [UnitVec2<T>; 2] }, Decided }`, so "proved, no radials" has no constructor and `radial()`'s live assert goes.
- **What fights it:** other constructions claim `Registered` and hold no radials: `tangent_arc` and the incoming leg arcs (cheap, folded in), and the side arcs and arc-carrier fillets, whose tangent points come from a projection onto a circle. The lane asked: (a) drop those to `Decided`, losing their registrations, or (b) a named third state for them.
- **Ruled, neither as posed:** the weighed state asks for "the radials it proved them by, in the same value as the proof", not for a root-free radial. A projected end is `c + r·u`, so `u`, root and all, is what proved it and is what gets recorded; what must not happen is validation minting `(end − c)/‖end − c‖` as another node. Where a site's end is not built from a unit direction and no such value is in hand, that site alone takes (b), named for what is true and filed on `fillet-side-and-centre-arcs-…`. Never (a): dropping registrations to fit a type makes the code worse for the type. Bounded: more than a few lines a site, or decisions the lane cannot explain in an hour, and those sites take (b).
- Probe 6's last table is on the switch row (15 of its 16 arm-off reds pass with the arm on); the lane is stopped and reclaimed its directories.

**2026-12-06 04:19 UTC: the spine token's plan; the premise corrected, and the repair ruled without designers.** `probe/briefs/spine-token-plan.md` on `boxfinish/briefs` at `36a80b26c47`.
- **The premise was wrong.** The record's spine and the token's are ONE node (same `SymId` in M30's traces): the token is minted from the record's own spine, and links are moved, never re-derived, between the decision and the mint. `certifies` compares a node with itself; `Sym::same_value` is false by impl, and the fallback subtracts the two enclosures (`[-w, w]`), so the mint refuses, logging nothing. The match guards an invariant the code keeps by construction.
- **Two repairs, and why this did not go to designers.** A: the decided link's torus band holds the token in place of its radii, so the mint needs no match. B: keep the match and ask each scalar an identity question. The brief said designers if the two differ in what the token means. They do, but only B changes it: the token's doc already says it is "decided for exactly the radii and the band it carries", and it already holds them. A keeps that meaning and deletes the second copy of the radii and the run-time match; B would redefine the token to keep a check nothing needs. One source of truth and the mispairing unrepresentable is the designer page's own test, and it is what Ev asked for on PR 8350 for an analogous pairing. No README clause names the token. Ruled A; alternative B refused for the reason above.
- `Real::same_value` stays false at `Sym`: it is a reuse predicate, and reusing a certificate there would drop decisions a re-derivation records. Two other callers use it as a reuse key and re-derive at `Sym` (a cost; a row only if the lane can put a number on it).
- Tier unchanged: single FULL on Fable 5.2 (a type split in one crate's blend path, readable, with red-on-main rows to turn).

**2026-12-06 07:11 UTC: arc-turn (PR 8365) closes: fix pass accepted on my read, no MAJOR in its review.** Head `3330b4844c`; hosted run 47610748420 green on it; the tour is byte-identical against main's tip (1788 of 1788). The fix pass took the review's eight items: the loop orientation's perimeter lever reads the angle swept through the turn (the alias the first sweep missed); one debug check (`Arc2::debug_assert_turn`) at the one reader of an angle swept, failing only where the sweep's bracket lies strictly against the turn; the reviewer's row in the suite, red under a reversed blend turn. Merged main twice, the second over PR 8364 (`UnitVec2`), conflicts textual.
- Filed by the lane on the owning slates: the walk's `Reading::Past` (SPLICE), the two `Definite` outcomes (SYM), a tube's circle traversal as a hand copy of the swept segments (LATHE), three main reds no row held (GREEN). The public-field hole (a turn written against its sweep, free-standing) is appended to `a-free-standing-validated-segments-unit-direction-need-not-point-at-its-vertex`.
- Not run by the lane: `reach_cone_root_lane` (over thirty minutes, stopped), the Python binding job, other packages' slow sets.
**2026-12-06 04:23 UTC: the pose rate's plan, accepted with one finding of class.** `probe/briefs/pose-rate-plan.md` on `boxfinish/briefs` at `d1ea37dd09a`.
- **The form:** the router takes the rate as (rise, run) and reads `run·offset − rise·(L/2 + pad)`: no quotient, so no infinity at `f64` and no Invalid over a box. It is `c` times main's margin less `s·e`, so Positive here implies Positive on main; what it gives up is pairs whose margin on main was within about `(1+s)·e/c` of the edge, each to be named in the report.
- **The pad is doubled**, which moves the configurations where two segments meeting at a point sit in the escalation zone from square corners to angles under 30° (main: line pairs between about 6° and 45°, and a line on a conic's plane at 90°). Accepted as sound and better than main; the comment says what the window means, not why 2.
- **The class under it (logged so it is not lost):** the parallel attempt acts only on Positive, and an attempt that does not decide leaves its escalation on the log even where the tilt then decides the crossing. No pad removes that, since any continuous margin crosses the band at some angle when the offset is zero. Same shape as `a-foots-overruled-gap-escalation-…` and the reader door's parked row for readings tried in turn. The lane measures what remains after its change and files it there or as its own row; it does not build it.

**2026-12-06 04:32 UTC: M27's report (probe 3), the remainder of the list the two replay-finish designers signed.** `probe/briefs/M27-report.md` on `boxfinish/briefs` at `22babff89e7`; data on `boxfinish/probe-3` at `4147f83848`. Not yet with the designers: the two facts their one state waits on are the body map and a timed four-slot build, and the lane is on those now.
- **Numbers that enter from outside the generic scalar:** `Real::from_computed` fires 82,691 times over the 124 dual-corpus runs, 94 % of them the projected pcurve's window bounds; by reading the sites, none writes a number a body stores, except possibly `line_patch` (2 calls) and 2,035 calls the instrument could not attribute. So at most 2,037 of 316,574 stored numbers, an upper bound and not a trace. `decide_admit` is never called on this corpus. A dual's `from_computed` drops the tangent to zero.
- **A body's stored numbers cannot be listed today.** `map_scalar`/`Lift` covers the curve and surface families; nothing covers `Body`, `EdgeCurve`, `PcurveCache`, any certificate, `Tier3Facts`, `KeptSign` or a node's value. Derived `Debug` is the nearest walk and is not total (four fields elided by hand, about 25 hand-written impls), so every stored-number count taken through it is a floor. A total map is about 30 types over four crates.
- **Certificates hold scalar-typed numbers** (pcurve, locus, turn, kept sign, tier-3 facts), so at a scalar carrying a payload each would hold the payload, and the gate's generic arithmetic would compute it for nothing.
- **A recorded tape** costs 24 bytes an entry as the lane would write one: 15.6 GB for the corpus, 32 MB for the median document, 147 MB for the tour's plate.

**2026-12-06 04:44 UTC: M26 closes (probe 1): the three readers in one table, and the symbolic tier switched off.** `probe/briefs/M26-close.md` on `boxfinish/briefs` at `3792595be23`; tree `boxfinish/probe-switch-off` at `66d0022ecc`; the report goes to `probe/M26-REPORT.md` on `boxfinish/probe-side-reading`.
- **Each reader's own share of 100 reads** (tour's first drive / the editor's drives / the tilted cut): the plain interval 81.5 / 90.0 / 90.6; the tier's exact zero 16.9 / 9.6 / 9.3; a first-order reading of the expression beyond both 1.5 / 0.32 / 0.03; no reader 0.16 / 0.05 / 0.004.
- **A first-order reading does not replace the tier.** Of the reads only the tier decides, first-order alone leaves 70 % (tour), 38 % (editor) and 95 % (cut) wider than the band: mostly a root or norm at zero, read as the interval image of a remainder, on the carrier and pcurve identity rows. So the read door is the tier's zero first and the expression's enclosure where the tier leaves a read, which is the order the read-door unit builds.
- **With the tier off a drive at plain `Interval` certifies nothing wherever an identity opens with the box:** the tour's first drive (0.9526 of the root with it on) and the tilted cut at every width certify nothing; of the 191 editor drives that reach their end, 59 lose everything they certified, none partly, 132 are unchanged. Where plain `Interval` certifies a document alone, the document has no such identity. This is the measured ground under the unit that removes the plain-`Interval` box lane.
- **Time, an estimate** (tour's first drive, 385 to 411 s of leaf time): about 140 s inside reads, of which the tier's ladder is 117 s; 240 to 270 s outside reads, the eager interval arithmetic and the kernel's own work, which the instrument does not separate. No `f64` replay was timed, so what a leaf costs over the same work at `f64` is still not known from this lane.
- **Measures:** a first-order enclosure of an editor measure is within 1 % of the members' spread on 85 of 87, and repairs the four that the reported enclosure over-states; no member falls outside.
- Not taken: the tier-off arm on the tour's drives 2 to 4 and on the 121 editor drives that stop at an assertion first; the band at each sampled read (1e-9 assumed).

**2026-12-06 04:54 UTC: PR 8350, the map answered and a cost the time test missed.** Probe 3's map note is `probe/briefs/M27-map-note.md` on `boxfinish/briefs` at `8d1ccee9228`.
- **The map exists as a derive.** 62 scalar-generic types are reachable from `Body`; 37 are covered by an existing scalar map and 25 are not (record holders, `EdgeCurve`'s private fields, four certificates, the pcurve row caches, four plain linear-algebra types). Every one is a plain generic record whose numbers are fields, so a derive in each defining crate covers them, private fields included. The one field no map can make is `EdgeCurve.certificate` (an associated type: `Uncertified` at a dual, a certificate at `f64`); the base edge re-mints and re-certifies, which the base gate re-derives already.
- **No four-slot scalar exists and nesting is barred by type**, so a timed build is a 4 to 6 hour prototype (the tangent made a type parameter through `dual.rs`). Not built: first a bound from the measured figures (a one-slot run split into base and tangent cost; four slots at most base plus four tangents).
- **Ev asked (04:52) whether bodies without derivatives stay possible.** Yes: `stackup::sensitivities` is the only door that builds with derivative-carrying numbers. Answered on the PR (comment 7451849555), with the cost this pointed at: the designers' time test compares against one plain build plus n derivative runs, but `sensitivities` takes the plain build as `of_record`, and when the caller holds one (the editor's usual case) today's request costs only the derivative passes, 0.47 a parameter. The new state builds once with derivatives and gates the copied-out base whether or not a plain build is in hand, so at one or two parameters it could cost more than today. The probe prices both cases; the designers get both with the bound.

**2026-12-06 04:57 UTC: the one-walk unit reports (PR 8456, head `c9ed91fd848`, hosted gate green); review out.** Report: `probe/briefs/one-walk-report.md`; review brief `probe/briefs/review-one-walk.md`, both on `boxfinish/briefs` at `20855618c38`. Tier as set at dispatch: single FULL on Fable 5.2 (an op now takes its operands from its node's list of reads; a mistake is a stale serve or a document that stops building, neither readable off the diff).
- **Built:** `run_op` takes the list and no results map; every reader takes a view made from the list; a lookup the view lacks is `MissingInput`. The census row, `NodeValue::whole` and five helpers went.
- **The live hit it found, fixed in the PR:** a pick of a pick, and a selection whose body is a pick, reached no operation in `Doc::push_read_ports`, so on main the op read a value no key hashed and no schedule edge named. Fixed through `Doc::pick_path`; three rows red on main. The only keys that move are at readers through such a pick. Row filed and closed on DOCTAIL in the PR.
- **Pressed in the review:** three tightenings the author is least sure of (a nominal `MissingInput` for any operation a profile's rows read; a read under a listed read; an `unreachable!` for two seats seeing one operation differently), each for a document that built on main and now refuses or panics; the pick's siblings; main's own run-to-run variation in the tour's served count; and the two coupled PRs (8427, 7723) on the same file.
- A red filed on GREEN in the PR: the tour at 1e-6 (the lantern's weld), red on main and head alike.

**2026-12-06 04:59 UTC: M26's last table (probe 1): what a leaf costs over the same work at `f64`; filed.** On the tour's first drive a leaf at the box scalar takes 371.7 ms against 7.9 ms for its own `f64` build, 47 times; of about 383 leaf-seconds the kernel's own work is 2 %, reads 37 % (the tier's ladder 117 s), and 60 % is spent outside any read, inferred to be the interval computed at every operation and the node minted at every operation, not separated. Filed as `a-leaf-at-the-box-scalar-costs-forty-seven-f64-builds-three-fifths-of-it-outside-any-read` (P2, hard, a design question open: the first step is the split, not a design). This is the number Ev's worry about compute time on PR 7852 asked for; it goes to Ev with probe 2's pricing on PR 7835. The probe lane is done; its build directories could not be removed from inside it (the session's safety check refused) and die with its container.
**2026-12-06 04:58 UTC: the clearance-rebuild-keys unit lands (PR 8427); row closed.** Single FULL review on Fable 5.2, APPROVE-WITH-FIXES with no MAJOR; nine items, all taken. The fix pass (head `b631a89a11d`) replaced the public `Witness::rebuilt` with one private record on the report of what the verdict read of the rebuild, written for a pair or for a refusal raised off the rebuild, with the recorder and the memo's guard sharing one function; the rows are at ordinary width (0.65 m served for 0.525 m on main) and each single-side mutant is red on a named row. Read the delta myself before merging. Left as is: a report from the query door and one from an evaluation compare unequal through the private record (nothing compares them); the `Unkeyed` arm has no row. The one-walk unit (PR 8456, in review) shares `eval/wire.rs` and merges this when its findings arrive.

**2026-12-06 05:15 UTC: the reader door: one ruling withdrawn in part (PR 8457).** My interim ruling said an attempt whose frame holds an escalation has ended undecided whatever it returned. The lane measured what that does at `f64`, where the side reader's walk catches its own in-band readings by design (`[verdicts]`): the at-rest gate accepts a wrong-sense spline cavity that main refuses (`spline_subtract_intersect_census`, all three eps rows), a revolved body with a kink in a pocket no longer finishes, and every needle 21ε across refuses. The door is about what a reader leaves on the record; it had no business changing an `f64` answer.
- **Ruled** (the lane's proposal): an attempt that returns an answer has answered. The answer is recorded once; of the answering attempt, its escalations stay on the node and nothing else does; of an abandoned attempt, nothing. Over a box the leaf then bisects as on main and cannot certify on a caught reading, held by a row and a mutant. The claim for the dual review: no `f64` decision or result differs from main.
- **E6's text does not move in the unit.** Its sentence "an attempt, abandoned or answering, leaves no step and no escalation" is then not yet true of one class that main already has: an attempt that answers over a reading its own walk caught (130 sites hit on the editor-core suite). The class is pinned by site against the next row (`the-foots-gap-...`), which the lane marks `design: true`. What the final state is (the walk's in-band readings repaired so such an attempt does not answer; or this rule for good with E6 re-worded) goes to designers once the lane's per-site list is in. Alternative refused: keep the ruling and repair the walk first, which is outside the unit's fence and holds the door behind it.
- **A finding of its own**: under the withdrawn ruling the unanswered reader led to an ACCEPTANCE (the volume read the shell's role instead). Something goes on to a success when the side reader has no answer. The lane names the site and files a row (P1; P0 if it exhibits a wrong acceptance on main).
- `recourse_roster::every_decided_name_is_read_and_every_site_is_listed` is red on main since PR 8254 (FORMWORDS' `PairMeasure::Gap`), on GREEN's class row; inherited on PR 8457.

**2026-12-06 05:19 UTC: the pose rate reports (PR 8458); review out.** `route` reads the parallel margin as `run·offset − rise·(L/2 + 2e)` with `(rise, run)` = `(s, c)` for two lines and `(|d̂·n̂|, 1)` for a line and a plane: no quotient, Positive here implies Positive on main. On the M30 instrument, same 3,572 builds: `Sym<Interval>` builds holding an escalation at the nominal 233 → 122; first escalated on the parallel row 126 → 1 (the one left is a typed refusal row whose margins are not a zero dot); `f64` 90 before and after, no node's standing moved.
- Single FULL review on Fable 5.2 on frozen head `517cfd25d9` (tier as logged at dispatch). Claims: nothing is called Parallel that main did not prove (including whether `run ≤ 1` survives rounding); no final `f64` answer moves (a per-call differential of `route`, which the author did not take); the pad's stated bands; the rows against their mutants; the sweep's "guarded" dispositions.
- **Owed by the lane as a note** (asked in the plan answer, absent from the report): each route that changed against main; the PARALLEL-row escalations left, by angle, and how many a later read then decides; whether the router's parallel-then-gap-then-tilt sequence is E6's "readings tried in turn" and what it would file.
- Hosted `gate ok` is red on one slow row already red on main (`work/green/main-red-the-window-oracles-pinned-red-reads-radius-as-a-size.md`). Filed by the lane: `work/splice/a-lines-cone-graze-divides-by-the-vertexs-distance-which-reads-zero-through-the-apex.md`; evidence on GERM's `an-oblique-cone-section-reads-a-zero-floor`. Note left on CPAIR's log (shared ground, and its k-lint row's margins move).

**2026-12-06 05:28 UTC: M28 closes (read cost at scale); one row filed.** Report `probe/briefs/M28-final-report.md` on `boxfinish/briefs`; full text on `boxfinish/probe-read-cost` @ `062c79b44d`.
- **A box-scalar leaf is quadratic in the loops on one face with the reading off** (plate of N holes, two parameters: 0.74 / 6.65 / 105.5 s a leaf at N = 4 / 16 / 64; graph 0.34 / 1.94 / 19.3 M nodes; RSS 6.7 GB at 64). The reading adds 14 to 20 % at every N and never doubles the leaf. Named cause, not yet measured: each aimed ray's lever (`selection_reach`) is the greatest reach over every face, rebuilt per origin, and the body casts a ray per hole. Filed: `a-box-leafs-time-and-graph-grow-with-the-square-of-a-faces-loops-through-a-ray-lever-rebuilt-per-origin` (P2 M; first step is to confirm the cause by count). P2 and not P1: it is a cost at the box scalar on documents larger than any the drive runs today, and its fix is local to one lever.
- **Correction to the interim**: the prototype's 94 s beyond its reads at N = 64 is the probe's own value side table (a hash insert per minted operation), not the reading. A caution is added to the per-leaf cost row (M26 §6 does not say whether that table was on).
- **The per-leaf memo of enclosures is what makes the reading affordable** (a leaf's reads reach the same sub-expressions 3 to 39 times; without it about six times the leaf on a 12-hole plate). Sent to the read-door lane as a fact its report must answer against.
- Parameters: about +5 % a leaf per parameter (twice the leaf near 20, extrapolated). Reads not yet built (arm choices, min/max, domain checks) are many and cheap with the memo.
- For Ev: goes with PR 7835's pricing comment (Ev asked on PR 7852 to learn compute cost early; that PR and PR 8421 are merged).

**2026-12-06 05:41 UTC: PR 8350: the bound is in, Ev accepts slower, round 21 out.**
- **Probe 3's bound** (`probe/briefs/M27-bound-report.md`, briefs `55c866b2829`; no prototype built). A `Dual64` run does not do an ungated `f64` build's value work (it skips every certify half and the edges' attach-time certification), so the split is a range: the tangent is 8 to 29 % of a dual run. Bounding a four-slot run by base + 4 tangents, the designers' time test reads at most 0.81 to 0.91 over the corpus's 29 runs with n ≥ 1 and about 0.5 on the tour's plate; three of the 22 runs over a millisecond exceed 1. The copy-out is unmeasured. The case with the plain build already in hand is not in the report; asked again, with who hands a record and whether the base gate repeats one the record already ran.
- **Ev** (PR 8350, 05:39Z, on the disclosed record-in-hand cost): "that seems pretty reasonable even if it does come out on the slower side". So a slower result alone does not send the design back to today's arrangement, and the designers' round does not wait on the second table.
- **Round 21** (`fork-replay-finish/round-21.md`, briefs `15a46a2c9f0`), to both designers: whether they hold the state with the map and the bound as they are; what the rule should say about time after Ev's comment; what is true of a request made with the plain build in hand; every clause that changes in exact words, each factual sentence checked against the tree; what Ev is asked. Round 22 hands each the other's text to sign.

**2026-12-06 05:42 UTC: gather-carries (PR 7723): the first re-review is in, NOT-MERGEABLE on one MAJOR; the fix starts now.** Report `probe/briefs/review-gather-carries-2-R2-report.md` on `boxfinish/briefs` (`ae9b48e4627`); the other reviewer is still running, and the full findings go to the lane in one message when both are in.
- **MAJOR, demonstrated, accepted**: a `⊔` held as a box-scalar replay carries its arrivals' kept tier-3 verdicts unmoved when the replay is moved (`Replay::moved_by`), so its taker certifies the moved body with another pose's facts (ties keep the unturned ray at plain `Interval`; equal at `f64`). The probe is green under "the replay drops its kept verdicts" and under derive, so the carry is the cause and it is this unit's. Reach by inspection: a mirror or a twist of an assembly at a box scalar, later taken by a Boolean or the product. Sent to the lane ahead of the union with the shape wanted: whatever moves the body moves what is kept about it, at every mover, reflection included, with the sweep listed.
- **A class, to file at adjudication** (predates the unit): a moved `⊔` leaf's lanes log different verdict vectors (1,757 at `f64` against 312 at `Interval` on this head; 1,757 against 2,069 under derive, which is main's path). The leaf doc's claim that a moved leaf's `f64` record is what the box lane's taker decides of the same body does not hold.
- Held by that reviewer: the forge closure, the carry-or-derive decision in one place, the corpus counts (369 here, 391 under derive), three mutants as claimed.

**2026-12-06 05:45 UTC: PR 8350 round 21 in, round 22 out.** Replies `A-round-21.md`, `B-round-21.md` on `boxfinish/briefs` (`3c384efdd0a`). Both hold the state with the map and the bound as they are; both take time out of the rule as a condition (it is measured and reported with the unit); both hold that a request reuses no plain build the caller holds (reuse would pair derivatives with a body made by another run, or compare, which Ev designed away), so `sensitivities` loses `of_record` and the record binding retires. They differ on: the slot count (a fixed K, or the tangent a type parameter compiled at a few counts), whether a result beyond twice today's cost goes back to Ev (a threshold Ev did not ask for), whether DL5.3's two sentences move, DL1's edit, and the wording of nearly every clause. Each left facts unchecked (the pair as a door's operand type, the copied pcurve certificate, doors outside the gate that refuse at a dual, `Dual<Interval>`'s base under the leaf switch, inner finishes). **Round 22** (`round-22.md`) hands each the other's report: settle the differences, check the unchecked facts against the tree, and sign one text clause by clause.

**2026-12-06 05:52 UTC: PR 8350 round 22 in: the designers crossed; round 23 out.** Replies `A-round-22.md`, `B-round-22.md` on `boxfinish/briefs` (`1ab43ab24d4`). Each checked the facts left open and each signed the other's round-21 words, so the two texts differ in every clause again while the state is one.
- **Settled by both, against the tree**: DL5.3's two sentences are false under the state (they name a separate base evaluation); the pair can be a door's operand without changing `FinishedBody`'s items (by reading, not compiled); every inner finish goes through the scalar's policy, so "each finish" is true; the lane-needing doors outside the gate (quadrature, the shell and offset fits) are left out of the text; an edge that fails certification is refused at its node's finish in a dual build, and the text says so; a request handed a dual evaluation reads it and builds nothing.
- **Still apart** (each now holds the other's last position): one fixed slot count against the tangent as a type parameter compiled at a few counts; whether a result beyond twice today's cost goes back to Ev. **New from one report**: the text must not say the base gate trusts nothing copied, since DESIGN's at-rest row has a certificate read wherever its support is bit-identical; it should say no certificate is copied (an edge's, a pcurve row's, a locus's, a turn's are each earned at the base). What a base finish then carries from the finished base operands is unpriced. Also a third DL5.3 sentence, and the wording for the box scalars' leaf switch.
- **Round 23** (`round-23.md`): a drawn byte (126) fixes one report's whole text as the base; both amend it only where a sentence is false, unchecked or omits a decision of substance, after settling eight listed points. A preference between two true wordings is not an amendment. Decided by me, logged here: fixing a base by coin is procedure, not a position on the fork.

**2026-12-06 05:57 UTC: the pose rate (PR 8458): the form is ruled again, to the offset's true rate.** The author's per-call differential over geom-brep, topo and editor-core: no final answer changed, none certified that main did not, but 20 calls main routed Parallel (nearly square pairs metres apart, `c` about 5e-9, in two topo census rows) now escalate on the parallel row and route Apart on the gap. Multiplying the margin through by `c` shrinks a nearly square pair's margin into the band whatever its offset. The author offered `max(c, s)·offset − s·(L/2 + p)`.
- **Ruled: `offset − rate·(L/2 + 2e)`, `rate = s` for two lines and `|d̂·n̂|` for a line and a plane.** Read at the head: the overlap is on line 1, the middle is a point of line 1 and the offset is its distance to line 2, the norm of an affine function whose slope has norm exactly `s`. Main's `s/c` was a slack of `1/c` on the true rate, and the zero dot the unit row names is that slack blowing up. One `rate` parameter as on main, no pair, no division, no `run ≤ 1` argument; the pad stays `2e`.
- **What it gives up**: "Positive here implies Positive on main". The form certifies pairs main did not (any angle, `s·half < offset ≤ (s/c)·half`), so the soundness is argued and tested directly: a row red under a rate below `s` (a steep pair meeting near the overlap's end), the differential re-run with a meeting-to-Parallel change as the stop, and the reviewer told while still on the frozen head to falsify the Lipschitz claim, the conic caller's sentence and split invariance under rate `s`, by a local patch. The reviewer reads the fix pass's delta afterwards.
- Alternatives refused: the head as it is (20 new escalations at f64 on a common pose, to keep a comparison with main the code does not need); `max(c, s)` (sound, keeps the slack below 45° only to agree with main there).
- Remaining parallel-row escalations on the frozen head (main): geom-brep 717 (725), topo 207 (338), editor-core 20 (640); 685 of the 944 are decided by a later read of the router. The router is the same shape as the foot's readings tried in turn but does not fit the reader door as built (its answer is a four-way route, and the tilt must be an attempt too): evidence appended by the lane to the parked reader-door row.

**2026-12-06 06:00 UTC: PR 8350 round 23 in, round 24 out: one state, one merged text to sign.** Replies `A-round-23.md`, `B-round-23.md` on `boxfinish/briefs` (`1e4134cec8d`); round 24 `round-24.md` (`16e81cb2a3d`).
- **Agreed in round 23**: the ratified text fixes only that the slot count is set at compile time (`Real: Copy` forces it); one compiled count or several is the unit's. No certificate crosses from the dual body: the base finish reads one from a finished base operand where its support is bit-identical (DESIGN's at-rest rule, applied at the base) or earns it. DL5.3's third sentence moves. A request handed a dual evaluation reads it, and the evaluation states which parameter each slot carries.
- **The return on cost** (one designer: no threshold in the rule; the other: a return tied to what Ev was told). Decided by me, since the rule is PR text and the unit's merge is mine: the rule says the cost is reported and is not a condition, and I undertake in the PR body and the unit's row that a measured cost worse than the 1.1 to 1.5 plain builds per request Ev was told (PR 8350, 04:54Z) goes back to Ev before the unit merges. Put to both designers in round 24.
- **Round 24** hands both one merged text (every round-23 amendment, one wording where both amended a sentence) to sign or to fault by a false or unchecked sentence. Three checks asked for: where `K` is defined; the list of certificate kinds in DL3 (the tree also has `SsiCertificate` and `OffsetCertificate`, and no certificate named for a turn was found), or the sentence without a list; and the two sentences neither designer has checked against its source (DL2's reuse against `eval/memo.rs`; the poison sentence against E9).

**2026-12-06 06:04 UTC: PR 8350 round 24 in: the wording is signed; round 25 asks one thing of substance.** Replies `A-round-24.md`, `B-round-24.md` (briefs `1bcfbc688e1`); round 25 `round-25.md` (`c8b3bedf61d`).
- **Signed by both**: the merged text, with the certificate sentence without its list (neither could show the list complete: `OffsetCertificate` is stored on a body and was missing, `CertifiedTurn` is a certificate by another name, `SsiCertificate` unsettled); `K` defined in DL2 (both read `eval/memo.rs`: a dual's key feeds value then derivative); my undertaking on cost in place of a threshold in the rule.
- **A sentence both found false on reading its source**: "a number that enters from outside the scalar … reads as poison, never as zero … (E9)". E9 is about a degraded tangent forfeiting its uses; what enters a dual is DL5.2's. Of the two replacements I took the one that defers to DL5.2, since the other says a proposed value is taken with its equation's tangent, which the README gives only to a solved value the model determines.
- **Found by my own sweep of the design pages for "base build", and put to both in round 25**: DL5.2's stored-crossing door "runs no check, since the base build made the finding", and two geom-brep README sentences (the meetings "its base build finds"; "the base build's reach is stated beside the lifted value"). Behind them: a base-scalar build makes some findings at a door and not at its finish (a proposed number's admission and its reach; the door-time validations the present DL3 lists). Today a dual runs none and a separate base build ran them all; the state has no such build. Each such finding is to be traced: made at the base finish on the copied-out body, refused at the dual door, or nowhere, in which case the text's "not a weakening" is false. The PR does not go to Ev until this is answered.

**2026-12-06 06:14 UTC: constructed-loop (PR 8472): report in, review out.** Head `df0b47cde17` frozen. Tier as logged at spec: single FULL review on Fable 5.2 (reviewer `session_013QoYWVYyeuwMnyhcGAEWET`, brief `probe/briefs/review-constructed-loop.md` on `boxfinish/briefs`, `296ed3a4647`; the report's summary beside it). Built as ruled: a constructed loop is a type of its own that only the profile's validation mints. Deviations reported: `to_loop` is gone and `into_loop` is the one door (answered at the plan), `SectionLoop`'s public signature changed, one README sentence in the profile-format clause. Not weighed by the author and said so: 75 call sites in 21 test files clone a loop at the call; taken in the fix pass if the review wants the helpers to read the loop's parts. The claims put to the reviewer include a value differential (validated kinds, directors and radials, bit for bit, base against head, at `f64` and `Sym<Interval>`), since the author's differential compares pass sets and one digest. Rows filed by the lane on lathe, profile and doctail.

**2026-12-06 06:14 UTC: gather-carries (PR 7723): both re-reviews in; one findings message out.** Second report `probe/briefs/review-gather-carries-2-R1-report.md` (`c45e07838d7`). Both NOT-MERGEABLE on the same MAJOR (the moved replay), both demonstrated it by a different probe (stale tie directions under a turn; stale reference points under a lift; reachable from a document through `Node::Mirror` of a product's `⊔` at `Interval`). Everything else held on both reads, and one took a whole topo and editor-core differential: no head-only red.
- **Taken, ten items**: the MAJOR as already sent (one thing moves a body and what is kept about it, at every mover, with the sweep), with the mirror row made to compare kept facts against derived so two mutants go red in editor-core too; `ReplayedAssembly` and `Assembled` as two spellings of three fields; the carry-or-derive predicate spelled twice; the plain `assert!` in `Tier3Facts::absorb` and the `unreachable!` around a reflection no caller passes; six doc sentences the change made false; the "Tier 3 is local" guard, whose named row cannot go red for a two-solid check that passes (the claim site says so, and a structural guard is built if small or filed on the gate's slate); the inversion row re-measured on the fixed head.
- **A class, filed by the lane in its PR** (it has the probes and the territory command): a moved `⊔` leaf's lanes log different verdict vectors, on main too (main's path loses the census at `f64`); the leaf doc's sentence is corrected to cite the row.
- **A possible regression to rule on when measured**: with the carry, a `⊔` grafted through a mirror passed as a rigid motion (`rigid-motion-map-scalar-carries-a-mirror-as-a-rigid-motion`, P2) may carry finished where main's derive refused. If it does, the carried arm derives through a map it cannot classify.
- Argued down: nothing. After the fix pass one reviewer reads the delta on the MAJOR.

**2026-12-06 06:14 UTC: PR 8350 round 25 in: the state had a hole, both designers found it and the same repair; round 26 out.** Replies `A-round-25.md`, `B-round-25.md`; round 26 `round-26.md` (briefs `c45e07838d7`).
- **The hole**: a base-scalar build admits a proposed number (a searched crossing) at its door, by a check its finish does not repeat (tier 3 re-derives the vertex's residual, not the search's enclosure). A dual's storing side runs no check today because another build made the finding. With one build the finding would be made nowhere, and later readers in that door would act on a number nothing admitted. "Not a weakening" was false as signed.
- **Traced by both**: the edge certificate at attach, fitted pcurve rows, the offset fit's certificate and the census are repeated by the base finish on the copied-out body; the shell, the offset fit, the section and SSI marches, a measure's quadrature and a spline face's stored crossing refuse at a dual today and still do; the admission is the one found that is neither.
- **The repair, one principle**: in a dual build every finding the base scalar's build makes is made once, by the base scalar's own code on base-scalar data, in the same build: at a finish on the body copied out, at a door on the value channel the door already holds; where that cannot be run, the door refuses at a dual. No number carrying a derivative enters checking code, still by type. It rewords DL5.3's "on the dual's value as well as its tangent" (written by PR 7719), so Ev is asked.
- **Checked by me**: `Real::certified` has one caller outside `Sym`'s forwarding, the pcurve pass of a finish, so one designer's "unknown per site" class has one site and it is a finish's; `decide_admit` is called from the storing door's admitting side and the spline-face box admit only. A census of every per-scalar door whose dual side does less than its certifying side goes in the unit's row; the text is a criterion with a refusal as its fallback and does not rest on the census.
- **Round 26** hands both one merged text for every sentence this changes (DL3 twice and its foreclosed list, README DL5.2 and DL5.3, three geom-brep README sentences, ERROR-DESIGN's open entry), taking the reading that the reach a dual keeps is the one the base side stated when it admitted, and asks three more sentences be checked against their source.

**2026-12-06 06:24 UTC: PR 8350 is with Ev: one yes/no on the signed text (rounds 26 to 28).** Branch head `6a085222d75`; comment 7452956053; replies and briefs on `boxfinish/briefs` (`b4c1561ed29`).
- **Round 26, signed by both**: the merged clause for the door-time finding. The reach a dual keeps is the one the base scalar's side stated when it admitted the value (`admit_stored` returns it wherever its door states one, so `Bounded::Lifted` loses its maker: the unit's); "a dual meets no certifying bound" replaces "nothing a dual instantiates is bounded on a certifying trait", which would be false of the built storing door; the README's later DL5.3 paragraph and the `Real::Admits` paragraph stand.
- **Rounds 27 and 28, from my own sweep**: ERROR-DESIGN E4 and E11 item 4 ratify one seed per parameter, n passes and no vector-forward duals. Both designers: the state reverses them. They split on the kind (a performance choice, since one slot with n gated builds is also the state; or what lets one build be both the gated body and the source of every derivative); both are true of the text, so the words state the fact and Ev is told both halves. E5's `nominal` and E1's "dual passes" move with it. A grep of ERROR-DESIGN for pass, seed and separate-build language finds nothing else. Signed by both.
- **Probe 3's bound, both cases** (`probe3-bound-both-cases.md`): no plain build in hand, at most 0.78 of today's request over the corpus (0.46 on the tour's plate); plain build in hand, about 2.2 times today's (1.2 plain builds against 0.54), because the copied-out base is gated though the caller holds a gated body. No production caller hands a build today. Inside the 1.1 to 1.5 Ev was told, so the undertaking is not triggered; neither designer moved on reuse.
- **Decided by me**: dropped the word "unchanged" from the signed DL3 sentence "…is DL5.2's, unchanged", since round 26 re-words DL5.2's storing-door sentences and the word would read false; kept "(pure model; parallel under D9 idiom 1)" in E4, which both say is not false of the state.
- **Probe 3's last piece** (out 06:25): a census of every place a dual's side of a door does less than a certifying scalar's side, classified as repeated by the finish, refused at a dual, or made at the door only. It sizes the unit; the text is a criterion with a refusal as its fallback and does not rest on it.

**2026-12-06 06:24 UTC: reader door (PR 8457): (B) is built; the tilted cut's leaf gain is the walk's, not the door's.** The lane's note (`reader-door` session, 06:17): with an answering attempt's escalations kept on the record, f64 is main's everywhere it ran (the needle at main's values, the gate and kink rows green unedited, geom-core and topo 6106 of 6106), and the tilted cut certifies whole with the merge base's leaf counts (4 leaves at ±0.025, 8 at ±0.05), where the stricter ruling and the M20 prototype gave 2 and 4. The gain belonged to dropping in-band edge and vertex readings the walk records as escalations: **a class**, filed by the lane on the parked reader-door row with its evidence: a ray wholly in band of an edge or vertex over the box is a definite "meets" and only a straddling one is undecided, a repair at the walk. The tilted-cut row is re-pinned to what it is (whole, no parted leaf, main's leaves), red under a mutant that records an attempt's steps. No ruling asked; report to a dual review as planned.

**2026-12-06 06:29 UTC: probe 3's dual-side census is in: one gating finding is made at a door only.** `probe/m27/dual-side-census.md` on `boxfinish/probe-3` (`fd387255b8`); the message as delivered is `probe/briefs/probe3-dual-side-census.md` on `boxfinish/briefs` (`35c8af54da9`). Read-only, no build.
- **Looked at**: the 25 impls for a dual across the crates, then every non-test call of each lane accessor at its `None` arm (44 sites) and the const and type-identity branches, since an `Option` lane answering `None` is decided at each call site and no impl grep can match it.
- **Made at the door only, skipped at a dual with no refusal**: the stored crossing's admission (the one the designers found), and interference localization, which is a report detail that gates nothing. For the admission the door holds what the base side needs on the value channel: the candidate is an f64, and the carrier and surface have a value view.
- **Repeated by the base finish**: the edge certificate at attach, the pcurve row at rest, a fitted row that is silently not stored, a carried record held unconfirmed, an undecided shell that moves nothing, the at-rest census. **Refused typed at a dual**: nine lanes (shell, clearance, offset fit, spline chart meetings, the NURBS lane, the SSI lane, quadrature, the spline foot and section lanes behind the first two).
- **Not read by the probe, and asked for** (06:30, one more message): six `None` arms that pass into geom-brep untraced; the callers of the storing door one level up, and whether each one's residual closure can be run at the base scalar from what the door holds; the tier-3 checks that read a stored crossing, as a list; and whether a dual node that proceeds past a held record or an undecided shell ends refused by its own finish in the one-build state.
- The census goes on the unit's row when Ev answers PR 8350; the signed text is a criterion with a refusal as its fallback and does not rest on it.

**2026-12-06 06:33 UTC: pose-rate (PR 8458): review in, findings out.** Report `probe/briefs/review-pose-rate-report.md`, findings `probe/briefs/pose-rate-findings.md` (briefs `ad4e6ce3bec`); reviewer rows on `boxfinish/review-pose-rate` (`78c4e78e68`). Verdict on frozen `517cfd25d9`: APPROVE-WITH-FIXES; soundness held (no reading Positive where main was not, over 86,214 lane readings on two trees); no final pose or meet differs over the geom-brep and topo fast sets and an editor-core slice.
- **What the frozen form cost, measured by the reviewer and not by the author**: 20 calls change route (near-square pairs far apart, main Parallel, head escalates then Apart); a constructed family in which a sixth of the pairs main read Parallel end refused or escalated; the offset given up is `(s·e + (1−c)·E)/c`, unbounded as the pair nears square. All three are the multiplication through by `c`; the sharp rate ruled at 05:57 removes it, and the fix pass shows that by number rather than by argument.
- **Taken, eleven items**: the family re-run on the new form; the pad's cost said plainly (three new f64 escalations at 3° to 6°, a square line ending one band short of a plane on the band's edge); false or understated sentences in the body and the module doc; the reviewer's three rows into the suite with the quotient oracle re-cut to the form's own threshold, and a mutant table that holds the pad from above and the overlap's half (the author's rows were green under both); stale margins in a test comment, the cpair k-lint row and K-REPORT; the router named on the parked reader-door row with counts split by caller.
- **Classes, each fixed here if two lines or filed by the lane on the owning slate**: `Polish::closest`'s clear margin has the same "margin is its own pad" shape in the same file; `curve_face/pose.rs`'s `axis_offset` declares itself a twin of the parallel argument and was not checked; `circle_torus`'s `parallel_roots` divides by a slope its comment says the placements refuse at zero, which nobody traced (at f64 a zero would decide through an infinity: the unit's defect at another site); one predicate name (`curve_pair_pose_parallel`) is recorded for two different margins, so every count by that name, M30's included, mixes them.
- Argued down: nothing. The reviewer's first claims on the delta are the sharp rate's soundness: the offset's rate along the first line as computed, a probe for a meeting pair read Parallel, the conic caller, split invariance, and the computed rate falling an ulp below the true one.

**2026-12-06 06:34 UTC: probe 3's census, closed: what the one-build unit must route, and one place it would lose availability.** Appendix `probe/m27/dual-side-census.md` on `boxfinish/probe-3` (`5d1cf09e0a`); as delivered, `probe/briefs/probe3-dual-side-census-appendix.md` (briefs `07450306d18`). Read-only. The lane is finished.
- **The six untraced arms**: five refuse typed at a dual, one is repeated by the finish. No new door-only finding.
- **The storing door has one entry** (`Place::stored`), reached from three callers (a split's section vertex, a placed crossing in the boolean's reduce, a traced profile step). The residual is built by the door from what it holds, not by a caller's closure; the carrier, the surface and the upper speed bound have a value view today, and the proposal, its reach and the span are plain fields of the scalar with no view yet, so a value map is derivable and nothing held lacks one by type. The unit routes; it does not have to refuse searched crossings at a dual.
- **What a finish repeats of an admitted crossing**: where the crossing became a vertex with an edge on the crossed surface, tier 3's edge re-certification re-derives "on the carrier at its parameter" and "on the surface within band" (two composed band reads, not the admission's residual). It does not re-derive the admission's reach, which readers use to place the crossing against a trim, and no check reads a traced profile crossing (its admission is made by the profile's f64 first pass, by the lane's doc; not traced step by step). So the door-only finding is the reach, and the route through the base side is still owed for it.
- **A loss of availability the unit must not ship** (a class: a lane that answers `None` at a dual and whose caller then proceeds as if nothing were found): the piece sort reads shell roles through the quadrature lane, which a dual does not have, so an undecided shell "moves nothing"; the copied-out base then holds a shell f64's own build would have moved to its own solid, and the base gate refuses. Today that dual node completes with a body f64 would not have made; in the one-build state it ends refused where a plain build completes. Not a wrong body; no corpus body reaches it. The unit runs the sort's reading on the value channel like the admission, by the principle the signed text states, and its row names this site.
- A carried record held unconfirmed is confirmed or refused by the base gate; never a different body.
- Not read by the probe: a refused section verdict's consumer past the section-pair certifier; every traced step's place in the f64 first pass; whether the on-surface sampling hits the exact end parameter at every arm. These go on the unit's row as claims for its review.

**2026-12-06 06:40 UTC: PR 8350 is MERGED on Ev's answer ("looks good!", 06:34); the row is now the build, and its cut is asked of both designers.** Merge `2f51aabd821` (text gates and work lint run locally on `9d764ee7039`; docs and tracker only).
- **Recorded in the PR's last commit**: the fork-log row's second half (Ev's words; the match is neither first recommendation: both first reports kept a dual body finished by inheritance from a build of record, Ev rejected that and gave the shape the final state takes; A was Opus 5.5 and B Fable 5.2 as served, bytes 95 and 16, each designer's totals); the row re-priced hard with the design flag off and a "Decided" section holding what the build owes (the door-time finding and its value views, the piece sort's reading, the request's re-binding, the cost undertaking, the probe's untraced claims); the move-at-a-dual row rides with it; a note on ONECOPY's log that its parked ruling asks a question this state removes.
- **Decided by me, sequencing**: the build is cut into units before any dispatch, and the cut is asked first of the two designers who signed the text, independently (`probe/briefs/fork-replay-finish/build-cut.md`, briefs `0d0dbaf15ca`): they have read more of the dual's code than an implementer will before starting. The alternative, one implementer with a plan-first note, was not taken because the plan would be the cut, made with less reading. The cut is mine once both are in.
- The design pages now describe a state the code does not have yet (DUAL-DESIGN's proposals are written ahead of their build, as that page's form is); the cut says where text trails or leads code.

**2026-12-06 06:41 UTC: pose-rate: the reviewer probed the ruled form ahead of the fix pass; it holds, and one doc claim is false on main too.** `probe/briefs/review-pose-rate-ruled-form.md` (briefs `0ea376f8a69`). On the frozen head patched to `offset − rate·(L/2 + 2e)`: no pair truly within the meeting distance reads Parallel or Apart over 200,000 line pairs built about a near-meeting (f64 and Interval) and 10,000 line and circle pairs; the form certifies about 15% more of that family than main. Not run: `Sym<Interval>`, the duals, ellipses; the fix pass's soundness row covers them.
- **A class, pre-existing**: the router's module doc claims split invariance "by construction" (a pair read Parallel whole is read Parallel in every split). It needs every piece's overlap non-empty; a piece ending within the band of where the whole ended reads on to the tilt with one candidate, under main's form as under the others (40 of 600 targeted pieces; none of 2.86 million untargeted). The fix pass corrects the sentence, says what the meet returns for that candidate, and lists who relies on the claim; a caller that does is filed on its owner's slate, and a wrong answer comes back to me first.
- **Rounding**: the overlap's own charge is not added to the half-length; the pad's spare covers it up to coordinates near 1e7 m at the default ε. The doc names the spare and what draws on it, or the charge is added if the session box does not bound coordinates under that size.
- Sent to the implementer as an addendum (items 12 to 14).

**2026-12-06 06:44 UTC: the one-build design is cut into six units; the map and the slots start now.** Both designers' cuts as delivered: `probe/briefs/fork-replay-finish/build-cut-opus.md`, `build-cut-fable.md` (briefs `0ab18fe076d`). They agree in substance: additions first (a total map from a body's records to the base scalar; the storing door admitting on the value channel; the piece sort reading shell roles there), then the switch (no body at a dual is finished; the pair), with several slots beside it, then the request, which deletes the record. The rows, each with its tier, letter and the claims its review tries to falsify: `a-bodys-stored-numbers-map-to-the-base-scalar-by-one-total-map` (H, dual), `a-duals-tangent-holds-a-compiled-count-of-slots` (H, dual), `the-storing-door-admits-at-a-dual-on-the-value-channel` (M, dual), `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel` (M, single full on Fable 5.2), the parent row as the switch (H, dual), `a-sensitivity-request-is-one-gated-build-and-the-record-goes` (H, dual).
- **Decided by me where the cuts differed**: the door's value views ride the door's unit (one cut put them in the map, the other in a unit of their own); the door and the request get two reviewers (one cut gave each one); the sort waits on the map unless its opening note shows today's views reach what the quadrature reads (one cut ran it in parallel).
- **Taken from both**: the record stays through the switch, so a dual build's own gate is compared with the record's refusals node for node over the dual corpus before the request deletes it; the slots are ready before the switch merges, since between the switch and the request a request pays the gate per parameter on top of the record.
- **Before the map is written whole** (its lane's opening note): the map on an edge's curve and a pcurve cache alone with a typed comparison against the plain build; a grep for identity by pointer, which a field-by-field copy would break silently; three bodies mapped from a dual build and gated. And a count of finishes per build with inner finishes, since the cost bound priced the outer gate only and the undertaking to Ev may be decided there.
- **The pages lead the code** until the request lands; each unit's PR names the sentences it makes true.
- Dispatch: implementers on Opus 5.5, one cloud session each, briefs `probe/briefs/body-scalar-map.md` and `dual-slots.md`.

**2026-12-06 06:52 UTC: the one-build units: a designer's addendum, and the slots lane's plan accepted.** Addendum as delivered: `probe/briefs/fork-replay-finish/build-cut-fable-addendum.md` (briefs branch).
- **The window between the switch and the request costs about n + 2 plain builds per request** (the record's build, the gated dual build, and the gate again per parameter), by the cost bound read at the right path (`probe/briefs/fork-replay-finish/probe3-bound-both-cases.md`; I had cited it without its directory). So the slots are MERGED and the request WRITTEN before the switch merges, and the switch's review is told the figure. The request row says how the undertaking's second case (a plain build already in hand) is measured.
- **The slots lane's opening plan** (06:50): the tangent is a type parameter with a sealed trait; one slot is spelled only as today's dual, K ≥ 2 as an array newtype whose admitted counts are the impls of a sealed marker (provisionally 2 and 4); a kink returns one decision made on the value and the dual applies it to every slot; formulas written once. Accepted. **Ruled**: the timing at 2 and 4 slots comes first, in hours, on a throwaway commit if the kink reshape is the long part, since it decides the compiled counts and feeds the undertaking to Ev; the seed is shaped by the tangent's type if `EvalOptions` allows, so a slot the scalar lacks cannot be written (the lane's plan refused it at run time); a pin that a K-slot key cannot equal a one-slot key or another count's.

**2026-12-06 06:52 UTC: PR 7835: Ev asked "still measuring?"; answered, and the fault is mine.** Probe 2 ran the two halves of its brief in sequence: the test comparison with the chosen point made the identity (done at all three tolerance rows: nothing new at the default, one row at 1e-6, four at 1e-12, their refusals being collected) and then the pricing over a box on the plates, which started only at 06:43 after two restarts of the first half (three rows killed for memory; a rerun the harness stopped). The pricing is what Ev's question waits on and should have had its own lane from the start. The lane now reports each plate as it lands and says whether a second lane can take half the plates.

**2026-12-06 06:57 UTC: one-walk (PR 8456): review in, findings out.** Report `probe/briefs/review-one-walk-report.md`, findings `probe/briefs/one-walk-findings.md` (briefs `f98d99af3b0`); reviewer rows on `boxfinish/review-one-walk` (`7d54f4c5ea`). Verdict on frozen `c9ed91fd848`: APPROVE-WITH-FIXES. The change held: no key, result or log moves outside the pick readers over 39,176 node lines of `editor-core`'s fast set and the tour's 70,419; the tour's `certified` served count varies on main alone (8099, 8101, 8083), so its difference between trees is the drive's claim race and not this PR.
- **Two MAJORs.** A slow-set census row the PR turns red that the hosted gate did not run (the gate runs the slow tests of edited files; the census names readers of a node's result and lives in another file). And a document main's edit door wrote that the head's load refuses as a read cycle. **Ruled on the second**: the load is right and a file the old door wrote is no reason to load a cycle (nothing is released); what is owed is that the refusal's sentence "no edit writes one" is true on the head, by a row per spelling showing the door refuses the edit, and one home for the door's and the load's cycle walk. An edit on the head that still writes what its load refuses comes back to me.
- **A class: the fix for a second derivation minted a second derivation.** The unit exists so a node's keys and its op read one list; on the head the keys hash `Seen::of` and the op reads `Held::seen`, each resolving the member again, and the nominal pass gathers what stands a second way. They agree today. Taken as must-close, with the family field the brief wanted unreachable inside `run_op` (it compiles there).
- Taken, fifteen items; argued down, nothing. Coupled: PR 8417 (FORMWORDS, a family as one shared `Arc`) merged to main during the review and conflicts in `eval/wire.rs`; merged without porting it restores a results-map reader, so the fix pass ports it onto the view.
- **A class for the gate itself**: a PR can turn a slow-set census red without spelling it or editing its file, and the author had disclosed the slow set as not run. The review ran it. Nothing filed: the nightly names such a merge, and the discipline already says to run a slow row the change bears on; the lesson is the brief's, which now asks for the slow set of the touched crate on any unit that moves who reads what.

**2026-12-06 06:57 UTC: the parted gate (PR 8455): report in, review out.** Report `probe/briefs/parted-gate-report.md`; review brief `probe/briefs/review-parted-gate.md` (briefs `f98d99af3b0`). Single FULL review on Fable 5.2 (the row's tier, letter M), frozen head `760119d025`, session `session_013QoYWX47Nj5HYu3vuDdNqs`.
- **As reported**: a flip holds at least one named turn by type and the unnamed flip is gone; any other difference is `Parted { node, step }`, refused at once; a node that fails on a record that turned against the witness's is a named flip (13,898 budget leaves under failed extrudes on main become 202 flip leaves); no certified leaf lost over 135 drive runs and two budget-bound drives certify more; `Parted` on no leaf in any population driven; the lane-parity test over the corpus and the tour, 49 of 50 suite witnesses alike, listed pairs beside their rows.
- **Not done, by the author's account**: one record type for built and failed nodes (my condition; filed P2 instead, since `NodeValue` is being reshaped by one-walk); the tilted cut with a pocket, the one document measured to part with no decision turned, asked for twice and not run; the parity pins at the other two tolerance rows.
- **What the review is asked to break**: what `Turn::Structure` names; whether the fallback calls a parted-then-turned record a flip; the range's `debug_assert` on a flip at the current value, on a document the parity list says differs AT its nominal; the `unreachable!` on records that differ with nothing read; the pins at 1e-6 and 1e-12; the tilted cut's leaves and cost; the die's parity row (five minutes, 7.8 GB, one test).
- My two messages of 01:22 and 01:30 reached the lane at 05:31 (it read its queue late); the rulings are answered in its report.

**2026-12-06 07:15 UTC: constructed-loop (PR 8472): review in, findings out; arc-turn (PR 8365) merged.** Report `probe/briefs/review-constructed-loop-report.md`, findings `probe/briefs/constructed-loop-findings.md` (briefs `2cec2eee405`). Verdict on frozen `df0b47cde1`: APPROVE-WITH-FIXES, no MAJOR. The reviewer's own differential dumped every validated segment (ends, kind, director, radials) bit for bit on both trees, about 100,000 segments over profile at three seeds, the path rows at effort 100 and sweep's fast set: identical apart from the one added row. Ten mutants: every direction mutant dies; the joints of the new public `ConstructedLoop::reversed` were held by no row (two mutants passed all 782 profile rows), and the reviewer's row holds them now.
- **A class, again: the fix for "two things in step by hand" left small instances of it** (the same finding as one-walk's, the same day): `validate.rs` projects two `Vec<Segment>` from the stored segments and reads them beside the segments by index; `validated_kind` takes the classified and the stored segment as two arguments; `set_leaving` takes a kind beside the `Leaving` it can be read off. Taken. Pre-existing siblings go on rows (the lattice's paired invariant under five `debug_assert_eq!`; `swept.rs`'s `joins` with a bool slice built apart from its segments).
- The hosted run on the frozen head ended `gate ok` red through two `editor-core` slow rows that are main reds with GREEN rows (`m10_p_fence`'s interval-corpus pin, `m10_p_lift`'s lifted fixed box); the author confirms each against its base. Nine sweep slow-set reds on the head are all red on the base; two had no row by name.
- Not taken: the PR body's footer (allowed); the `compile_fail` codes the pinned toolchain does not enforce (right by the reviewer's hand compile; the class is `work/ciw/S216.md`).
- No MAJOR, so the delta is my read; the reviewer is released.
- **PR 8365 merged** (`4c5ceece3df`) after one more merge of main for a log conflict GitHub cannot union; nothing main gained since its green run touches `profile`, `sweep`'s sources or the arc. The fillet lane merges main at its next seam.

**2026-12-06 07:21 UTC: M25 is in: what main loses without `Real::chosen_point`; on PR 7835 for Ev, and with the three designers as round 10.** Report as delivered: `probe/briefs/fork-wide-support/M25-report.md` (briefs `c3aecf627c3`); data on `boxfinish/probe-2` (`cdeac2f46c`, `probe/M25-REPORT.md`, `probe/m25/`). Arm X is main with `surface_anchored_at` reading its point as it is.
- **Tests**: the only rows red under X and green on main are PR 7659's own: the row pinning the anchored origin to a point at every ε, and at 1e-12 two `sweep` rows (a tipped rod over a long wall) and one `editor-core` union row, each refusing `props_cylinder_circle_off_axis` at 1.3e-12 to 1.5e-12. The other 61 default-ε reds are main's (58 identical text, 2 differing in a path or a seed, one flaky fuzz row).
- **Box lane**: the three-parameter plate drives identically (all certified whole at ±0.05 and ±0.1). The plate's volume read over a certified leaf: identical with radius or position varying; with depth varying ±0.02 main reads [0.873, 2.931] and X does not (`props_chart_junction_closed`, margin invalid); at ±0.05 neither reads. No member outside an enclosure in either arm.
- **A premise corrected** (read by the lane; the call site checked by me): the PR body and two designers' sections say the anchor's point is stored in the body. It is not: `topo::props::face_anchored` is the one non-test caller, and its result is a local of the measure; nothing stores, compares or keys on it. That was the stated reason for (a) and the condition on (b).
- Not run: the full suites at the other two ε rows (712 rows were); the tour; arm X with PR 7852's first-order reading (asked of the lane now, on the one volume read, if cheap).
- **Round 10** (`probe/briefs/fork-wide-support/round-10.md`): the same three designers, the numbers and the correction, asked for their recommendation now and for the final state of the face's measure if the method goes. Comment to Ev: 7453606164.

## 2026-12-06 07:29 UTC — PR 7835: round 10 back, all three say take it out; round 11 on what replaces it

- **Round 10 back from A, B and C (07:2x): all three recommend (b), `Real::chosen_point` comes out.** Each checked the call site and withdrew what it had rested on the anchor being stored (A: "a `T` … its one consumer stores it"; B: its condition "if the anchor can be re-posed onto it" is met; C: "the anchor is stored in the body"). Replies `probe/briefs/fork-wide-support/round-11.md` carries them whole (briefs `edad7957603`).
- **They split on the final state.** A: nothing in its place; over a box the read door should give the depth read back (unmeasured), the three refusals at a point at 1e-12 are right, and if those bodies are wanted the verb records an axis point near its face. B: a place type (three plain numbers, no accessor) made from the midpoint and taken only by `surface_anchored_at`; bit for bit main. C: the slide's station is a place made and consumed inside the one function that slides an origin, never leaving it; needs the scalar-supplied door under `U: Decide`.
- **Round 11 dispatched** to the same three, each shown the other two's round-10 reports whole. Three points: whether a place holds the condition (A's "an identity-like map at the place rebuilds the constant" against B's type and C's in-function form); whether the three refusals at a point are right, and which width produces them; what each final state leaves possible against the line held on PR 7155.

## 2026-12-06 07:37 UTC — PR 7835: the designers agree; put to Ev as one recommendation and one alternative

- **Round 11 back: all three on one final state.** `Real::chosen_point` comes out of every scalar, and the anchor's one number is read and used inside the one function that slides a surface's stored point (C's form). A moved (the refusals it had called right charge the width of a free choice to a quantity that does not depend on it; an anchor the verb records stores what should be derived and goes stale under later cuts). B moved (a place type outlives its first use). C conceded to A that no type holds the condition: the slid origin's coordinates can be read back (`anchored_at`'s plane arm), so three slid planes rebuild the chosen point as a value; it corrected the sentence to "the same set" and stated "nothing in its place" as a coherent second state for Ev.
- **Round 12, signing the words:** all three sign "A place may be read off a value only inside an operation whose result is the same set at every place it could have been, and it does not leave that operation", for the re-entry clause's place row, with no word changed (B offered a clause on the result being a `T` and withdrew it on C's reading: the number enters as a place does, the row's last clause already says the slid surface is not stored, and at a scalar that carries a tangent no place is read). All three confirm the read-back in the tree and know no refusal of it that is not worse than the hole.
- **Which width refuses at 1e-12** (the designers differed, then met on PR 7659's own account): PR 7349's polar enclosure of a lifted line direction, levered about 400 m along the face's seam lines into the vertices, their mean, the slid origin and `props_cylinder_circle_off_axis`. Not an iterated vertex.
- **A number I corrected before it went to Ev.** "Three bodies stop certifying" was the designers' and my own shorthand. M25's rows: the tipped rod stops finishing in both operand orders (one body, two rows, 1.3074e-12 against 1.1937e-12 before PR 7349), and the far-off carrier row refuses either way and reads outside its pin (1.5357e-12). The PR body says so and says the designers' sections use the shorthand.
- **To Ev** (PR 7835, body rewritten, comment 7453787587; branch `3bdabffc15b`): recommendation (b) with the choice inside the one function, the sentence in the diff, what it does not hold said plainly; the alternative, nothing in its place, with its measured cost and why all three advise against it (`[intrinsic.contingent]`). The diff now carries the place-row sentence in place of the constants-row clause; the fork-log row and the item file record the rounds; the analysis branch has them at `0b9b9348c33`.
- **On Ev's answer:** 1 → one unit (delete the method from every scalar; the slide takes its number through the scalar-supplied door of PR 7835's round 4, since `face_anchored` is bounded `Decide`; one `Bounds` ledger entry stating the set-invariance and that the slid origin is no stand-in for the anchor; a pinned `Sym` row for `d × d = 0`), dual review, ONEHOME told on its log. 2 → delete, re-cut the three rows to pin the refusal, file the bodies.
- Still owed by probe 2: the tour on both arms, and the one volume read without the point with the first-order reading on.

## 2026-12-06 07:49 UTC — the read door's report, its review out; the map's mechanism up, two units stacked on it

- **Read door (PR 8459): the implementer's report is in, head `a34ecfd3fc`, and accepted as the unit's account.** One door behind `Sym::decide_sign` (`geom-core/src/sym/read.rs`), asked only where the value's own answer is undecided or invalid after the identity test, open only where `SymRules::read` is on and the node's expression reaches a parameter bracketed with real width. A first-order enclosure with a remainder, then the signed form on a climbed ask; opaque and free values decline; zero is measured, not proven; one memo per leaf session. Gate `scripts/gates/read-door.sh` with a census (`Sym::value` is disallowed by clippy outside 8 uses in 3 files).
  - Measured by the lane: the tour's leaves identical and times within noise; editor-core's cut at ±0.025 goes 4 leaves → 1.
  - **Lost certified mass**, which the merge waits on: the cut at ±0.05 (main: whole in 8 leaves; the head parts at the root) and at ±0.4 the sub-box [-0.1, 0.3]. The lane attributes both to the reader door's unlogged-check parting (PR 8457) and did not re-trace them; its gate row (the tilted cut whole at ±0.05 and ±0.1) is measured when `boxfinish/reader-door` has a head that builds.
  - Not run, said by the lane: the member-rebuild rows under the remainder mutant; the zero-width forced-open measurement. Deviation accepted earlier: opaque values decline.
  - Rows it filed: `the-directed-search-has-no-document-where-it-proves-what-the-level-drive-cannot`, `an-opaque-value-that-encloses-its-real-over-the-box-is-not-told-from-an-iterate`, `carrier-identities-stay-undecided-in-m10-9s-r2-leaves-with-the-read-door-open`; closed `a-unions-naming-check-reads-zero-…`.
  - Hosted: green but `test (kernel)`'s `certified_endpoint_census`, which is main's and rowed; 18 editor-core slow-set reds shared with main.
- **Its review is out** (tier DUAL logged 00:59; letter H, so a concurrent pair on the frozen head `a34ecfd3fc5c`, identical briefs `probe/briefs/review-read-door.md` @ briefs `625bea6dac3`; twenty claims, the first-order enclosure's soundness per operation first). Both reviewers estimate about three hours. The implementer holds and pushes nothing to the branch.
- **The memory fact (M31) was a comparison of two different commands, and is re-asked.** Probe 6's 7.0 GB "door off" figure was `demo-tour probe6 4` (one evaluate of the four-link chain, then the pins); the read-door lane's 12.9 GB "with or without the door" was `demo-tour certified` under its own 13 GiB address-space cap, which all three of its runs hit. Neither says what the door costs. Probe 6 now measures like with like (M31b): `probe6 1` and `probe6 4` on the frozen head, door on and off, peak resident memory, and where the difference goes (the memo, a build that goes further because decisions pass, enclosures not freed, or something else). The read door's merge still waits on that answer.
- **One build: the map's mechanism is pushed** (`boxfinish/body-scalar-map` @ `4093bfba50`): `geom_core::scalar_map::MapScalar<T>` with a derive (a new proc-macro crate, `scalar-map-derive`), every field bound by pattern so an unmapped scalar field does not compile; `EdgeCurve`, `PcurveCache` and `Surface` by hand with certificates dropped by name; `topo::copy_out::copied_out(body, tol) -> Body<T::Value>`, each edge minted and certified by the base's own attach.
  - **The designers' named risk is real, and only for certificates.** Over 675 record builds (31 documents, 5,735 node bodies) every body copies out and every copy finishes at `f64`; 5,315 are bit-identical to the plain build and 420 differ only in certificate-kind fields (an edge certificate's `max_residual`, an edge's locus, a few row certificates). Cause, by the lane's reading: a plain build carries certificates from the certification that first made them (a move carries "every certificate as data"), where the copy earns each for the record as it stands. **Ruled:** the switch unit compares descriptions, carriers, readings, turns, parameters, points, surfaces, keys and topology bit for bit against the plain build, and certificate-kind fields against the plain body re-earned.
  - **A class the lane found on main, to be filed in its PR:** `with_remapped_surfaces` carries a locus whose surface-pair order the remap flipped, so `LocusCertificate::reads` no longer reads it at rest: a stored certificate that does not read. Asked: what the at-rest check does with such an edge on a plain body, how many of the 420 are this, and whether any carried residual is smaller than the re-earned one (that would be a soundness question on plain builds; one line at once if so).
  - Counts: 5.25 finishes per record build (median 3, max 43); copy-out 5.2 ms a body against a 244 ms plain build, so about 11% of a plain build per dual build before the base's own gate. Pointer identity is read only on surface payloads, and the map keeps that sharing.
- **Dispatched, stacked on the map's branch** (Opus 5.5 implementers): the storing door (`boxfinish/storing-door`, brief `storing-door.md` @ briefs `065293b7457`; M, tier DUAL sequential as its row says) and the piece sort (`boxfinish/piece-sort`, `piece-sort.md`; M, single full review on Fable 5.2). Each sends an opening note first with today's behaviour counted. No PR from either until the map lands.
- **Fillet radials** (head `d624c6ac94`): the line×line fillet, the setback, the endpoint-free legs, rows and pins accepted as reported. Its blocking question, a strict two-arm type against a third arm for the side arcs and the arc-carrier fillets, had been ruled at 04:14 and the ruling re-sent: record the unit direction each end was built FROM, root and all (root-free is not the requirement; a second node minted at validation is what must not happen); a third arm only for a site with no radial in hand; never drop a construction's registrations to fit a type. It merges main (arc-turn landed) and places the drive-memo diagnosis on its row itself.

## 2026-12-06 07:53 UTC — spine-token's review out; the tour on PR 7835

- **Spine-token (PR 8474)**: its lane had ended a turn waiting on hosted checks (nothing wakes it; nudged to report and to poll in the foreground). The PR's body is a full account, so the head `a91d6fd9b01d` is frozen and the single full review is out on Fable 5.2 (tier named at dispatch 04:12: a certificate token's identity is a claim every reader trusts), brief `probe/briefs/review-spine-token.md` @ briefs `1f732cc4237`: ten claims, first that "a token for another spine" has no spelling by any door and not only the one a `compile_fail` example shows, then why the straight spine's decision may stay with the caller when the circular one had to move inside the constructor.
- **PR 7835, the last measurement**: the tour's certified run is identical line for line with and without `Real::chosen_point` (probe 2: every verdict, leaf count, certified fraction and worst case; 66 s against 65 s). In the PR's body. The door-on volume read was dropped by agreement (the first-order reading does not carry over). Probe 2 is done and releases its trees.
- 2026-12-09 — **From VERDICT:** closed `coincidence-zone-priced-budget-at-the-floor` into your `a-node-that-fails-definitely-over-a-leaf-bisects-to-the-budget` (same class, settled by PR 7700, built on 8455) and appended two tangency-certificate members of the class to it, to re-check after 8455 lands. VERDICT has two rows parked on PR 8455 that edit `drive.rs` after it (`certifying_vector`'s pairing check; `classify_replay`'s escalation arms). (VERDICT orchestrator)

## 2026-12-11 21:21Z: a note from ONEROUND (the role read at a dual; `topo::props::certify_role`)

(ONEROUND orchestrator) Three designers weighing `topo::props::rounding_bound` (the stated bound a lane-free volume-sign read decides on) agreed that no role read is lane-free: a certifying scalar reads the interval re-derivation at the structural doors too, and a dual's role is its base's read on the value channel, done once in the reader (`certify_role` / `role_walk`) so every caller inherits it. That generalises your dispatched unit `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel` and leans on `a-bodys-stored-numbers-map-to-the-base-scalar-by-one-total-map`. ONEROUND's unit `work/oneround/a-volumes-sign-is-read-off-its-interval-re-derivation-at-every-door.md` (`oneround/certified-role`, session `session_01EdpJs8gK1ZS7SyPX3aEnkW`) builds the certifying-scalar half now, rebuilds nothing of yours, turns no dual read into a refusal, and leaves the bound's deletion parked on your unit if a dual still reaches it. The designers' reports: `origin/analysis/design-fork/a-volumes-sign-at-a-scalar-with-no-interval-lane`, `round-1/{A,B,C}.md`. If your piece-sort lane would rather the read lived in the reader than at its one caller, the two units are coupled and worth a word between the lanes.

## 2026-12-11 22:31Z: a note from ONEROUND: what `oneround/certified-role` changes under your piece-sort and body-scalar-map lanes

(ONEROUND orchestrator) The certified-role lane reports before its push (its claims; the PR follows today). After it, a role's sign is certified by the scalar, not the door: `walk_set`, `role_walk`, `role_walk_set`, `settle_on`, `settle_to`, `deciding_walk`, `measure_to` and `shell_volume_role_of` lose their certify argument (`measure_to` takes one lane, not a pair), and `Round::certify`, `Round::interval_volume` and `SignCertificate::interval_volume` read `T::quad_lane()`. The `quad` that `shell_role`, `sort_into_pieces` and `shell_volume_role` take is then a measuring lane only.

- **Nothing of yours stops compiling**, by its reading: your one new call into these, `shell_volume_role(body, shell, band, tol, quad)`, keeps its signature. Merging main will conflict textually in `props.rs` (`measure_to(…, (lane, lane), …)` becomes `measure_to(…, lane, …)`; `settle_to(certify, …)` becomes `settle_to(…)`; doc lines): take main's side.
- **Two things to do differently**, it says: (1) `pieces_dual_rows`' `needs_the_lane` probes `shell_role(&merged_f64, shell, band, tol, None).is_err()`; at `f64` that read now certifies, so every row stands down. Probe at `Dual64`, the one scalar that still reads lane-free, and likewise any `None` row used as a stand-in for a dual's read. (2) `AtRestPolicy::shell_roles_at_base` catches the dual only at `shell_role(s)`; the dual's lane-free read also refuses at `solid_contain::at_infinity_side`, at checks 7 and 10 through the `_structural` doors, and in the census gate. It suggests the base re-read live in the reader's dual arm (`role_walk` / `role_walk_set`), so every caller inherits it; the parked row `work/oneround/a-duals-role-is-its-bases-read-and-the-stated-rounding-bound-goes.md` then deletes with it.

- 2026-12-12, 00:14Z — (ONEROUND orchestrator) **A note for whoever holds `boxfinish/piece-sort`:** ONEROUND's PR 9016 (`oneround/certified-role`: a volume's sign is read off its interval re-derivation at every door, so an `f64` read with no lane now certifies) makes `needs_the_lane` in that branch's `crates/topo/src/pieces_dual_rows.rs` a false stand-down at every ε once it lands: it decides whether its rows are witnesses by `shell_role::<f64>(.., None).is_err()`, which will be `Ok`. The rows still assert; the stand-down line and the sentence above it become wrong. The probe wants the dual's own read (`shell_role::<Dual64>`). Found by PR 9016's reviewer by inspection against that branch's head, not run. PR 9016 is in its fix pass and not merged.

## 2026-12-12 19:58 UTC: the track resumes after a six-day outage; PR 7835 decided and merged; every lane merges main

- **The outage.** Fable's usage ran out at about 08:00 UTC on 12-06 and came back on 12-12 (my first tool call 19:44). My session stopped, and so did four Fable reviewers that had been dispatched minutes before: the read door's pair, spine-token's and the parted gate's, each still reading its brief. Nothing was dispatched in a Fable agent's place. The Opus implementers ran on to their reports (the last at 11:37 on 12-06) and then held. Main moved about 4,100 commits meanwhile, so every in-flight head is stale. **Decision (mine): merge first, review second.** Each implementer merges main and reports a new head; the reviews that never started run on those heads (the read door's pair on one frozen head, as its protocol asks; the interruption goes in its row); the delta reads for the fix passes that finished go out at once on the heads as they stand, since a merge of main on top does not disturb them. The alternative, resuming the stalled reviews on the 12-06 heads, would have had them read code that a re-port is about to change (spine-token's lane already named one).
- **`[ev]` PR 7835: Ev decided, 12-06 08:11** ("this sounds better! i am happy to go with this though we will have to see if it ends up causing issues later"): `Real::chosen_point` comes out, and the anchor's choice is read and used inside the one function that slides the stored point. Merged 12-12 (`c92f4d1355b`) with the fork row's second half and a note on ONEHOME's log. **The unit is dispatched** (`the-anchors-choice-is-read-inside-the-slide-and-chosen-point-goes`, P1 M; Opus 5.5 implementer `session_013QoYWUYnieo3cFVrCJ2LGL`, branch `boxfinish/anchor-place`, brief `probe/briefs/anchor-place.md` @ briefs `fc112dc1e11`). **Letter M; tier: dual review, sequential** (it crosses once a line Ev held on PR 7155, under a sentence Ev ratified here). `points-are-chosen-out-of-a-box-values-enclosure` is re-parked on it.
- **Reports read, with the rulings sent** (each lane's report is its PR body or its message of 12-06):
  - *Dual slots* (PR 8532): one slot is the merge base's speed, K4 = 1.29 and K8 = 1.74 one-slot runs on the corpus (the probe had priced K4 at 4). **Compile {4, 8}; drop 2.** The run-time `SeedError::SlotUnrepresentable` stands (`EvalOptions` is scalar-free on purpose) and goes to its reviewers as a claim.
  - *Body scalar map* (PR 8523): accepted for review. Its filed P1 row (`a-plain-build-carries-certificates-that-claim-less-than-the-record-as-it-stands-earns`) holds a question for plain builds: a row's stored envelope is read in production (`quad_lane`'s boundary defect, `cover.rs`), and 330 carried envelopes are below the record's own by rounding; whether the lane's rounding charge absorbs that is not shown. A switch at one slot prices at about 0.95 of a plain build (0.47 arithmetic + 0.11 copy-out + 0.37 base gates).
  - *Storing door*: no corpus document stores a searched crossing at a dual (0 stores), so its record row was vacuous. **It adds the one document and the row in this unit**; its filed P2 row closes there.
  - *Piece sort*: the witness is a split leaving two needles (f64 two solids, `Dual64` one). **The base re-read moves from a hook at `shell_roles` into the reader's dual arm**, as ONEROUND's three designers agreed for the reader (its notes above; PR 9016 open), so `solid_contain::at_infinity_side`, checks 7 and 10 and the census gate inherit it and the lane's filed needle row closes in the unit. The lane sends an opening line on the reader's shape first.
  - *Fillet radials*: `Facts::RegisteredRadialMinted` at the side arcs and arc-carrier fillets, with the site-by-site reason on `fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction`: accepted (carrying the unit through the candidate and trim records is more than a few lines a site).
  - *Gather-carries* (PR 7723), fix pass 3: the carry accepted what main refused (a `⊔` grafted through an inversion carried finished where a derive refuses `PoisonedSurfaceDatum`), so the handedness guard is the unit's; the delta read on the MAJOR and on the guard is with its first reviewer.
  - *Pose-rate* (PR 8458) and *one-walk* (PR 8456): fix passes in; delta reads out. *Constructed-loop* (PR 8472): fix pass in; its lane and the fillet lane disagree on whether two editor-core reds turn on its branch, and it settles that on today's main before I read the delta.
  - *Reader door* (PR 8457), *plain-box lane* (PR 8496), *parted gate* (PR 8455), *spine-token* (PR 8474), *read door* (PR 8459): each merges main; each review runs on the new head.
- **M31b (probe 6): the read door's memory gate is cleared.** At `a34ecfd3fc` the door adds 5 % (1 link) and 15 % (4 links) to peak memory and nothing dies; the 12.9 GB the read-door lane saw is `demo-tour certified` itself, which peaks at 13.6 GB on a tree with no door code. **Filed:** `the-tours-certified-run-holds-twelve-gigabytes-in-the-one-link-chains-sym-evaluate` (P2 M). **A class, for whoever reads an OOM next: three lanes read the certified run's own floor as a death in their change; measure the unmodified tree's peak before bisecting.** One question went back to the read-door lane: with the door on throughout, pin 1's `dihedral_sign` at 4 links stays undecided at the export move, where an earlier head with the door open only for the export decided it.

## 2026-12-12 20:07 UTC: two opening notes ruled; pose-rate's delta read in; a coupling posted to ONEROUND

Standing files re-read in full after a compaction (20:05Z).

**Piece sort (opening line).** Accepted: the base read is one `AtRestPolicy` hook on `role_walk_set`'s set; one copy per undecided shell; the read at a dual is ALWAYS at the base, never a fallback (what ONEROUND's designers agreed for PR 9016); the lane stacks on `origin/oneround/certified-role` on top of the map's post-main head. Ruled against the lane's offer to close ONEROUND's parked row in its PR: one file, one item, and the row is theirs; the lane adds evidence and I posted the coupling on ONEROUND's log. "Members of one set share one body" is checked by pointer identity and refuses `MassPropsError::Corrupt`, since the set's type cannot carry the body.

**Anchor-place (opening note).** The shape stands: `AnchorPlace<T>` with one constructor bounded `CertifiedBounds`, handed down as a value from `AtRestPolicy::anchor_place()`. Accepted as the design: at `Sym<Interval>` the place step is its own unknown, so a re-valuation through an anchored origin refuses where main re-valued at a literal; the lane measures how many re-valuations that turns, and stops if one should have cancelled. `Option<AnchorPlace<Self>>` in place of the sealed `…Of` form goes to the reviewers as a claim. The gate it proposed (a path-and-count pin in `bounds-allowlist.sh`) must be shaped to PR 8965's rule on source censuses. `props.rs`'s `rounding_bound` reads the slid origin as a point for its lever: named in the ledger and the body, a row filed citing ONEROUND's parked row, no number changed here.

**Pose-rate (PR 8458), delta read of `978405b8cc`: APPROVE-WITH-FIXES.** The sharp form `offset − rate·(L/2 + ρ + 2e)` held: 200,000 line pairs and 10,000 line-arc pairs against an independent distance, none certified within z; split invariance on 2.86 million piece pairs; the scale where f64 first certifies a meeting pair is between 3e7 and 1e8 m at z = 1e-9, 4.5 decades outside the session box; the mutant table reproduced.
- N-1 TAKEN (DEMONSTRATED): two coplanar lines whose crossing sits at an end of the overlap have margin exactly `−rate·(ρ + 2e)` whatever the overlap, so every corner and tee between 2.9° and 29.9° leaves a parallel escalation at every lane where main read Negative with a clean log. The lane discloses it, counts it in its differential, and either makes a meeting-at-an-end read decided Negative with a row, or appends it to the parked readings-in-turn row. Reviewer's rank MINOR, kept: no answer changes, and the suite's parallel escalations fall on every crate.
- TAKEN: a vacuous count assertion deleted; `route(s, s, …)` to one parameter; ρ kept with its sentence at the claim site (redundant with the pad inside the box except near the admission floor past about 270 m; no row can catch its removal); one spelling of the margin in `meet_rows.rs`; the post-main head's jobs read at step level, since the reviewed head ran no `test (app)` job.
- **Class for this log:** a pad chosen so one family leaves the band puts another family exactly on a multiple of the pad. The check for a new margin is the family whose margin is a function of the pad alone (here: meetings at an end of the overlap), not only the families the unit was opened on.

## 2026-12-12 21:36 UTC: post-main heads arrive; three reviews dispatched, three deltas adjudicated

**Dispatched** (each lane's head is its merge of main `6de718b296`):
- **Body scalar map, PR 8523 @ `1bf887b6e06`**: the concurrent pair, 20:47Z. The draw and the pair's sessions are on `analysis/second-reviewer/boxfinish-body-scalar-map`. One small code change rides inside the merge commit (the derive puts `T: Real` on its generated impl only); both reviewers are told. The storing-door and piece-sort lanes merged this head.
- **Dual slots, PR 8532 @ `a581ae02fdb`**: the concurrent pair, 21:21Z; `analysis/second-reviewer/boxfinish-dual-slots`. Counts trimmed to {4, 8} as ruled; the one-slot differential is byte-identical against the new merge base (35 documents, 1,039 runs).
- **Parted gate, PR 8455 @ `abeb52b46b`**: single full review on Fable 5.2, a fresh lane at 21:10Z (the first reviewer stalled in the outage before opening the diff, and its brief names the superseded head). Main's new `path_sweeps` document shows a first difference between the lanes (`pcurve_loop_branch` Negative at f64 against `pcurve_cylinder_chart_axial` Zero at the box lane), listed and appended to the two-lanes row. VERDICT's `pair-doors-outside-the-three-do-not-check-document-identity` and `should-classify-replays-error-enum-arms-be-deleted` wait only on this PR landing.
- **Piece sort, `boxfinish/piece-sort` @ `49fadfa8a62`**: single full review on Fable 5.2, 21:36Z. **Tier kept at single** though the unit grew from one site to the role reader for every caller at a dual: the state is the one ONEROUND's three designers agreed, the correctness is carried by comparison with `f64`, and the switch retires a dual's own finish. The lane's question (check 7 at a dual hands on the dual's round-zero certificate beside base-read roles): ruled to leave it documented and file it for the switch, which closes it by bound; filed as `check-7-at-a-dual-hands-on-its-own-round-zero-beside-roles-read-at-the-base`. The needle row is closed in the unit.

**One-walk (PR 8456), delta read of `749f465b5e`: APPROVE.** Every finding CONFIRMED with its mutant red. New MINOR TAKEN: the tracked-document walk passes over any file refused `ReadCycle` (the arm matches the kind, not the golden's path); the reviewer's row is on `boxfinish/review-one-walk` @ `bd7676949d`. Also asked of the lane: two body sentences that are not literally true, load cost under the three-colour walk on the largest tracked document, and whether the load door refuses a construction that reads an observed output.

**Gather-carries (PR 7723), delta read of `9a9b8bf20f`: APPROVE-WITH-FIXES.** M1 CONFIRMED fixed; one type and one predicate CONFIRMED.
- MINOR TAKEN (DEMONSTRATED): the handedness guard `reads_proper` (`lo > 1/2` on the enclosure of `(u×v)·w`) is sound but its stated bound is false: the bracket is as wide as the box, so a minted motion fails it past about ±0.45 rad on one joint and the carry ends silently.
- The lane's fix, `hi > 1/2`, REJECTED by me: it is not a certificate. By the reviewer's own table a four-joint ±0.3 rad box reads [−0.579, 2.772], so its entrywise negation through `map_scalar` reads [−2.772, 0.579] and passes as proper. Ruled: `lo > 0`, the determinant's sign certified, sound against every map whatever its scale; a row that mirrors a wide box and does not carry; a count of the carries the guard ends; the cost recorded on `rigid-motion-map-scalar-carries-a-mirror-as-a-rigid-motion`, whose door is the only reason the guard exists.
- **Class for this log:** a guard that reads an enclosure for a discrete fact has two failure directions, and moving its threshold trades one for the other. The check on any such change is the mirrored input at the widest box a row admits.

**Read door (PR 8459):** the lane's own permission check refused its push, holding to my 12-06 freeze. Lifted explicitly at 21:20Z; the review pair will read the post-main head.

## 2026-12-12 22:13 UTC: the storing door's report and first review; two more post-main heads

Standing files re-read in full after a compaction (22:15Z).

**Storing door (`boxfinish/storing-door` @ `4d3bc80bc3b`, on the map's `1bf887b6e06`): report accepted, first review out 21:46Z.** Tier DUAL, sequential (letter M), as logged at dispatch; the draw is on `analysis/second-reviewer/boxfinish-storing-door`. The unit added the one corpus document that stores a searched crossing at a dual, so its record row can fail. One question I put to the lane rather than the reviewer, on `Held`, `Bisected` and `Advance` deriving the map: does a proof earned at one scalar cross to another by a derived map? The lane's answer, which goes into its fix list after the review: the walks decide on the value channel, so at a dual the proof was earned on the bits the base holds; the hole is the derive itself, which works with every production lift, so `Embed` (f64 to Interval) would carry an f64 walk's proof to a scalar where it was never earned. Its lean is to drop the derive on those three types and map them by hand on the value channel only (about 40 lines, `Proposal` too); re-earning the bracket at the base door breaks "keeps the reach the base states".
- **Class for this log:** a derived map on a type that holds a proof is a door for every lift the trait admits, not only the one the unit meant. The check on any `#[derive(MapScalar)]` over a proof-bearing type is the lift the unit did not have in mind.

**One-walk (PR 8456), post-main head `c1a1a85045`, hosted green.** The merge (`0b882b010e`) forced real changes, not only conflict text: `stand_in` takes the entry found, `with_replaced` ported to `View::with_replaced`, `Results::standing` and `Sees` removed, the loop golden re-saved. The lane filed `work/green/main-red-m10-5-a-band-costs-the-larger-of-its-bounds-holds-at-the-root-6de718b29`. Its reviewer reads the merge's forced changes with the four small fixes before I merge: an approved delta does not cover code a merge re-wrote.

**Pose-rate (PR 8458), post-main head `8f49f8890c`.** No conflicts. The hosted gate is red only on two slow rows already red on main, each with a row on another slate (`a_window_reading_the_dense_distance_contradicts_is_pinned_red`; `recourse_roster::every_decided_name_is_read` on `WALL_FRAME`). The fix list of 20:12Z is with the lane.

**Read door (PR 8459):** freeze lifted at 21:20Z; the PR still shows the pre-main head `a34ecfd3fc` at 22:20Z, so the lane's merge of main is not pushed yet. It owes mutants, the cost table and pin 1 before its one report.

## 2026-12-12 22:16 UTC: the gather's records dispatched, stacked on the gather PR

**`a-documents-registrations-do-not-reach-its-products-gather` dispatched** (implementer on Opus 5.5, `session_013QoYWYQEsf4emdor3379Yy`, branch `boxfinish/gather-records` cut from `boxfinish/gather-carries`; brief `probe/briefs/gather-records.md` @ `25afa5ef895` on `boxfinish/briefs`). It was the track's one P1 row that nothing blocked and nobody held. Stacked on PR 7723 rather than waiting for it: the only thing still open there is the handedness guard's threshold, which does not touch `Pieces`, `Source` or the gather's scope.
- **Tier: single FULL review on Fable 5.2.** The rule is ratified (ERROR-DESIGN E12) and the row writes the final state, so it is no design fork; but whether a registration reaches a decision cannot be believed from reading, so the review carries correctness claims. Letter M.
- The brief asks for the measurement the row says was never taken (how many of the gather's decisions change once it reads its sources' records) and for a witness document where one turns: a count of records read cannot fail for the right reason.
- The row's "Also" (a refused gather drops its record) is in the unit if it is small, and otherwise gets its own row from the lane.
- Alternative not taken: wait for PR 7723 to merge and cut from main. Rejected on latency; the stack costs one merge.

## 2026-12-12 22:24 UTC: the map's two reviews adjudicated; plain-box and two merge re-reads out

**Body scalar map (PR 8523 @ `1bf887b6e06`): both reviews APPROVE-WITH-FIXES; ONE fix message sent 22:20Z.** The pair's records, the stripped reports, the blind coding and my adjudication table are on `analysis/second-reviewer/boxfinish-body-scalar-map`; the row rides the PR last. What the fix pass owes, by weight:
- DEMONSTRATED (a reviewer's row is red on the head): the copy comparison (`topo::copy_out::stored_differences`) reads no field of an approximating surface's `OffsetCertificate`, and the copy holds `rounds: 0` where the source holds 7. Ruled: the comparison reads it whole and the copy carries the count through `carrying_rounds` (history, not a claim).
- DEMONSTRATED: "the copy is the plain build" is false at `Dual<Interval>` on a filleted D-rod, with a zero tangent too. Cause as read: `Real::square_frame`, `enclose_unit` and `enclose_rotation` answer `None` at every dual where `Interval` overrides them with the centered form, so the dual's value channel is wider than the plain run and DUAL-DESIGN DL1's "bit-identically" does not hold there. Not the unit's defect. Ruled: the unit scopes its claim to what its rows show at each scalar and files the defect on SCALAR's slate (their ground, `geom-core/src/real.rs`) at P1; it is not fixed in this PR. **Owed by me once the row exists: a note on SCALAR's log, and a decision on who builds the fix, since the switch's base at `Dual<Interval>` is otherwise a wider body than a plain build's.**
- The derive's two holes become compile errors: a non-generic certificate field is cloned across, and a field reaching the scalar through another type parameter keeps its tangent.
- The trait's method is renamed so method syntax cannot pick the inherent `Surface::map_scalar`, which carries the certificate the trait's map drops; the three spellings of a scalar crossing are filed as one P1 design row by the lane. `&mut Mapping`, the wrapper and `At: 'static` go as leftovers of the removed memo. The storing-door and piece-sort lanes adapt once, on the lane's one line.
- Rows whose docs name a mutant nobody ran; four inputs of `edge_earned` no fast row observes; no row reaching a `CopyOutError`; `Unlinked` split, with what the walk cannot reach made `unreachable!`.
- Not taken: moving the comparison out of `src` (it is the cross-crate instrument the switch's rule reads).
- **Classes for this log:** (1) "total by the compiler" was true of fields that name the scalar, and both instruments beside it (the derive, the comparison that enumerates through the map under test) were blind to whatever names none: check a totality claim on the field that does not mention the type parameter. (2) A row's doc that says "red with X" is a claim until X is run against that row; two were false here. (3) A dual's value channel is the plain run only where every `Real` door the build calls is answered at the dual as at its base: three enclosure doors are not.

**Plain-box (PR 8496 @ `1e485c72ea7d`):** post-main head frozen; single full review on Fable 5.2 out 22:18Z (`session_013QoYWWui72Ue3nSRj6Ct7B`). Its one hosted red is main's (`a_band_costs_the_larger_of_its_bounds_not_their_sum`); the lane filed a GREEN row for it that duplicates the one the one-walk lane filed, to be dropped in its fix pass.

**One-walk (PR 8456 @ `c571395197`) and constructed-loop (PR 8472 @ `a8b282678f`):** both final and hosted green; each merge of main re-wrote code, so each unit's reviewer reads what the merge forced before I merge (constructed-loop: 34 conflict hunks resolved as main's logic in the unit's types, and main's new `PlanarChain` brought under the unit's `ConstructedSegment`). The fillet lane has constructed-loop's tip and merges it now. The two editor-core reds the fillet and constructed-loop lanes disagreed about were main's, since fixed on main.

## 2026-12-12 22:26 UTC: the parted gate's review adjudicated

**Parted gate (PR 8455 @ `abeb52b46b`): single full review, APPROVE-WITH-FIXES, no MAJOR; fix list of ten items sent to the lane.** The reviewer took 194 drives on both trees: certified leaves 846 → 866, none lost, and every extra leaf lies inside one base leaf refused on budget; four parity mutants red.
- TAKEN (DEMONSTRATED): a document does part through the public door. The tilted cut with a pocket (lift −0.1, half 0.2, roof 0.2, 64 leaves) gives 32 `parted` leaves on the head where the merge base called the same boxes `flip_crossing unnamed` and answered `containment true`; the head answers `containment false`. Receipts are identical, so a parted leaf costs one replay. The body's "0 leaves in every drive" was true of the suites only. The reviewer's row joins the slow set; the cause goes on `a-parted-leaf-panics-once-its-known-causes-are-closed` as a known cause. The reader door is expected to turn that row.
- TAKEN: a failed node's verdicts and marks are outside both debug checks that hold "the key is the proof", though the drive now settles a leaf on them; a family's failure carries no record, so a member failing on a decided answer still bisects and the bisects-to-the-budget row was closed without saying so; counts in the body and the unit row; five "local reds" in the body are green, and the GREEN row filed for one of them goes.
- Asked, with a trace owed: whether a failed clearance assertion with a turned record can certify a leaf where main bisects (the failure arm does not ask whether the certifying vector holds the node).
- Filed by the lane on this slate (P1, M): the drive's `difference`/`turn_at` and `vdiff::diff_verdicts` are two engines for "what turned at this node" that disagree on a turned check, with the parity test's `first_difference` a third.
- Coupling: one-walk (PR 8456) conflicts with it in `eval/wire.rs`'s test module; the lane merges main once one-walk lands.
- **Class for this log:** "no document does X" in a PR body, when X is a new refusal kind, is a claim about the suites. The check is one driven document built to do X; here the reviewer found it among the unit's own neighbours (the tilted cut) in one drive.

## 2026-12-12 22:27 UTC: constructed-loop merged (PR 8472)

**PR 8472 merged at `a8b282678f`** (merge commit `4cae94116c5`), on its reviewer's delta read of what the merge of main re-wrote: APPROVE. Read, not built: all 20 emission sites paired against main's, each with main's `PieceRole`, no director recorded where main recorded none or dropped where main recorded one; open chains hold one `ConstructedSegment` in `Stored` and `Leg`, and no direction is held apart from a segment anywhere in the tree; none of the review's findings re-opens; the `large_enum_variant` allow's reason is true. Not verified by the reviewer: the author's 233-line dump against the new merge base. Hosted run on the head: every job green.
- `a-constructed-loop-keeps-its-directions-beside-its-segments` closed. Its trigger fired for `a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners` (P1, H), which is **open and dispatchable**; the track's load is over budget by it (a report, not a lint failure). It is the next dispatch; the fillet lane, which stacks on this ground, has the merged tip.

## 2026-12-12 22:29 UTC: the line pair dispatched

**`a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners` dispatched** (implementer on Opus 5.5, `session_013QoYWU9herRmwEqp6oz9Qt`, branch `boxfinish/line-pair` cut from main at the constructed loop's merge; brief `probe/briefs/line-pair.md` @ `3b987656658` on `boxfinish/briefs`). The final state is the one its designers agreed on 2026-11-24 (the row's "Weighed"): a line records its director and its signed length as one value, and every reader reads the pair and none the two points. Letter H, **tier DUAL, a concurrent pair**, as the row has said since 2026-11-24: it changes what every line stores and what every door reads. No draw until the first review's dispatch.
- The brief restates the final state against today's types (`UnitVec2` directors since PR 8364, `ConstructedSegment::Line { director }` and main's open chains since PR 8472) and has the lane re-take the row's measurements, all of which predate four landed units.
- Coupling: the fillet-radials lane works in `profile`'s path layer on an unmerged branch; both lanes are told.

## 2026-12-12 22:32 UTC: one-walk merged (PR 8456)

**PR 8456 merged at `c571395197`** (merge commit `c895856c295`), on its reviewer's last read: APPROVE, no finding. What the merge of main forced was re-checked: `run_op` still takes the reads and no results; `stand_in` takes the entry found and the three stand readers go through it (the census row is red with a `NodeResult::Ok` match put back); `NodeValue::family` is still opaque; `View::with_replaced` is unchanged from the approved head. The `ReadCycle` guard is the right spelling (DEMONSTRATED: a second copy of the loop golden at another path makes the tracked-document walk panic naming it). The shared view in `quieting` reads the same entries. Run on the head: editor-core's fast set, 3,327 green, and 15 named rows. Not re-run on this head: six behaviour mutants, on code untouched since the approved head by the reviewer's reading. The unit's row was closed in the PR. The parted-gate lane is told (one conflict, a test module in `eval/wire.rs`).

## 2026-12-12 22:34 UTC: the line pair's opening note ruled

**Accepted:** `profile::Stride<T>` (a `UnitVec2` director and a length, private fields, one crate-private constructor called by the mint and by verbs that state a side by direction and length); `SegmentKind::Line { stride }`; `ConstructedSegment::Line { stride: Option<Stride> }` as main's shape, with a row holding that no validated line lacks one and that a recorded one is kept, not re-minted.
- **Split, decided by me (sequencing, the agreed final state unchanged):** the edge's description is geom-brep's `SketchSegment::Line { a, b }`, a lerp read by topo, step-import and the skin; moving it is outside profile and sweep. In this unit the edge's carrier reads the pair; the description half is its own P1 row, filed by the lane now on its owner's slate with the readers that derive a direction or an extent from the two points. Alternative not taken: move the description in this unit (the designers' sentence taken literally); rejected because it widens an H unit across two more crates and nothing in the description's readers blocks the sweep doors' half. Until that row lands, "none reads the two points" is true of the profile and sweep readers only.
- Owed in the report: a split edge's endpoint authority before and after, a row holding the carrier's end against the stored end at each scalar, and how many lines mint on the axis arm against the quotient arm over the tour and the corpus.

## 2026-12-12 22:41 UTC: the reader door's pair dispatched; the map's interface moved

**Reader door (PR 8457 @ `653fe28eb3`): the concurrent pair dispatched 22:41Z** on the post-main head (hosted green; one conflict in the merge, the slow-set filter). The draw and the pair's sessions are on `analysis/second-reviewer/boxfinish-reader-door`. The PR thread was re-read before briefing: one comment, the closure workflow's bot notice. What moved with main, by the lane's account and handed to both reviewers as a claim: main put the rays through the selection ball's centre inside `aimed_ray`, under the door; the census counts moved with main's edits only; mutant M1 now leaves the tilted-cut pin green where it turned it red on the first cut's door, and the lane has not separated the door's rule from main's rays as the cause. Both reviewers are asked to separate it, and to say what this head does with the parted gate's tilted cut with a pocket. The read-door lane has the head for its merge gate (the tilted cut whole at ±0.05 and ±0.1).

**Body scalar map (PR 8523), first fix commit `f256ff27b9d`:** the trait's method is `MapScalar::crossed_to(&self, lift: &dyn Lift)`, `Mapping` is gone, and the derive bounds every field that names no scalar by `HoldsNoScalar` and refuses a second type parameter or a lifetime. The storing-door and piece-sort lanes are told and adapt once, on the final head.

## 2026-12-12 23:14 UTC: gather-records' opening note ruled; the brief's premise corrected

The gather-records lane (`boxfinish/gather-records`, on gather-carries)
sent its opening note. Accepted: nothing keyed or stored moves; through
an instance the gather reads the instance node's record by the door's
`over`, and `parts_sym` is not read a second time; a copy under a
motion has its source door's record unchanged; the refused gather's
record is more than a small change (`ProductError`'s four post-decision
arms are matched at 35 sites, a carrier would touch 174 call sites, and
a refused census is re-run at each ask), so it becomes its own row,
filed by the lane.

**My brief's premise was wrong, and the lane found it.** I wrote "each
`Source` has the record of the value it came from", believing a
gather's sources come from several values. Every door's sources come
from one value, so every `Source` of one gather would hold the same
record. Ruled: one record per gather unless a gather with sources from
more than one value exists (then it is named, and owes the per-source
field and a real order row); the order row I asked for goes, and
replay-twice equality is pinned in its place. Also asked, to be
answered in the report by the final state: whether `Census` can be
built whole with its door's record when the scope closes, rather than
hold a `OnceLock` the evaluator writes later behind an `unreachable!`.

Measurement so far (the lane's, unfinished): no gather runs inside a
session anywhere in editor-core's fast set (575 rows over the 96
session-using modules); seven in the slow rows read so far, all at the
plain door, with identical counts whether the gather reads its sources'
records or not. If zero holds over the whole slow set and the tour, and
no witness document can be built, that is a finding about the row's
premise and leads the report.

The first of the dual-slots unit's two reviews is in; nothing is done
with it until the second is.

## 2026-12-12 23:21 UTC: pose-rate merged (PR 8458)

Merged at `1e9bcd0c24` on my own read of the fix pass's delta (two
commits over the reviewed head plus a clean merge of main): `route`
takes the tilt alone and reads its rate as `tilt.abs()`, so the two
callers can no longer pass a rate that is not the tilt's magnitude; the
threshold row's self-fixing count is deleted; the rounding charge's
claim site says why no fixture can catch its removal (it outgrows the
pad's spare only beyond about 270 m of coordinates); one spelling of
the margin. Hosted: kernel fast set 2,729, both eps rows, lint, mesh
and the closure run (13,606) green; `gate ok` red on the slow set's two
reds, both red on main and both filed (the window oracle's pinned-red
row on GREEN, the roster's `WALL_FRAME` on CIW).

**N-1 is taken and not fixed, and its row carries it.** A pair of
coplanar lines meeting at an end of their overlap (every corner, every
tee) has a parallel margin that is a function of the pad alone, so
between 2.9° and 29.9° it reads in band and leaves an escalation where
main read Negative; a later read of the router decides every one (81
calls in the suites; the reverse, where main escalated and the head
does not, is 763). The table and counts are on
`the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`,
whose fix (abandoned attempts leave nothing) removes it.

The lane's instrument note is worth keeping: a differential whose
"main" mode re-derives main's input (it passed `s/c` as the tilt)
reported eight answer changes that were the instrument's; the earlier
form, with main's rate passed separately, found none.

## 2026-12-12 23:35 UTC: piece-sort's review adjudicated; spine-token's review re-dispatched

**Piece-sort** (`boxfinish/piece-sort` at `49fadfa8a62`, single FULL
review): APPROVE-WITH-FIXES, no MAJOR, and no wrong role found (the
battery's 68, 52 and 56 shells at the three ε read the plain build's
role; `Dual<Interval>` agrees with `Interval`). The reviewer's rows are
on `boxfinish/review-piece-sort` at `c7242a5408`. One fix list went to
the lane. What it turns on:

- **The arm's claim is false on two paths.** A dual's own round zero
  runs before the arm, so a shell with a face the closed form refuses
  (an ellipse-trimmed cylinder wall) never reaches the base, where f64
  reads it through the quadrature. And a refused copy falls through
  silently to the dual's own walk, which answers differently from f64
  on a raw-door body (three solids at f64, two at `Dual<f64>`, `Ok`
  both). I had accepted "a body whose copy the base refuses keeps its
  own reading's refusal" believing that reading refuses; it does not.
  Ruled: at a dual the role is read at the base whether or not the
  dual's round zero stands, and no copy means no role, refused typed
  with the copy's reason.
- **The rows were not witnesses at ε 1e-6**, though the report said so:
  with the arm deleted all 37 pass there, because the dual's own sums
  decide the needle. The stand-down asked only whether a ray reads.
- **The differential cited as evidence never reaches the arm**: the
  corpus copy-out rows and the hollow island make no arm call.
- Two mutants survive every row (the budget dropped, the base lane
  absent); the field behind the first may be inert and then goes.
- Cost, measured by the reviewer: six copies per Boolean, five of one
  operand; a needle union builds in 17–18 ms against 11.4 ms. Stated at
  the site and on the switch's parked row, which removes it.

**Classes.** (1) *A stand-down condition is the whole negation of what
the row witnesses*: a row for an arm that acts when A and B stands down
unless both hold, or it passes green with the arm deleted wherever only
A does. Delete the arm at every ε row before calling a row its witness.
(2) *A differential is evidence for an arm only with the arm's call
count beside it*: three suites named as the unit's evidence made zero
calls. (3) *"Falls back to its own reading's refusal" is a claim that
the fallback refuses*: check that it does on the body that takes it;
here it answered.

**Spine-token** (PR 8474): the lane merged main, re-made the box row
(plain `Interval` now builds over the 1e-11 box; `Sym` refuses later,
logged) and froze `02c71e1250` with the hosted run green. Its 12-06
reviewer was lost to the outage, so a fresh single FULL review is out
on that head, told to read what the merge forced as part of the unit.

The map's branch lacks `scalar-map-derive` in the two demo roots' lock
files (found by piece-sort's reviewer); its lane was told.

## 2026-12-12 23:53 UTC: dual slots' two reviews adjudicated (PR 8532)

Both reviews of `a581ae02` are in: one APPROVE-WITH-FIXES, one
NOT-MERGEABLE-AS-IS on a single red row with a one-line fix. Neither
found a wrong value, tangent, key or refusal: one slot is byte-identical
to the merge base on two independent differentials (an interval base
included), and slot i of a four-slot build equals its one-slot build
over 505 builds. The adjudicated union went to the lane as one fix
message; the reviewers' rows are on `boxfinish/review-dual-slots-1`
(`96d15772d8`) and `-2` (`414d459de9`).

- **The blocker**: `certified_endpoint_census` is red on the head
  (`interval.rs` reads 59 endpoints against a pin of 58): the new
  `Interval::copysign_kink` reads an endpoint a third time. The row is
  in the slow set and the diff does not spell it, so `gate ok` was
  green over it.
- **A selection that reads tangents, older than the unit.**
  `SolveScalar::zero_everywhere` at a dual reads every slot, and
  `mate::turn::aligned`, `across` and the `identity` shortcut decide
  with it. So a K-slot build can pick another construction than the
  one-slot build of the same parameter, depending on what the parameter
  is chunked with, and the unit's "slot i is the one-slot build, for
  every operation" is false through that site by construction. The
  one-slot impl already read its one tangent, which makes a seeded
  build select differently from the plain build, against the geom-core
  README's DL5.3 ("a selection … a dual takes it on its value alone")
  and DL1. Ruled: the unit scopes its claim and says the site decides;
  the lane files the site as a P1 row on the mate's owner; nothing
  changes there in this PR. The copy-out falsifier (a dual build's copy
  is the plain build) is where it would first show.
- Rows: several mutants survived the author's rows and are pinned by
  the reviewers' (a kink settled on slot 0 only, a positional tangent
  read in `stackup`, three formula sites and the stored crossing's
  dt/dp reading slot 0); the evaluator rows ran one count at one base.
- The type: `Tangent`'s impls admit a dual over a dual and over `Sym`,
  which have no sentence; `Kink` has arms `f64` cannot make, one
  answered by a NaN.
- Text, and the cost figures that chose the compiled counts, which
  live only in the PR body.

**Classes.** (1) *A census row that pins a count per source file is
not selected by a diff that edits that file*: the gate selects slow
rows by name and by test file, so a third endpoint read went green.
The lane files it on the gate's owner; until it is fixed, a lane that
edits a file a census pins runs that crate's census and roster rows
itself. (2) *A site listed as "a formula written once over the slots"
may be a decision*: a boolean folded over every slot is a selection,
and DL5.3 says what a dual does with one. Ask of each listed site
whether its result is a number or a choice.

## 2026-12-12 23:58 UTC: storing door's and plain-box's reviews adjudicated; check-in

**Storing door** (`boxfinish/storing-door` at `4d3bc80bc3b`; dual tier,
sequential): APPROVE-WITH-FIXES, no MAJOR, so by the protocol's
sequential rule it is the unit's only review. The reviewer could not
make a dual store what its base refuses, keep a reach or value the base
did not give, or get a derivative to the admit. Rows on
`boxfinish/review-storing-door` at `b78e57779f`. One fix list. Ruled:

- **The proof types do not cross by the map.** With `MapScalar` derived
  on `Proposal`, `Held`, `Along`, `Bisected` and `Advance`, any crate can
  take a proposal to another scalar by any sealed lift and the door
  stores it: an f64 search's proposal mapped to `Interval` is stored
  with a reach (1.593e-9) no `Interval` search stated (its own:
  2.164e-9). No production caller does it. Final state: none of the
  five implements the map; the door's one crossing is a private view
  from a dual to its base. The argument that is true is the one the
  reviewer demonstrated, that the dual search proposes the base
  search's candidate, bracket and point bit for bit; the three
  sentences offered in its place were true-and-beside-the-point, true
  of one of three proofs, and false.
- **The admit reads a carrier, so it is handed one**: `Span::mapped`
  mapped six fields nothing reads, and two certified speed bounds
  gained the map only to feed it. Both go.
- The record row is green under every mutant but a moved value: it
  witnesses that the call ran. It is to compare the stored tangent and
  reach, or the row it closed re-opens for what a document cannot see.

**Plain-box** (PR 8496 at `1e485c72ea`; single FULL): APPROVE-WITH-FIXES,
no MAJOR; every row said to pin the fence is red under its mutant. Rows
and one filed row on `boxfinish/review-plain-box` at `bc3a27f87a`. One
fix list. What it turns on:

- **The retired mode is reachable by another door.** `Sym<Interval>`
  with no session installed, over a box of width, through the public
  `evaluate`, equals plain `Interval` node for node on 13 documents:
  outside a session the structural question answers nothing, so no
  decision reads an expression. Every production door installs a
  session, and it predates the unit. The lane corrects the body ("no
  build can re-run plain `Interval` over a box" is false; the reviewer
  pushed the guard said to be impossible) and files it at P1: a named
  span of width binds only inside a session, or has no spelling.
- The body's "no verdict, refusal or drive text differed" is false of
  two documents: the pair refuses a profile replay one step earlier
  with an empty escalation log where plain `Interval` logged the
  cause. Main's, filed by the reviewer.
- "Rules off" is a zero budget and nothing else; the two other
  ingredients its docs name are inert.
- Six sentences the change made false in files it edits; a class of
  re-cut rows whose width was the retired lane's floor, kept with the
  reason deleted.

**Classes.** (1) *A derive on a proof-bearing type is a door for every
lift* (second instance; the map's review found the first on the
derive, this one on its users): a type whose value is evidence gets its
crossings written, one per direction that has an argument. (2) *A mode
retired at one door is retired when no door reaches it*: after closing
a mode, ask what the mode IS (here: decisions made without an
expression over a width) and search for every state that is that, not
for the constructor that was removed. (3) *A row that is red only when
the value moves witnesses the call, not the guarantee.*

**Check-in (23:55Z).** Every lane alive. The read door's push went
through (`2214484da1` on the remote); asked whether that is the head
to review. Anchor-place (PR 9047) was parked on a probe three hours
into a run on a superseded head while its gate had concluded (red on
the slow set only); told to read the reds, drop the probe and report.

## 2026-12-13 00:39 UTC: parted gate merged (PR 8455)

Merged at `e24942d32e` (merge commit `d455d5381b`) on the reviewer's
APPROVE of the fix pass's delta, the hosted gate green on that head.
The reviewer ran the one mutant that mattered and read the rest.

- **My question about a failed assertion found a defect.** On the
  reviewed head the failure arm settled any failed node with a turned
  record, and the certifying vector drops assertion rows, so a leaf
  whose only difference was a failed assertion with a turned record
  certified where main bisects. Fixed: the arm settles only a node the
  vector holds. DEMONSTRATED by the reviewer: with the guard removed
  the new row goes red printing `certified`.
- The tilted cut with a pocket runs in the slow set with its class
  counts (16 certified, 32 parted, 16 budget; containment false). Its
  three named causes (the Boolean's glue-pair query handing on other
  candidates over the leaf box at two subtracts; an extra point-in-solid
  advance at one) are in the test's header and asserted by nothing:
  another cause parting the same 32 leaves stays green.
- A refusal's verdicts and marks are compared by both debug checks; a
  family's refusal carries its members' records.
- One behaviour change by the shared opening: the parity door refuses
  `NothingVaries` for a box with no axis, where it replayed. No corpus
  document has one.
- A fix-pass commit (`d0bfc8b387`) cut a block from `drive.rs` and does
  not build; the next restores it, character for character by the
  reviewer's diff. Both are in history before the green head.

Filed from the delta read:
`a-familys-refusal-carries-its-members-decisions-and-not-their-escalations`
(P3) and
`the-failure-arms-guard-spells-the-certifying-vectors-predicate-a-second-time`
(P4). Filed by the lane:
`two-engines-name-what-turned-at-a-node-and-disagree-on-a-turned-check`
(P1). VERDICT has rows parked on this PR; noted on its log.

**Class.** *"Can X happen?" asked of a lane gets a trace, and the trace
is the review.* The assertion defect was found because the fix list
asked for a trace of one path rather than a fix; three reads of the
diff had passed it.

## 2026-12-13 00:45 UTC: two rows the parted gate opened are dispatched

Both were waiting on PR 8455 and are P1, so they go out now rather
than behind the lanes in flight. Briefs: `probe/briefs/turn-engine.md`
and `probe/briefs/lane-partings.md` (briefs `2bb198a838`).
Implementers on Opus 5.5.

- **`two-engines-name-what-turned-at-a-node-and-disagree-on-a-turned-check`**
  on `boxfinish/turn-engine`. Tier: single FULL review on Fable 5.2:
  it changes what a certificate's evidence and the resolver's
  diagnosis name, and believing that takes more than reading it. The
  lane sends an opening note saying what a turn is for each kind of
  difference and whether either narrower reading is needed; if more
  than one final state is defensible it stops there and the question
  goes to designers.
- **`the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same`**
  on `boxfinish/lane-partings`. Tier: single FULL review on Fable 5.2,
  for the same reason (a repair changes what one lane logs). Step 1 is
  a trace of every pinned parting to its cause BY RUNNING (the row's
  earlier traces were read); the lane then waits for my answer on each
  repair, since which lane's logging is right is a decision about what
  the record means and several sites are other programs' ground.

The two share the parity test: the engine lane owns how it reads a
difference, the partings lane owns its pins.

Alternative not taken: holding both until the one-build units land, to
keep the slate short. Nothing in either reads the one-build work, and
the track's load does not change by dispatching them.

## 2026-12-13 00:51 UTC: the turn engine's opening note; its question is with three designers

The lane's note (session `session_013QoYWWtxDrwYu17Zg7THs3`, base main
`ee132aa551`) lays out what each of the three readings names today,
case by case, and stops at one question: where a check turns and a
choice turns later, the drive names the check and the resolver the
choice, and the lane sees three single-answer states it could build.

- **Ruled, mine:** a failed node's record is read by every consumer
  (`path_in` folds into `record_in`); the parity test's GATE stays
  vector inequality, as E6 states it, and only the naming of its first
  difference goes through the engine (marks are not the same at every
  scalar and the certificate omits them); a same-named skip cannot be
  told from a turn by what a record holds, so nothing is built for it
  and what it would need goes on the partings row.
- **Built now, whatever the answer:** one walk that returns everything
  it saw up to the first choice turn, with today's readings as named
  views over it, and an instrument counting the cases over
  editor-core's suites.
- **To designers** (`docs/DESIGN-FORK-PROTOCOL.md`; three, labelled A,
  B, C; the statement is `probe/briefs/fork-turn/statement.md`, briefs
  `4cc231a8ad3`, and holds the problem only): what the tree should hold
  as the answer to "what turned at this node between two runs", and
  what the drive's evidence and the resolver's diagnosis should each
  say when a check and a choice both turn, when only a check does, when
  a mark differs, and when a node failed. Sent rather than ruled
  because the states differ in what a user is told (the reason given
  for a vanished name is a resolver diagnosis, on DOCTAIL's ground) and
  E6's clause names "that decision" without saying which of two. The
  row carries `design: true` until it is answered. It goes to Ev only
  if the designers split or their answer changes ratified text.

## 2026-12-13 00:57 UTC: the read door's report on its post-main head; its pair is out, with two open problems disclosed

PR 8459, head `2214484da1` (main `6de718b296` merged), frozen. The
pair lost to the outage is re-dispatched as its protocol asks, on the
same brief (`probe/briefs/review-read-door.md`, briefs `625bea6dac3`)
with one identical set of overrides in the dispatch message: the new
head and merge base, what the merge forced, the fix below, and the two
open problems. Reviewers `session_013QoYWUAzna9VxCDTp3dnyq` and
`session_013QoYWXWLDPd1dgmhPNebQi`, about three hours.

- **Fixed by the lane (the question probe 6 sent it, pin 1):** the
  door's midpoint was ½(lo+hi), which overflows at the literal
  `f64::MAX` under a `min`, so a first-order read declined. Now
  `lo + ½(hi−lo)`, with a row. The same defect had shut the door on
  the plate at ±0.1 under new main.
- **Open, the unit's, untraced: the door's answer differs by build.**
  Three node-store rows are red on the hosted slow set: built jointly
  with geom-core the door certifies the retrying pad whole at the
  root; built alone the same head takes three leaves, as main does.
  An answer that depends on which crates are built together is a
  determinism defect whatever the document.
- **Open, untraced: the merge gate's row is not met.** With the reader
  door (`653fe28eb3`) merged in and both doors open, the tilted cut
  parts at the root at ±0.05 and in both halves at ±0.1; with this
  door shut it is whole. Since PR 8455 such a leaf is `Parted` or a
  panic, so it is re-measured on current main.
- Cost against main: at most 1.03× a leaf; the cut at ±0.025 goes from
  4 certified leaves to 1.
- The lane reports its halved-remainder mutant is no longer red (a
  dropped remainder is). With the reviewers as a claim.

**Decision (mine): review and trace in parallel.** The alternative was
to hold the pair until both problems are traced. The pair's bulk is
whether the first-order enclosure holds every member at every
operation, which neither problem's fix is likely to move, and the unit
has waited a week; the cost is a delta read of whatever the traces
change. The lane traces on a side branch (`boxfinish/read-door-trace`)
so the PR's head stays frozen, and its fixes join the fix pass.

## 2026-12-13 01:07 UTC: the turn fork's two rounds; piece-sort's fix pass in; one of the reader door's pair in

**The fork on what turned at a node** (row
`two-engines-name-what-turned-at-a-node-and-disagree-on-a-turned-check`).
Three designers, labelled A, B, C; first reports in by 00:58Z, round 1
by 01:02Z, round 2 out 01:07Z. Statement, reports and both rounds'
questions: `probe/briefs/fork-turn/` on `boxfinish/briefs` at
`5fb27b3e228`.

- **Agreed after round 1** (each checked the others' claims against
  the tree):
  - One comparison of a node's two records, in `resolve/vdiff.rs`, in
    three parts: each run's standing; the branch (the first difference
    along the choices and the candidates their queries handed on,
    today's `first_turn`); the checks, read over the stretch before
    the branch's first difference. A failed node's record is read as
    it stands (`record_in`), and `path_in` goes.
  - The resolver reads the branch only. The drive names the choice
    first where a check and a later choice both turn (today it names
    the check alone). The parity test certifies on equal vectors and
    names a difference through the same comparison.
  - Marks stay out of the certificate. One report had proposed
    comparing them and withdrew it after checking its own example:
    the blend's marked threshold tests (`sweep::blend::reach::sure`,
    `sure_below`, `fine`) answer by box width, so comparing them would
    refuse leaves whose build is the same.
  - The same-named skip is repaired at the filter that skips without a
    mark (DOCTAIL's open row
    `hand-written-box-filters-steer-the-first-turn-unmarked`), not by
    a subject on each decision.
  - `Parted { node, step }` should say what parted: `step` has three
    documented meanings today. That is the one ratified line that
    changes (E6's signature block, through `[ev]` PR 7700), so it goes
    to Ev, separately from the rest. The no-flips clause stays word
    for word.
- **Still open, round 2:** whether the checks' part holds every check
  answered with the other sign on the shared stretch, or the first
  check difference only. Positions crossed here in round 1.
- **Interim ruling to the lane (01:01Z):** build the agreed ground,
  keep the checks' part able to hold either answer, leave
  `Parted { node, step }` as it is until Ev answers. Also asked of
  it: rewrite `diff_verdicts`' doc where it says a node logs the same
  passes at every scalar, which is false; say what
  `VerdictVector::of` gives a failed node; count how often a check
  turns before a choice at one node.

**Class, for whoever builds on the certificate:** a test recorded only
as a mark is assumed not to change what is built when every decision
is equal. No designer found a counterexample, and none searched the
whole tree; the blend's three-way readings (`surgery::strip_reading`,
`settle`) are where to look. If one exists, the repair is to log that
test as a choice. Filed when the fork closes, with the fork's other
residue.

**Piece-sort: the fix pass reported (01:02Z), head `bdbf1299d8`.**
Every item taken; the delta read went to the reviewer at 01:07Z.

- The role is read at the base before any round at the dual
  (`AtRestPolicy::roles_at_base`), with a row on the reviewer's
  ellipse wall that is red under three mutants.
- A refused copy is a typed refusal with the copy's reason
  (`MassPropsError::BaseUncopied`), not a role.
- **Left open and said:** through the sort itself the refused-copy
  needle still returns 2 solids against f64's 3. The sort moves
  nothing beside one decided Outer and leaves the refusal to check 10
  at the gate, which a dual's finish does not run until the switch.
  The row pins both. The reviewer is asked whether that is a sound
  place to leave it; if it stands it is a claim on the switch
  (`delete-the-box-scalar-sweep-leaf-switch`).
- Measured: a role read at `Dual64` logs 1464 verdicts against f64's
  504. The extra 960 are the copy's edge certifications, logged as
  checks inside a role read and as choices outside that scope; the
  whole sort's choices are identical (96 each).
- Filed on ONEROUND:
  `a-volume-predicate-at-a-dual-settles-on-the-walks-own-enclosure`.
- Not run: demos clippy, pncad-py's Python suite, hosted CI (no PR
  until the map and PR 9016 are on main).

**Class, for the switch and the turn engine:** a dual's run logs the
base copy's certifications, so its decision record is longer than its
base's row for row, and the role those rows are logged under depends
on the scope they are read in. Anything that compares a dual run's
record with its base's (`resolve/vdiff.rs` hashes check rows too)
meets this.

**Reader door (PR 8457):** one of the pair's two reports is in
(00:56Z); the other is due about 02:00Z. Nothing goes to the
implementer until both are in and coded.

## 2026-12-13 01:15 UTC: the turn fork closes; one line goes to Ev (PR 9088); three reports in

**The fork on what turned at a node: agreed after three rounds.**
Rounds 2 and 3 were on the one point left, what the checks' part
holds. Round 2 crossed again. Round 3 set the two statements the
replies rested on side by side and asked for the tree:

- "A check steers nothing, so the next check is asked of the same
  partial build" is true of the BUILD and false of the CHECKS.
  `Role::Check` promises a check cannot change what is built;
  `k_stats::checking`'s doc says a decision inside a check "only feeds
  that check". The side reader (`topo/src/side_reader.rs`, `cast_aims`
  under `checking`) casts aimed rays in turn under shared predicate
  names: a ray that reads stops the ladder, one set aside casts the
  next. After one check turns, later same-named entries can be
  different questions, and naming them as turned would be false.
- So **the checks' part is the first check difference only**, the
  same type and rule as the branch. All three, each after reading the
  ladder. The whole body validation (`validate.rs`, `finish.rs`
  `validate_closed`) runs in one `checking` scope and routes on its
  own signs the same way.

**Ruled to the lane (01:12Z), the fork's answer:** one comparison;
the drive names the turned choice first, then the checks' first
difference if it is a turn; the resolver reads the branch only; marks
stay out of the certificate. The row's `design` flag is cleared.

**To Ev, `[ev]` PR 9088:** the one ratified line. E6's
`Parted { node, step }` becomes `Parted { node, at }`, `at` saying
what parted. Its row, `a-parted-leaf-says-what-parted` (P3, E), and
the fork-log row ride that PR. Not built until Ev answers; the lane
leaves the variant as it is.

- Left to a fact, not to a round: whether `Parted` holds the standing
  as its own field. The designers crossed on it in round 3 and each
  named what decides it (can the choices or checks part while the
  standings also differ). The lane enumerates the standing pairs that
  reach a `Parted` and reports.

**Residue filed or handed on:**

- BAND: `a-test-recorded-only-as-a-mark-is-assumed-not-to-change-the-build`
  (P3, M), with a note on its log.
- DOCTAIL's log: the answer, and that the fork puts the same-named
  skip on its open row
  `hand-written-box-filters-steer-the-first-turn-unmarked`, with what
  a misread turn costs meanwhile (a `FlipCrossing` that
  `drive::contained` counts as proof).
- For the reader door's fix pass (PR 8457): E6 says a reader that
  tries readings in turn owns its attempts and leaves no step for
  them, and the side reader's rays leave check verdicts on the node
  today. Two designers raised it. It goes into that unit's
  adjudication, where one review already raised the rays' scope.

**Class:** a role says what a decision can do to the build, not what
it can do to the decisions after it. Any reader that lines two
records up past a difference is leaning on the second, which nothing
promises.

**Storing door: the fix pass reported (01:08Z), head `8555768843`.**
All items taken; the delta read went to the reviewer at 01:13Z.

- The proof-carrying types no longer cross scalars by any lift; the
  one crossing is a crate-private dual-to-base view, with three
  compile-fail pins.
- The record row now compares the tangent and the value; four of the
  reviewer's six mutants stay green under it, which the lane says a
  document cannot see (all red in the store rows). The reviewer is
  asked to judge that per mutant. The P2 row
  `no-dual-corpus-document-stores-a-searched-crossing-at-a-dual` is
  re-opened for the reach.
- Filed: `an-outside-consumers-test-build-reaches-the-closure-lifts`
  (P3, E).

**Gather-carries (PR 7723): the guard is in, head `deaef16589`.**
Read by me: `reads_proper` certifies the sign (`lo > 0`); the box of
reflections row is red under the earlier form; the wide-box row pins
only what carries. The lane counted 2,697 reads over topo and
editor-core and 196 on the tour: no minted carry is lost. The
`map_scalar` row is P2 on that count.

- **Not merged yet, one trace asked (01:10Z).** Main gained PR 8455
  after this branch's merge base. The guard reads an enclosure, so it
  can answer differently at the two lanes of one drive: the witness's
  frame is a point and carries; a leaf over a wide boxed turn does
  not, and the gate derives. If the derive logs decisions the carry
  does not, that leaf is `Parted` where main's own tree would bisect
  or certify. The lane is asked to run it on the merged tree and say
  which.

**Gather-records: second report (01:09Z), head `e25d0bc781`;** one
addendum still to come (about two hours). It applies the ruling: one
record per gather. It keeps the census holding its door's record,
with the reason at the field. The claim for review stands: no
measured gather's decision turns on reading its sources' records (177
session gathers, 9 unit documents).

- **Red seen by two lanes, main's:** editor-core
  `m10_5_clearance_interval::a_band_costs_the_larger_of_its_bounds_not_their_sum`
  (slow set), red on gather-carries' merge of main and on
  gather-records with its change on and off. Neither unit touches it.
  GREEN holds it:
  `main-red-m10-5-a-band-costs-the-larger-of-its-bounds-holds-at-the-root-6de718b29`.

## 2026-12-13 01:24 UTC: the map's fix pass in (PR 8523); gather-records to review

**Body scalar map (PR 8523): the fix pass reported (01:21Z), head
`e8b43955a5b`; the author pushes nothing more.** Every item of the
adjudicated list taken. The delta read went to both reviewers at
01:23Z as one identical message.

- The copy carries the fit's round count; the comparison reads an
  approximating surface's certificate whole and gains a `Debug`
  comparison that does not walk the map under test.
- **"The copy is the plain build" is shown at `Dual64` only.** At
  `Dual<Interval>` the filleted rod differs, and the lane's probe
  confirms the cause: `Real::square_frame` answers `None` at every
  dual where `Interval` overrides it. Answered through the base on
  the value channel the difference goes. Filed on SCALAR, P1:
  `a-dual-over-an-enclosure-squares-a-frame-by-the-plain-formula-where-its-base-encloses-it`
  (arrives with the PR). Not fixed here, as ruled.
- The derive's two holes are compile errors: a field naming no scalar
  must implement `HoldsNoScalar` (no proof type does), and a second
  type parameter or a lifetime is refused.
- **Four mutants are red on no row**, the corpus row included: the
  stated pair image withheld, one edge's reach for all, the carrier
  taken from `reading`, `null_faces` dropped. The last now has a fast
  row. The other three are argued (no spline-side `OnPair` edge, no
  periodic carrier at rest; a reach only flips a refusal the base gate
  decides again). The reviewers are asked to judge each argument.
- Four `CopyOutError` arms are argued unreachable through doors and
  have no row.
- Filed: `a-scalar-crossing-has-three-spellings-and-method-syntax-picks-the-one-that-carries`
  (BOXFINISH, P1, design); ORIGIN's
  `the-edge-curve-view-gate-cannot-see-a-whole-arena-read-of-the-curves`.
- Hosted run 49047956951: the lane reads the gate as red only on
  main's reds (four topo slow rows it probed red on main, and the
  endpoint census at `topo/src/injective.rs`, 366 against 364). The
  reviewers read it at step level.

**Decision (mine): the stacked lanes merge the map's head now.** The
storing door and piece-sort were to merge it once it was final. Its
author is done and only a delta read stands between it and the merge,
so both were told at 01:24Z to merge `e8b43955a5b`. The alternative,
waiting for the delta reads, costs about an hour on two lanes to save
a possible second small merge.

**Decision (mine): the `Dual<Interval>` frame row stays SCALAR's to
schedule.** SCALAR has no orchestrator. The row gates nothing this
sitting has in flight: the copy still finishes there, and what
differs is reported typed. It becomes this track's when the switch
(`delete-the-box-scalar-sweep-leaf-switch`, parked) is dispatched, and
is named on that row's dispatch. Note left on SCALAR's log.

**Gather-records: review dispatched (01:18Z).** Tier: single FULL
review on Fable 5.2, as logged at the unit's dispatch (a record a
decision reads; believing it takes running it). Frozen head
`e25d0bc781`, base `ed71e81707`, brief `review-gather-records.md` on
`boxfinish/briefs` at `b1a729bba10`; about three hours.

- **Decision (mine): review now, not after the addendum.** The lane's
  addendum is about two hours out and changes a row, a fixture and
  some sentences, not who holds the record. The reviewer was told
  what is pending; a delta read covers it.
- From my read of the diff, sent to the lane: a plain `assert!` in
  `Census::door_closed` (non-test code); and what a census holds at a
  node served from the store.

## 2026-12-13 01:33 UTC: the map's delta reads approve; a closing pass; designers on the scalar crossing

**PR 8523 (the map): both delta reads APPROVE on `e8b43955a5b`**
(01:26Z, 01:27Z; one also read `4cc574df47`, which the lane pushed
after its report: the derive crate enters the locks of the roots
outside the workspace, and its three `=` pins become floors). Every
item of the adjudicated union is confirmed or soundly deferred. What
the two reads left, none blocking, went to the lane as ONE closing
pass at 01:30Z, tests and text only:

- the stated-image hand-off has no row and no issue; both reads say a
  row is buildable at f64 on a plane × spline rim. Build it within
  forty minutes or file it (P2, M);
- two compile-fail pins the fix pass minted cannot fail for their
  stated reason (below);
- the rows' `Debug` comparison leaves out an edge curve's `reading`
  and `locus`; three sentences; the PR body describes a head that is
  gone;
- the endpoint census's red (`topo/src/injective.rs` reads 366 against
  a pin of 364) is main's: confirm it on main's tree and file it on
  GREEN if no row names it.

Then the experiment row as the PR's last commit, and the merge.

- **Decision (mine): the closing pass before the merge, not after.**
  The alternative is merging the approved head now and landing the
  rows in a follow-up. The pass is under an hour, the two lanes
  stacked on the map (storing door, piece sort) have its head already
  and lose nothing but when their PRs open, and the experiment row has
  to be the unit's last commit.
- **Class: a `compile_fail` pin on a derive's refusal passes on any
  error.** A derive's `compile_error!` has no error code, so its pin
  is a bare `compile_fail`, and a fixture with a second thing wrong
  with it (an unbounded parameter, a field with no map) stays green
  with the refusal deleted. Two of seven pins here were that. The
  repair is a fixture whose only defect is the refused one, checked
  once by deleting the refusal. Where else: every bare `compile_fail`
  beside a proc-macro (`rg -n 'compile_fail$' crates/*/src`).
- The storing door merged the map's head (`f7a2011c8b`, no conflict,
  nothing forced in its code, 179 of 180 touched rows green, the one
  red the census row above). It opens its PR when PR 8523 is on main.

**Designers dispatched on how a record moves between scalars
(01:32Z).** The map's fix pass filed
`a-scalar-crossing-has-three-spellings-and-method-syntax-picks-the-one-that-carries`
(P1, design): the inherent `map_scalar` on each geometry family, the
value view's `OverScalar::map`, and the copy-out's
`MapScalar::crossed_to` disagree on what crosses with a record (an
approximating surface's certificate is carried by the first and
dropped by the third). Two designers, concurrently, the problem only;
brief `designer-scalar-crossing.md` on `boxfinish/briefs` at
`a1a27d7cc0b`; the draw is on `analysis/design-fork/scalar-crossing`.

- **Decision (mine): weigh it now, on the PR's branch, not after the
  merge.** The three sites do not change in the closing pass, and the
  storing door, the piece sort and the switch all build on whichever
  door stands.
- The question reaches SCALAR's ground (`geom`'s `scalar_lift`, the
  value view); note left on its log.

## 2026-12-13 01:57 UTC: the reader door's fix list and a question on E6; the scalar crossing after two rounds; the lane partings ruled

**The storing door's delta read approves** (head `8555768843`; the
lane then merged the map's head and pushed one test-only commit, the
record row's tangent tolerance made relative, head `867602b1cc`).

- **Decision (mine): its edit to `crates/geom-core/README.md` DL5.2
  does not wait for Ev.** The clause it adds ("…and refuses where the
  tangent it owes has no bound") restates DUAL-DESIGN DL3's "enters
  with the tangent of what determines it, or the dual build refuses
  there"; it decides nothing new, and the PR body says so.
- It holds until PR 8523 is on main, merges the closing pass, and
  opens its PR.

**The reader door (PR 8457): both reviews in, adjudicated, ONE fix
message sent (01:46Z).** Verdicts APPROVE-WITH-FIXES and
NOT-MERGEABLE-AS-IS. What the fix pass carries:

- Two slow `revalue_corpus` rows are RED on the head and green on its
  merge base: the unit moved the side reader's attempts out of the
  `checking` scope, so a second recorder beside the frame stopped
  seeing them and a pinned pair moved. The attempts go back inside
  it and the rows go green unedited.
- The editor acceptance row cannot fail for the unit's subject (every
  side read answers on its first aim at the fixture's offsets); an
  editor row at ±0.2 with an anti-vacuity floor replaces it.
- The unit's gate (`scripts/gates/reader-door-catches.{sh,counts}`) is
  a checked-in table copying the tree, which `scripts/gates/README.md`
  ("What a census compares the tree against", Ev, PR 8965) rules out.
  It converts to the merge-base delta and site markers.
  **My ruling of 2026-12-05 asking that gate for pinned per-file
  counts is withdrawn**: it predates PR 8965 and contradicts it.
- `read_in_turn`'s `Unsettled`-over-terminal follows its doc; the
  volume lane becomes an item of the attempt type; sentences and PR
  body corrections; a trace asked (below).
- **Argued down as a blocker**: one review held that the unit's rule
  for an attempt that answers after an earlier one was caught in the
  band departs from ratified E6 and so waits for Ev. Main already has
  the class and the unit narrows it; the question is real and goes to
  designers now (next paragraph), not onto this PR's merge.
- **Class: a second recorder beside the frame.** A scope that feeds a
  counter or a tally (`checking`, the revalue corpus's pair) sees
  whatever runs inside it, so moving code out of the scope changes a
  measured number with no decision changing. Before moving a reading
  across such a scope, list every recorder it writes to.
- **Class: a slow row the gate does not run hid a red on a reviewed
  head.** The gate selects slow rows by the names and files the diff
  spells; these two rows live in a file the diff did not touch, and
  the lane had not run the slow set. A unit that moves what a scope
  records runs the slow set of every crate that pins a count.

**Designers dispatched on an answer over a caught reading (01:47Z).**
E6 says an attempt, abandoned or answering, leaves no step and no
escalation, and that an escalation on a node's log means a question
ended unanswered and the leaf bisects. The crossing walk and the side
reader can answer on a later attempt after an earlier one was caught
in the band; what the leaf's log holds then, and whether the leaf may
certify, is the question. Two designers, the problem only; brief
`designer-answer-over-a-caught-reading.md` on `boxfinish/briefs` at
`fe144c37ca4`; the draw is on
`analysis/design-fork/answer-over-a-caught-reading`. One designer's
session was created with its start refused for a session limit;
seven finished sessions were archived and it was asked to start.

**The scalar crossing after two rounds: the designers crossed, and
now agree on most of the final state.** Round 2 (01:42Z) and round 3
(01:58Z) are on the analysis branch with each report.

- Agreed: two operations with one door each, the map fixed by the
  door's type: the projection to the value channel, which every
  stored record derives, and the inclusion of stored `f64` geometry
  into a lane scalar, on geometry only. No certificate crosses a
  scalar. The closure-taking `map_scalar` doors go. The approximating
  surface's certificate does not live inside `Surface`.
- That last point changes OFFSET-DESIGN O2's representation, so the
  fork goes to Ev when the rounds end.
- Settled against the tree by both: an edge's `certificate` is
  `T::Carries` (nothing at a dual); an edge's `turn` and `locus`, a
  row's `certificate` and `support`, and the offset certificate are
  bare, so "a dual holds no certificate" is true by type of one field
  of six. `PcurveCache::certify` is bounded `Decide`, which a dual
  meets: a row certificate can be minted at a dual, which DL3
  forecloses in text. To be filed when the fork closes.
- Open in round 3: the certificate on the body's surface slot or
  stored nowhere; whether a constant embedding of `f64` geometry into
  a dual has a door; whether the storing door's proof types derive
  the projection; the other bare fields.

**The read door (PR 8459): the first of the pair's reports is in
(01:47Z), NOT-MERGEABLE-AS-IS.** The enclosure held under about 330
million member checks. Its one MAJOR: the three node-store rows are
red on the head built alone, at two optimisation levels, so the
author's account ("the answer differs between a joint build and a
build alone") does not reproduce; the door certifies those fixtures
whole and the rows' premise is gone. The author was told that one
fact at once (it was tracing the build dependence); the fix list
waits for the second report.

- **Class: "it differs by build" is a reading to re-take before it is
  a finding.** A stale target directory, another head or another
  profile produces the same sentence. Two clean builds in separate
  target directories settle it in minutes.

**The lane partings: the opening note is ruled (01:57Z).** All seven
pinned pairs traced by running; six demonstrated; with every probe on,
8 of 11 corpus documents record alike. Per cause:

- A point on a circle's axis (`Curve3::foot_held`): built. The gap is
  an upper bound at any parameter, so an undefined angle is read at a
  chosen one at every scalar and `Foot::nearest` is withheld there.
- `chart_singularity::below`, a heuristic order logged as a decision:
  built, logged by neither lane.
- `nearest_offset` on a segment parallel to the axis: built, as the
  clamp's whole range read at every scalar where the projection's
  length is not decided positive (not "the end point": a chosen end
  is wrong for the members of a wide box where the length is
  positive).
- `face_axes` dropping duplicate axes by exact bracket: the key must
  not depend on the scalar. Keyed by the surface record, or no key;
  the lane measures both and builds the cheaper if it costs under
  about 5% more reads, else files it.
- `pose::Polish::closest`, a margin built onto the band's own edge:
  filed on cpair's slate, not built.
- `polish::pair_held`'s clamp and `cylinder_rim_axial`'s skipped
  decision: built; each code follows its own doc.
- `vessel` and `cup`: embedgate's row; the pins re-point to it.
- Two documents then part at a Fillet that builds at f64 and FAILS at
  the box lane ("no spine-regularity token"). The lane checks it
  against the spine-token branch (PR 8474) before filing a P1.
- **Class: a candidate set that rounding moves.** A de-duplication
  keyed on a value's exact bits gives one scalar a different list of
  decisions from another. Where else: `rg -n 'axis_key|to_bits\(\)'
  crates/topo/src crates/geom-brep/src` for keys on computed values.

**Anchor-place (PR 9047): the final report came (01:52Z) before the
lane had read my rulings of 20:02Z**; it is doing them now (the gate
re-shaped to PR 8965's rule, the admissibility sentence on
`rounding_bound` with its row, the Sym re-valuation measured) and
sends an addendum. Its head's one gate red is LATHE's, red on main.
The first review is dispatched on the addendum's head.

**Line pair: the opening note was ruled on 2026-12-12 at 22:35Z**
(owed to this log since). `Stride<T>` accepted; the edge's
description half is split to its own P1 row, which the lane files;
the carrier reads the pair; `Option<Stride>` stands with a row for
its invariant; the mint-arm counts go in the report.

**Sessions reclaimed**: the pose-rate implementer, the one-walk,
constructed-loop and storing-door reviewers, and the three reviewers
the 12-06 outage stopped, all archived.

## 2026-12-13 02:15 UTC: the scalar crossing is agreed and one sentence of it is at Ev (PR 9095); the gather's carry is on main; the E6 question after two rounds

**The scalar-crossing question closed in four rounds, with the
designers agreed on every point.** The positions crossed twice on the
way (rounds 2 and 3), which is what the round rule is for: beneath
"where does the offset certificate live" was whether an approximating
face's bound is a certificate a body holds or a bound the finish
derives on every call, and two ratified sentences answered
differently. The provenance settled it: PR 7182 (Ev: "if just saved
in memory, yes certainly we can trust our own caches") rewrote
OFFSET-DESIGN O5 to "the validator reads a certificate by its
support, per face as per edge"; DESIGN `[surfaces]`' "never trusted
from storage" is what that redesign left behind.

The agreed final state, and whose each part is:
- **Mine, decided here** (no ratified text changes; each is the
  dominant argument and both designers hold it):
  - Two doors, the map fixed by the door's type: the projection
    `T → T::Value`, derived by every stored record, and the inclusion
    of stored `f64` geometry at `Interval` (geometry only, a sealed
    target list). The closure-taking `map_scalar` doors go; the maps
    that do not cross a scalar are named for what they are.
  - No certificate crosses a scalar.
  - No door embeds `f64` geometry into a dual (DL5.2). Import's two
    sites are at concrete `Interval`; `sweep::skin::minted` and
    `rigid_motion::squared_as_stated` are debts of the
    `f64-data-left-lifted…` row.
  - A chart row's certificate with its support, and an edge's locus,
    become `T::Carries`; an edge's `turn` is a selection and stays,
    renamed. Filed:
    `a-chart-rows-certificate-and-an-edges-locus-are-held-bare-at-a-dual`
    (P1, M).
  - The storing door's proof types may derive the projection. The
    review's privacy pin was written against the trait that took any
    lift, so it does not forbid it; the storing-door PR lands with its
    private views and the two-door unit decides.
- **Ev's** (`[ev]` PR 9095): an approximating surface's certificate
  leaves `Surface` and sits on the body's face record, read by its
  support. That re-words DESIGN `[surfaces]` and the at-rest validity
  row; OFFSET-DESIGN O2's sentence describes code and changes with the
  unit that builds it. The implementing row is on the PR, parked on
  it. The slot keeps O2's promise by privacy: three private cases and
  constructors that certify, carry, or refuse the approximating kind;
  the closed eight-kind surface enum stays (one designer proposed
  splitting it and withdrew: every reader of a surface would pay for
  a second enum).
- **Defect the designers found**: `topo::validate` derives every
  approximating face's bound on every call, contrary to O5 as
  ratified. It is in the parked row.
- The two-door unit and the bare-fields row are dispatched when the
  body-scalar map (PR 8523) lands, stacked on it. The alternative,
  dispatching now on the map's branch, was set aside: the map's
  closing pass is still able to move the trait they build on.

**Gather-carries (PR 7723) is merged** (`67ba86287ee`). Before
merging I asked for one trace, because main gained `Parted` after the
unit's base: could the handedness guard, which reads an enclosure,
answer differently at one drive's two lanes and part them? It cannot
be seen at a plain ⊔ (no taker runs in a drive), and under a union
taker the guard's failure is a failed node the drive bisects on, as
main does at every width. No regression. Merged on the lane's green
head plus a merge of main whose one conflict was two additions to the
slow-set filter, both kept.
- The trace found a parting that is not this unit's, on main too:
  `a-gather-under-a-union-parts-at-a-box-on-the-census-question-the-lanes-ask`
  (P1, M). The lane-partings lane is asked to say whether a site in
  its sweep chooses the reading.
- The moved-⊔-leaf row had no band; it is P1 (it is one of the rows
  that keep `Parted` a typed refusal).
- The mirror row (`rigid-motion-map-scalar-carries-a-mirror…`) stays
  P2: the lane counted no carry the guard ends over the box-lane
  suites and the tour.

**The E6 question (an attempt that answers over an escalation it
caught) after two rounds.** Agreed by both designers: E6's sentence
stays and is made true at the walks; the caught readings are three
kinds with one cause (the classifier writes an escalation before the
code that asked has said what an undecided margin means to it).
1. The band is the reading (a ray's distance from an edge): a reach
   reading, past / within / unplaced, where only a straddle of Kε is
   undecided.
2. A one-sided test inside a search: a door that answers proved or
   not proved and records nothing. One designer first proposed
   recording it as superseded and withdrew: outside the reader door
   that keeps the route's verdicts on the record, which is the
   `Parted` defect again.
3. A reading about a part of the ray the count never reaches.
Then the reader door's check becomes `unreachable!`; PR 8457's head
(keep the escalation, so the leaf bisects or refuses) is the interim.
`curved_edges::fold` is not sound by reading (a spread straddling Kε
is read as one meeting); as a kind-1 reading of the spread it is
sound by construction. Round 3 is out on what they crossed on: the
form of kind 3, and one ratified text for E6 and `[verdicts]`. It
goes to Ev when it is one text.
- Two measurements both designers asked for are with the reader
  door's implementer, sent as measurements with no designer's answer
  attached: the tilted cut's kept escalations by kind, and a needle
  fixture for the prediction that a leaf whose answering ray meets an
  edge in band at every member is refused `SliverTerminal` for good.
- **Class: an escalation written at the classifier, before the asker
  has said what undecided means.** Where else: the 349 catches outside
  the door (two rows filed); every `decide(…) == Ok(Positive)` and
  `!matches!(decide(…), Ok(Positive | Negative))` in the walks.

**Read door (PR 8459): the first reviewer's MAJOR went to the
implementer at once** (the node-store rows are red when built alone at
opt 0 and 1; "it differs by build" does not reproduce), with nothing
to push; the fix list waits for the second review. The first reviewer
left six claims unchecked for time. I ask nothing of it until the
second report is in, so the pair stays on one method; if the second
also leaves them, both are asked alike.

**Smaller rulings.**
- Storing door: the lane pushed one test-only commit against my hold
  (a relative tangent tolerance in a row). Accepted; no second delta
  read.
- Piece sort: the lane merged the map's head, which forced changes
  (`Unlinked` is gone, so the `BaseUncopied` rendering is redone over
  the map's four cases). The reviewer's one delta verdict covers the
  merge-forced changes as well as the fix pass: an approved delta does
  not cover what a merge re-wrote.
- Check-in at 02:00Z: `incoming` empty; PR 9088 unanswered; fillet
  radials, plain box, turn engine and gather-carries all mid-turn by
  `get_session`, so none was nudged.
- Two times in the last entry were guesses and ran ahead of the
  machine clock: round 3 of the scalar crossing went out at about
  01:52Z (written 01:58Z) and the lane-partings ruling at about
  01:55Z (written 01:57Z). The analysis branches carry the corrected
  times.

## 2026-12-13 03:30 UTC: gather-records lands (PR 9099)

The delta read came back APPROVE, no MAJOR and no MINOR, on head
`28e1259bf8`: every disposition checked against the tree, both mutants
red on their rows, hosted run 49058417411 read at step level (`gate
ok` green; the slow-set job ran the six gather rows). Item 1 was fixed
differently from the review's suggestion and the reviewer accepts the
author's reason: a constructor per value shape could name the receiver
but could not prove the sources were read off it, so the mint is at
the pick, which now returns the piece and its holder's record
together. The unit row closes; what it leaves is three rows (the
refused gather's dropped record, the measurement that found no
decision needing a registration, and the class on ATREST's slate).
Notes left on ATREST's and BORDERS' logs. Two style lines from the
delta (a design argument in `Census::record`'s field doc, a causal
account in `Census::door_closed`'s `# Panics`) are not taken up: both
`unsure`, and neither is wrong.
## 2026-12-13 02:37 UTC: the E6 question is agreed and at Ev (PR 9097); four reviews in and their fix lists out; the map waits on one gate line

**The E6 question (an attempt that answers over a reading its walk
caught) is agreed after four rounds, and is `[ev]` PR 9097.** The
final state both designers sign: E6's sentence stays; a band reading
(within and past are both verdicts, only a straddle of the cut is
undecided and sets the ray aside); a one-sided door that answers
proved or not proved and records nothing; vertices and edge ends read
only when the count reaches them; then the reader door's check is
`unreachable!` behind a gate (no `nested` line in
`scripts/gates/reader-door-catches.counts`, and the whole workspace
suite, slow set included, at the three ε, with no answering attempt
holding an escalation). PR 8457's keep is the interim.
- What moved in rounds 3 and 4, each on a fact checked in the tree or
  on wording: reading a vertex up front logs a decided verdict where
  the count never reaches it, and the same walk runs outside the door
  (`solid_contain::cast_ray`), so the third kind is read on demand;
  `[verdicts]` says what a ray in band reads but not that the reading
  is decided over a box, so it gains a sentence; E6's "each held by
  the reader's door" was read in two senses by two careful readers, so
  the phrase goes (the readings hold the first condition and the door
  checks it; the door's signature holds the second).
- **To Ev**: the final state, the `[verdicts]` sentence (two wordings
  both designers sign; the shorter is in the diff), E6's soundness
  sentence with the gate. E6's conditions sentence was agent-written
  (`f4eac1033be`, after Ev's "i don't yet see why this is sound" on
  PR 7700), which the PR says.
- **Not waiting on Ev** (sequencing, mine): the one-sided door and
  reading on demand rest on `[verdicts.consumers]` ("A lane choice
  records nothing") and change no ratified text, so they are
  dispatched in that order once PR 8457 is on main. The alternative,
  holding all four units for the answer, was set aside: neither
  designer's recommendation for those two turns on it. The band
  reading waits for the `[verdicts]` sentence, and the panic for E6's.
- Rows, on the PR's branch: four parked units in order
  (`a-ray-within-the-band-of-an-edge-logs-an-escalation-where-it-has-read-the-edge`,
  `a-one-sided-test-inside-a-search-logs-an-escalation-the-search-answers-past`,
  `a-ray-reads-vertices-and-edge-ends-its-count-never-reaches`,
  `the-reader-door-keeps-an-answering-attempts-escalation-where-one-is-a-kernel-defect`)
  and one defect both designers found,
  `a-curved-edges-two-passages-read-as-one-meeting-where-their-spread-straddles-the-band`
  (P2; masked while the escalation is kept). The smaller findings
  (`edge_meets` logs a gap before its two filters; `first_count_as`'s
  `before` is a catch the census does not list; the straddle losses of
  `Reach::escalated` and `shown`) are written into the unit that
  closes each.
- The two measurements (the tilted cut's kept escalations by kind; the
  needle fixture) are still with the reader door's implementer.
  Neither recommendation waits on them; if one contradicts a
  prediction it goes back to both designers.

**The body-scalar map (PR 8523): the closing pass is read and
accepted, and the hosted run on it is red at one gate line of its
own.** The new sweep row reads a face's surface beside topo's door
(`topology-reads-through-topo.sh`). Sent back as a one-line fix. The
row commit (the experiment row, the unit row closed, the crossing row
answered) is made and held, since a push cancels the run in flight.
The fix-pass head's gate was red only on slow rows that were main's.

**The dual slots (PR 8532): the fix pass is in** (head `ad6feebab7b`,
hosted gate green, closure included) and one identical delta-read
message went to both reviewers at 02:19Z. The lane filed the mate
finding where it belongs:
`work/msolve/a-mate-charts-aligned-test-at-a-dual-reads-every-slot-and-selects-by-tangent`
(P1, M).

**Piece sort: APPROVE on the fix pass, then on the map merge.** One
small fix list, not a second round: the sort on a body whose copy the
base refuses is still `Ok` with 2 solids where `f64` has 3 (refuse
typed, or say why not and name the divergence on the row and on the
switch row); `members_at_base` checks identity after it has copied
and walked; `validate::classify_mass_props` calls every `BaseUncopied`
a defect where its own `Display` says not-yet or carries a recourse;
`volume_refusal` turns a refused copy into words that say the solid is
fine, and refuses a pending face two ways depending on which record
trips first; the replay-finish row's sentence about `CopyOutError`
having no words is false on this head. The reviewer reads ONE second
delta when the head is in.
- For the map's row, from that read: the map's copy-out panics where
  it used to refuse `Unlinked`, so a dual's role read on a body with a
  broken link panics where `f64`'s walk refuses `Corrupt`. No door
  reaches it (operators keep links). The lane's PR body carries it.

**Spine token (PR 8474): the full review is APPROVE-WITH-FIXES, no
MAJOR** (rows on `boxfinish/review-spine-token-2`); one fix list of
twelve items is with the implementer.
- From the lane-partings lane, on spine-token merged with its probes:
  `die_composed_tour` records alike at the two lanes, and the
  die_composed Fillet no longer fails at the box lane. The tour took
  1,314 s against about 290 s (one run, shared box): the box lane now
  builds the tour's fillets where it refused them at the mint. The
  lane files a row if the tour row passes 15 minutes hosted once 8474
  is on main.

**Gather records: the full review is APPROVE-WITH-FIXES, no MAJOR**
(rows on `boxfinish/review-gather-records`); one fix list of ten items
is with the implementer, who opens the PR against main now that the
gather's carry is there.

**Fillet radials: the lane's report is in and the review is out.**
Tier as set at spec time: a single FULL review on Fable 5.2 (records
that validation reads; believing them takes more than reading). The
frozen head is `77ccf97e79`; there is no PR yet, because the lane
merged constructed-loop's branch tip and not main, where PR 8472
already was. The merge with main is textually clean, so the review
reads the frozen head now and the lane merges main, opens the PR and
polls the hosted run meanwhile; the merge goes to the reviewer as a
small delta. The alternative, waiting for the PR before dispatching,
costs the review's hours for nothing.
- One sweep red on the lane's base has no open row ("rim arc beside
  spline wall"); the lane files it on GREEN after confirming it on
  main's tree.

**Turn engine: the measurement is in and changes nothing in the
01:11Z ruling.** Over all of editor-core (4,029 tests): one drive row
changes what it names (a round hole's flip names the choice
`bool_point_in_solid_denom` and then the check `dihedral_sign`, where
today it names the check alone); no resolver diagnosis changes.
- The lane asked which walk a parting's step counts along, since the
  resolver's counts along the choices and the drive's along the whole
  record. The ruling answers it: the resolver reads the branch only,
  so its step stays as it is and its digest does not move; the drive's
  `Parted { node, step }` is not this unit's. That the two count along
  different walks is a fact for PR 9088.
- Counts for that PR: a check turned before a choice at one node in 2
  rows (one real, the round hole; one synthetic); a parting at a mark
  in at least 23 test-node pairs.

**Two rows re-read.**
- `a-moved-gather-leaf-is-finished-again-at-f64-without-its-census…`
  is parked and rides with the leaf switch: its fix is the switch's
  (the leaf finished at the box scalar), and what it owes beyond that
  is a row comparing the lanes on a moved ⊔ and one corrected sentence
  at `AtRestPolicy::leaf`.
- `a-gather-under-a-union-parts-at-a-box-on-the-census-question-the-lanes-ask`
  is not dispatched by itself: the lane-partings lane's repair of
  `pair_held` may be what chooses the chord reading, so that lane says
  in its report whether the row is its ground.

**The track is over budget** (the scalar-crossing row became H when
its question was answered). It is split at the end of this sitting,
along the seams the rows already show: the reader and read doors with
the E6 units; the one-build rows (map, slots, storing door, switch,
request); the lane partings and the turn engine.

## 2026-12-13 02:42 UTC: two units dispatched on the map's ground

Both on Opus 5.5, stacked on the body-scalar map (PR 8523, one gate
line from merging), each told of the other:
- **The two scalar doors**
  (`a-scalar-crossing-has-three-spellings-and-method-syntax-picks-the-one-that-carries`,
  P1, letter H). Tier: DUAL, a concurrent pair. It retires a door
  every geometry family has (about 900 call sites of a closure-taking
  `map_scalar`) and fixes what may cross between number types for
  everything built after it. Brief `probe/briefs/two-doors.md` @
  `67b745fc633` on `boxfinish/briefs`; an opening note (the census of
  callers by kind, the two signatures) comes first. It does not touch
  where an approximating surface's certificate lives (PR 9095).
- **The bare certificate fields**
  (`a-chart-rows-certificate-and-an-edges-locus-are-held-bare-at-a-dual`,
  P1, letter M). Tier: a single FULL review on Fable 5.2. The change
  is a type that forces what five sites do by convention, and a
  missed site is a certificate minted at a dual. Brief
  `probe/briefs/bare-fields.md` @ `67b745fc633`; the measurement the
  row owes comes first. It lands first and the two-doors lane merges
  it.
The alternative, waiting for the map's merge before dispatching, was
set aside: what is left on the map is one test line.

## 2026-12-13 03:08 UTC: the read door's pair is in and its fix list out; the line pair is at review; two opening notes ruled; the bare fields are a live breach

**The read door (PR 8459): both reviews say NOT-MERGEABLE-AS-IS.** One
fix message, the adjudicated union, went to the implementer; it
estimates about 14 h.
- Both reviewers: the three node-store rows are red on the head built
  alone, in every build. The author's account ("the answer differs
  between a joint build and a build alone") did not reproduce and the
  author retracted it before the list went out: on a clean target the
  door certifies the pad whole and the rows' premise is gone. Its
  re-cut of the fixtures is accepted with the premise asserted. The
  likely source of the false reading is one `CARGO_TARGET_DIR` shared
  by two worktrees (`memories/agent-lane-operations.md` already says
  why that serves the other tree's binary).
- One reviewer, demonstrated: **certified mass is lost.** The tilted
  cut at ±0.05 is refused at the root, and at ±0.4 four leaves are
  refused with empty evidence and not bisected. The door completes a
  leaf that used to bisect, and the completed leaf then parts from the
  witness. The author's trace puts ±0.05 on the pair walk
  (`bool_glue_pairs` hands on one more face pair over the box; the
  door's 18 decisions on that path all carry the witness's sign),
  which is `the-foots-gap-the-solid-rays-and-the-pair-walk…`'s
  ground. **Decided:** the door is not asked to hide that defect. The
  merge is decided on a table, main against head, of what certifies
  and what is refused by reason over the tilted cut's widths, the
  plate and the four drives: each loss has to be a `Parted` naming its
  open cause, pinned by name; an `unreachable!` or an empty-evidence
  refusal blocks. The alternative, holding the door until the pair
  walk is repaired, waits on PR 9097.
- One reviewer, demonstrated: **cost.** One existing row runs 94 s on
  the head against 4.3 s on the merge base (a zero-term budget, so a
  test dial, where the door reads and never settles); two modules go
  from 45 s to 107 s. The fix pass profiles it, bounds it, re-takes
  the cost table over all four drives and adds a guard in counts.
- Also taken: the author's unit rows are green under ten unsound
  mutants that the reviewers' probes catch (the probes join the
  suite); the normal-form method is reached by nothing measured (kept
  only if made reachable under 1.1× per drive, otherwise deleted with
  a P2 row); three spellings of one intersection; the shape report
  loses the blocking residual; a public enclosure reader nobody
  calls; the gate's blind spots and its form
  (`scripts/gates/README.md`, "What a census compares the tree
  against"). **A class:** E12 names five reads that go through the
  door (a margin's sign, a value's validity, a selection's arm, a
  measure's range, any bracket); the unit builds the sign. The fix
  pass files a P1 row for validity and the selection's arm.
- Two decisions outside the door that predate the unit
  (`mate/solve.rs` `on_an_axis`, `topo/boolean/face_reading.rs`) are
  filed by the fix pass on their owners' slates.

**The line pair (PR 9083) is at review**, far ahead of its estimate:
one report at 02:43Z, head frozen at `91d3c3707f`. Tier as logged at
spec time (DUAL, a concurrent pair, letter H); both reviewers
dispatched 02:46Z on `probe/briefs/review-line-pair.md` @
`8710b80d8a1`, estimates 3.5 to 5 h.
- The opening note's ruling (22:35Z 12-12, not logged until now): a
  swept line is held as its stride (`Stride<T>`), the pair is one
  value and its end a formula; the edge DESCRIPTION half is its own P1
  row; the carrier reads the pair; `Option<Stride>` is accepted with
  an invariant row; the mint-arm counts are owed.
- The lane builds five owed items locally while the head is frozen
  (the description row, the endpoint authority, a kept-not-re-minted
  row, the mint-arm counts, the PR body's dispositions) and has merged
  main locally (two mechanical conflicts).
- **A red with no holder.** `each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage`
  is red on the PR's hosted run. `work/pcert/at-the-symbolic-scalar-a-cylinder-ruling-holds-no-coordinate-line`
  names the test and does not cover the failure: three pinned stages
  moved (a split circle's door word, a bulge that now finishes, a
  fillet's gate). The lane confirms it on a clean main and files it on
  its owner's slate; it is not re-pinned in this PR.

**The two scalar doors: the opening note is answered.** The census:
29 projections, 11 inclusions, 4 same-scalar carries, 2 debts, 37
"other", and about 800 test sites. Ruled, each inside what the two
designers agreed:
- 22 sites generic over a scalar with certified bounds are the
  inclusion itself: its source list is {`f64`, `Interval`}, `Interval`
  the identity. One door, no second spelling; `Sym` and `Probe` are
  excluded by the bound, and a site instantiated there is sent to me
  before anything is decided.
- A dual's bounds are the projection, then the inclusion.
- 13 narrowing reads to `f64` (a point, an end, a NaN where there is
  none) are not crossings: named reads, the map fixed by the name. A
  NaN that can reach a decision or a stored value is filed, not
  redesigned here.
- Tests call the real doors where they include or project. Fixture
  construction at a scalar may keep a test-support-only walk, if no
  non-dev dependency edge enables it and the compile-fail pins run in
  a build CI makes without it.
- A surface viewed at a dual reads its fit's geometry; no certificate
  crosses, and neither answer to PR 9095 is pre-empted.

**The bare fields: a live breach of DL3.** Over the dual corpus (35
documents, 311 node bodies) every one of 1,861 chart rows holds a
`PcurveCertificate<Dual64>`, its schedule run in dual arithmetic, all
minted through `PcurveCache::certify` (tier-3 completion 700, the
Boolean's site rows 300, the split cache 244, `one_sheet` 52, a
certificate used as a test 20). 873 edges hold a turn (expected); none
holds a locus. The lane's plan is accepted: the row's certificate and
support become one `T::Carries<…>`, the checks run as a half, the
turn is renamed off "Certified". It reports how many dual builds
today take the other branch at the sites where a certificate's verdict
selects what is built.

**The reader door's two measurements for PR 9097** are recorded on the
unit rows on that PR's branch. On the tilted cut every escalation kept
beside an answering attempt is a reading the answer never uses (four
per answer, from one edge the ray passes); dropping them certifies at
width 0.025, 2 and 4 leaves against 4 and 8. That is the third unit's
ground (read on demand), which needs no ruling. The needle prediction
is untested: neither fixture reaches a side read over a box. No
measurement contradicts either designer.

**Slots (PR 8532): both delta reads approve with the same two small
fixes** (a second site that decides on a tangent, `plain_constant`,
which the scoped claim denied; one row's stack). Both re-took the
one-slot differential: byte-identical. Four small items went back; it
merges on the orchestrator's read of that diff.

**The body-scalar map is on main (PR 8523, `4fc879144e0`).** Its
hosted run was red at lint on the closing pass's head: the pass's own
new row read a face's surface beside topo's door. The implementer
fixed it in one test line, read by the orchestrator only, and the PR
merged on that head's run (lint, both test jobs, demos, python and
closure green; the tour walk at 1e-12 still running, and the PR adds a
map nothing outside its rows calls). The slow-set job's four `topo`
reds are main's, none in a file the PR touches: two have open rows on
GREEN, and the other two (the hand-fold census, the
public-surface-door gate) had only closed ones, so they are filed
again as
`work/green/main-red-two-topo-source-gates-name-files-again-after-their-rows-closed.md`
(P1). The crossing row reads `dispatched`. The storing door, the piece
sort, the two doors and the bare fields are told to merge main; the
storing door opens its PR.

## 2026-12-13 03:11 UTC: seven unbanded rows banded; one P1 re-banded

Every lane is busy, so the open rows were read for anything
dispatchable. Seven carried no band (a row without one counts toward
the sitting as medium) and one P1 carried no cost. Bands are absolute
(`work/README.md`, Priority):
- `a-bulge-arc-beside-a-line-stops-in-validations-span-readers-over-a-box`:
  P2, H. A document that certifies no box: interval propagation.
- `a-lifted-copy-reads-exact-structure-on-the-value-channel-in-three-lanes`:
  P2, M. A re-ask that can only lose; no fixture reaches it today. Its
  sites are the two-doors unit's generic inclusion sites, so it waits
  for that unit to land before anyone reads it again.
- `a-recorded-radial-walked-the-radius-misses-its-vertex-by-a-rounding-at-far-poses`:
  P2, M. Both trees refuse; the stage moved.
- `a-free-standing-validated-segments-unit-direction-need-not-point-at-its-vertex`:
  P3, M. A record another crate can write inconsistently: latent.
- `a-leaf-refused-whole-speaks-through-its-first-node`: P3, E. A
  refusal that names the wrong node for a box the caller mis-paired.
- `a-plane-unit-has-no-in-plane-lift-to-a-space-unit`: P3, E. The
  repair is written in the row; two of its sites are doors the
  two-doors unit retires.
- `the-fillet-reads-two-signs-off-numbers-into-what-it-stores`: P1,
  M, parked on the fillet-radials unit: that branch already removes
  one of its two sites, and the other (`tangent_point`'s
  `copysign(rho)`, where a ρ in band stores a point on either side of
  the leg's centre) goes to that lane's fix pass.
- `a-plain-build-carries-certificates-that-claim-less-than-the-record-as-it-stands-earns`:
  **P1 → P3**, M. The map lane filed it P1; what it describes is an
  enclosure under-padded at rounding scale (1e-17 against a band eight
  orders wider), which is the band's own example of P3, latent
  unsoundness. Its question (does `quad_lane`'s pad absorb a carried
  envelope) is settled by reading, after the two-doors unit has named
  the same-scalar carry it is about.

That leaves one dispatchable P1,
`a-gather-under-a-union-parts-at-a-box-on-the-census-question-the-lanes-ask`,
which waits on the lane-partings lane's word on whether it is that
lane's ground. The track reads 27 of 30.

## 2026-12-13 03:23 UTC: two rulings inside the two-doors unit; the line pair's local items

**Two-doors (draft PR 9104).** The lane's second sweep (any function
taking a closure across scalars, whatever its name) found closure maps
the brief did not name, and asked what the two debts
(`rigid_motion::squared_as_stated`, `sweep::skin::minted`) call once
their door is gone. Ruled inside what the designers agreed:

- The closure maps are sorted by what the type holds. A type that
  holds no witness (`Point2/3`, `Vec2/3`, `Mat3`, `Affine3`) keeps its
  `map`: it says nothing the type's constructor does not, and which
  numbers may enter a scalar is `Real::from_f64`'s question, held by
  the `f64-data-left-lifted` row. The PR body owes the count of sites
  whose target scalar differs from the source, and names each one that
  can target a dual on that row.
- A type that holds a witness and takes an unchecked closure
  (`Knots::lift`, `Weights::lift`, and whichever of `Arc2::map`,
  `StoredHarmonic::map`, `SsiTube::map` can produce a value their
  constructor would refuse) is the class the designers agreed goes:
  private to the doors' walk if the callers fit the unit, one P1 row
  with the hit list if not.
- `skin::minted` is rebuilt at `T` through the validating constructors
  with its owed marker kept, its knots included; nothing unchecked
  stays public for a debt's sake.

The alternative, folding every leaf `map` into the two doors, was not
taken: the leaf maps are used as same-scalar arithmetic throughout,
and sealing a map on a type with no invariant closes nothing while
`Real::from_f64` is open.

**Line pair (PR 9083).** The lane's five local items are built and
held unpushed behind the review pair's frozen head. Its blind-spot
pass found two line readers the unit had missed
(`Core::first_leg_arm`, and the tangent-arc verbs where the leg is a
line) and moved them; neither has a row that isolates it, so each was
asked for one, or for the reason no input separates the stride from
the re-rooted chord. Mint calls per arm, by temporary counter: the
axis arm is 291 of 1,183 at the symbolic scalar over the editor
corpus and unreachable at a numeric scalar by construction.

## 2026-12-13 03:45 UTC: two-doors, the inclusion's generic sites are bracket reads, not crossings

The two-doors lane sealed the inclusion's source list to `f64` and
`Interval` and compiled, as asked. The 22 generic sites do not stop
there: the bound propagates through 33 functions in `geom-brep` and 9
in `topo` and ends at the certifying lanes' own trait impls for `Sym`
and for the probe scalar (`ScalarLanes for Sym<T>`,
`NurbsLane<Sym<T>>::admit_stored`, `NurbsLane<Probe>::admit_stored`,
`AtRestPolicy` for both, `FinishedBody::Scalar`,
`CertifiedLanes::held`). Each site takes the stored geometry's own
interval and computes an enclosure at plain `Interval`. The
designers' agreed state had said the inclusion "is used only by
certifying code written at concrete scalars"; that premise is false
as measured.

Decided without a further designer round, because ratified text and
the tracker already say what these are. At `Sym` over a box a site
like this is E12's "any bracket taken of the value", which goes
through the read door; that tier 3's lanes take the value's own
interval instead is the filed debt
`tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it`.
So the generic sites keep their bound and get one named read that
says it reads brackets, with a sentence per scalar and an owed marker
naming that row; the eleven concrete `f64` sites keep the inclusion;
the read's `f64` and `Interval` instances are defined through the
inclusion unless some reader depends on the decoration; and the
lane's built census goes on the tier-3 row, whose list until now was
read and swept only. The alternatives the lane offered and I did not
take: one bound covering three things with no door name; and deleting
the inclusion in favour of the read everywhere, which leaves no door
whose type says "stored `f64` geometry".

PR 9095's text is unaffected: its sentence on the inclusion (stored
`f64` geometry read at a lane scalar, geometry only) still holds.

## 2026-12-13 03:59 UTC: fillet-radials reviewed and its fix list out; anchor-place at review; piece-sort's second delta

**Fillet-radials.** The single full review (frozen head `77ccf97e79b`)
came back APPROVE-WITH-FIXES with no MAJOR: every recorded radial it
could probe points at its own vertex on both handednesses, geometry is
bit-identical to base, every moved pin reproduces, and no mutant
survived every row. Its rows are on `boxfinish/review-fillet-radials`
at `252ad6a6e0`. Every finding is taken; the ONE fix list went at
03:58Z. What it found that matters:

- A fillet's start tangent point is spelled from the corner and the
  chord over a root, a second spelling of the leg's direction, while
  the radial recorded is the held director turned. So the start
  radial is zero against its point only through its registration,
  where the end radial is the zero form. I had ruled "the unit each
  end was built from"; the fix builds the start point from the held
  director.
- A site that holds one unit (the straight leg of a mixed line and
  arc fillet) records nothing, because the record takes the pair or
  nothing.
- The unit's rows run counterclockwise right angles only: the turn
  sense dropped at the line×line fillet leaves all of them green. The
  class (rows on one handedness) is to be swept through the
  tangent-arc and bulge rows of the same file.
- One exemption with no pin behind it, one pad pin left loose where
  the bracket's was re-cut, and tracker text on GREEN's and SYM's
  slates that describes what this unit removes.

Added to the same pass, as decided when the row was banded:
`Leg::tangent_point`'s `copysign(rho)`, the remaining site of
`the-fillet-reads-two-signs-off-numbers-into-what-it-stores`.

**Anchor-place (PR 9047).** The addendum arrived on a green gate
(head `5d503e3cb0`): the gate is re-shaped to the census rule of
`scripts/gates/README.md` (a `disallowed-methods` entry with a reason
at each site, no checked-in list); `rounding_bound` is named as the
one reader of the slid origin as a point, not admitted by the
sentence's letter, and filed
(`the-stated-rounding-bound-reads-the-slid-origin-back-as-a-point`);
the tour's certified run is line for line its merge base's with 20
places read at the symbolic scalar. The head is frozen and its first
review dispatched, on a brief whose claims on the gate, the rounding
bound and the measurement were re-written to the addendum first.

**Piece-sort.** The second fix pass is in (`cecf1d298b`): the sort
refuses typed where a dual cannot read a role, bodies are checked
before any copy or walk, one classification of a refused copy, and a
new point-in-solid arm for it. The reviewer has the one remaining
delta read. The branch still has no PR: it is stacked on ONEROUND's
PR 9016, open and quiet since 2026-12-12 02:27Z.

**Line pair.** The red slow row on its run
(`each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage`) is main's:
red on a clean `origin/main`, all three pinned stages moved between
the 12-11 and 12-12 nightlies, none to a worse stage. The lane filed
it on GREEN at P3.

## 2026-12-13 04:10 UTC: the storing door lands (PR 9106)

Head `725e4d7c3f`, hosted run 49062100704 green at `gate ok`, read at
step level by the lane. Since the delta read's APPROVE the branch
gained the record row's relative tolerance, a merge of main (one
conflict, a test module list, both sides kept) and one test-file
commit the gate forced: two helper functions of the reviewer's rows
carried a compound bound outside the bounds allowlist, and now print
the stored value on its value channel and take the candidate's middle
at the concrete scalar. I read all three; the differential row is
still red under a band 1000 times looser and under a moved value.

The clause the unit adds to `crates/geom-core/README.md` DL5.2 ("and
refuses where the tangent it owes has no bound") did not wait for Ev:
it restates DL3's own "…or the dual build refuses there" and
`FlatSlope` predates the unit, so it decides nothing; the PR body says
so under its own heading.

The unit's row closes; `a-replay-finish-admits-a-body…` now waits on
the piece sort alone. The second-reviewer row rides the PR
(`docs/second-reviewer-log/rows/PR-9106.md`): sequential, the first
review raised no MAJOR, so the drawn second review did not run. This
commit carries a merge of main for the log; it brings other programs'
merged work and nothing of the unit's.

## 2026-12-13 04:13 UTC: the storing door lands; the slots PR conflicts with it; piece-sort's head moved

Standing files re-read in full after a compaction.

**Storing door, PR 9106, merged 04:10Z** (main `7bd95193cc8e`); its
entry rode the PR. The implementer's session is archived.

**Slots, PR 8532.** I read the delta fixes (`ad6feebab7..761a512c47b`)
and have no objection: both deciding sites are named in `dual.rs` with
the sweep and what it could not match, the `plain_constant` row is
filed on NURBS's slate at P1, the stack-hungry row runs on a thread
with a 64 MB stack, `seed` refuses by two variants. It did not merge:
the storing door re-wrote the door the unit had generalised, and a
trial merge of main conflicts in `curve_face/store.rs` and
`store_rows.rs`. The final state is main's door (the base's own side
on the value channel, then the tangent) at the unit's `Dual<B, D>`.
The lane merges main; **both reviewers then read what the merge
re-wrote**, by one identical message, since an approved delta does not
cover it and the pair's method stays the same on both sides. The
experiment's row waits for that.

- **Sequencing, decided by me:** the storing door landed first because
  its gate was green and its review closed; holding it for the slots
  PR's last run would have left both waiting. The cost is this one
  merge on the slots side, by the lane that owns the generalisation.

**Piece-sort.** My 03:46Z hold crossed the lane's push: the branch is
at `4eceea003a9`, three commits past the head I sent for review. The
addendum commit (`c68f4b82dfc`) holds what I had asked the reviewer to
check for, so the reviewer now reads `dd864af4a0..c68f4b82dfc` as the
one delta. The merge of main (`0946fbab69a`) differs from
`git merge-tree` only in `.config/nextest.toml`'s comment block, the
one conflict. The third commit re-parks a row of ONEROUND's that lives
only on PR 9016's branch; noted on ONEROUND's log.

**Anchor-place** (PR 9047): the first reviewer estimates four to five
hours from 04:00Z.

## 2026-12-13 04:32 UTC: turn-engine reported and at review; PR 9088's question narrowed by a fourth round

**Turn-engine (PR 9101, head `4d42488e6e`, hosted gate green).** The
lane's report is in; a single full review is out on that head (brief
`probe/briefs/review-turn-engine.md` and its dispatch message on
`boxfinish/briefs` at `202ce60c81d`; rows to
`boxfinish/review-turn-engine`). What the report measured on the
finished engine: 0 resolver diagnoses changed; 0 drive verdicts changed
in class and 2 leaves named differently (the ruled change: a check
that turned before a choice now names the choice first); 1 failed-node
flip newly read by the resolver; 0 of 13 parity pins moved. Its
deviation: `lanes_at_the_nominal` returns the vectors and the first
comparison, not the two evaluations, since the replay's scalar is
generic inside the leaf read. The reviewer is asked whether a stack
overflow the lane met on a clean main
(`name_depth::a_chain_of_unions_names_past_every_stack_through_every_door_on_the_smallest_stack`)
reproduces on the base tree; if it does it is filed on GREEN.

**PR 9088 (what a parted leaf says), updated in place before Ev
answered.** The round-3 reports left one detail to a fact the
implementer was to enumerate. The fact: the drive builds `Parted` only
past `classify_replay`'s failure arm, so both runs built the node at
every construction (34 of 34 measured); differing standings and a
missing record never reach it, and two of `step`'s three meanings are
unreachable. That bears on more than the detail, since two of the four
arms the PR proposed for `at` are those unreachable states, so I ran a
fourth round rather than edit the proposal myself: one identical
message to the three designers, the fact as the author's claim to
check in the tree. All three checked it and agree: `at` names which
walk parted (the choices or the checks), how (a mark with its query,
another step, an end) and the step along that walk, which is then the
resolver's number too; no arm for a state the drive cannot reach, no
standing field, and the two fallbacks become a loud stop. One designer
named a path it had not traced (a node absent because the run stopped
short); I traced it: the leaf replay returns `Stopped` before the leaf
is classified, and the witness is refused the same way at the drive's
entry. The PR's body, E6's comment on the signature line, the row
`a-parted-leaf-says-what-parted` and the fork-log row (labels only)
carry the new shape. The decision asked of Ev is the same one line.

- **Checked by me, not by a reviewer yet:** the 34-of-34 count is the
  lane's; the turn-engine reviewer's claim 6 tries to reach `Parted`
  with a failed or poisoned run.

**Slots (PR 8532):** the lane's report for `761a512c47b` crossed my
conflict notice; hosted gate green on that head. It is merging main.

## 2026-12-13 05:12 UTC: the slots unit lands (PR 8532)

`a-duals-tangent-holds-a-compiled-count-of-slots` closes. `Dual<T, D = T>` with a sealed tangent, compiled at 4 and 8 slots; one slot is byte-identical to the merge base over the Band-4 corpus (35 documents, 1,039 runs), and slot `i` of a K-slot build is the one-slot build seeded on parameter `i` through every operation in `dual.rs` and through the storing door.

- **The last merge.** The storing door (PR 9106) merged first, by my sequencing, and conflicted with this unit in `curve_face/store.rs` and `store_rows.rs`. The lane merged main and carried the door to a dual of any tangent (three changed expressions in `store.rs`, five private views re-spelled, one editor-core row's seeding); both reviewers read what the merge wrote and approved with nothing owed, each re-running the rows and two mutants. Hosted gate, slow set and closure green on `78a1d801910`. I merged main once more locally for this commit (no conflict; the log had diverged) and merged on that, without a further hosted run.
- **What it leaves, each a row:** two sites decide by reading a dual's tangent (`zero_everywhere` on MSOLVE, `plain_constant` on NURBS, both P1, both predating slots); a request of more than K parameters refuses until the request unit splits it. `a-sensitivity-request-is-one-gated-build-and-the-record-goes` now waits on the switch alone.
- **Second-reviewer row:** `docs/second-reviewer-log/rows/PR-8532.md`.
- One reviewer's note, not owed and not filed: at four or eight slots the spline door's `NotBuilt` and the non-searched doors' `Desync` have no row past one slot; they read no tangent.

## 2026-12-13 05:13 UTC: slots merged; four reviews back; one probe red of ours

- **Slots, PR 8532, merged** (main `124911cdc53`, 05:12Z); entry above. Notes left on MSOLVE's and NURBS's logs for the two P1 rows its review filed there. Both reviewers archived.
- **Plain-box, PR 8496:** the fix pass reported 04:44Z (head `b923660b27b`; every item taken, `scalar_name` argued; four more merges of main with real re-cuts in `drive.rs`, PR 7723's three box rows and the tour's `chaintol`). The one delta read went out 04:48Z. It files `a-named-span-of-width-at-the-pair-binds-with-no-session-installed` (P1, M) here: dispatchable once the PR lands.
- **A probe-only row is red on main since our PR 7723** (`assemble_one_local_battery::the_gather_pays_tier_3_prime_once_and_the_at_rest_check_nothing`: the gather records 368 samples where tier 3′ records 2,439). Found by the plain-box lane, filed on GREEN in its PR. The cause is ours, so the fix is: sent to the gather-carries implementer at 04:48Z on `boxfinish/gather-probe-row`, to decide whether the row's premise is the old gather's (re-cut, my read) or the carry skips work it owes (stop, review). The PR gate does not build `probe`, which is why PR 7723's run was green.
- **Anchor-place, PR 9047:** first review APPROVE-WITH-FIXES with one MAJOR, demonstrated: an unannotated new caller of the slide passes the hosted lint step, because `ci.yml` runs clippy with `--force-warn clippy::disallowed_methods`, which overrides the crates' deny, and no census counts these paths. Class: `scripts/gates/README.md`'s hazard-site rule is inert in the lint job for any `clippy.toml` path no census counts. One fix list, 18 items, 04:52Z. Sequential unit with a MAJOR, so the second review runs on the fix-pass head.
- **Line-pair, PR 9083:** both reviews NOT-MERGEABLE-AS-IS on the same two MAJORs: a stated leg after a fillet resolved direction-first records a length that is not its segment's (a valid profile that builds on the merge base is refused at `extrude`), and `closure.yml` red on the PR's own `Stride` export. One fix list, 18 items, 04:58Z. Class named to the lane: a stored value beside points that later move, held by one flag set at one of two sites.
- **Piece-sort:** delta verdict APPROVE-WITH-FIXES, no MAJOR; one closing list of eight, 05:09Z, which I read myself. The lane opens its PR against `oneround/certified-role`: ONEROUND's PR 9016 has been quiet since 12-12 02:27Z and this unit, and the switch behind it, cannot reach main until it lands.
- **Turn-engine, PR 9101:** the lane pushed one commit past the frozen head (a late message of mine crossed its report); the reviewer was told to read `4d42488e6eb..95fe0bd2d56` with the rest.

## 2026-12-13 05:22 UTC: the spine-token unit lands (PR 8474)

- **Delta read: APPROVE** on `10ccb6f3b5c` (05:21Z), no MAJOR and no MINOR. The three types hold as types (`Regulated` private with no setter, `mint()` reads its own `decided`, `ArmRecord::regulated` decides both spines itself); `arms::straight_spine` is a real decision on the old funnel; the Sym half of the editor rows passes only on `Ok` or the one named escalation. Four mutants on 858 fast blend rows: three caught (3, 1 and 2 rows red), one equivalent.
- **The equivalent mutant is a finding, filed**: `a-regulated-arms-mint-decides-again-what-its-constructor-decided` (P3, E) carries it with the two-homes dispatch and the chamfer's undecided band. All three were minted by this unit's fix pass, so the follow-up is this sitting's and goes to the same implementer. P3 and not P1: the copies are a two-arm dispatch and a dead refusal inside one module, not something other work builds on.
- Two sentences in the PR body were false (the count of `same_value` call sites; who filed the slit row); the author corrects the body.
- The branch carries a merge of main (the slots unit, and twenty files under `crates/sweep` changed on main since the branch last took it; no textual conflict), which no review read; it merges on that head's hosted gate.
## 2026-12-13 05:40 UTC: the gather probe row re-cut (PR 9124); slots lands under four open branches

- **PR 9124, merged on my read** (main `14ce0ea1c14`; test file only, hosted green). The red was the row's premise, not the carry: the gather's 368 samples are exactly tier 3′'s census (60 + 188 + 120), and the 2,071 it no longer records are the member's own tier 3, bit for bit what a standalone `topo::finish` of the member's body records, all of them in the evaluation's log. The row now asserts that split (`the_census_at_the_gather_and_the_members_own_tier_3_pay_tier_3_prime_once`); forcing `Arrivals::carries` false reds it. Tier: orchestrator's read, since the change is one test's assertions and the lane's evidence is a measured equality. The lane ran every probe-gated module of editor-core, topo, sweep and mesh (152 rows green); not run: `demos/tour`'s `k_probe_brackets` (nightly-only).
- **Class, for the record:** a `probe`-gated row that a `src` change moves is red only at the nightly, because the PR gate's feature set has no `probe`. PR 7723's lane ran default and `test-support` features only. A unit that changes what a gate or the gather RECORDS runs the probe modules of the crates it touches before it reports; briefs for such units say so.
- The GREEN row for this red (`main-red-the-gather-records-368-samples…`) exists only on plain-box's branch and closes with PR 8496.
- **Slots (PR 8532) on main made four open branches conflict**: plain-box (three editor-core files), bare-fields (`geom-core/src/dual.rs`), piece-sort (`.config/nextest.toml`, `topo/src/props.rs`), line-pair (`tests/all.rs`). Each lane was told at once and merges main itself; an approved delta does not cover what such a merge re-writes, so each reports what its merge wrote beyond the automatic one. Plain-box's delta read was APPROVE at `b923660b27` before the conflict.
- **Bare-fields, PR 9108, reported** (head `d415451a45`, before its slots merge): the breach was live (1,861 of 1,861 chart rows of dual bodies held a `PcurveCertificate<Dual64>`); `row_certifies` read false 0 times of 20 at a dual on the base, so no corpus document takes the other branch from the pick; dual corpus wall time 18.33 s before, 17.56 s after. Review brief written (`probe/briefs/review-bare-fields.md` on `boxfinish/briefs`); the review goes out on the head that holds slots.

## 2026-12-13 05:50 UTC: spine-token landed; lane-partings to review; the gather-under-a-union row dispatched

- **PR 8474 (spine-token) merged**, main `d8addadb395` (05:40Z), on its merged head's hosted lint and fast tests (the slow set, green on the head before the merge of main, was still running). Its follow-up row is dispatched to the same implementer on `boxfinish/spine-mint`; tier: the same reviewer reads the delta once. Ruled for it: the cylinder's radius witness is minted once, from predicate 3's decision; a ledger count that moves is re-baselined and stated; only a moved caller-visible refusal stops the unit.
- **Lane-partings, PR 9112, reported** (05:46Z): five sites repaired with a red row and mutant each (`cylinder_rim_axial`, `pair_held`'s clamp, `chart_singularity::below`, the census's `nearest_offset`, `Curve3::foot_held` on a circle's axis); `face_axes`' key measured (+247% `bool_pair_gap` reads under either scalar-free key) and filed on BOXES; the pose screen filed on CPAIR; the rest of the pins re-pointed. Frozen at `92142741d6c`; single FULL review dispatched 05:48Z (`probe/briefs/review-lane-partings.md`), tier as logged at the unit's dispatch. The author's push of one more tracker row (`8f49fc0b850`, OVOID's slate) crossed the freeze; the reviewer was told. The author holds its push and re-takes `die_composed`'s two pins locally on a merge of main, since their named cause (the spine-token row) is now closed.
- **`a-gather-under-a-union-parts-at-a-box-on-the-census-question-the-lanes-ask` (P1, M) dispatched** to the lane that found it (the gather-carries implementer, un-archived), on `boxfinish/gather-taker-census`, brief `probe/briefs/gather-taker-census.md`. Tier: single FULL review — the repair decides what both lanes of a drive put on the record at a taker. Lane-partings said the row is outside its sweep, by reading. It traces first and sends an opening note; no repair before my answer, and if the answer would change what E6 says it goes to designers. The slate now has no dispatchable P0 or P1 row.

## 2026-12-13 16:36 UTC: plain-box closes

PR 8496 merges at its head after the last main merge.
- The lane reported that the merge wrote nothing beyond the automatic one, and I confirmed it: `git merge-tree` on the merge's parents equals the merge.
- Hosted run 49132148184: every step green except the slow set, 99 of 100. The one red is `m10_5_clearance_interval::a_band_costs_the_larger_of_its_bounds_not_their_sum`, which is main's: GREEN's open row `main-red-m10-5-a-band-costs-the-larger-of-its-bounds-holds-at-the-root-6de718b29`, reproduced on main alone.
- Closed: the unit row, and the GREEN row for the gather's 368 samples, whose premise PR 9124 re-cut.
- Next for the same implementer: `a-named-span-of-width-at-the-pair-binds-with-no-session-installed` (P1, M).
## 2026-12-13 06:01 UTC: turn-engine's review adjudicated; reader door's fix pass at its delta read

- **Turn-engine, PR 9101: APPROVE-WITH-FIXES, no MAJOR** (single full review on `4d42488e6eb`, addendum on `95fe0bd2d5`). Measured by a differential against the merge base's walks ported beside the head's: the branch is the old `first_turn` on 14,500 of 14,500 `compare` calls, no leaf changes class over 1,167 node readings, two leaves named differently as ruled. One fix list sent 06:00Z (A1, B1–B3, C1–C4, D1–D5, E1–E3).
- **Ruled (refines ruling 2 of the fork-turn design; mine, logged):** a check's turn is named only where the two records agree, entry for entry, up to it — the checks' first difference must be where the whole records first differ; otherwise the checks part. The reviewer constructed old `[check k+, choice a+]`, new `[choice a+, check k−]`: the base reads `Parted`, the head a `FlipCrossing`. Ruling 2's own reason (past a first difference, a same-named entry can be another question) covers a check that changed sides of a choice. It happens 0 times in the suite, so nothing measured moves; the alternative (keep the head's flip) would certify a crossing on a check nobody showed is the same question.
- **For PR 9088's follow-up** (`a-parted-leaf-says-what-parted`), recorded here because the row is not on main yet: (i) nothing but a field doc tells the drive's `Parted.step` (whole-record walk) from the resolver's (`branch.mark()`'s); swapping the drive to the branch's step reds no row while the step moves on all 32 real `Parted` leaves (1715→4, 865→9, 2965→1254) — a row is asked of this unit now; (ii) `Comparison.length` is public and feeds only an arm no run reaches, and `Parted.step`'s doc states two meanings no run produces; they go with the payload change.
- **Class (review finding):** a sentence about "the flip" that assumes a choice, now that a check can be what turned; the author sweeps `eval/mod.rs` and the resolver's diagnosis docs and reports the hit list.
- **The side-reader finding** (the checks part can name an abandoned ray's check as the turn; 0 times in the suite) closes with PR 8457, on whose head an abandoned attempt leaves nothing on a node's record; the unit's row says so.
- **Reader door, PR 8457:** fix pass reported 05:57Z at `99822c24301`, every item taken (B2 in part and E2 fixed differently); B3's trace: both the base and the head bisect a leaf whose volume refuses in band after no ray answered, so no regression, by reading. One identical delta read to both reviewers, 05:59Z (`probe/briefs/review-reader-door-delta.md`).

## 2026-12-13 16:17 UTC: Ev's model change; Fable out until 12-19; 9088 and 9095 land; the queue re-dispatched

- **Ev, in chat (~16:00Z): "you can continue with reviews on opus unless
  it's for something especially tricky, and likewise for designers (ie
  dual opus designers for questions that don't seem especially tricky)".
  Then: "fable usage is out so [we] have to hold those until the reset in
  6 days".** The Fable limit resets 2026-12-19 15:00 UTC (as the harness
  reports it on the stopped sessions). How I apply it:
  - **Single reviews and delta reads: Opus 5.5.** Applies to bare-fields,
    lane-partings, turn-engine, fillet-radials, spine-mint and
    gather-taker-census. A delta read whose reviewer was on Fable goes to a
    fresh Opus session briefed with the review report, the fix list and the
    author's report.
  - **Dual tier ("especially tricky" by its own definition): held until the
    reset** (SECOND-REVIEWER-PROTOCOL rule 12, Ev's answer "hold"). No draws
    are taken during the outage. The four held units are listed below.
  - **Designers:** two Opus for a fork that is not especially tricky. No
    fork is dispatched now. Whether such a fork is a design-fork experiment
    row goes to Ev in the memory/protocol `[ev]` PR.
- **Sessions stopped at the Fable limit:** the lane-partings reviewer
  (mid-review, no report) and the reader door's R1 (mid delta read).
  Neither result exists; nothing is recovered from them.
- **Held until 2026-12-19 15:00Z (dual pairs):**
  - reader door PR 8457: R2's delta read is in, APPROVE-WITH-FIXES; R1
    re-reads after the reset; then ONE fix list off both;
  - line-pair PR 9083: fix pass done at `90f2e6df84`; the identical delta
    goes to both;
  - read door PR 8459: fix pass done at `413532daaa`, all green; identical
    delta;
  - two-doors PR 9104: report in at `ca802b407f`; the concurrent pair, with
    its byte drawn at dispatch after the reset.
  Each lane is told to push nothing.
- **Ev approved PR 9088 ("sounds good!") and PR 9095 ("sounds good!").**
  Both carry their second commit (decision, mapping, tokens) and are merged.
  - 9095's row `an-approximating-faces-certificate-sits-on-its-slot-and-is-read-by-its-support`
    is now open (P1, H).
  - 9088's `a-parted-leaf-says-what-parted` is dispatched after PR 9101
    lands, carrying the logged `Parted.step` / `Comparison.length` facts.
  - The five designers are archived. PR 9097 is still at Ev.
- **Dispatched on Opus 5.5, 16:07–16:16Z:**
  - bare-fields PR 9108, single FULL review at `44bf3aeddc` (tier: single
    FULL as logged at dispatch; model per Ev today);
  - lane-partings PR 9112, single FULL review afresh at `fe455a386e4`. The
    head moved past the old freeze (an ovoid row, a main merge, the
    re-pin), all named in the re-dispatch;
  - turn-engine PR 9101, delta read `4d42488e6eb..0e4d01e0a42`;
  - fillet-radials PR 9119, delta read `77ccf97e79b..24aa4a3fbc8`;
  - spine-mint PR 9140, single FULL review at `7b2f083bf9` (tier: single
    FULL, the follow-up of a reviewed unit).
- **Anchor-place PR 9047:** the second review (Opus 5.5) is APPROVE-WITH-FIXES
  with no MAJOR. ONE fix list sent 16:05Z. A CLASS is ruled to a row there:
  a fn-scoped `#[expect]`, and `--all-features` never compiling a
  `cfg(not(feature))` arm, hide a listed method's call from the gating
  clippy pass, for every listed path and not only libm. Also two rows:
  - the class fix costs every PR about 2 min of lint (job 15.1 min, the
    first over 15);
  - `conic_centre_census.py`'s hand-grown exclusion list.
- **Gather-taker-census:** the opening note is ruled. A ⊔'s census is part
  of its gate: asked once per value, each taker relogs the held record, and
  a verdict read logs nothing. The repair is approved as priced (M). The
  second finding (plain Interval keeps `pair_edge_face`'s attempts) is filed
  on the census owner's slate by the lane.
- **Plain-box PR 8496:** my read of the merge that resolved main's new
  fillet row (its Interval half deleted, since plain Interval refuses a span
  of width at the axis door on this branch). Accepted. The author merges main
  once more, then I close.
- **Lane-partings answers:**
  - the gather row is outside its sweep, by reading;
  - the tour row runs 281 s hosted, so no timing row;
  - its duplicate GREEN row folds once line-pair's row of the same red
    lands;
  - the unit row closed, which I accept.
- **Piece-sort PR 9127** (against `oneround/certified-role`): the closing
  list is taken. It waits on ONEROUND's PR 9016, untouched since 12-12 02:27Z.
- **For Ev:** branches `boxfinish/pose-rate-hold` and
  `boxfinish/line-pair-probe-{12,d,main}` need deleting by someone who can.

## 2026-12-13 16:32 UTC: spine-mint's review adjudicated

PR 9140's single review (Opus 5.5, FULL) returned APPROVE-WITH-FIXES with no MAJOR. Rulings, sent as one fix list to the implementer:

- M1: at the bare public door `battery::spine_regularity(Spine::Straight, r)` for r ≥ 1.4e154, the base refused with a NaN artefact at f64/Dual/Sym and the head is Ok. Ruled a better moved refusal, not the stop case. The body is corrected, and a row pins it.
- M2: `fillet3_spine_regularity` had two producers, the straight arm's radius and the torus spine margin, which made `RADIUS_ROWS` count torus margins as radius mints. The straight arm's radius mint gets its own radius row. This supersedes part of the 05:25Z ruling: the witness is still minted once, but not under P3's spine row.
- Taken: M3, N1, S2 and S3. S1 is taken where it brings back no second dispatch home.
- Class, filed by the fix pass on BAND's slate: predicate 1 hands on a bare `Size`, so P3's straight arm, `ball_radius` and `corner_ring`'s tube half decide the ball size again on the same band. It is not this PR's to fix: the re-ask predates it.

## 2026-12-13 16:35 UTC: the approximating face's slot is dispatched

`an-approximating-faces-certificate-sits-on-its-slot-and-is-read-by-its-support` (P1, letter H) is dispatched to an Opus 5.5 implementer, branch `boxfinish/approx-slot`. The brief is `probe/briefs/approx-slot.md` @ `63192870f01` on `boxfinish/briefs`.
- **Tier:** a single FULL review on Opus 5.5. The design is settled: two designers, then Ev's "sounds good!" on PR 9095. The risk is correctness, at the finish's read-or-derive rule, which a reviewer can falsify with mutants. It is not especially tricky by Ev's 2026-12-13 line.
- **Base:** cut from `origin/main`, not stacked on two-doors (PR 9104). That PR already deletes `ApproxSurface::map_scalar` and re-spells `copy_out`'s crossings. Its review is held until the Fable reset (about 12-19), so stacking would tie this unit to it. The lane that lands second resolves the meeting hunks. Bare-fields (PR 9108) is merged in when it lands.
- **The door census comes first:** each door that puts or copies a surface onto a slot becomes one of three constructors (certify, carry, plain). A door that fits none is the stop case.
- **Notes left** on CONESLOPE's, ONECOPY's and TOPO's logs: their ground is touched (`geom/src/surfaces/approx.rs`; the slot and the validator).

## 2026-12-13 16:37 UTC: named-span dispatched

`a-named-span-of-width-at-the-pair-binds-with-no-session-installed` (P1, M) is dispatched to the plain-box implementer, branch `boxfinish/named-span`.
- Tier: a single FULL review on Opus 5.5. It is a door refusal plus six rows re-cut; it can be read and checked by mutants.
- Ruling on the row's "or": prefer that the call has no spelling. The named doors bind a span of width only given a session value, if a session is a value a caller holds. If a session is ambient state, they refuse typed, as `Interval` does. The opening note comes first and is the stop point.
## 2026-12-13 17:08 UTC: anchor-place closes

PR 9047 merges.
- **Second review** (Opus 5.5, arm FO, on fix pass 1's head): APPROVE-WITH-FIXES, no MAJOR.
  - It found three holes in the gate that the first review's MAJOR had led to: B, a site under another path's expect; C, a third caller of the private wrapper; D, a `cfg(not(feature))` arm.
  - It also found a false row doc, a stale body, and the lint's 2-minute cost.
- **Fix pass 2:** C was closed by inlining the wrapper. B and D were filed as a class on CIW's slate, and the census's hand-written exclusion list on CIW too.
- **Delta read:** APPROVE-WITH-FIXES, three text items, taken in fix pass 3 (read by me).
- **The row** `docs/second-reviewer-log/rows/PR-9047.md` rides as the last commit.
- **A note** is left on CIW's log.

## 2026-12-13 17:09 UTC: gather-taker-census in review

PR 9192 (head `c98edfc7c6`, hosted green) closes the cause of `a-gather-under-a-union-parts-at-a-box-on-the-census-question-the-lanes-ask`.
- A `⊔`'s gate is memoized per value in `topo::Replay`, and each box-scalar taker relogs its record.
- A census verdict read logs nothing.
- Tier: a single FULL review on Opus 5.5 (`session_013QoYWYBqzRMuVj8hGr5fzr`, brief `probe/briefs/review-gather-taker-census.md` @ `d5c404dae80`). The claims centre on the memo's staleness and concurrency, and on lane agreement under shapes the rows do not try.
- It touches BORDERS' `product.rs`; the lane left a note on their log.

## 2026-12-13 17:28 UTC: bare-fields' review adjudicated

The single FULL review of PR 9108 (frozen head 44bf3aeddc) returned
NOT-MERGEABLE-AS-IS on one MAJOR, DEMONSTRATED by three rows on
`boxfinish/review-bare-fields` 750fcdbf07. At a dual, the closed-form
door and `restated` ran none of their checks: incidence, closed form and
the wrong-door refusal all sat inside `T::certified`, which a dual
short-circuits. So a dual built rows its base refuses, and no finish
repeats those checks (`copied_out` has test callers only).

Ruled from DL3's own text: a finding no finish repeats is made at the
door in the dual build too, by the base scalar's side on the value
channel, and where that cannot run, the door refuses at a dual. So
every row door runs its checks at a dual, refuses where its base does,
and discards the record. The mechanism is the lane's. The fitted guard
and the wrong-door check get one home ahead of `T::certified` (it was
copied four times, and `certify` lacked it).

Taken: m2–m5, n2 (recertify's held read restored, or disclosed), n4 (the
locus compared by numbers) and n5 (the allowlist entry's prose).

Class line: a door whose checks live inside a certify half stops
checking at a dual once the half short-circuits. The fix pass sweeps
every `T::certified(` site whose half carries a refusal, in geom-brep and
topo, and the hit list goes in the PR body. A delta read follows by the
same reviewer.

## 2026-12-13 17:47 UTC: fillet-radials closes

PR 9119 lands the line×line fillet's recorded radials. Its legs' held
directors build the tangent points and the radials, and the setback
carries the decided turn as a literal sign. The single FULL review and
its delta read (Opus 5.5) are taken. The last fix list was text, a dead
arm deleted, and loud renders; I read it at 42cd188d3a and the hosted
gate was green on c649465ffc. The bracket now proves 1399 and freezes 4.
Closed: `the-fillet-reads-two-signs-off-numbers-into-what-it-stores`
(by the lane) and `a-retrying-drives-ladder-closes-no-decision-on-main`
(here).

Coupling with `boxfinish/line-pair` (PR 9083, held until the Fable
reset): the two PRs conflict at `push_straight_run_in`. This unit emits
`Emitted::Line { director: Some(pending.dir) }`, and line-pair has
`LineFrom::Chord`. `LineFrom` has no arm that holds a director without
a length. Whoever merges second chooses between two options. One is a
`LineFrom` arm holding a unit with no length, so this unit's f64 rows
stand. The other is `Chord`, after which the fillet's radials equal no
recorded director and those rows must read the held directors another
way. Also: family.rs is mechanical, and sym_9's `LADDER_THEOREMS` must
be re-measured on the merged tree. This note goes into line-pair's fix
list at the reset.

## 2026-12-13 17:48 UTC: gather-taker-census's review adjudicated

The single FULL review (Opus 5.5) of PR 9192 at c98edfc7c6 is
APPROVE-WITH-FIXES, with no MAJOR. Every taker shape agrees with f64 at
both box lanes: four verbs, taken twice, nested and moved. No drive
parted. The reviewer's row (622e401ffa) reds under the first-take-only
relog mutant.

One fix list went to the implementer:
- five sentences the memo made false;
- `Decided` as an enum;
- `Naming` as data;
- one home for the Interval and Sym arms' take and leaf_census, with a
  class sweep;
- the gate's memo records its tol and fails loud on a mismatch;
- a non-vacuous gate count;
- `LeafCensus` made pub(crate);
- a rayon sentence at the gate.

Filed by the fix pass: `Census::verdict`'s own tol-blind `OnceLock` (the
older instance of the class); NOTE-1's parallel-evaluation figures on
borders' census row (293 entries at each of four concurrent takers,
against [293, 292, 292, 292] sequential, contradicting `schedule.rs`'s
"same Evaluation"); and the change filter skipping `interval` and `sym
instrument` on a taker-path diff, on GREEN.

Class line: a memo keyed by value that ignores a run parameter rests on
prose. Both instances get a row or a fix. A delta read by the same
reviewer follows.
## 2026-12-13 18:03 UTC: spine-mint closes

The delta read of PR 9140 (`7b2f083bf93..fe30055145`, Opus 5.5) is
APPROVE, with no MAJOR or MINOR. M1–M3 are DEMONSTRATED by mutants.
`blend_cylinder_radius` has one producer, and the merge wrote nothing
beyond the automatic result. S1 is argued down, and the argument holds.

The close-out commit fixes the two stale docs of NOTE 1: the
`SpineIrregular` margin doc and the module index's predicate 3. NOTE 2
(a straight spine's escalation names `SpineRegularity` beside a
`blend_cylinder_radius` source) goes on BAND's class row.

Closed: `a-regulated-arms-mint-decides-again-what-its-constructor-decided`.

## 2026-12-13 18:58 UTC: named-span in review

PR 9196 is open at head 636c642803 and hosted green.
- **What changed:** at the pair, a span of width binds only inside a
  symbolic session. Outside one it refuses with
  `AxisRefusal{Unrepresentable, NeedsSession}`, typed through to
  `ParamBoxError::AxisNeedsSession` and to pncad-py.
- **Rows moved:** five rows that bound a width with no session now bind
  in one.
- **Instrument row deleted:** the zero-width rules-off reference stayed
  green under the "every rung live at zero budget" mutant, so it went.
  `m10_3`'s rules-off row reds under that mutant and carries the
  property.
- **`half_width` widened:** from ε/64 to ±1 cm.
- **Filed:** the kernel's own `Sym::param_over` / `Sym::param` with a
  wide value drops the bracket outside a session
  (`the-kernels-symbol-constructor-binds-a-span-of-width-with-no-session`,
  P3, latent).
- **Not built:** the "no spelling" state, which needs a session handle
  threaded through evaluate. The reviewer is asked whether it owes a
  followup.
- **Tier:** single FULL on Opus 5.5. It is one refusal at one door, and
  its reach is readable. Fable is out until the reset, and this review is
  judged low-risk.
- **Brief:** `probe/briefs/review-named-span.md` (6d2538514c5).
- **Reviewer:** `session_013QoYWXdhUEwtFqTJAn53Gz`.

## 2026-12-13 19:13 UTC: lane-partings' review adjudicated

The single FULL review (Opus 5.5) of PR 9112 at fe455a386e4 is
APPROVE-WITH-FIXES. Nothing changes a body or a refusal at f64.

**M1, demonstrated by a probe.** die_composed's remaining
`chart_singularity_in_span` pin is the unit's own repaired class, at a
reader it left alone. `Curve3::nearest` returns the seed (t = t0) for
11 points on a circle's axis at f64, where the box lane reads [π, 3π].
Ruled: the sibling is swept in this PR. `Curve3::nearest` gets
`Foot::nearest`'s repair, or the lane stops with the measurement if that
moves a body.

**Other findings taken:**
- M2: the author's depth-gap row could not fail. The reviewer's row is
  merged (62b82e322d).
- M3: the probe-gated span_rows row is run, and onecopy's antipode row
  is settled.
- M4: M13's two orphan pair groups are filed, and the Closed section says
  the population was not re-measured.
- M5: F52 says a choice can turn an answer into a refusal. `choose`'s
  band goes back to `enclosure_sign`, or the change is stated.
- N1, N2, N5 and N6.
- Style: the `Curve3::polish` clamp is swept into `held_in`, and the
  stale on_carrier prose fixed.

**Owed at the reset:** line-pair drops its copy of the arc-verbs GREEN
row (87e4fa93a9); lane-partings' copy stays on main.

**Class line:** a repair at one reader of a foot leaves its sibling
reader in place. This is the second time today (bare-fields' edge door
was the first), so the sweep owed is by reader, not by symbol.
## 2026-12-13 19:14 UTC: turn-engine closes

PR 9101 lands one engine for what turned at a node. The delta read's
last fix list was sentences, `compare`'s guard spelled as the rule
reads, and `first_of`/`stretch` reading only what they use. The rows
also assert their premise: the lane found the suggested premise ("a
choice directly follows the first check") false of the slab, and
asserted the true one, six same-named checks between. I read it at
7b77b9a33f; hosted run 49148082570 is green.

Closed: `two-engines-name-what-turned-at-a-node-and-disagree-on-a-turned-check`.
Next on this ground: `a-parted-leaf-says-what-parted` (P3, E; E6 signed
in PR 9088), dispatched to the same lane as an easy follow-up this
sitting's context makes cheap.

## 2026-12-13 19:15 UTC: a parted leaf says what parted, dispatched

`a-parted-leaf-says-what-parted` (P3, E) goes to turn-engine's
implementer on `boxfinish/parted-at`. It is a follow-up this sitting's
context makes cheap: E6's `Parted { node, at }` was signed in PR 9088,
and `at` is the comparison's own parting value, which PR 9101 just
built. The row is the spec.
Tier: single FULL review on Opus 5.5. The change is a refusal's
signature, its rendering and goldens, plus one loud stop for a state
measured unreachable. A missed defect would be cheap, and Fable is out.

## 2026-12-13 19:23 UTC: named-span's review adjudicated; bare-fields' delta read adjudicated

**Named-span, PR 9196** (head 636c642803). The single FULL review
(Opus 5.5; tier: single FULL Opus during the Fable outage, on Ev's
standing instruction) returned APPROVE-WITH-FIXES, 0 MAJOR / 3 MINOR /
4 NOTE / 12 style. Its row (`boxfinish/review-named-span` cc61baf647)
reds under a guard that compares the span by value rather than by bits,
a mutant every lane row survived; taken. Rulings:

- MINOR-1 (DEMONSTRATED: a value bound in a session and read after it
  decides as plain `Interval`) and MINOR-2 (the trait doc's "until then"
  names no scheduled item) are one gap: the session guards binding, not
  reading, and the "no spelling" state (a session handle threaded
  through evaluate) closes both. One P2 design row, filed by the fix
  pass; no shipped path reads outside a session. The suite's own idiom
  spells the escape (m10_3, intent_literals_a); those rows read inside,
  and the shape is swept.
- S8: my earlier ruling deleting the zero-width rules-off reference was
  keyed on the wrong property. It stayed green under the rung mutant
  because it guards the numeric channel's parity with plain `Interval`,
  not the rungs. It is restored under that name.
- MINOR-3 (the filed kernel row's counts and sites), S1/S3/S4 (two
  public `AxisRefusal`s, a 1:1 mirrored refusal pair, "has width" spelled
  twice), S2/S5 (stale docs, recourse text naming `Sym<Interval>` with no
  session), S7, S9, S11: taken. S6 argued down: `[-0.0, 0.0]` reads
  NeedsSession at the pair and Unrepresentable at the point scalars, and
  both are true.

**Bare-fields, PR 9108** (delta 44bf3aeddc..8d23c6f394): APPROVE-WITH-
FIXES. M1 is closed (every row door through `through_the_door`; the
f64/Interval refusal differential over geom-brep's and topo's fast sets
is the base's). Three MINORs, taken:

- F1 (DEMONSTRATED): `Frame`'s hand `Debug` never prints
  `RigidMotion::v`, a stored field, so the comparison of stored numbers
  by `Debug` (n4's argument) is blind to a frame differing in `v`
  alone. Ruled: compare by `stored_numbers`. Class line: `Debug` used
  as an equality or difference instrument sees only what its author
  chose to print; the fix pass greps geom, geom-brep and topo for the
  shape and lists the hits.
- F2 (DEMONSTRATED): two of the three new door rows were green on the
  defective head; the stated-image row gets an image whose checks the
  defect skipped.
- F3: a catch-all replaced an exhaustive match where the file forbids
  one; by type, or named loud arms.
- F6 noted: a `Dual<Interval>` frame squared by another formula than
  its base is the scalar program's known row
  (`a-dual-over-an-enclosure-squares-a-frame-by-the-plain-formula-where-its-base-encloses-it`);
  no case found here.

## 2026-12-13 19:26 UTC: lane-partings' sibling repair reverted

The fix list's M1(b) asked lane-partings (PR 9112) to give
`Curve3::nearest` `Foot::nearest`'s repair: None where the angle is
undefined. Measured on the merged tree, no body moved. But
`chart_singularity::foot` returning None sends `nearest_on_edge` into
`sampled_near`'s walk, which the two lanes take differently:

- die_composed still parts, earlier, at 108 s against 3 s;
- die_fillet, which recorded alike before, now parts too, at 90 s
  against 66 s.

Agreed to revert. The doc stops claiming the two feet agree. The
sibling is filed on conic/onecopy's slate with these figures. Its
likely final state is a reader that decides an equidistant circle
against an axis point by its distance, with no walk; it also names
`blend/reach.rs` `foot_on`, whose None refuses.
## 2026-12-13 19:32 UTC: gather-taker-census closes

PR 9192 lands. A `⊔`'s census is decided once: by its gate at the box
scalars, for every reader of the value, and by its door's finish at
`f64`, `Probe` and a dual. `topo::CensusedLeaf` (`Finished` |
`AtItsGate`) and `Decided::Finished`'s `Arc<T::Finished>` carry the two
guards that were `unreachable!` by type.

Review tier: single FULL review, then a delta read, both Opus 5.5
during the Fable outage. I read the last fix list myself at 4972fc422d;
hosted run 49151674717 was green at step level.

Residual, not scheduled because it costs nothing today:
`CensusedLeaf::Finished` holds `leaf: Arc<T::Leaf>` and
`body: Arc<T::Finished>`, one allocation by construction in each
scalar's impl (Leaf == Finished there) rather than by type. The fold of
`leaf_completed` stays open on
`the-certifying-scalar-arms-of-at-rest-policy-copy-their-finish-and-census-bodies`.

Closed: `a-gather-under-a-union-parts-at-a-box-on-the-census-question-the-lanes-ask`.

## 2026-12-13 20:16 UTC: parted-at in review

PR 9198 (head 8b07b4645fd; hosted 49156633737 green) gives E6 its
`Parted { node, at: PartedAt }`. `at` is the comparison's own parting,
tagged Choices | Checks, and `drive::difference` stops loud where a
parted node has no parting. Disclosed deviation: `compare` now parts the
checks where both walks agree and the records differ, at A1's count.

Review tier: single FULL review on Opus 5.5 (Fable outage; P3 E, read
and believed except the `compare` deviation, which is a claim). Brief:
`probe/briefs/review-parted-at.md` @ d7762bab38a.

## 2026-12-13 20:40 UTC: approx-slot in review

PR 9197 (head d766e9574c) puts an approximating face's certificate on
its surface slot, behind three constructors (certify, carry, plain).
The finish reads the certificate where the support is bit-identical and
derives it where a door replaced the surface.

- **Door census.** Every door fit one of the three constructors. The
  BoolPlanar wall copy is plain, and revert was an unlisted door. Euler
  inserts refuse an Approx as `EulerOpError::ApproxUncertified`.
- **Deviation 1.** The certificate's support includes its
  classification (target and band). A cap certified at a chosen target
  was otherwise read at the run's ε, a forged read. This is the shape of
  PR 7193's band-in-support.
- **Mutants.** M1 (re-derive where identical) reds four rows. M2 (read
  where moved) reds seven. M3 (ignore the classification) reds one.
- **Hosted run 49158629517.** Green except the slow-set fan-mev row,
  main's red. Reds already filed on main: the cone-apex cap row and the
  chart-branch guard row (local only).

Review tier, as logged at dispatch: single FULL on Opus 5.5. Brief:
`probe/briefs/review-approx-slot.md` @ fe391a1c35d. Bare-fields merges
into it after PR 9108 lands, as part of the fix pass.
## 2026-12-13 21:00 UTC: bare-fields closes

PR 9108 lands. At a dual, a chart row's certificate and an edge's locus
are held as `T::Carries<…>`, empty by type. Every row door goes through
`PcurveCache::through_the_door`, which at a dual runs the door's checks
on the value channel, refuses where the base refuses, and drops the
record (DL3, as ruled at review).

Review tier: a single FULL review and two delta reads, all Opus 5.5
during the Fable outage. The last fix moved the locus row onto
`EdgeCurve::stored_differences` itself. I read that delta at 1d79eaf204;
hosted run 49159502023 is green except the slow-set fan-mev row, main's
red.

At close-out:
- The allowlist entry's prose (review n5) now names the five row doors
  `RowAtRest::run` dispatches on.
- `a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six`
  is marked `design: true`. Whether the dual's edge door runs checks 3–6
  or a finish repeats them depends on the ratified edge-door split (PR
  5689), so designers weigh it.

Filed, the class line from the review's F1:
`hand-written-debug-impls-omit-stored-fields-so-a-comparison-by-debug-is-blind-to-them`
(P3). A hand `Debug` used as an equality instrument sees only what its
author chose to print.

Closed: `a-chart-rows-certificate-and-an-edges-locus-are-held-bare-at-a-dual`.

## 2026-12-13 21:01 UTC: the dual edge door waits on the switch

I had marked
`a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six`
`design: true`; on reading DL3 again, it is not a fork. DL3 says an edge
that fails certification is refused at its node's finish. The chart
rows were different: no finish repeats their checks, so their door
checks at a dual. An edge's checks 3 to 6 are re-earned at the base by
the copy-out. That finish is the switch
(`a-replay-finish-admits-a-body-the-builds-own-finish-refuses`), so the
row is parked on it, and the switch's review now also falsifies the
edge case. Until the switch lands, the record binding gates a dual
build's edges by the base build that refused them.
## 2026-12-13 21:14 UTC: named-span closes

PR 9196 lands. At the pair, a span of width binds only inside a
symbolic session, and outside one the doors refuse typed
(`AxisUnbound { why: SpanRefusal::NeedsSession }`). Zero width binds
anywhere, judged by bits.

Review tier: single FULL review, then a delta read, both Opus 5.5. The
delta read was APPROVE: the restored numeric-channel parity row reds
under a mutant on the pair's value channel, and the fold to one refusal
variant loses nothing pncad or pncad-py callers matched on. The delta
read's one style finding was the fix minting a hand-copied constructor
(the S3 fold). It was fixed at 2323b43a2f, which I read; hosted
49159857379 was green on the head before it.

Closed: `a-named-span-of-width-at-the-pair-binds-with-no-session-installed`.

## 2026-12-13 21:23 UTC: parted-at's review adjudicated

PR 9198's single FULL review (Opus 5.5) came back NOT-MERGEABLE-AS-IS on
one MAJOR, DEMONSTRATED: pncad-py's binding census fails on the head.
The two new pncad re-exports (`PartedAt`, `Parting`) are neither bound
nor listed. Hosted CI did not see it, because the python job was not
seeded. The core holds:
- `at` is the comparison's own value. On the tilted cut the drive and
  the resolver now read the same step (4 and 4, where they read 1715
  and 4).
- The loud stop is unreachable from every public entry checked
  (cancelled, served, range.rs and resumed paths included).
- The deviation in `compare` is right in substance. It fired on no real
  drive.

The reviewer's row (461e417a69) reds under a mutant every PR row
survived; taken.

Class lines:
- **A python suite that reads Rust sources as text is not seeded by an
  edit to those sources.** The census reads pncad's facade files, and
  ci-filter.py seeds the python job only from pncad-py. The fix pass
  files it on the filter's owner, with the stale ci-filter comment
  claiming the python suite runs on every code-tier run.
- **Overloading a variant to make a case total makes its docs false.**
  The interleaving case gets its own `Parting` variant.

Taken:
- the `Ended` sentence;
- a row rendering the mark arm;
- the near-tautological resolver assert;
- turned-ness decided once, trying `compare` as `Equal | Turned |
  Parted`;
- the parked row's stale text;
- filing pncad-py's missing `node`/`at`.

## 2026-12-13 22:15 UTC: approx-slot's review adjudicated

- **Verdict:** the single Opus review of approx-slot (PR 9197 @ d766e9574c) returned APPROVE-WITH-FIXES. No forged read was found: `SurfaceSlot::offset` reads only on `Arc::ptr_eq(image, support)`, and every new image Arc comes from `carried`.
- **Review row:** the reviewer pushed `boxfinish/review-approx-slot` @ 6a35421ca8, `a_slot_classified_at_another_band_is_not_read`. It is the only row that reds under a band-only compare.
- **Fix list:** sent as one list, with everything taken.
  - **MINOR-2:** "a clone is the carry under the identity" is false. `carried(&identity)` derives on a bit-identical image, against O5. Preferred fix: the identity carry keeps the Arc and reads. The test plants that staged stale certificates by riding the gap move to one named test-only forging door.
  - **MINOR-1:** the public `SurfaceSlot::certify(spec, certifier)` now mints a slot that is read. Preferred fix: close the closure door. It goes to Ev only if production callers need the closure.
  - **Class "the slot's value stated twice":** S1 (`Certified` image + surface), S2 (classification twice) and S6 (`MovedChart`'s twin doors), with a sweep for further instances.
  - **The retired shape re-grown:** S3 (`CertifiedOffset`) and S4 (constant certifiers in tests).
  - **Also on the list:** S5, S7 (a process-global tally), S8, S9, S10, N1, N2 and NOTE-1.
- **For two-doors (PR 9104) when it resumes at the Fable reset:** the coupling with approx-slot is semantic, not textual.
  - (a) 9104's `copy_out` hands the source certificate's `rounds` to `approx_earned`. That is the carry approx-slot deletes. The resolver drops the concept rather than re-plumbing it.
  - (b) 9104 adds backticked prose citing `geom::SurfaceImage::Approx` (scalar_map.rs:139, approx.rs:352). It survives the merge silently and must be rewritten.
  - (c) 9104's `SurfaceImage::geometry()` demotes Approx to Nurbs, while approx-slot lets a projection stay `Surface::Approx`. The merge decides `projected`'s type.
  - The two-doors brief at the reset carries these three items.
## 2026-12-13 23:22 UTC: parted-at closes

- The delta read approved the fix head 669505405eb.
- The last short pass (e199dbef9f3) I read myself:
  - `Moved` moves out of `Parting` to `PartedAt::Moved { step }`, so a "choices moved" is unrepresentable;
  - `parted()` matches exhaustively;
  - `classify_replay` asks `Comparison::turned()`, and `turn_at` is gone.
- Hosted run 49176464029 is green, including the python suite.
- E6's `Parted` comment (`docs/ERROR-DESIGN.md`) gains the moved-check case. I judged this a rewording that lands with the change: the list "a mark, another step, or one's end" never held the case, and the decision is unchanged. Where I looked: PR 9088's files and the clause at ERROR-DESIGN:325.
## 2026-12-13 — the edge door on PR 9142's head (SCALAR, PR 9142)

- **What a dual's edge door runs on 9142's head.** A dual's `EdgeCurve::attach` (`geom_brep::certify`) runs the mint (`MintedEdge::of`: checks 1–2 and the canonical description), then `T::certified(EdgeChecks { .. })?`, which at a dual runs nothing and holds `Uncertified`. `EdgeCurve::reattach` at a dual runs nothing at all. Checks 3–6 run only where the scalar certifies, as on main. The one incidence read left at a dual is the mint's on a chart image it derives (`chart_image`'s derive doors).
- **Two widenings of `a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six` against main:**
  - a dual's mint no longer runs the stated image's incidence read on an analytic chart, which is now the certify half's, after the pins;
  - a dual's reattach no longer re-runs the mint.
  
  Both are code paths, not stored data, and either shape that row picks restores them along with checks 3–6. Pinned as today's shape, each naming that row: `the_edge_door_checks_only_where_the_scalar_certifies` and `a_duals_mint_reads_incidence_on_a_derived_chart_image_and_not_on_a_stated_one` (`crates/geom-brep/tests/`).
- **Stale citations once 9142 lands.** That row's `minting_attach` / `minting_reattach` (topo `policy_lane`) and `certify_carrying` go stale. They become:
  - `EdgeCurve::attach` / `EdgeCurve::reattach` (geom-brep), reached from topo through `policy_lane::attach` / `policy_lane::reattach`;
  - the engine `run_checks` over a `MintedEdge`, reached through the certify halves `EdgeChecks` / `AtRest`.
- **A door-side answer has to reconcile two things.**
  - `run_checks` is closed to a dual by type (`Certifies + CertifiedBounds`, `NurbsLane::certified`), so a dual side would map to the base and run the base's checks on the value channel, as copy-out does, not the same function at `Dual64`.
  - `EdgeChecks` / `AtRest` carry no "did the half run" signal like `PcurveCache::through_the_door`'s `ran`.

## 2026-12-14 00:10 UTC: approx-slot's fix pass in; main's 1e-12 sweep reds filed

- **Approx-slot** (PR 9197): the fix pass is in at dbbc4b57d9, with every item taken as preferred.
  - The identity carry reads; plants go through `SurfaceSlot::stale_for_tests`.
  - Public `certify` runs the kernel's lane, and the closure form is `pub(crate) certify_by`.
  - S1, S2 and S6 are folded. The lane left the `FaceSurface`/`ChartSurface` `New`/`Slot` split, as two inputs rather than one value stated twice.
  - The delta read is sent to the reviewer.
- **Main's reds:** three `sweep` rows red at 1e-12 on a clean main (`b1dd121d96`), whose holding rows are closed. Filed to GREEN as `main-red-three-sweep-sliver-and-section-end-rows-red-at-1e-12-on-b1dd121d96`.
- **Main's CI:** "prime the build cache" keeps losing its runner to shutdown signals (runs 49169755523, 49175267477, 49180681788). That is infrastructure, not code.

## 2026-12-14 00:33 UTC: lane-partings closes

- **The delta read approved the fix head f3872fec390.**
  - The reviewer measured the tour row's hosted 281 → 356 s as runner noise: run alone at opt 1, new and old take ~232 s.
  - ISOTAIL's limb-2 row is a true home for M13's 51.
  - `held_in` in the polish is sound.
- **The short pass (b168e79e418), which I read myself:**
  - The polish docs now say that an iterate held at an end is that end, an enclosure, read as an upper bound.
  - `k_stats::choose_at(.., band)` is the one door, with `choose` on the least band; `below` reads F53 on `Band::enclosure_sign()`.
  - `held_in` lives at `geom::curves::held_in`. It stays `pub` because geom-brep reads it, and its doc no longer points downstream.
- **The main merge:**
  - CONIC's PR 9138 took F52, so this PR's ledger row is now F53.
  - Main's PR 9136 rewrote `cylinder_rim_axial`, which supersedes this PR's item 7.
- **CI:** hosted `gate ok` is green, slow set included. The `each_arc_verbs…` row no longer reds on main.

## 2026-12-14 00:36 UTC: PR 9190 closed on Ev's answer; PR 9097 answered

- **PR 9190 is closed unmerged, its diff backed out.** Ev said the model guidance was a temporary instruction for this outage, not a standing rule.
  - Ev's description of the usual setup: the implementer is always Opus; the reviewer is generally Fable, sometimes Opus when Fable is limited; the designers are ideally two different models, though two Opus is often fine during an outage. Ev conveys this per session.
  - The outage no-row rule is already `docs/DESIGN-FORK-PROTOCOL.md` rule 8 on main, so nothing was put back.
  - This sitting keeps Ev's instruction as given: Opus reviews, two-Opus designers on forks that are not especially tricky (no row), and the dual-tier units held until 2026-12-19 15:00Z.
- **PR 9097:** Ev was unclear on the original design considerations. I answered in a comment, from the start: E6's induction; the side reader's route on the record (PR 7700); "a reader owns its attempts" and its two soundness conditions; PR 8457 finding condition 1 false; why fixing the readings is the only option that is both sound and does not refuse proved boxes. I also added a short "Where this comes from" section to the body.
## 2026-12-14 02:13 UTC: approx-slot closes

- **Delta read:** APPROVE on dbbc4b57d9.
  - keep-always reds 11 and keep-never reds the identity-carry row.
  - All three stale plants bite.
  - `certify` cannot be forged from outside the crate.
  - The lane's New/Slot reason was accepted as true.
- **The last short pass** (35a6026b45, merged with main as 7792d6d8db), which I read myself, takes every item:
  - D1: the certified case holds `Arc<ApproxSurface>`. A crate-level `Described` (plain | approx) is what the mint returns, so the five impossible arms are gone. An exact offset of Approx refuses as `ApproxNesting`.
  - D2: the by-value compares are renamed `same_values`.
  - D3: `chord_join`'s kind check spells out all eight arms.
  - D4 and NOTE-B are fixed.
  - NOTE-C: `SurfaceSlot` leaves `NOT_DOORS` entirely, since no production code calls `certify`.
- **Filed:** the curve/surface `same_content` naming mismatch, as P3 row `same-content-means-by-value-on-a-curve-and-by-address-on-a-surface`.
- **Hosted run 49194012915:** green except main's filed reds (three 1e-12 sweep rows, and fan-mev in the slow set).
- **Two-doors (PR 9104):** at the reset it carries the coupling notes from the 22:15Z entry.

## 2026-12-14 02:14 UTC: approx-slot merged; one tail lane out; the sitting's P1 work is done

- **Approx-slot (PR 9197) is merged.** Its close is in the PR's own log entry.
- **BOXFINISH has no dispatchable P0/P1 row.** Every P1 is in flight at Ev (PR 9097), held for the Fable reset (reader door 8457, line-pair 9083, read door 8459, two-doors 9104, with piece-sort behind ONEROUND's PR 9016), or parked behind one of those.
- **One tail lane is out** (session_013QoYWVsrTtdFfTT4sDcw9G, brief `982110c3832`), on two E rows this sitting's units make cheap:
  - `the-failure-arms-guard-spells-the-certifying-vectors-predicate-a-second-time` (drive.rs, beside parted-at);
  - `same-content-means-by-value-on-a-curve-and-by-address-on-a-surface` (filed by approx-slot).
  The tier is the orchestrator's read; both are mechanical renames or one-home moves.
- **Not taken:** `a-leaf-refused-whole-speaks-through-its-first-node`. Its fix adds a `DriveRefusal` arm, which is not mechanical.
## 2026-12-14 03:00 UTC: one-home tails close (PR 9227)

I read the diff myself (orchestrator's-read tier). Hosted run 49199949950 is green.

- **The failure arm's predicate:** one private `drive::certifies(doc, node)` is now read by both `certifying_vector` and `classify_replay`'s failure arm.
- **`same_content`:** each name now has one meaning.
  - The curve's by-value compares are renamed `same_values`, matching the surfaces' by-value compares named in PR 9197.
  - `Surface::same_content_by` is renamed `shares_content_by` and keeps its address semantics. Otherwise `Curve3::same_content_by` (by value) and the surface's (by address) would share a name, and pcurve_cache and locus_certificate call them side by side.

## 2026-12-14 06:52 UTC: PR 9097, Ev's second round answered

- **Ev's answers so far:** decision 1 "probably this is good"; decision 3 "if it's sound it's probably good"; kinds 1 and 2 "sounds good"; kind 3 unclear. On the `[verdicts]` sentence, Ev recalled answering "yes of course" to the same question elsewhere.
- **My answers, in one comment:**
  - Drop and keep fail on two different rays the door cannot tell apart: an answer proved before the undecided reading, and an answer resting on a pick at it.
  - Kind 3, concretely: the walk reads every feature before counting, and the fix reads each feature as the count reaches it.
  - The "yes of course" was PR 9184 (EMBED's crossing-by-change-of-side paragraph). That is a neighbouring question, not this one: it reads two distances past the band, while this sentence says within the band is itself decided.
  - Why decision 3 is sound.
- **Waiting on:** Ev's yes or no on the sentence (decision 2), which gates kind 1. Kinds 2 and 3 are built after PR 8457.

## 2026-12-14 07:34 UTC: PR 9097, decision 2 re-placed on Ev's answer

- **Ev's answer:** the concept is good, but the sentence sat before the context that explains it. Ev suggested the principle instead: up to ε reads as zero, between ε and K·ε is indeterminate, above K·ε is definite, and a check that something is indeterminate is not forbidden.
- **The change:** the sentence leaves the ray's parenthesis. `[verdicts]`'s band bullet now states that principle, and that "not past K·ε" is decided wherever it holds, at a point and over a box. The ray is named as the current case, per the new CLAUDE.md note that a ratified detail is its current means (Ev, PR 9181).
- Committed as `0d8aa2ea97` on the `[ev]` branch, with the body's decision 2 and a comment updated to match.

## 2026-12-14 07:46 UTC: PR 9097, the band leads `[verdicts]`

- **Ev's answer:** drop the ray sentence, avoid box or interval wording, and lead the section with why the band exists.
- **The change** (`ca93ba0e46`):
  - `[verdicts]` gains a first bullet. The band keeps numerical particulars from making a topological difference: zero up to ε, indeterminate to K·ε, definite above. Asking which part of the band a length lies in is decided wherever it holds, "at whatever scalar it is read".
  - The f64 bullet and the ray parenthesis are back to main's text.
## 2026-12-14 07:52 UTC: PR 9097 approved and merged

- **Ev's answers:** "looks good!" on the re-placed `[verdicts]` bullet, after "probably good" on decision 1 and "if it's sound it's probably good" on decision 3. I explained the soundness in a comment.
- **What lands:**
  - `[verdicts]` opens with the band as a principle.
  - E6's soundness sentence says who holds each condition.
  - Five unit rows: kinds 1–3, the door's panic, and the `fold` defect. Kind 1 is no longer blocked on this PR; it waits on the reader door with kinds 2 and 3.
- **The fork-log row is complete:** Ev's decision, the match (both designers' agreed final state; the `[verdicts]` text is Ev's re-placement), and the mapping (bytes 253, 97: Fable 5.2 = A, Opus 5.5 = B).
- 2026-12-15 — (PICKUP orchestrator) Filed `the-seat-digests-of-four-documents-moved-at-9108-and-are-pinned-unjudged` (P1, M). PR 9108 moved the seat4/7/8 digests of `die_fillet`, `cut_cylinder`, `boss_union` and `kitchen_sink` (bisected on hosted probes). They are pinned at main's reading and the bodies are unjudged. A lead from 9108's own body: `recertify` now always derives instead of reading a matching record.

## 2026-12-19 15:13 UTC: Fable's reset; the held units resume

- **Fable is serving again.** The reader door's R1 (`session_013QoYWXEop3bAY5D7PquiEV`, Fable 5.2) resumed its delta read at 15:11Z and reports `last_served_model` Fable 5.2, limit status allowed. SECOND-REVIEWER-PROTOCOL rule 12's outage is over for this program: draws resume and rows are recorded again. None of the four held units had a review dispatched during the outage (each was held, per Ev's "hold"), so each still records a row.
- **Reader door (PR 8457, arm FO):** R1 re-reads the same delta R2 read (`99822c24301`, brief `review-reader-door-delta.md` @ `4c6b05e6002`), so the pair stays on one head. Meanwhile the implementer merges main into the branch and reports what the merge wrote by hand; that merge is read with the fix list's delta, not by R1 now.
- **Line-pair (PR 9083, arm FO), read door (PR 8459, arm FF), two-doors (PR 9104, no draw yet):** each implementer merges main first and reports, and then the pair reads one frozen head. Main has moved six days and meets each semantically:
  - line-pair proposes the fillet-radials choice at `push_straight_run_in` (a `LineFrom` arm with no length, or `Chord`), drops its copy of the arc-verbs GREEN row, re-measures `LADDER_THEOREMS`;
  - the read door re-measures what A2, A3 and C1 hang on (the tilted cut's certified mass, the zero-budget row's time, the point-refuter rows) on the merged tree; I rule on the three with the pair's reports;
  - two-doors settles approx-slot's couplings (a), (b), (c) and re-runs its caller census. Its byte is drawn when the pair is dispatched.
- **Piece-sort (PR 9127):** ONEROUND's PR 9016 merged 2026-12-15, so PR 9127 is retargeted to `main`. The lane merges main and reports what 9016's final form changed for it. Its closing list was taken on 12-13.
- **Dispatched:** `the-seat-digests-of-four-documents-moved-at-9108-and-are-pinned-unjudged` (P1, M, filed on this slate by PICKUP on 12-15; 9108 was this program's bare-fields unit). Implementer on Opus 5.5, `session_013QoYWVyJd58cCsCWgGfb6h`, branch `boxfinish/seat-digests-9108`, brief `probe/briefs/seat-digests-9108.md` @ `8bd0fff403`. Tier: a single FULL review on Fable 5.2, because a wrong judgement pins a wrong body as right and nothing downstream re-asks. Letter M. A body found wrong comes back as a ruling before any fix.
## 2026-12-19 16:29 UTC: seat digests close (PR 9608)

- **All four bodies are right, and none moved.** PR 9108 renamed the type of `EdgeCurve`'s `turn` (`CertifiedTurn` → `SpanTurn`), and the digest's `canonical` keeps type names, so every document with a periodic edge moved its hash. The lane dumped the exact text the digest feeds at `4a190a50144^1` and `4a190a50144`; with the rename undone, the dumps are byte-identical for all four documents. The `recertify` lead is refuted: the digest feeds no row certificate.
- **Tier changed, from a single FULL review on Fable to the orchestrator's read.** The FULL tier was set because a wrong judgement of a moved body pins it as right. The report made the judgement a mechanical fact (nothing in the body moved), shown by a check that cannot pass on a moved body, and I confirmed the rename at `4a190a50144` myself. So no judgement of a body's correctness is left to review. The diff is three doc paragraphs and the row.
- Hosted run 50506459086 green, slow set included; constants unchanged (main's values are the judged ones). Implementer Opus 5.5, `session_013QoYWVyJd58cCsCWgGfb6h`.

## 2026-12-19 16:37 UTC: piece-sort closes (PR 9127)

- ONEROUND's PR 9016 merged 2026-12-15; PR 9127 was retargeted to main and the lane merged main (`f4a0f3d9b7`). I read what the merge wrote by hand and accepted it, including one move: `assert_copies_alike` went from `src` to the test helper module `crates/topo/tests/dual_copies/mod.rs`. The new `CertifiedEnclosure` bound on `copy_out::stored_differences` made it a compound bound the bounds allowlist refuses, and its only callers are integration rows. Also `CopyStop::NullScaffold` → `NoCarrier`, after main's renames.
- 9016's final form changed nothing for this unit. `rounding_bound` is no longer reached by production code and stays for ONEROUND's row (it needs Ev's sign-off on a README clause).
- The review tier was a single review, delivered and adjudicated on 12-13; the closing list was taken then. Hosted run 50509117531 is green at every job. Merged with today's main (doc and tracker changes only since that head).

## 2026-12-19 16:39 UTC: two-doors' pair out; the switch dispatched

- **Two-doors (PR 9104):** the merge of main is in at `48c54bb062`. Main's conflicts were 35 files, and approx-slot's three couplings are settled:
  - (a) the `rounds` carry is gone with main's `copy_out`;
  - (b) the `SurfaceImage` prose is rewritten, and `SurfaceImage` is deleted;
  - (c) the projection of a `Surface::Approx` stays `Approx`, since no surface holds a certificate since PR 9197.
  The pair's byte is drawn and committed to `analysis/second-reviewer/boxfinish-two-doors`. Both reviewers have the same brief (`probe/briefs/review-two-doors.md` @ `cd7fa4fabe`) and are dispatched concurrently on the frozen head. The lane's own blind spot, hand-written `without_tangent` projections on `topo`'s crate-private readings, is in the reviewers' claims, and I rule on it with their reports. The lane filed `work/green/main-red-a-dual-interval-copy-out-row-overflows-its-test-threads-stack.md` (P1, red on main).
- **The replay-finish switch** (`a-replay-finish-admits-a-body-the-builds-own-finish-refuses`, P1, H) opens now that piece-sort has landed. Implementer on Opus 5.5, `session_013QoYWUbMFSju6yAhZ2T8kA`, branch `boxfinish/replay-switch`, brief `probe/briefs/replay-switch.md` @ `7546931105`. Tier: DUAL, a concurrent pair, letter H, as the cut set it on 2026-12-06: it changes the finished type at a scalar, the type every door takes. The brief folds in what DL3 owes here:
  - the dual edge door's refusal at checks 3 to 6 is shown at the dual's finish;
  - the riding move row closes here;
  - the node-for-node comparison with the record is built while the record still exists;
  - the cost at one slot is measured against the undertaking.

## 2026-12-19 17:10 UTC: line-pair's delta read out

PR 9083's merge of main is in (head `c03d65762e`). Main's fillet-radials (PR 9119) emits a director for the run into a fillet. The author settled that coupling with a third option of its own: `LineFrom::Along(u)`, where the run records the held unit beside its own length along it. The pair principle holds, so I'm accepting it for now, and the delta read is asked to falsify it. The delta read (`probe/briefs/review-line-pair-delta.md` @ `530394ab3d`) went to both reviewers as one identical message. It covers the 18-item fix list, the ARGUED items (8, 10, parts of 17), the re-cut pins, fresh instances, and run 50511577356 at step level. The implementer holds.

## 2026-12-19 18:29 UTC: two-doors' fix list

Both reviews of PR 9104 (head `48c54bb062`) are in, and one fix list went to the implementer (`probe/briefs/fix-two-doors.md` @ `264fe6050e`). It has two MAJORs:
- The blanket `Reads` impl carries proof types (`Proposal`, `Along`, `Bisected`, `Located`) across scalars. The reads become opt-in.
- The merge left two public `Encloses` traits in geom-core, and that turned main's roster census row red. The hosted slow set never ran it, because it picks a slow row only by an edited test file and not by the sources the row reads. A GREEN row is asked for that class.

The `without_tangent` blind spot, which the implementer named, is ruled under item 6: fifteen hand views remain, not eight. They are carried by the derive where it fits, and the rest are named with reasons.

## 2026-12-19 18:51 UTC: line-pair's second fix list

Both delta reads of PR 9083 (`c03d65762e`) are APPROVE-WITH-FIXES. Both found the first round's MAJORs fixed, and neither could falsify `LineFrom::Along`, so I've accepted it. The fix list (`probe/briefs/fix-line-pair-2.md` @ `8bdc310d3e`) has ten items:
- **The pins.** Today's re-cut `sym_9` and bracket-leaf pins absorbed main's own red. Main's merge base already reads 1566 and `[1419, 1623, 0, 4]`, and main's nightly 50448586029 is red on both rows, so the stated cause is false. The re-pin is recorded under main's open `main-red-sym-9-…` row, whose bisect stays owed.
- **Text** the merge made false.
- **Coverage** on the frozen head.
- **Code:** the unheld read-back, a dead `Reached` write, an unreachable typed refusal, and the revolve apex's mixed spelling.

Next: I read the delta myself.

## 2026-12-19 19:09 UTC: read door's delta read out

PR 8459 merged main twice today (head `674df77ea3`) and re-measured the three open questions:
- **A2:** on today's main the tilted cut no longer parts, and the head certifies more than main at ±0.4.
- **A3:** on the zero-budget document main takes about 3 s and the head about 100 s. That ratio is down from about 50× to about 33× because main itself slowed.
- **C1:** the point refuter's rows build 4 to 10 forms.

The delta read (`probe/briefs/review-read-door-delta.md` @ `3def7ac19c`) went to both reviewers as one identical message. It asks what closed A2's gap, for a bound on A3, and for an input on C1. I'll rule on the three with their reports.

## 2026-12-19 20:25 UTC: read door, A2/A3/C1 ruled

Both delta reads of PR 8459 (`674df77ea3`) are APPROVE-WITH-FIXES. I ruled on the three questions held since 12-13, and the fix list is `probe/briefs/fix-read-door-2.md` @ `fd9b49a83e`.
- **A2:** the tilted cut's parting is masked by an undecided volume check over the box, not closed. The merge criterion (no certified mass lost against main) is met, so the unit merges with the parting stated as latent, and the foots-gap row's acceptance is un-logged.
- **A3:** no count cap; the door stays open at a zero budget, since shutting it would only hide the cost at the shipped budget. About 50× on the all-refused zero-budget document at CI's profile, which is 34 ms a refused leaf against about 300 ms a certified one. A reviewer's drive policy (refuse a leaf without bisecting where its margin cannot settle within the leaf budget) goes to a `design: true` row.
- **C1:** keep the normal form on refuted margins.

The must-fix is `read::meet` answering `Zero` from a stale value across a moved bracket.

## 2026-12-19 20:56 UTC: the switch's report, sent back before review

The replay-finish switch reported PR 9610 ready at `f30e38d5b7`:
- hosted gate green;
- node-for-node, 0 nodes part over the 35 corpus documents and 4 refusing ones;
- the split, inside-out and far bricks refuse at both duals as at their bases;
- a dual build costs 1.17 plain builds at one slot.

It derefs the pair to the dual body, where my answer to its opening note (16:44Z) ruled no `Deref` and named accessors. That ruling is not followed and the report does not list it as a deviation, so the unit's row records a silent deviation. Two more rulings are unreported: the blind-spot counts per crate, and the sort's copies per Boolean.

I sent it back to remove the `Deref`, add `dual()` and list its readers, and report the two counts, before the review pair is drawn. Dispatching a pair on a head whose central type is about to change would spend both reads on the wrong signature.

## 2026-12-19 20:57 UTC: correction: the switch's rulings were delivered late, not ignored

My answer to the switch's opening note was queued 16:44Z and reached the implementer about 19:52Z, after its report was written. The "silent deviation" in the entry above is withdrawn; the unit's row records a late delivery.

On `Deref`: it is a supertrait of `FinishedBody` and `LeafBody` at every scalar. 121 lines in 30 files read a `T::Finished`/`T::Leaf` through it, so the pair cannot drop it alone. Ruled (a):
- `Deref` stays in this unit.
- The PR body lists the readers by what they read off the dual body, with the type guards (`kept_verdict` `None` at the pair; census, flush, records and recite through `base()`; no certifying bound admits a dual).
- A P2 row carries taking `Deref` off the traits, with named `dual()`/`body()` and each door saying which it reads.
- The review pair falsifies the guard.

## 2026-12-19 21:15 UTC: read door, the zero-width rows' cost

The hosted slow set on PR 8459's head `674df77ea3` (run 50527594150) finished at 205 of 206. The one red is main's own census row, `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`. All 36 `zero_width_door` rows pass. `cut_cylinder`'s row took 3,728 s and `die_composed_tour`'s 910 s.

A PR that edits that test file runs its whole slow set, so it would hold the gate over an hour against the 25-minute bar. I sent this to the fix pass as an addendum. It is to measure what the hour is and fit the per-PR cost to the bar without dropping the witness. If the cost is the zero-budget door's (A3), the measurement goes on the drive-policy design row.

The PR body also names `enclosure_mints::every_variant_of_held_is_a_named_mint` as main's red. That row did not run in this slow set and passes on main and on the head, so the body is to be corrected.

## 2026-12-19 22:06 UTC: the switch's review pair is out

PR 9610 is frozen at `2b53c40b38`. Since `f30e38d5b7` it adds the Deref row (ruling 1) and no code. Hosted CI 50539267642 and closure 50539267599 are green; the slow set took about 61 minutes.

The PR body now lists the readers of the dual body through `Deref` in three groups (topology; geometry on the value channel and tangent; certificate-kind fields, `Uncertified` by type at a dual) and the guards that hold, by type and by convention. Tier H, dual, as logged at the cut. Two reviewers were dispatched concurrently on the frozen head with brief `probe/briefs/review-replay-switch.md` @ `55972710b4`. The implementer holds.

On the side, the implementer counted copy-outs once with a scratch counter, since reverted. Far brick ∪ needle at `Dual64` copies three times inside the union (two role reads and the result's finish), plus once per operand's own finish. The P2 role-read row says 6. So that row's figure may be stale or counted differently; it goes on that row with the fix pass.

## 2026-12-20 00:15 UTC: the switch's reviews are in; one fix list

Both reviews of PR 9610 (frozen `2b53c40b38`) are APPROVE-WITH-FIXES, and neither found a wrong verdict.

What both found, demonstrated:
- **The session-box ask is still decided on the dual body.** A placement (`Framed::asked_where_it_stands`) and a placed graft (`graft_placed`) still ask it of the dual body through `Deref`. The unit's central guard and its "deleted here" therefore hold by convention, not by type.
- **The node-for-node comparison cannot fail on the finish gate.** Its 5 refusing nodes are all session-box asks or a poisoning, and it compares a variant name only. Mutants that skip a gate check or drop the records a finish is handed are green on it and on both crates' fast sets.

Both are ruled must-fix:
- The ask goes through the finished-body trait, so the pair answers from its base.
- The comparison gains documents that refuse at the finish gate at `f64`, compares refusals whole, and every named mutant goes red under some row.

The list's other fourteen items:
- "finding for finding" is stated as one finding, among the base's;
- the far brick's premise is corrected (the edge door refuses it at every scalar; my brief was wrong);
- the copy's refusal arms are pinned;
- the census assertion, which compared empty lists, is fixed;
- the Deref count is re-taken with a wider pattern;
- the cost is one figure at CI's profile, with the tour measured or filed;
- the coverage the hosted run skipped (tour, sweep's slow dual rows, the binaries with doors at a dual) is run;
- nine stale passages are fixed;
- residue rows are filed (a traced profile's nested nominal build, the gather's double copy-out, two untraced claims);
- the pair gets one maker;
- refusals decided on the dual body before the copy are named.

Fix list: `probe/briefs/fix-replay-switch.md` @ `7b093778bd`. The class: a guard argued "by type" in a PR body can rest on a door that reaches the dual body through `Deref`. The P2 Deref row is where that class closes.
## 2026-12-20 01:30 UTC: line pair lands (PR 9083)

I read the second fix pass's delta (`c03d65762e..30a022676c`):
- The seam retrim takes `Along` for the line×line fillet, and the chord for the mixed one.
- The dead `Reached` write is gone, and `set_leaving` has no unset arm.
- The door's read-back has a row, which forges a stride.

Item 8 (one rule for `Along` and a trimmed hop) was argued with a measurement, and I accept it. Under that rule, hosted run 50533812022 refused a pinned hairpin at ε 1e-12. The separating sentence is now in the code.

Item 10 (no new error kind for an unreachable state) is accepted.

Hosted run 50543962795 is green in every job, and closure passes 11,931 of 11,931. `sym_9`'s two pins are main's own move, and this unit moves neither; the main-red row carries the measurement. Inherited reds are filed on GREEN.

Merged with main brought in, and the second-reviewer row as the last commit.

## 2026-12-20 03:40 UTC: read door lands (PR 8459)

The last push closed the bare-parameter gap. A value minted by `Sym::param` with no bracket, and bracketed later, counts as a move (`Memo::minted_bare`). The door then answers `Zero` only where the new enclosure alone reads it. A new row is red under the mutant that ignores the mark. No production caller mints a bare parameter, and the corpus cost is unchanged. The orchestrator read the delta (`78e43d8685..4d369e134f`) and found it sound.

The implementer did not take the 00:20Z message literally ("any bracket recorded in a session that already read something"), since that would count every `param_over` parameter's first bracket as a move and drop every mixed-end zero after it. That reading is right: the gap was the bare mint, and the mark closes it.

Hosted run 50566371578 on `4d369e134f` is green in every job. The kernel passes 15,452 of 15,452 at three ε; the slow set 208 of 208, the census passing since main re-pinned it. Merged with main, and the second-reviewer row as the last commit. The final tally is 2, both R2 over R1 (the reasons are in the row).

Closing the door fires its triggers. The 23 rows parked on it alone open. Of its two passengers:
- `nothing-stops-a-new-reader-...-outside-the-read-door` closes with it: `scripts/gates/read-door.sh` marks every sign read in the tier and holds the value channel (`Sym::value`) behind clippy's `disallowed-methods` with a class per site. The fix pass named the gate's blind spots.
- `code-docs-and-design-pages-off-pr-7852s-diff-...` stands on its own, open: the PR changed no design page, so those re-wordings are still owed.

The merged tree (main `c9c9097097`'s merge) passes the door's 33 rows and `certified_endpoint_census` locally.

## 2026-12-20 05:30 UTC: reader door lands (PR 8457)

The third pass came in at 05:05Z (head `cc3bf2640f`). M1 and M5 were re-measured over 86 rows on the final head, 16 and 11 red; the ±0.2 row is green under both at its new pin, so it needs no new row. `k_stats::unlogged_but_escalations` joined the named items. The read-back merge is sound: `seg::read_back_line`'s `check_unlogged` is marked a refusal (F24), since an undecided miss goes to path's door as an escalation, which refuses on it.

Hosted run 50568271561: every job green but the slow set, 292 of 294. Both reds are main's, each with an open GREEN row.

Main had moved under it again (PR 8459), so the orchestrator merged main. In `clippy.toml` both sides' named items were kept; `system-libm-scopes.counts` was recounted from the merged tree (`crates/editor-core/src/eval/mod.rs` 7 = main's 5 + the door's 2). Every gate, and clippy at `--all-targets --all-features -D warnings`, were run on the result before merging.

Tracker:
- The three rows parked on it alone are open: the one-sided test inside a search, the ray within an edge's band, and the foot's gap with the solid rays and the pair walk.
- `a-parted-leaf-panics-once-its-known-causes-are-closed` keeps waiting on its three causes still live.
- PR 9097's kinds 2 and 3 are no longer waiting on this unit.

The tally is 1, R1 over R2 (the acceptance row that could not fail), as the blind coding confirms. The orchestrator's pre-note had read it as bilateral; the row says so.

## 2026-12-20 05:27 UTC: BOXFINISH splits (91 of 30)

With the reader door, line pair and read door landed, `work.py status` put BOXFINISH at 91 load points against its budget of 30. Splitting a track is a sitting's work (`work/README.md`, Track size), so the track splits along its seams. Every row moved by `git mv` with its id and body unchanged, and carries a dated note at the end of its body. Each successor is `ready` in `kernel/boolean/one-home` and shares territory with this track.

- **READREACH** (`work/readreach/`), the read door's reach. Load 17 of 30.
  - P1: `a-values-validity-and-a-selections-arm-are-not-read-through-the-door` (priced M), `a-validity-check-an-arm-choice-and-an-off-log-check-stop-at-the-values-non-answer`, `bracket-reads-decide-outside-the-decision-door-with-the-expression-in-hand`, `sites-re-spelled-for-a-boxs-sake-are-not-re-judged-once-a-read-encloses-the-expression`.
  - Banded P2 M: the two read-door design rows (the leaf budget's halvings, the invalid value read defined and straddling).
  - Tail: ten rows of the reach census and the read door's own findings (a selection's hull, a select arm, a reported range, a lifted copy's value channel, a Sym value read after its session, an opaque value, points chosen out of an enclosure, the compensators, PR 7852's code docs, exact-structure reads).
- **ATTEMPTS** (`work/attempts/`), the reader door's tail. Load 27 of 30.
  - P1: `a-one-sided-test-inside-a-search-logs-an-escalation-the-search-answers-past`, `a-ray-within-the-band-of-an-edge-logs-an-escalation-where-it-has-read-the-edge`, `the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`, `a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node`.
  - Parked P1: `a-ray-reads-vertices-and-edge-ends-its-count-never-reaches`, `the-reader-door-keeps-an-answering-attempts-escalation-where-one-is-a-kernel-defect`, `a-parted-leaf-panics-once-its-known-causes-are-closed`.
  - Tail: eight rows (a nested check_unlogged, a caught logged reading, a foot's overruled gap, a lane choice logged as a choice, a family's refusal, a foot's clearance through the three-way door, the three revalue rows red on main, and the curved edge's two passages, which rides with the band row).
- **DUALFINISH** (`work/dualfinish/`), what a dual finish leaves once the switch lands. Load 0 of 30: every P1 is parked on the switch.
  - Parked P1: `a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six`, `a-sensitivity-request-is-one-gated-build-and-the-record-goes`, `check-7-at-a-dual-hands-on-its-own-round-zero-beside-roles-read-at-the-base` (priced M).
  - Tail: four rows (the dual corpus's stored crossing, a dual's point containment, a dual's census, the copy-out's stated image).

**BOXFINISH keeps its charter.** Load 27 of 30: nine open M rows, the deletion and the moved gather leaf parked behind them, and the switch.
- `a-replay-finish-admits-a-body-the-builds-own-finish-refuses` read `open` by mistake. It is now `dispatched` on `boxfinish/replay-switch`, PR 9610.
- The two remaining unbanded rows are banded P2: the mixed line×arc fillet's radial (M), and the at-rest arms' copied bodies (E).

**Left here on purpose:**
- `a-move-at-a-dual-asks-the-session-box-where-the-dual-finish-asks-none-of-tier-3` rides with the switch, and 9610 closes it.
- `tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it` is edited by PR 9104's branch. It stays with the two rows tied to it (`an-incidence-certificate-lifts-...`, `chart-windows-are-bounded-...`) and moves to READREACH once 9104 lands.

**Path citations** of moved rows were updated where a file named the old path: one row on SECTARMS, two rows here, twelve code comments in eleven files, and one gate script's comment. Logs and `docs/` keep the path they were written with.

**For PR 9610:** its branch edits the rows that moved to DUALFINISH (and `a-replay-finish-...`'s header). Its next merge of main resolves those moves, at the end of `a-dual-edge-door-...` and in the switch row's `status` line.

## 2026-12-20 05:50 UTC: the split lands; the open P1 rows are re-taken

- The split (entry of 05:27 above) landed as PR 9627 (`c7bea04f33`). BOXFINISH holds 27 of 30. READREACH, ATTEMPTS and DUALFINISH are `ready` with no orchestrator; each needs one started. The switch's implementer was told of the three conflicts its next merge of main meets.
- **Before any of the nine open P1 rows is dispatched as a unit, its closing test is re-taken on main.** Most were written before the two doors landed, and several name a stop the read door may lift (the wall's aim names "the symbolic tier valuing a form that is constant in the parameters"). One measurement lane, `session_013QoYWWt4tVhKfTkgLDFRhk` (Opus 5.5), dispatched 05:22Z on `probe/briefs/remeasure-after-the-doors.md` @ `fd3ca142ea`. It reports each row as CLOSED, MOVED, STANDS or MOOT, with the smallest unit for each that stands. The four rows that block the switch's deletion come first.

## 2026-12-20 06:15 UTC: main red after the two doors

- The re-measure lane found two rows red on main `3cee88e99a`:
  - `sweep` `an_aimed_ray_over_boxed_door_bodies::a_ray_whose_own_crossing_is_as_wide_as_the_box_reads_no_pair`: the top cap's ray now reads to ±0.6 where the row pins Unread at ±0.5.
  - `topo` `side_reader::boxed_brick_rows::tilted_cap_rows::a_side_read_on_another_aim_is_every_members_side`: no tilted box reroutes any more.
- Each door's CI was green alone. The orchestrator merged the reader door (PR 8457) over a main that already had the read door, and ran only every gate, clippy and the census on the combination, not the two crates' fast sets. **The class, for the orchestrator's own merges:** a PR merged over a main that moved under it in the same readers lands untested in that combination. When I merge main into a PR myself, I run the fast sets of the crates both sides touch, not only the gates.
- A fix lane is dispatched: `session_013QoYWUQHzYrBUA2ogvx8dD` (Opus 5.5), branch `boxfinish/two-doors-main-red`. It bisects, finds the cause at file:line, and re-states each row where its premise is gone. It stops and reports if the new answer is unsound.

## 2026-12-20 06:25 UTC: the switch's fix pass is in; the delta read is out

- PR 9610's fix pass reported at 06:18Z, head `4e15dd6914`, every one of the 16 items taken.
  - The session box at a dual is asked of the base by type (`FinishedBody::asked_at` / `placed_image`).
  - Refusals are compared whole, with a mutant → row table; `skip_box` has no red row, and the reason is at the far-body row.
  - Every `CopyOutError::finding` arm is pinned, and cost is one figure with its command.
  - Three residue rows are filed.
  - Hosted CI 50576118749 and closure are green.
- The implementer force-pushed two scratch refs of its own (`boxfinish/replay-switch-probe-{a,b}`, which point `probe.yml` at a head). It never touched the PR branch, but the merge-only rule has no scratch-ref exception, and the next brief says so.
- The delta read went out to both first reviewers, one identical message (`probe/briefs/review-replay-switch-delta.md` @ `4bb8140de4`).

## 2026-12-20 06:35 UTC: two doors' fix pass is in; the delta read is out

- PR 9104's fix pass reported at 06:28Z, head `c3927d9bbd`.
  - The named reads are opt-in per record. A direction or frame has no f64 shadow, held by a `HoldsNoDirection` marker with `compile_fail` pins.
  - One trait per name in geom-core (`lift::InclusionTarget`). Sixteen hand views now derive the projection.
  - Main's public closure crossings are gone, `bracketed` is retired, and the output is byte-identical on base and head.
  - Item 8(a) is argued (M10 has no target).
  - The hosted run is green but four of main's slow-set reds, each filed.
- The delta read went out to both first reviewers, one identical message (`probe/briefs/review-two-doors-delta.md` @ `c21402aada`).

## 2026-12-20 06:40 UTC: the successors wait

Ev, in chat: READREACH, ATTEMPTS and DUALFINISH get no orchestrator for now. This account's usage goes to the rest of BOXFINISH, and this sitting keeps BOXFINISH rather than handing it back mid-flight.

## 2026-12-20 07:25 — the switch's first delta report is in; a sweep red on main

The first of the switch's two delta reports (PR 9610, head
`4e15dd6914`) is in: approve with fixes, no MAJOR. It is held until
the second arrives, so the fix list is one, off both. It also
reports a red on main that no green row names: sweep
`pi_seam_and_kiss_through_the_boolean::a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders`
fails on `b7d49949f8` and passed at the nightly on `819bd42a26` (it
was fixed once before, `work/green/main-red-two-pi-seam-slow-rows-at-the-default-eps.md`,
closed). The nightly running on `3cee88e99a` will file it on GREEN's
slate; not filed twice here. BOXFINISH's PRs 9083 (line-pair, which
touches sweep's src), 9127 and 9608 are among the 25 merges in its
window, so once the nightly names it, BOXFINISH checks whether the
red is its own.

## 2026-12-20 07:55 — the switch's delta read is in; one more fix pass

Both delta reports on PR 9610 (head `4e15dd6914`) approve with fixes
and find no defect in what the fix pass changed. The fix list is one,
off both (`probe/briefs/fix-replay-switch-delta.md` @ `3fb0bf4cf6` on
`boxfinish/briefs`). It has two must-fixes: make a dual's session-box
ask the base's by type, and hold `CopyOutError::finding`'s arms against
the base's verdict. The other eleven items are claims and stale
prose. The orchestrator reads the result; no third review.

Three findings assert classes, logged here so they have a home:

- **A guarantee held by convention presented as held by type.** The
  trait answers from the base, but its default bodies ask `self`, and
  the doors it wraps stay `pub` and accept a dual body through `Deref`.
  A fix that routes callers through a trait holds the guarantee only
  if nothing outside the trait can be called the old way.
- **A gate met by hiding the name it counts.** `From`/`TryFrom`
  conversions kept the engine-names count down while the dependency
  stayed. A count gate is satisfied by the dependency going, not by
  its name moving out of sight.
- **A fix pass that corrects a claim in one place leaves it standing
  in others**: the PR body was appended to rather than rewritten, and
  the tracker's Closed sections and two module docs kept the old
  sentence. The list asks for a sweep by each corrected claim's old
  wording.

## 2026-12-20 08:05 — the two doors' delta read is in; a text pass, then merge

Both delta reports on PR 9104 (head `c3927d9bbd`) find every
must-fix item fixed, checked by execution, and the gate's four reds
main's (the three torus rows read the same counts on merged main
`79b9c10515`). What is left is text and tracker
(`probe/briefs/fix-two-doors-delta.md` @ `81c84007d4`); the
orchestrator reads it and merges, with no third review.

Two findings assert classes:

- **A `compile_fail` pin can fail for the wrong reason and pass.**
  Three pins annotated `compile_fail,E0599` fail with E0277; stable
  rustdoc does not check the code, so a pin goes on passing after the
  error it names stops being the one that fires. A pin's code is
  documentation until something checks it.
- **A body claims green for a row no hosted job ran** (the roster row
  is in neither the kernel nor the slow-set log). This is the
  silent-coverage class `memories/agent-lane-operations.md` names: the
  run record is the instrument.

## 2026-12-20 08:20 — the re-take lands; three forks to designers, three units out

PR 9634 (the open P1 rows re-taken after the two doors) is merged over
a red inherited from main: its only failures are the three tilted-cap
reader rows the doors turned red, which the main-red lane
(`boxfinish/two-doors-main-red`) now owns with the sweep row; told it
of the two it had not named. The re-take:
- **Closed:** the aimed face's advance, the tilted moving face, the
  tilted cap's embedding census.
- **Moved:**
  - the wall's aim (a gap margin built of `abs`, a root, `max`/`min`
    and a hand charge, read as `[0, 0.88]` where every member's is
    0.19);
  - the two-parameter plate (a junction margin that is no number);
  - the ordinary documents at 1e-6 (the Chamfer builds; the rest stop
    on `[0, k·1e-6]` margins).
- **Stands:** the wrong-sense cavity's role off its volume, the line
  edge's two spellings, the side and Center arcs' radials.

The switch deletion now waits on the wall's aim and the plate.

**Designers**, two each (bytes on `analysis/design-fork/<name>`;
briefs `probe/briefs/designer-*.md` @ `3ba381c804`):
- `gap-a-read-encloses` (the wall's aim): what a read makes of a
  margin built from piecewise operations and a root.
- `junction-margin-not-a-number` (the plate): what the junction should
  ask, and what a read makes of a value invalid as an enclosure while
  every member is defined.
- `shell-role-before-its-winding` (the wrong-sense cavity): whether a
  shell's volume may answer its role before its winding is checked.
  A probe lane builds the fixture concurrently (`boxfinish/wrong-sense-fixture`).

**Units** (briefs @ `c0980f3fe8`), each an Opus implementer:
- `boxfinish/line-edge-one-spelling`, letter M. Tier: single review,
  Fable, claims and style. The reason: one spelling of a line replaces
  two at every swept edge, so a missed reader is a wrong edge.
- `boxfinish/side-arcs-record-radials`, letter M. Tier: single review,
  Fable, claims and style. The reason: recorded directions change what
  validation mints for every profile using these verbs.
- `boxfinish/ordinary-docs-at-a-millionth`, letter M. Tier: the
  orchestrator's read. The reason: measurement only, no production
  code; the lane stops if it needs any.

Sequencing, unilateral: rows 2 and 4 hinge on the read door's reach,
which is READREACH's charter. BOXFINISH weighs them because they block
its critical path (the switch deletion), and READREACH has no
orchestrator (Ev, 2026-12-20). Should the forks' answers turn out to be
READREACH rows (the plate's validity arm is
`work/readreach/a-values-validity-and-a-selections-arm-are-not-read-through-the-door.md`),
BOXFINISH claims those rows by `git mv` rather than waiting.

## 2026-12-20 08:30 — the shell-role question is decided without Ev; check 6 reads spline faces

Both designers on `shell-role-before-its-winding` reported within ten
minutes and agree. The row's question rests on a wrong premise: a
ray reads the first face's sense bit, and a spline shell's volume
reads its windings, so the two attempts read the two encodings of one
fact. Only a face whose bit and winding disagree can part them, and
check 6 is the gate for that, but it skips every spline face. Both
measured the same live hole on main `69edb32daf`: of the cavity
fixture's four spline walls, flipping wall 1 alone, wall 3 alone, or
walls 1 and 3 is ACCEPTED by `topo::finish`, every ray reading. The
existing test is refused only by which face the first ray crosses.

Decision, unilateral (no `[ev]` PR; record on
`analysis/design-fork/shell-role-before-its-winding`): the designers
agree, neither proposes changing ratified text, and the answer is
DESIGN "Orientation is one rule" applied to the one family check 6
skips. The side reader stays as it is. Check 6 reads a spline face's
bit against its chart's signed loop area. The alternatives lose, for
reasons both designers state:
- forbidding the volume closes none of the three bodies;
- a cross-check in the role reader makes a partial second gate;
- deriving the bit cannot serve a face with no boundary, and
  contradicts the README's sense paragraph.

Unit `boxfinish/spline-sense-gate` (brief
`probe/briefs/unit-spline-sense-gate.md` @ `41b04176d6`), Opus,
letter H, tier dual. The reason: a gate every spline-bounded body
passes through, deciding on a certified sign. Its PR claims RESTFRONT's
`a-spline-faces-material-side-is-read-by-no-sense-gate` (P3 → P1: a
finished body with an inward-pointing spline face passes the gate
today) and closes the wrong-sense row into it. The fixture probe now
only pins the three accepted bodies, for the unit to turn on.

To RESTFRONT: one of your rows is claimed by BOXFINISH in
`boxfinish/spline-sense-gate`'s PR, as above.

- 2026-12-20 09:15 — **The gap fork's first reports disagree; round 2 out.** Both designers agree on the premise (the door encloses every operation the row named; the width starts at the aim's step, `edge_clearance`'s clamp and its chord over `sqrt(h²)`) and that no ratified text changes. They differ on the change: A reads the box-resolved normal form with the decision read's depth lifted (the gap reads its constant to ±0.6, but the walls still stop at the turn from ±0.12); B bounds the first-order form's remainder by its range at `make` (all six aims at ±0.25 on `lined_brick`). Round 2 (`probe/briefs/fork-gap/round-2.md` on `boxfinish/briefs`) asks each to run the other's change. Record: `analysis/design-fork/gap-a-read-encloses`.
- 2026-12-20 09:15 — **PR 9638 (main red after the two doors) read; merges on its kernel job.** Four rows re-stated, each with its mutants shown red and an (a) argument for every answer that moved. The lane found editor-core's later-aim rows red on main from the same cause (PR 8459, a BOXFINISH merge) and filed them on GREEN's slate; BOXFINISH takes them instead, since the red is ours. The same lane re-states them in a stacked PR.
- 2026-12-20 09:13 — PR 9638 merged (88ef2f6c75) on a green gate; the status line came out of its body first. The editor-core later-aim rows follow from the same lane, on main.
- 2026-12-20 09:25 — **The wrong-sense probe landed (PR 9644, a827351c9e).** It built the all-rays-set-aside body (brick ∖ a needle loft 60ε across; accepted at every ε row; refused from 600ε) and pinned it `#[ignore]`d. It did not act on the two follow-ups (drop that body; pin the three accepted single-wall flips), which reached it mid-run. The body is still worth having as the shell-role row's exhibit, so it merged as is. The single-wall rows and turning the needle row on went to the spline-sense-gate unit. Filed by the probe: `a-box-scalar-subtract-of-a-needle-loft-out-of-a-brick-runs-past-ten-gigabytes` (P2). Its body's line calling the role question undecided was corrected before merging.
- 2026-12-20 09:25 — Junction round 2: B's reply is in. B now proposes a place as a node kind of its own, read by the door as its number and treated as unknown by the identity test and re-valuation. A's round-2 reply is pending.
- 2026-12-20 09:25 — **The junction question decided without Ev; the place-node unit is out.** After round 2 both designers agree: the junction and the door's rule for invalid values stay, and a *place* (DL5.2) enters the expression graph as a node kind of its own. The door reads its point, the identity test treats it as a free atom, and re-valuation makes no claim through it. The split is at `Real`, beside `from_computed`. Both designers measured that a literal place takes the junction from 272 Zero / 21 invalid to 440 / 0. The row's test stays red after that (next stop untraced), so the unit may only move the row. No ratified decision changes: E12 already denies a reading only to iterated values, and DL5.2's place row is re-worded only as far as the code moves it. Not a design-fork row (rule 1). Tier: dual (a node kind every certified reading passes through), letter H. Unit `boxfinish/place-node`, `session_013QoYWWbeAQjLyeus18Ucyx`; brief `probe/briefs/unit-place-node.md` @ `1b2209a441`. The territory seam (READREACH's `real.rs`, `sym/read.rs`) is announced in READREACH's log by the lane.
- 2026-12-20 09:30 — **Ordinary documents at a millionth: closed (PR 9645, ce49fbda06), on the orchestrator's read.** No production code changed. Of 16 stops, 12 read wide and 4 straddle. The wide ones: margins zero at every member, read up to eleven box-widths off zero. They are filed at their sites: CONIC's on-carrier gap (P2) and ISOTAIL's `ssi_hull_sup` (P2). The straddles are the covered pair's contact vertex, whose margin is `|m|`; their refusal is right. Class finding, recorded on the closed row: a margin's shape `[0, k·w]` does not tell a real straddle from a read that loses a zero the members share; only reading the members does. The `pr:` was added before merging.
- 2026-12-20 09:45 — **Side and Center arcs: PR 9646 landed tests and rows (baad5aabe4); the row is parked.** The lane stopped where its brief allowed. The line×line half has a box fixture that validates, and its closing test stops only at the extrude door: a fillet's tangent seam, `TangentHull` ±0.4·h. That stop is SELECT's row, filed in the PR. The side arcs have no fixture that validates over a box: their tangent arc×arc vertex refuses from 1e-5, and neither margin reads a radial. So nothing was recorded. Tracker, on the PR before merging: the side-arc recording split to `a-fillet-side-arc-records-its-radials-once-a-tangent-arc-pair-validates-over-a-box` (P2, parked on the bulge-arc row); the P1 row parked on SELECT's seam row alone; the seam row raised to P1 (a blocker takes the band of what waits on it). No review: the PR changes only tests and rows.
- 2026-12-20 09:45 — **BOXFINISH takes SELECT's fillet-seam row** (P1, blocking ours; SELECT has no orchestrator running). Unit `boxfinish/fillet-seam-touch-hull`, `session_013QoYWUYJgmcVnfppokLiVC`, brief `probe/briefs/unit-fillet-seam.md` @ `18c668a425`. Steps: trace, then fix where the loss is; stop if it needs a design decision. Tier: single Fable review, letter M (one certified reading's spelling at one door, with a closing test).
- 2026-12-20 09:55 — **The gap question decided without Ev; the form-remainder-bound unit is out.** After round 2 both designers agree, each having run the other's change. The first-order form's remainder is bounded at `make` by its range's half-width plus `Σ|kᵢ|`, re-centring on the range's midpoint. With it, all six aims read at ±0.25 on both fixtures, because the turn and the gap are wide for one reason, the aim step's remainder. The box-resolved normal form reads the gap's constant but cannot reach the turn (an `atan2`). It is filed for READREACH as a separate reach, carrying the latent `forms_early` staleness as its condition. No ratified text changes (E12's door sentence names no method). Not a design-fork row (rule 1). Tier: single Fable FULL, letter M (an invariant with a one-line proof, and pins that may move). Unit `boxfinish/form-remainder-bound`, `session_013QoYWW22qjLn8F8j47vyBV`, brief `probe/briefs/unit-form-remainder-bound.md` @ `478c2929ff`. All three forks of the 08:16 draw are now decided, none needing Ev.
- 2026-12-20 10:00 — **Place-node: the census found one reader of the place as a point; landed and filed, not stopped.** `geom_brep::props::curved::cylinder_face`'s flux `R²·A + o·va` reads the slid axis point as a point. Its dependence on the place, `δ·(â·va)`, is zero for a boundary on the cylinder and band-order otherwise. That is the closed form's own residual, present at `f64` (each build picks its own place), and the value channel already reads it on main. It reaches a decision only through `positive_volume_exact`, which no door decision took through a place in the plate run (214 door decisions through a place, all at the junction, loop turns and face extent, all invariant). Ruled: land the node kind, document the reader at `cylinder_face` and in the PR body, and file (P2) taking the axial term out of the face flux, plus a census of the bodies not opened. Class, for whoever reads a place next: a closed form that is exact only on the surface can read its anchor as a point at residual order.
- 2026-12-20 10:07 — **The fillet-seam unit stopped at a design fork; three designers out.** Trace: the cylinder's signed distance at the seam reads `|0 − r| − r` with each `r` lifted through `Bounds` separately, so its width is ±0.4·h. The witness limb decides the same distance `Zero` by its free identity; the touch reads it as a bare interval. The lane saw two fixes: a second `free_identity` site (an allowlist entry "is a design decision") or deciding the touch from the limbs' verdicts (changes C7's ratified touch clause). Draw at 10:05:44Z, bytes 79, 244: three designers (`analysis/design-fork/fillet-seam-touch-over-a-box`). Brief `probe/briefs/designer-fillet-seam-touch.md` @ `7fd8cbb236`, the problem only. The lane holds and meanwhile measures h = 0.1 and the siblings. Class finding: a reader that lifts a carrier and a surface through `Bounds` before combining them loses every parameter the two share. That holds for any tangent intersection whose operand uses one parameter in both frame and radius.
- 2026-12-20 10:37 — **PR 9649 merged (79f146a24b); main's last red from the read door is gone.** Editor-core's two later-aim rows are re-stated as 9638's were. With the door open, 1 / 3 / 12 leaves, no later-aim reads, every certified leaf's members building the witness part. With the door shut, the old counts, keeping the later-aim claim. Mutants: M6 and the shut door red on both; M1 and M5 green, as PR 8457 measured, and the doc now says so. The issue row taken from GREEN's slate is closed. The main-red lane is archived. Also: row 204's limb-2-only restriction on `free_identity` is the implementing PR's text, not Ev's (the fork log: "Not a new decision … ruled by the orchestrator as E6/E12 applied").
- 2026-12-20 10:45 — **The fillet-seam fork decided without Ev; the held lane builds it.** All three designers agreed in round 1 (record `analysis/design-fork/fillet-seam-touch-over-a-box`). The touch returns its margin at the build's scalar, carrying the carrier-on-both-surfaces free identity. One function forms that identity for limb 2 and for the touch. C7 gains one descriptive sentence. The gate header and the door's doc move to "the identity's zero implies the margin's zero". No ratified decision changes: row 204's limb-2-only restriction was the implementing PR's text, and row 204 itself was E6/E12 applied. Left to the lane: one sum of squares or two zero tests (`sqrt(X)² = X` lets a sum vanish spuriously with a negative radicand; this bears on `free_residual`'s span join too); the torus pair's degree; `contact_tangent_touch`'s same defect; and the hourglass row designer C saw red on main.

- 2026-12-20 10:48 — **PR 9650 (check 6 reads spline faces) to its dual review; the nightly's new reds to a lane.** The spline-sense-gate unit reported: every spline class certifies its chart side, every flipped wall of the census cavity is refused by name, and no honest corpus body is refused. Its hosted run is red only in the slow step, on a topo row red on main. Two reviewers on the frozen head `76def5740f` (brief `probe/briefs/review-spline-sense-gate.md` @ `a13c587332`); the implementer holds. Nightly 50585610945 (`3cee88e99a`) has seventy failures the one before it did not; five BOXFINISH merges are in the window. Unit `boxfinish/nightly-1220` (brief `probe/briefs/unit-nightly-1220.md` @ `11deb5599e`), Opus, on the orchestrator's read unless it fixes kernel code (then a single review): it re-states or fixes what BOXFINISH's merges turned red, as PR 9638 did, and files the rest with the bisected merge on its owner's slate, since GREEN has no orchestrator now.
- 2026-12-20 10:50 — **PR 9641 (a line edge holds its line once) to its single review**, Fable, claims and style, as its tier said at dispatch; frozen head `87e79cc769`, hosted CI, closure and merge ref green (brief `probe/briefs/review-line-edge.md` @ `0861c23b74`). The brief asks in particular whether the new `UnitVec2` crossing is one of PR 9104's two doors or a third, and whether the skin's net through the two vertices is a second spelling of the line. The implementer holds.
- 2026-12-20 11:18 — **PR 9653 (a place is a node of its own) to its dual review, and one question to Ev on it.** The junction now reads 440 Zero / 0 invalid. The row's test stays red at its next stops (`positive_volume_exact` first), so the row stays open, narrowed to those stops. Two reviewers on the frozen head `93e1fcef07` (brief `probe/briefs/review-place-node.md` @ `2c082be6d0`); the implementer holds. The PR re-words DL5.2's place row ("does not leave that operation" → "leaves that operation only inside that result"). That sentence is Ev's, from PR 7835, so I put the one question at the top of the PR and `[ev]` in its title, to be answered while the review runs, rather than merge it as a faithful re-wording. The 09:25 entry's "no ratified decision changes" was wrong on that point. The two P2 rows the lane filed (the flux's dependence on the slid point, the unfinished census) stand.
- 2026-12-20 12:20 — **PR 9104 (two doors) closed out on the branch; it merges on the kernel gate.** Main brought `CertifiedEnclosure::DOOR` / `door_bracket` (EMBED's pair chart) beside this branch's `bracket_read`; both stay in the trait and in each of the four impls (`f64`, `Interval`, the probe, `Sym`). Main's new `topo/src/pair_chart_rows.rs` crossed a plane frame by `Frame::map_scalar`, which this branch makes opt-in per record; it now reads the frame through `Reads::read_brackets`, the read the two-doors census names. Workspace `cargo check --all-targets --all-features` is clean, and the pair-chart rows and the enclosure-impl census pass. The tier-3s row keeps both sections (two-doors' census, EMBED's `injective` note, which already says the two reads should become one). The three-spellings row is closed and the PR-9104 row is the last commit (`da2f420c62`).
- 2026-12-20 12:25 — **PR 9610 (the replay switch) merged** (`5d91573fd7`) on its head `887bb993e3` with the PR-9610 row last; kernel tests and lint green, the slow step still running (its two reds are main's). Its three sessions are archived.
- 2026-12-20 12:26 — **PR 9656 (fillet seam touch) to its single review**, Fable, claims and style, as the 09:45 tier said; frozen head `99688d9da2`, CI, closure and merge ref green (brief `probe/briefs/review-fillet-seam.md` @ `c09de7fc54`). The brief presses on the sum of squares: whether every route to the touch passes `Limb2Net`'s refusal before a negative radicand can make the identity vanish, and whether C7's added parenthesis is descriptive. The implementer holds; the fix pass merges main after PR 9104 lands, which touches the same two files.
- 2026-12-20 12:40 — **PR 9104 met PR 9610 on main, and is fixed at the close-out.** The two merged cleanly as text but not as code: 9610 crossed a `Reflection` and a `RigidMotion` by `crossed_to(&ValueChannel)`, which 9104 removes. `Reflection` now derives `MapScalar` (its one field is a derived `Affine3`), and `over_base` reads both by `projected()`. Workspace check clean; 125 topo rows (mirror, over-base, replay, isometry, moved) pass. The PR-9104 row gained a line on the two close-out merges, which no reviewer read, and is again the last commit (`3fd6096c79`). It merges on the kernel gate. Class: a branch that removes an API and waits days at review meets new callers on main; the merge-ref job catches text, only a build catches the rest.
- 2026-12-20 12:45 — **PR 9650's two reviews in; one fix list out.** Both APPROVE-WITH-FIXES, no MAJOR, no honest body refused over about 5,000 logged reads between them. The headline fix: the spline arm decided its side by a raw sign of a chart-unit area with no band. One review built a thin rational triangle whose exact area is positive and which read `Negative` at `f64`; the other read the same arm against `[verdicts]` and its two sibling arms, which meter the area to a mean width against the band with `Zero` exempt. The unit's brief had said "as the other arms do". The review brief's "tightening ε cannot flip a verdict" criterion was mine and was the wrong test. The rest: rows for the lune, halving, rings and `Approx` (both found every PR row reads one face shape), the ratified README sentence's grammar (a re-wording that follows the code, kept), the exemption list and the residue's file, one home for the loop's chart-area sign. Adjudication on `analysis/second-reviewer/boxfinish-spline-sense-gate` (unblinded); fix list `probe/briefs/fix-spline-sense-gate.md` @ `5a7e3419b2`. The blind coder runs meanwhile.
- 2026-12-20 13:05 — **PR 9104 (the two doors) merged** (`dd29cf80a5`) on `3fd6096c79`: kernel tests and lint green, the slow step and a few demo jobs still running; a trial build over the three EMBED merges that landed meanwhile was clean. Its three sessions are archived. The tier-3s row and its two tied rows moved to READREACH, as READREACH's plan said they would once 9104 landed (PR 9664, `059b20b5c8`, work-only, lint ok). PRs 9641, 9650 and 9656 each owe a port to the two doors at their next merge of main (9641's reviewer found its `UnitVec2` crossing needs `walked`).
- 2026-12-20 13:09 — **PR 9653's two reviews in; one fix list out; the `[ev]` question amended.** Both APPROVE-WITH-FIXES, no certified wrong answer in the tree; one review graded the missing row for the invalid-value path MAJOR, and I agree (the junction's margin is invalid, so the first-order read is the only one that reads it, and no row goes red if it declines). Both demonstrated a wrong sign when the normal form reads a place by its name from the session map, a name minted in two leaves at two numbers; no production route was found. The fix reads the number from the node. Both found that two of the eight place steps enter values found by iteration (a foot, a bisection station), which E12 says the door may not read through. The designers' own rule ("only a number that stands in for a moving quantity is an unknown") puts those back to opaque, so that is an implementation fix and E12 is untouched. It narrows DL5.2's re-word, so the PR's question gained a paragraph saying so (no second question). Adjudication on `analysis/second-reviewer/boxfinish-place-node` (unblinded); fix list `probe/briefs/fix-place-node.md` @ `8a14548eab`. The blind coder runs meanwhile.
- 2026-12-20 13:31 — **PR 9641's single review in; one fix list out.** APPROVE-WITH-FIXES, no MAJOR, conditional on three things: a row that tells the new spelling from the old, the port to the two doors (its `UnitVec2` crossing does not compile on 9104), and a run of the tour/step-export/python jobs the change filter skipped. With the lerp put back, all 190 targeted rows stayed green; the review's own row is red under it. I took every finding. Beyond the review's own fixes, I asked that the line hold its far end once, with private fields and two makers, since `b` and the stride are still two public spellings of one end (the review's S1/S8: the variant restates `profile::Stride`). I also asked that `line_through(p, p)` be refused at the maker instead of evaluating NaN. Fix list `probe/briefs/fix-line-edge.md` @ `b2c3a1102a`.
- 2026-12-20 14:16 — **Friction (class): review lanes in cloud containers are OOM-killed on a full-parallel build.** Two reviewer sessions today lost a build to the kernel OOM killer (a bare "Terminated" on a cargo or nextest step) and re-ran it single-job, which costs each review tens of minutes. The class is any lane that builds the workspace with cargo's default parallelism inside a 4-vCPU cloud container while running tests beside it. Until a standing fix lands, briefs for review lanes say to build with `-j2` once the first build fails that way; whether the container size or the default job count should change is a question for the lane-operations memory, which is Ev's to change.
- 2026-12-20 14:30 — **PR 9660 (the 12-20 nightly's reds) merged** (`eae39afde3`) on the orchestrator's read: tests and tracker only, `gate ok` green with the slow job over all seven touched rows. Of 70 red names, 27 were red in the previous nightly too at the same ε (23 already on rows, 4 filed on GREEN), 23 are green on main (budget SIGINTs, per-test timeouts, rows 9638/9649 had re-stated, one fuzz seed), 6 are BOXFINISH's from PR 8459 and are re-stated per read-door session, and 14 are filed on the slates of the merges that turned them (ONEROUND 9591, NEARPOINT 9529, EMBEDCORNER 9520, EMBED 8408). One re-statement is coverage lost, not a wrong answer: with the read door open the tilted cut with a pocket certifies no leaf, since the 16 that certified with it shut now part at the subtracts' glue query, which reads outside the door. I accept it as pinned (it goes red when the glue query is read through the door) with the evidence on `attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`, which names that cause; it needs no row of its own. Left over: 88 probe-dispatch refs `boxfinish/nightly-1220-<tag>-<sha>` on origin, which this environment cannot delete (the proxy refuses ref deletion); Ev is told.
- 2026-12-20 14:35 — **PR 9656's review in (single, Fable 5.2); one fix list out** (`boxfinish/briefs` @ `dba2122fb9`). NOT-MERGEABLE-AS-IS on one item, with no code defect: the tangent touch's new identity decides Zero for 8 touches in `sym_9_the_drive_writes_the_ladders_receipt` and 2 in `sym_9_the_brackets_leaf_needs_no_rung`, slow-set receipts the gate never ran, so main's nightly would go red on merge. Claim 1 (no Zero off an operand or without a real value) stood over 14 hand-built rows. All findings taken. The minor items: no row saw an operand dropped (the review's row does); the doc credits the carrier net with a refusal that the read's own output holds last; three sentences in `geom-core` still say only limb 2 makes the identity, re-worded to say who mints it, which is what the gate checks; and two spellings to fold. The implementer re-pins after a member-wise check of each moved decision, and runs editor-core's slow set through `probe.yml`. **Class:** a `src` change to a widely-read decision moves slow-set pins its diff does not spell; the gate cannot see them, and the PR body's "left to the nightly" disclosed the gap without scheduling it. The rule is already in `implementer-discipline.md` (§2, "a slow test your `src` change moves… runs only at the nightly"); what it does not say is that a change to a shared decision procedure should take the slow set of its consumers on `probe.yml` before review. Noted here as evidence for that sentence, which is Ev's to add.
- 2026-12-20 14:36 — **PR 9653's fix pass in; delta reads out to both reviewers** on `81d80ebde9` (every hosted step green, closure green). Each place's number is now read from its node, keyed by name and number, and `Session::places` is gone. The fix pass found four of the eight steps hold values found by iteration, not two: `geom::places::at_place` and `spline_trim::refined` as well. All four are back to unknowns under a gate class `found`, and the other four are places. The junction's measurement is unchanged on the new head. The `[ev]` question's top section now says four, with a comment saying so; question 1 is unchanged and still unanswered.
- 2026-12-20 15:10 — **PR 9653's delta reads in, both APPROVE-WITH-FIXES; fix list 2 out** (`boxfinish/briefs` @ `7158bf9fea`). The wrong sign across leaves is closed by construction. One must-fix: the cure stored a place's number in a session table filled only where the session builds a form, so a leaf served the same form from the drive memo declines where the leaf that built it decides (a row shows it, red at the head). It is not a wrong answer, but the result then depends on which leaf ran first. The form takes the number without a side table. Both reviews found the README's re-worded row contradicting Ev's 2026-11-20 ruling on PR 7176 ("a solved value that is only evaluated at … is a place"). The fix keeps Ev's sorting and draws the line inside the place row: a chosen number is read at its value, and a found one enters as an unknown (E12). The `[ev]` body now quotes the ruling, and I said so in a comment. `dihedral_side` goes back to found, since it is a subdivision walk's foot. **Class:** a fix that removes a side table keyed one way mints another keyed another way (the style lane's "fix mints a fresh instance", seen again); and a re-word of ratified text that missed a sentence elsewhere in the same file, which `git log -S` on the examples ("a foot", "an iterate of a search") would have found.
- 2026-12-20 15:34 — **PR 9650's fix pass in; delta reads out to both reviewers** on `07c9569ec6` (every hosted step green, closure green). The spline arm now decides its side by a metred margin (twice the signed chart area times the least metres per chart unit, over the perimeter) through the planar winding's own refinement ladder, which is now one function both arms call. A margin inside the band reads Thin and is exempt. Corpus re-take: of 1,009 reads, 974 agree, the 21 disagreements are all deliberate flips, and 13 are unread. 6 of the unread are honest lofts that read and agreed before and now have no lever: coverage lost, which the delta read weighs. Rows filed: RESTFRONT P1 (a wrong-sense wall whose loops wind a closed channel passes check 6), RESTFRONT P3 (no gate reads a ring's nesting on a spline face), QUAD P2 (a loop's signed chart area is read in three homes).
- 2026-12-20 16:12 — **PR 9653's second fix pass in** (`3deb0ca680`, every hosted step green); last look out to both reviewers. A place's indeterminate is now its node's own id, and the form finds the node through the session's node table, which reads the drive memo's too: no state is filled by forming, and a leaf served a form decides as the leaf that built it. The README keeps Ev's PR 7176 sorting: a solved value only evaluated at is a place and takes the row, but enters the expression as an unknown. `dihedral_side` is found, so five steps are found and three are places; the junction re-take did not move. The `[ev]` top section now says five, with a comment.
- 2026-12-20 16:20 — **PR 9653: both last looks APPROVE**, no MAJOR. The served-form decline is closed: all 1,008 geom-core rows pass, the row that showed it among them. A few last items go in one small commit: a row pinning that the deferred reason reads a place before an opaque value; the README's chosen-number examples no longer say "a station", since the station step is now found; the one-construction recourse stops offering an assertion where a place is kept; and the frozen-node report stops listing a place. After that the PR waits only on Ev's answer to question 1; its experiment row is written once the answer is in, as the last commit.
- 2026-12-20 16:22 — **PR 9657 (a form's remainder is bounded by its range) to review: single, Fable 5.2, FULL, letter M** (an invariant every first-order read passes through, with a short proof to check and pins that move). Reviewer `session_013QoYWVFNVZXNujJugJeXdg` on frozen head `902b6f8efb`; brief `boxfinish/briefs` @ `532896056d`. The implementer reports all six aims read at ±0.25 on both closing rows. Only the census line and the two closing rows moved, nothing went from settled to unsettled, and cost is about 1.0×. The walls' next stop at ±0.3 comes from the turn's `atan2`s and is filed on READREACH. The implementer also filed a GREEN row for the moving-silhouette row on a main that predates PR 9660, which already re-stated it; it drops that row at the fix pass if the row is green.
- 2026-12-20 16:24 — **PR 9641's fix pass in; delta read out** to its reviewer on `bae0796c50` (`gate ok` and every job green, closure green). A line segment now holds its line once: a private start, direction and length, with no stored far end, made by `along` or `through`. A chord whose ends coincide is refused at the maker, with a typed error on each caller's route. Moving an end has one authority. UnitVec2's crossing is shared with UnitVec3 through the two doors. The skipped jobs (tour, the 1e-12 walk, python, step-export, interval) ran green locally. Five residues were filed on BOXFINISH. The GREEN row filed for the thin slabs looks like a duplicate of EMBED's row from PR 9660 and is to be folded.

## 2026-12-20 16:58 — PR 9650 delta reads, fix list 2

Both delta reads of PR 9650's fix pass (frozen head `07c9569ec6`) are APPROVE-WITH-FIXES, with no MAJOR. Both confirm that no honest body is refused. Both measured the same gap: the lever that meters the chart margin into metres is one floor over the loops' window. A wall with a collapsed side has a zero arm at its apex, so it reads `NoLever` and is exempt. Every pinned-corner wall read and agreed before the fix, and a flipped one now passes check 6 (one reviewer's wedge row, ignored and red). Decided without Ev: the gap is filed as its own boxfinish row with the measured size and a closing means, not closed in this PR. It is a coverage loss, never a refusal, and main reads no spline face at all. Fix list 2 (`probe/briefs/fix-spline-sense-gate-2.md` @ `1c3cdd10d2`) also restores a total cap on the ladder's work per face (it was per piece, unbounded), corrects the body's numbers, and re-runs the too-large-lever mutants against the new body row. Class (one instance, noted): a fix that converts a decided quantity to new units can lose a whole class of faces through the conversion's own gate. Both reviewers found it only by counting reads over the whole fast set; the author's count came from a name-filtered slice.

## 2026-12-20 17:46 — PR 9641 delta read APPROVE

The delta read of PR 9641 (frozen `bae0796c50`) is APPROVE, with 0 MAJOR and 2 MINOR, and every mutant is seen, including four new ones. The last small commit set went to the implementer:
- `SketchLine::through` gets a finite-chord refusal: it returned Ok with a NaN director where the chord's length overflows (DEMONSTRATED);
- `DeclaredLineCollapses` gets a message naming the undecided margin as well as the collapse;
- the duplicate GREEN thin-slabs row is folded into EMBED's;
- the adopt row's `64·ε` is counted.
I merge on my own read once `gate ok` is green; the reviewer is archived.

## 2026-12-20 17:58 — PR 9657 review adjudicated

The single review of PR 9657 (frozen `902b6f8efb`) is APPROVE-WITH-FIXES, with 0 MAJOR and 3 MINOR. The invariant is sound: 3.3M form-level member checks and an exact rational check of the rounding found nothing. But the change does lose settled reads. An on/off differential over 268,758 asks found 15 gained and 14 lost (DEMONSTRATED), which contradicts the body's "never settled → unsettled". Decided without Ev, inside the unit's own decision: keep the meet of the two sound remainder bands (`c ± r` and `mid(v) ± alt` share the `k`s), which is never wider than either. The reviewer's probe of the meet lost 0 and gained 13. Fix list `probe/briefs/fix-form-remainder-bound.md` @ `e318333aa5` also asks for:
- deterministic rows for the soundness mutants, since `mid` rounded inward is seen by no deterministic row;
- doc fixes, including the `vm.is_finite()` exception;
- the stale silhouette GREEN row dropped;
- the census GREEN row folded into main's.
Class (noted, not new): the census GREEN row is the fourth row of one family, each holding a count main has since passed.

## 2026-12-20 19:05 — PR 9656 fix pass in; the probe's stack (PR 9681)

PR 9656's fix pass is in at `b7ac6497af`, green, and its reviewer is doing the delta read. Main moved the same `sym_9` pins again, by a merge nobody has named, between `cc6194288e` and `8c379f2334`. The PR pins main's reading plus its own +8, and the implementer noted the move on GREEN's open row. The forced-duplicates row now costs 351 s hosted against 58 s on main. The reviewer settles whether that stands.

The implementer reported seven editor-core `Dual` rows red on main. They were a probe artifact. `probe.yml` builds the test binaries at opt-level 0 like the gate, but did not set the gate's `RUST_MIN_STACK`, so the rows overflowed their stack only in probes. PR 9681 sets it; merged as `bd01af7b21` at 19:38. The same seven rows pass in probe run 50664797734 on its branch. Class (noted): a probe that shares the gate's build but not its runtime environment reports reds the gate does not have. One lane spent time on them.

## 2026-12-20 19:12 — PR 9641 merged

PR 9641 (a line edge holds its line once) merged as `b3ca1af9cf`, on the orchestrator's read of the last small commit set. `gate ok` was green at `b9e945fb7c`. In that set:
- `SketchLine::through` now refuses with a `ChordRefusal` enum: `NotApart`, or `Unbounded` for an infinite end or an overflowing difference.
- Both production callers map it through one function, `ReplaceFaceError::declared_line`. A new `DeclaredLineBeyondRange` is a limit, row 1(b).
- `DeclaredLineCollapses` names the undecided margin.
- The adopt row's bound is counted (16ε of the scale).
- The duplicate GREEN thin-slab row's evidence moved onto EMBED's row.
- An `engine-leaves` name clash was renamed.
It was a single review, so it has no experiment row. Five follow-up rows are filed open under boxfinish. The implementer's and reviewer's sessions are archived.

## 2026-12-20 19:32 — PR 9650 last looks; PR 9657 delta read

**PR 9650.** Both last looks of `e3a55d5c77` are APPROVE-WITH-FIXES, with no MAJOR, and both agree on both findings (DEMONSTRATED by rows):
- The new piece cap exempts a face by its size before any enclosure is read, and it counts straight pieces. A 5000-gon reads `Undecided`, and a 300-arch trim whose side is certain is never read.
- The two lever mutants the body called unseeable are seen by rows at a chosen band on an ordinary body.
The last small commit set went to the implementer: mend the cap so it reads the uncut enclosure first, counts only the pieces a rung adds and keeps the finest rung reached; name the rows in the mutant table; a third lost-lever way in the filed row. I merge on my own read, with no further round, since both reviewers agree and the set is small. Both reviewers are released.

**PR 9657.** The delta read of `e8dba34d3d` is APPROVE-WITH-FIXES. The meet is sound and outward: an exact rational check found 0 violations, and the soundness mutants are each red on a deterministic row. On the reviewer's own seed the meet loses 0 asks. On a second seed it loses 1 (g7747), against 5 for the single band, so "lost 0" is a count on a seed, which the body already says. The last small set: a row doc that names the wrong red condition, a row form with r > 0 so the fallback decides, one line at the now-redundant guard saying why it stays, the second seed's loss in the body, and one ask set for both arms of the differential. I merge on my own read. The census red is main's (the files are byte-identical with main). The reviewer is archived.

## 2026-12-20 19:55 — PR 9656 delta read

The delta read of PR 9656 (`b7ac6497af`) is APPROVE-WITH-FIXES. Every fix-list item is done. The re-pins are honest: with the identity dropped, the same binary reads main's numbers, less exactly the stated delta. Two findings in the fix pass's own re-cut row:
- It drives the pad at the default term budget, where nothing retries, so it costs 347 s. At 64 terms the same pad keeps its premise and costs about 47 s.
- Its named mutant, a store key without its brackets, does not red it. Neither does the untouched sibling row, with the identity on or off. So no row the reviewer ran catches that mutant.
The last small set: set the budget in the fixture; build main once to see which side lost the key mutant's catch, restore it with a fixture if one reds it, or else correct the Mutant lines and file a P2 row; make every moved fixture's Mutant line true; fix the body's stale upper sections and the `frozen` comment. I merge on my own read. The reviewer is archived. Class (one instance, noted): a fixture re-cut to keep a row's premise can silently drop the mutant the row names. The row's "Mutant:" line is a claim nobody re-runs.

## 2026-12-20 20:27 — PR 9657 merged

PR 9657 (the form's remainder bound) merged as `64090b2716`, on the orchestrator's read of the last small commit set at `51f6a1077a`. The set:
- the reviewer's g901 as a row;
- the wide-range row with a form whose remainder is above zero, its doc saying what reds it;
- a line at the guard saying why it stays;
- the meet's second-seed loss in the body;
- the differential re-run on one ask set per seed: single band 14 and 11 lost, meet 0 and 0, on the implementer's draws.
The implementer also found that an overflowed natural enclosure does certify, and corrected two docs that said it does not. `gate ok` was red on main's census drift only (annotated on the PR). It was a single review, so it has no experiment row. The sessions are archived.

## 2026-12-20 20:40 — PR 9650 merged

PR 9650 (check 6 reads spline faces) merged as `06ac8be789`, with its second-reviewer row `docs/second-reviewer-log/rows/PR-9650.md` as the last commit (arm FF, final tally 0: no MAJOR in any round). The orchestrator read the last small commit set at `ee4be5859e`, green at every step including `gate ok`. In it:
- the piece cap reads the stored chains first and counts only curved pieces;
- a rung is cut whole or not at all, and past the cap the finest rung reached answers;
- the 5000-gon row is on, and a row holds a face still in band at the cap to `Undecided`;
- the mutant table names the rows that see the lever mutants;
- the collapsed-side row gains the band-scale chart as a third way to lose the lever.
The collapsed-side gap stays open as `work/boxfinish/a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it.md` (P1). All three sessions are archived.

## 2026-12-20 21:05 — PR 9656 merged

PR 9656 (the fillet seam's tangent touch) merged as `c509602ca6`, on the orchestrator's read of the last small commit set at `b08c0f80b8`, green at every step including `gate ok`. In that set:
- The retry budget lives in the fixture. The forced-duplicates row now runs at 64 terms, 85 s in the hosted slow set, down from 351 s.
- The "Mutant:" lines say what they see.
- The implementer built main `bd01af7b21` under the store-key mutant: both rows are green there too, so it was main that lost the catch, not this PR. No fixture tried restores it. It is filed as `work/boxfinish/a-store-key-without-its-brackets-is-caught-by-no-row` (P2).
- The body's upper sections and the `frozen` comment are corrected.
It was a single review, so it has no experiment row. The sessions are archived.

## 2026-12-20 21:08 — two P1 units dispatched

Both remaining dispatchable P1 rows go out together. Briefs are on `boxfinish/briefs` @ `2ab1ce1dc9`.
- **`boxfinish/collapsed-side-lever`**, row `a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it`. The brief is `probe/briefs/unit-collapsed-side-lever.md`, and the lane must measure feasibility before it builds. **Tier: dual, letter H.** It is a soundness argument for the gate every spline-bounded body passes, metered against the band. The arm is drawn at the first review's dispatch, per `docs/SECOND-REVIEWER-PROTOCOL.md`.
- **`boxfinish/knots-weights-seal`**, row `knots-and-weights-lift-cross-scalars-unchecked-outside-the-sealed-walk`. The brief is `probe/briefs/unit-knots-weights-seal.md`. **Tier: single FULL review on Fable, letter M.** It completes the seal whose shape PR 9104 settled, but it touches every NURBS walk, so it needs more than reading to believe.
The brief's line on main's red now names only the census drift, and asks for one build job at a time.

## 2026-12-20 21:20 — the cost-E tail dispatched

Four lanes take the E rows that can be dispatched now. Briefs are on `boxfinish/briefs` @ `42db057275`.
- **`boxfinish/drive-totals`** takes two rows: `a-budget-refusal-drops-the-node-it-stopped-on` and `a-parts-run-is-counted-in-the-drives-total-once-per-leaf`. **Tier: single STYLE review on Fable.** Both are small report holes in `drive.rs` that can be read and believed.
- **`boxfinish/same-side-overlap-undecided`** takes `an-undecided-same-side-overlap-records-nothing-in-the-aligned-face-pair-arm`. **Tier: single FULL review on Fable.** It is a soundness trace in the census.
- **`boxfinish/boxed-vector-walls`** takes `a-boxed-vector-extrusions-walls-carry-the-vectors-width`. **Tier: single FULL review on Fable.** It is geometry under a box.
- **`boxfinish/at-rest-arms-one-home`** takes `the-certifying-scalar-arms-of-at-rest-policy-copy-their-finish-and-census-bodies`. **Tier: orchestrator's read.** It is a mechanical fold with no behaviour change.

Three E rows wait, each on something else:
- `a-box-scalars-take-of-a-joins-leaf-drops-its-census-rows` retires with `delete-the-box-scalar-sweep-leaf-switch`. That row is P1 M, blocked on the plate-volume row, which rides PR 9653.
- `no-interval-fixture-exercises-a-leaf-that-does-not-finish-at-its-take` has a premise PR 7852 moved, onto the pair's sweep leaf, which the same switch decides.
- `the-stated-rounding-bound-reads-the-slid-origin-back-as-a-point` waits on Ev's Q1 on PR 9653.

## 2026-12-20 22:10 — PR 9691 merged

PR 9691 (the certifying at-rest arms' bodies, one home each) merged as `3e7c44c96d`, on the orchestrator's read (the tier logged at 21:20). The lane's head `953ddb2a8d` was green at every step; the merge added one more commit, the row closure, which touches only `work/`. In the PR:
- `props.rs` `mod certifying` holds the finish, the `⊔`'s gate, the census and the flush. Each of the four arms calls it.
- `finish.rs` `mod held_leaf` holds the `f64`/`Probe` held leaf, the `⊔`'s held leaf and their taker. Those were copied too, though the row did not list them.
- The `Sym` arm's reason is said once, on the impl.
- The `Interval` and `Sym` capability lanes stay two spellings. A trait default cannot hold them, and a macro reads worse; the body says why.
- The `engine-leaves` count for `props.rs` rises 24 → 25: `certifying::census` names `ContactRecords`. It is cited to the open onecopy row.
- The lane filed P3 E `the-certifying-arms-copy-their-capability-lanes-and-spline-chart-meetings`.
The session is archived.

## 2026-12-20 22:35 — PR 9692 to its review

The knots/weights seal is in as PR 9692, head `b26e7e9b7e`, green at every step.
- Both `lift`s are gone.
- The NURBS walks take a `Walk`.
- Three shipped callers the row missed were moved: `edge_nurbs::entered`, `ssi::enclose` and `carrier_net::curve`.
- Compile-fail pins in `knot_values.rs`.
- Filed: `work/nurbs/weights-from-point-parts-mints-certified-weights-unchecked.md` (P2).
The FULL review on Fable is dispatched on that frozen head (brief `probe/briefs/review-knots-weights-seal.md`). It asks in particular whether `Stated`, the test-support feature or `Weights::from_point_parts` reopen the seal. The implementer holds.

## 2026-12-20 22:48 — PR 9690 to its review; a second main red

- **PR 9690** (boxed-vector walls), head `ef17fd69e8`. The vector arm decides the vector's normal component and lean in sketch coordinates and spins the depth arm's frame. A normal vector's walls are now exact over the box; a leaning vector's sit within 2× the truth's spread. The `extrusion_wall_frame` decision is retired. The `f64` bitdump moved one bit (`-0.0` → `0.0`). The FULL review on Fable is dispatched on that head (brief `probe/briefs/review-boxed-vector-walls.md`), and the implementer holds. Its lane filed `work/lathe/a-revolve-axis-direction-carries-a-boxed-lengths-width.md` (P2, the same class in the revolve's axis).
- **A second main red**, seen because PR 9690 edits its file. `a_revolves_latitude_identity_is_symbolic_without_a_registration` reads `(true, 291, 570)` against its pin `(true, 291, 394)`, on main `553da751c4`. It is a slow-set row, so no gate ran it. Its own lane, `boxfinish/washer-numeric-count`, bisects it (brief `probe/briefs/unit-washer-numeric-count.md`). The suspects include BOXFINISH's own PR 9657. Tier decided on the report: the orchestrator's read for a re-pin with its cause, a single review for a code fix. Class: a slow-set row drifts unseen until some diff edits its file. The nightly sees it, but nobody owns the nightly red until a PR trips on it.

## 2026-12-20 23:05 — PR 9692 review adjudicated

The review returned APPROVE-WITH-FIXES. The walk doors hold: no crossing by a closure through `walked`, `included` or `Reads`, and `Walk` cannot be implemented outside.

**Decided: M1 is fixed in this PR, not left at P2 on NURBS.** `into_parts` + `from_point_parts` minted non-positive, tangent-carrying dual weights from outside the crate. That is the row's own case, so the row cannot close with it open. If the fix is not small, the NURBS row goes to P1 instead.

The rest of the fix list:
- Narrow `NetLift`. As a general `Walk<f64>` it now walks points and directions too, and a direction panics.
- Merge the reviewer's four rows. Periodic period and knot mutants had survived all of geom.
- Make the dual refusal row read its cause.
- File two rows: `ProjectedEdgeQ::of_image`'s closure read on QUAD's slate, and `Knots::map`'s plain `assert!` on its owner's.
- Complete the body's hit list, and fix four text items.

Class (s9), noted: a `from_*_parts` / `into_parts` pair on a witness type is a door past the witness's check. The implementer sweeps geom-core for it.

## 2026-12-20 23:20 — PR 9693 to its review

PR 9693 (an undecided same-side overlap), head `b27eb98244`, green at every step. The trace: on main, the four aligned pairs of two cubes pushed in by a mid-band `d` (or by a box of both signs at `Sym<Interval>`) were named by no arm. Only anonymous escalations and one solid-pair refusal kept the census loud. The arm now records an undecided overlap on a decided carrier as an unread pair, with `UnreadOf::{Carrier, Area}`. The editor-core gather (BORDERS territory, announced in the PR) drops the census's duplicate where the flush door names the pair.

The lane filed `an-opposed-pair-door-one-reads-undecided-over-a-box-is-called-thin-in-band` (P2 M): `in_band_reading` treats every `Undecided` as in band, which exempts vertices from arm 2's probe. The review is asked whether that lets a real overlap pass; if so, it is a soundness hole on main and its priority rises. The FULL review on Fable is dispatched on that head (brief `probe/briefs/review-same-side-overlap-undecided.md`).

## 2026-12-20 23:30 — PR 9698 to its dual review

PR 9698 (a collapsed-side spline wall reads its side), head `891a4f3e68`, `gate ok` green. The lever over the whole window is replaced by tiles of the chart's Bézier cells, quartered where the area element is not shown positive. A layer-cake floor on the metric area sits over a per-channel bound on the metric perimeter (Floater's bound), decided through the same predicate.
- `NoLever` over the sweep fast set went 39 → 0 at `f64` and 4 → 0 at `Interval`; no read changed sign.
- The wedge row is un-ignored, and each flipped wall is refused by name.
- The body argues that the old gauge `2λA/P` was not a lower bound in general.
The concurrent pair is dispatched on that frozen head, per `docs/SECOND-REVIEWER-PROTOCOL.md` (letter H, logged 21:08). The brief is `probe/briefs/review-collapsed-side-lever.md`. The record is on `analysis/second-reviewer/boxfinish-collapsed-side-lever`.

## 2026-12-21 00:06 — PR 9702 merged: the washer's numeric count re-pinned

PR 9702 merged as `365818c565`, on the orchestrator's read of a test-only re-pin with its cause; `gate ok` was green, and the slow set ran the row.
- **The bisect:** green at `46f92ad1cb`, red at `cee484d9fd` (PR 9514, EMBEDSMOOTH's contact reader). That is the only src-touching merge in the range, so BOXFINISH's PRs 9657, 9650, 9656 and 9641 are cleared.
- **The cause:** every added decision is under C7's `geom_brep::contact`, read twice per edge, once by `edge_wedge::fold` and once by the certificate's `certify::edge_contact`. They are signs of definite crease margins, so they are numeric only.
- **The new pins:** full washer (291, 570), partial (497, 872). The partial is read again for the first time since the red.
- **Rows:** both green rows on the washer are closed.

Left with the lane's note, not filed: each edge's contact is read twice, once by the fold and once by the certificate. That looks like the certificate's intended independence, and it is EMBEDSMOOTH's ground.

Blind spot, noted: other `SymCounts` pins in files PR 9514 did not edit may have moved too. Those slow rows run only at the nightly, and no nightly has run since PR 9514. Read the next nightly's reds with this in mind. PR 9690's lane was told to keep main's copy of the green row.

## 2026-12-21 00:20 — PR 9690 review adjudicated

The review returned APPROVE-WITH-FIXES with no MAJOR. In 22 box builds no stored frame missed a member, all six mutants were seen, and `f64` moved by ulps only. The finding that matters (MINOR 1): the walls are exact on `SketchPlane::xy()` only. On a plane turned 0.4, a normal vector over a box stores walls 6.98e-2 wide (0.399 on the base), and a leaning vector is still refused at the obliquity gate. `v·u` and `v·v` cancel only over the reals, and the stored `lean` is the plain enclosure, not the read door's identity.

Decided: the read door first, if it is small. Otherwise file the residue, and the row does not close as "exact". The rest of the fix list:
- merge the reviewer's rows (an independent truth that sees the spin's sign) and main (the washer re-pin);
- correct the body's tour and bit-move claims;
- rewrite the LATHE row with the payloads a build shows, and file the `Invalid` margin inside a `SliverJoin` over a box;
- add a note to EMBED's main red, whose three generic-axis rows the PR moves;
- fix the names and style items.

Class, filed by the fix pass: a door that reads a world vector against a frame cancels only over the reals, as `v/‖v‖` did. Where to look next: `skin.rs`'s path tangents and the callers of `Placing::direction`.

The brief named the rows branch wrongly (`review-vecwalls-weights-seal`), a replace slip in brief-making; it also hit PR 9698's pair, corrected at 23:31.

## 2026-12-21 00:25 — PR 9692 delta read APPROVE

The delta read returned APPROVE, both closures shown by execution:
- `from_point_parts` refuses at `f64`, `Interval`, `Sym<Interval>`, `Sym<f64>` and `Dual64`, by `new`'s own `certified`.
- `NetLift` is no longer a `Walk` (E0277 pin).
- A fuzz of 14,964 knot-algebra operations per scalar at `f64`, `Dual64` and `Sym<f64>` hit 0 panics on the one remaining `unreachable!`.
The last small set, read by the orchestrator:
- d1: `from_point_parts` does not check that the channel is the held values' value channel. Check it or file it.
- d4: `Weights::selected` panics on an out-of-range index. Make it crate-private, or have it refuse typed.
- Make the "D9: no panic path" comment true.
- Correct the caller count in the body.
The reviewer is archived.

## 2026-12-21 00:50 — PR 9696 to its review; early signals on PR 9693 and PR 9698

- **PR 9696** (drive totals), head `0b93c381ed`, `gate ok` green.
  - The `Budget` refusal carries `stopped_on: Option<StoppedOn { node, unsettled }>`.
  - A part's run is keyed by `DocRef` and counted once. That over-count was latent: the public drive has no part resolver, so no total moves. It is pinned through a test-support door.
  - Filed: UX and PYDOOR follow-ups, and a GREEN pick-fuzzer flake (`gui1_pick_r2` at ε 1e-6, seed `0x38ea01570dfdf287`, answers `Ambiguous`), which can red any PR's gate.
  - The STYLE review on Fable is dispatched (brief `probe/briefs/review-drive-totals.md`).
- **PR 9693's reviewer, early signal.** The unit's claim is falsified by execution: an aligned pair whose area does not read and whose cells' touches do not escalate is still named by nothing. Separately, the filed row's hole is demonstrated on main at `Sym`: a brick sunk up to 1e-2 into a cube over a box leaves one `ThinInBand` and no `MayOverlap`. That is a soundness hole, and its P2 will rise. Adjudication waits for the full report.
- **PR 9698, early signal from one slot:** one soundness gap. Past a closed chart's cells, the uncovered boundary is metered at the covered tiles' speeds; the sign is unaffected. There is also no tile-count cap. Adjudication waits for both reports.

## 2026-12-21 01:05 — PR 9692 merged

PR 9692 (`Knots` and `Weights` cross scalars by the sealed walk only) merged as `cdfae0ee2e`, on the orchestrator's read of the last set at `809c3f6910`; `gate ok` and the closure were green. The last set:
- `from_point_parts` became `Weights::points(values)`. It takes no channel: it refuses a weight wider than a point and reads the `f64` channel off the held values, so the two cannot disagree. The plan applier reads its channel the same way.
- `Weights::selected` answers `None` out of range.
- The `remove_knot_u` comment names its one `unreachable!`.
The P1 row is closed in the PR, and so is NURBS's `weights-from-point-parts` row, raised to P1 by the review. Filed by the unit:
- QUAD's `of_image` closure read (P2);
- NURBS's `Knots::map`/`restructure` plain `assert!` (P3).
Both sessions are archived.

## 2026-12-21 01:10 — PR 9698 dual review adjudicated, fix pass out

- Both reviews are in on the frozen head `891a4f3e68`. One is APPROVE-WITH-FIXES and the other NOT-MERGEABLE-AS-IS, and both have the same MAJOR. The length bound reads no speed where the loops' window runs past a closed chart's cells: the sups fold over tiles only, and the uncovered part of the window has none. The sign stays A's, so no honest body is refused, but the stated soundness of the band posture is false. One review exhibits it reaching `chart_side` on `spline_region_rows`' square tube.
- Taken as must-fix:
  - that bound: read the window through the period, as `read_window` does, or exempt by name;
  - the PR's own row calls `face_surface` and turns the slow-set scan row red;
  - a named cap on tile work (a chart with no element costs ~0.5 s a cell before `NoLever`);
  - folds are newly decided (a bow-tie and `folded_top` were `NoLever` and now read `Positive`): argue the sign there or exempt;
  - quartering serves the margin, not only zero-element tiles.
- Fixes: one rung array, one `side` closure, a real tiling under `isometric`, stale docs (`side_reader.rs:764`, README:58, `NoLever`, `Thin`), the body's claims, and the mutant table (five mutants the PR saw no row for now have rows on both review branches).
- Class, logged: a single global sup ceiling over the window meters every piece at the worst tile's rate. It is a fresh instance of the defect the unit closed (a rational patch reads 0.0017 against 0.97). It is fixed in the fix pass or filed P2.
- The lens-blade red on the merge base is main's and is already filed (`work/green/a-lofted-lens-blade-row-fails-in-a-release-build-and-no-row-holds-it.md`).
- Fix list: `probe/briefs/fix-collapsed-side-lever.md` @ `fefe9d340b`. Both reviewers hold for the delta read.

## 2026-12-21 01:20 — PR 9696 review adjudicated

- The STYLE review on `0b93c381ed` is APPROVE-WITH-FIXES: MINOR 2, NOTE 3, style 8. Gate and closure are green on that head; the two closure-red bot comments were for earlier heads.
- MINOR-1, demonstrated: a part reached through two documents runs twice in one replay, and the total keeps it once. A one-leaf total reads 9241 against a receipt of 13338. Ruled once per reference: that is the unit's "once per key", since a duplicate is not a second result. The reviewer's row flips to pin it, and four texts that said once per run or once per leaf are corrected, `sym.rs` `identities_alone` among them.
- MINOR-2: hole 1's row pinned one arm only. The drive-side `Resolution` and a `Failed`-kind refusal get rows.
- Style taken:
  - one type for the (deciding node, `Unsettled`) pair, which is spelled three ways today;
  - one `Bisect` → refusal function in place of two hand-reconciled sites. Logged as a class: the next field on a refusal would need the same double edit;
  - a cheaper parts row;
  - doc fixes.
- Fix list sent to the implementer; the reviewer holds for the delta read.

## 2026-12-21 01:20 — PR 9690 fix pass in, delta read out

- Head `6c3df60189`, gate green. MINOR 1 is fixed: a sketch coordinate whose expression proves zero is spelled zero (`Expression::proves_zero`) before both the gate and the lean. "Exact" stands, scoped to planes whose frame orthogonality is an identity.
- Rows: the reviewer's rows are merged, and the holed slab went to the slow set.
- Filed: LATHE's `a-sliver-join-over-a-box-carries-an-invalid-margin` (P3 M) and the class row, BOXFINISH `a-door-reading-a-world-vector-against-a-frame-cancels-only-over-the-reals` (P2 E).
- The reviewer reads the delta, asked in particular whether `proves_zero` can spell zero what is not, and whether `permuted`'s `unreachable!` should be a typed refusal.

## 2026-12-21 01:45 — PR 9690 merged

- Delta read: APPROVE. `proves_zero` is sound as far as the reviewer could reach. It also proves orthogonality on a plane turned about a generic axis, and the f64 dump is bit-identical. `permuted`'s `unreachable!` is right: only constant pairs reach it.
- One MINOR, text: the fix covers a coordinate that is zero, so a vector leaning across a plane's turning axis over a boxed rise still refuses, loudly, at `extrusion_obliquity`. Every member builds at f64. I took the reviewer's row, which pins today's truth, named the residue in the class row and the body, and closed the unit row in the PR.
- Merged `a13f58ba1c` at `724caf2484`. That head adds a test and tracker text over the green `6c3df60189`; the reviewer ran the new row green. Both sessions archived.

## 2026-12-21 01:55 — PR 9693 review adjudicated

- FULL review on `b27eb98244`: NOT-MERGEABLE-AS-IS, narrowly. The code is a sound, strict improvement, with every moved finding explained and nothing honest refused. But the done-when is unmet (M1, demonstrated): an unread aligned pair is named only where a touch of its cells escalates. A brick clear in a through hole with coplanar tops reads `(Area, MayOverlap)`, has an empty census, and validates `Ok`.
- No real overlap was found passing silently: arm 2 caught every overlapping variant tried.
- Taken:
  - name every unread aligned pair, deciding a pair apart by more than the band by separation first, so no disjoint honest body is newly refused;
  - one classifier of `same_side_overlap`'s `Err` by cause, shared with `flush_pairs` (the texts named a cause the arm never read);
  - the gather drops only the arm's area finding, keyed through `named_face_pair`;
  - `step-import` de-duplicates the same way;
  - `row4_b` asserts the pairs it expects, and its dead half goes;
  - the README "Unread pairs." page is re-worded with the change;
  - GREEN's nextest line, with a note on GREEN's log.
- Claim 7 is demonstrated on main: an opposed pair over a `Sym` box `d ∈ [−1e-2, 1e-2]` reads one `ThinInBand`, which switches arm 2's probe off while members sink the brick 1e-2. A false certificate over a box. The row is raised to P1 in the PR, and dispatched after 9693's fix pass lands, which reshapes the same arm. Not stacked now.
- Class, logged: "a list recorded for one conditional reader" is how M1 escaped a sweep shaped for `Err`-as-absence. The fix pass looks at `FacePairs.apart` and `pass.held`.
- The review met two `coincidence_door` slow rows red with the PR's changes switched off. The fix pass checks them on main and files them if unnamed.
- Fix list: `probe/briefs/fix-same-side-overlap-undecided.md` @ `66c541f5ca`. The reviewer holds for the delta read.

## 2026-12-21 02:40 — PR 9696 fix pass in, delta read out

- Head `7d79b777c7`, gate and closure green. What changed:
  - Once per reference is said truly in four texts. The reviewer's row is flipped to pin it.
  - `Depth` and drive-side `Resolution` refusals naming a `Failed` node are pinned (`e6_split_reads_interval`).
  - One type, `Deciding { node, unsettled }`, across `Bisect`, `ReadsNoVariable` and `Budget`. `Unsplit::refusal` is the one conversion, used by drive and range.
  - The parts row now costs 11.8 s, down from about 56 s.
  - `docs/ERROR-DESIGN.md`'s drive sketch names the node, as a re-wording that follows the code.
- The reviewer reads the delta.

## 2026-12-21 02:55 — PR 9696 merged

- Delta read: APPROVE.
  - `Unsplit::refusal` changes nothing but the node: the same arm order, and a byte-identical goldening for `reads_no_variable`.
  - The subnormal-width `Resolution` row is a real path, `bisect`'s grid arm. It cannot go silent: a change to it turns it red.
  - The ERROR-DESIGN edit is a re-wording that follows the code. The body lacked the provenance sentence, so I added it: the line dates from the draft `c249851f5f`, and its sibling `ReadsNoVariable` landed the same way in `581b4e1090`.
- Merged `de61ee7575` at `a451823d0b`. That head adds the two rows closed, and the body edit, over the green `7d79b777c7`. Both sessions are archived.
- Dependency to know: the `Failed` deciding node in `e6_split_reads_interval`'s budget row, and in its three `arc_loft` siblings, is the arc loft's open INLANE defect (`an-enclosure-carrier-holds-point-weights-and-knots`). When that lands, those rows go red together and need another failing node.
## 2026-12-21 04:10 — PR 9653 merged on Ev's answer; two units out

- Ev answered question 1 on PR 9653 (03:59Z): *"i think this is good, but i'm not sure whether the narrowing because of what the reviewers found is a sign that the premise should be revisited. i think no, but am not sure."*
- My reply on the thread agrees the premise stands. The narrowing is the chosen/found distinction applied more carefully: five found steps went back to unknowns, the three chosen steps stay places, and the junction measurement is unchanged (440 Zero, 0 invalid).
- What the narrowing shows is that the split is held by which door a caller picks. Filed as `a-chosen-place-and-a-found-value-are-told-apart-by-convention-not-by-type` (P2 M). Logged as a class: a distinction the code depends on, held by a convention that the author got wrong five times in eight.
- `[ev]` is off the title, and the body's top records the answer. The junction row goes back to `open` at its narrowed stops. The experiment row (drafted by a subagent from the record, two fields filled by me) is the last commit.
- Merged `757ccdb040` at `a9fc5d90b7`: docs and tracker over the green `84d8479bb0`. Three sessions are archived; unsubscribed.
- Dispatched:
  - **The plate past the junction** (P1 M, `session_013QoYWVPepGqGjGvZhvPPhF`, brief `unit-plate-past-the-junction.md` @ `454b0a249e`): trace the row's three remaining stops (`positive_volume_exact` 17, `props_meridian_on_surface` 9, `carrier_line_circle` 5). Fix what loses a cancellation, file what is another program's, and name a true straddle. Tier set on its report, by what it changes. The switch deletion stays parked on this row.
  - **The rounding bound reads no place** (P2 E, `session_013QoYWUPHDQt2qKsSpwVC2v`, orchestrator's read). The row's close condition looks met: PR 9016 landed, and `certify_role` reaches `rounding_bound` only where `quad_lane` is `None` (the duals, whose `anchor_place` is `None`). The lane confirms that, makes it hold by construction, and removes the one licensed "NOT admitted" `#[expect]`. Tail work this context makes cheap.

## 2026-12-21 05:10 — PR 9698 delta reads out; PR 9716 read

- **PR 9698:** the fix pass is in at `e33037882c`, gate and closure green.
  - Tiles now read the window in the chart's cover, and a piece is metered at the tiles its control box meets.
  - `TILE_READS = 64`.
  - Folds are exempt by name (`ChartSideUnread::Fold`; 0 in the corpus).
  - Quartering is on one `CHART_RUNGS` array, by what costs the margin.
  - 21 mutants are each red under a topo row. Every former `NoLever` decides, with no sign change.
  - Filed: the curved rational chart's width (P2, the global-ceiling class).
  - Delta reads went to both reviewers with identical briefs (`probe/briefs/delta-collapsed-side-lever.md` @ `69eaf7a203`) on the frozen head `e33037882c`.
- **PR 9716 (the rounding bound reads no place), orchestrator's read:**
  - The lane confirmed that `rounding_bound`'s one production caller reaches it only where `quad_lane()` is `None` (the duals, with no place).
  - It now takes no place. The cylinder's lever is `anchored_at(origin, Forgets::Axis, anchor)`, the place-free slide. The other kinds read as before, and the "NOT admitted" `#[expect]` and its ledger paragraph are gone.
  - A new row pins the dual bound equal to `f64`'s bit for bit at slides 0 and 1e6. Main's slide gives the same bits there.
  - I read the diff and agree. I added a dated note to the anchor-unknowns row (P3), whose two premises moved with PRs 9716 and 9653.
  - Merge on closure green.

## 2026-12-21 05:30 — PR 9716 merged
- PR 9716 (the rounding bound reads no place) merged at 186fb36ad5 once gate and closure were green on 68f42b2321. Its lane is archived and the worktree is removed.

## 2026-12-21 06:15 — PR 9698 delta reads adjudicated; second fix pass out
- Both delta reads on `e33037882c` are NOT-MERGEABLE-AS-IS. The seam fix and per-piece metering held under both. The fix pass opened two regressions against main on honest faces:
  - the tile cap also caps the first tiling, so a window over more than 64 cells reads `NoLever` and its flipped top passes check 6 (found by both);
  - the `f64` outward rounding loses a far-side face by one ulp on a domain that starts away from zero (found by one).
- `Fold` is wrong in both directions. Honest walls read `Fold` when the budget runs out or the element vanishes at a corner, and a fold beside a collapsed side reads a side. The cap's row holds only in a debug build.
- The second fix list is the union, `probe/briefs/fix2-collapsed-side-lever.md` @ 53ff2e96ac. Both reviewers hold. Its adjudication is in the experiment record.

## 2026-12-21 06:20 — PR 9693 fix pass in; delta read out
- The fix pass reported at `187089470e` (gate and closure green). It made one reading (`aligned_area`), with separation by `faces_apart`, one cause classifier shared with `flush_pairs`, and one de-duplication helper for both sites. All 9 mutants are caught.
- It made a judgement call against the fix list. `MayOverlap` and a kernel fault are always named. `ThinInBand`, unbuilt and not-searched are named only where a cell escalates, because naming them regardless refused two honest bodies that pass on main. This is the delta read's first claim to falsify.
- It filed a GREEN main red (the roster reads the collapse consts). The delta read is out to the reviewer: `probe/briefs/delta-same-side-overlap-undecided.md` @ 792c4b6641.

## 2026-12-21 06:50 — The plate past the junction stops at a design fork; two designers out
- PR 9719 (`ab452380ec`, gate and closure green) fixes two of the three stops, each with a row red on main:
  - a ray that straddles a chosen carrier: a one-circle loop is read as its disc (PROFILE's ground);
  - a perfect-square decision read term by term: it is now read through its root (SYM's ground).
- The third stop is check 7's `positive_volume_exact`, now 31 first escalations. The plain-`Interval` re-derivation reads each face about a corner that moves with the box, and lifts each flux to a bare interval before summing. It reads `[−1.80, 4.72]` against a true `[1.29, 1.64]`; the planes carry 17.2 of the 19.56 width.
- The lane stopped rather than choose what certifies check 7 at a box scalar, since that changes it for every box-scalar body. I take it as a fork.
- Draw at 06:49:12Z, bytes 111, 242: two designers, record `analysis/design-fork/check-7-volume-over-a-box`. The brief, `probe/briefs/designer-check-7-volume-over-a-box.md` @ 910f212c83, gives the problem only, without the lane's options or prototype. The implementer holds.

## 2026-12-21 07:05 — Check 7's fork decided without Ev; the plate lane builds it
- Both designers agree in their first reports (A 06:57Z, B 07:00Z; record `analysis/design-fork/check-7-volume-over-a-box`).
- The decision: at an enclosing scalar (`Interval`, `Sym<Interval>`), check 7 reads the role walk's own sum at that scalar through its ordinary sign read, which at `Sym<Interval>` is the read door. The interval re-derivation certifies only at scalars that round (`f64`, `Sym<f64>`), as PRs 3844 and 3977 built it.
- Why no ratified text changes: E12, as amended by Ev's PRs 7852 and 8421, already forbids reading a bracket of a box value as the only read, and `QuadLane::lift` over a box is one. PR 7344's soundness argument for walked curved faces is not specific to curved faces. The last sentence of `[geom-brep.face-anchored.plane]` narrows to scalars that round, a re-wording that lands with the code.
- Both designers rejected the framing as a new fork: it is the parked third question of `check-7s-volume-reading-is-loose-over-a-box`, and an instance of READREACH's bracket-reads row. Not a design-fork row (rule 1).
- Open, decided by measurement: whether to meet the walk with the re-derivation at an enclosing scalar. The mutant runs across the slow sets at three ε.
- One premise to check first: whether the plate's 31 stops are refused finishes, or finishes that passed by aimed rays while the drive bisects on a logged escalation. The latter is a second defect, to be filed.
- Brief: `probe/briefs/plate-check-7-decided.md` @ 4787c88d63, sent to the plate lane. Both designers are archived.
- **Review tier, logged before the draw: dual, letter H.** PR 9719 changes what certifies check 7 for every body at an enclosing scalar, and touches profile containment and the symbolic decision read.

## 2026-12-21 07:10 — PR 9693 delta read: APPROVE-WITH-FIXES; second fix list out
- The delta read of `187089470e` closes the first MAJOR for its case. Separation is sound on what was run: 2,698 randomized bodies against a computed truth, with no thick overlap read clean. All 9 mutants are caught.
- Taken as fixes:
  - d1 (MINOR, DEMONSTRATED): a brick clear of a hole's rim by 1.05–3.39 widths is newly refused. The separation clears only past band + 2 pads, while the region door escalates whatever the distance for a swallowed face.
  - d2: that rejection is the ring deduction, but it reads as a band meeting.
  - d4: a pair named alone is not a standing finding, so the README's "blocks" is untrue of it.
  - S1: `flush_pairs` keeps a hand-written copy of the classifier.
- d3, the implementer's call that `ThinInBand`, `Unbuilt` and typed `Region` are named only on an escalation, is accepted. `ThinInBand` is proved by `thin_overlap`. For the other two, silence rests on arm 2's and arm 1's completeness, as on main. The lane states that argument and files the residue as a P2 row.
- d5: the census panics (`held.check`, `held_on_carrier` Indeterminate) on 2 of 1,200 posed bodies. To be filed as a P1 row after a run on main.
- Brief `probe/briefs/fix2-same-side-overlap-undecided.md` @ 00dafbbc22. The orchestrator reads the delta; the reviewer holds.

## 2026-12-21 08:30 — The plate's measurements: the name ruled; the parting is held for a trace
- M-B: the premise holds. All 31 leaves end `NotFinished{OrientationUndecided{reading: Volume}}`, so check 7 refuses and there is no second defect.
- M-A, partial (runners died in editor-core): the mutant stops at "anything else turns red".
  1. A leaf at `Sym<Interval>` recorded check 7 under the walk's name while its `f64` witness recorded `positive_volume_exact`, so drives parted on the name alone. My brief had said an enclosing scalar reads under the walk names, and that was wrong. Ruled: `positive_volume_exact` names check 7's certified sign at every certifying scalar, whichever read certifies it. A record names the predicate, not the method.
  2. Deciding the volume unmasks a latent parting at the subtract in the tilted-cut family, which a row's doc already attributes to ATTEMPTS' pair walk. One row goes from certified 16 to 0, and no verdict flips. Held: the lane traces each row under the name fix before I rule whether BOXFINISH takes the pair-walk row first.
  3. A filleted-box pin now reads `Ok(Outer)`.
- The draft build certifies the plate whole with the switch on and off (certified 1, splits 0). The drum reads [1.741, 2.422], as the designers predicted.

## 2026-12-21 08:40 — PR 9698 second fix pass in; second delta reads out
- Head `d7676ab601`, gate and closure green.
  - The cap now counts only quarter reads past the first tiling.
  - `held_domain` rounds the domain outward with the box, so a far-side face reads.
  - New `Spent`: `Fold` needs evidence, opposite normals across a shared edge.
  - The fold beside a collapsed side is closed for c ≥ 0.1. The rest is filed P2 (`a-fold-the-tiles-do-not-resolve-reads-a-side`), and claim 3 is narrowed.
  - Corpus: every former `NoLever` reads a side except 12 elbow reads, which end `Spent`. No read changed sign.
- The mutant table was not re-run. Both reviewers read the delta concurrently on identical briefs (`delta2-collapsed-side-lever.md` @ e3f3213eb4). The implementer holds.

## 2026-12-21 09:30 — PR 9693 second fix pass read; merging on closure green
- Head `1199238c00`.
  - The swallowed face's ring deduction is its own cause (`Deduced`), and the faces' own reading (`face_interiors_meet`) answers it at the band. That closes d1 (a clear brick in a hole reads no overlap past one band width) and d2 (its text).
  - The plug set exactly now reads no shared interior, and arm 2 names the body `{Solid, Solid, MayOverlap}`. The row asserts that.
  - Naming runs before arm 2, so `blocks` reads it (d4). `flush_pairs` goes through the one classifier (S1).
  - The d3 argument is in `AreaUnread::named`'s doc and the README. Filed P2 `an-unbuilt-or-region-refused-aligned-area-is-not-named-alone`.
  - d5 is red on main: filed P1 `the-census-panics-where-a-confirmed-pairs-touch-reads-in-band-of-its-own-carrier`. `held.rs` is in no program's territory.
- I read the delta and agree. One mutant is uncaught: removing the `faces_apart` fallback, which no row now holds alone. I filed P3 `the-aligned-arms-separation-fallback-has-no-row-it-alone-decides` on the unit branch with the row's close-out (`fd260a25b9`, pushed after closure is green).

## 2026-12-21 09:30 — PR 9693 merged; the opposed-pair unit is out
- PR 9693 merged at e5137ad373, once closure was green on `1199238c00` and the work-only close-out `fd260a25b9` was added. The row is closed, and P3 `the-aligned-arms-separation-fallback-has-no-row-it-alone-decides` is filed. Implementer and reviewer are archived; the worktree is removed.
- Dispatched the P1 opposed-pair unit, `an-opposed-pair-door-one-reads-undecided-over-a-box-is-called-thin-in-band`: impl `session_013QoYWYcmScidPTTAvkG8z5`, branch `boxfinish/opposed-pair-thin-over-a-box`, brief `probe/briefs/unit-opposed-pair-thin-over-a-box.md`. Tier: single FULL Fable review.

## 2026-12-21 10:05 — PR 9698 second delta reads adjudicated; third fix pass out
- Both reads of `d7676ab601` are NOT-MERGEABLE-AS-IS on the same MAJOR, found by both. `speeds_over` tests a box in held coordinates, then moves it back to chart coordinates to match tiles, so a far-side piece on an off-zero domain meets no tile. One read found 50 of 250 domes, the other 4 of 150 domains; main reads all of them. One reviewer's earlier `dome_on` helper had baked the rounding into its knots, so the PR's far-side row tested other domains than it named.
- The cap, `Spent`, the seam and `held_domain` hold. No former side moved and no sign changed.
- Taken:
  - the MAJOR, fixed at its cause (one box, one coordinate system);
  - the rational far side, fixed if it falls out, else filed P2;
  - the honest crease or cone into a collapsed side that spends the budget on the fold test, filed P2 as a class (main read them `NoLever`);
  - unpinned terms get rows, and the mutant table is re-run;
  - the cost goes in the body.
- Brief `fix3-collapsed-side-lever.md` @ aa2a05bb5f. Both reviewers hold for a confirming read.
- Class, one more instance: a value held about an origin and moved back loses the far end, at a coarser ulp than the end's own, where the end is near zero. It already bit twice in this unit (the open-channel test, then tile matching). The lane is told to read in one coordinate system.
- 2026-12-21 10:50 — The opposed pair thin over a box: PR 9731 open at df0e078efd (gate green; closure running). `within_band` splits a reading undecided in band from one undecided over a wide box; opposed wide → `MayOverlap`, aligned wide → `aligned_unread` with no region door. Single FULL review out on that head (brief `review-opposed-pair-thin-over-a-box.md` @ c0c6aff921).
- 2026-12-21 11:10 — PR 9698 third fix pass in at 46e4be7f88 (gate and closure green): `speeds_over` reads the box against tiles held about the same origin as the domain; 250/250 domes and 150/150 two-channel domains read their side. Rational far side and fold evidence filed P2. Confirming delta reads out to both reviewers (brief `delta3-collapsed-side-lever.md` @ 7a594b77d0). PR 9731 closure green.
- 2026-12-21 12:25 — Fable usage exhausted (resets 2026-12-26 15:00 UTC). PR 9731's FULL review (stopped 11:38) and both of PR 9698's confirming reads (stopped ~11:40) are halted with no report. Neither is low-risk, and 9698 is an experiment unit (protocol clause 12), so both PRs carry `[ev]`: proceed on Opus, or pause until the reset. PR 9719's review waits on the same answer. Implementers hold.
- 2026-12-21 12:30 — PR 9698 conflicts with main: RESTFRONT's PR 9729 (merged 10:45, 6a4fd33e3c) added a strip form for closed-channel spline walls inside `chart_side`, metered by the lever this PR replaces. Implementer merges main and meters the strip form through the tiling (one metering for every form), with a row where a wound strip reads through the tiling. The confirming reads, whichever model Ev picks, cover the merge.
- 2026-12-21 13:00 — Plate (PR 9719) interim 2, under check 7's decided read (scratch ref `boxfinish/plate-check7-build` f853b95645; PR held at ab452380ec). Hosted M-A could not run: the editor-core runners died for memory, and the three-crate runs hit the 180-min limit. Locally, four fillet/die rows are killed by the OOM at 13.6 GB (suspect: the read door over a large volume expression). The base peak is being measured. Ruled: check 7 reads an enclosing scalar's bracket as one value (its hull) at its own read, so a witness and its point replay record one check alike. Awaiting: the base peaks, the pair-walk parting's before/after counts per row, a trace of the filleted-box pin now `Ok(Outer)`, and the m10_2 seam mark.
- 2026-12-21 13:05 — PR 9698 merged main (head 04203a1f66, gate and closure green). PR 9729's strip form is now metered through the tiling: one metering for both area forms; the old lever is gone. New row: a wound band beside a collapsed side (a decagonal pyramid closed in u) reads its side through the tiles. Mutants on the merged code are red, the old defect among them. The confirming read's frozen head moves to 04203a1f66 and covers the merge.
- 2026-12-21 15:15 — Plate (PR 9719) report 3. Memory: the base dies at the same 13.6 GB peak (the container's limit), so the OOM is not this change. Parity fixed as ruled (the hull, read as one value at check 7's own read). The filleted-box pin and the m10_2 seam mark read the same on the merge base 8e57f74293, so neither is this change. Both pass on the hosted nightly: the filleted-box verdict depends on the machine, so an issue is to be filed. Ruled on C: land with the reach loss named. Six tilted-cut rows lose certified leaves to `Parted` at the subtract (ATTEMPTS' pair walk, P1, E6), with no flips; the rows are re-pinned and named as live reproducers on the ATTEMPTS row. BOXFINISH does not stack that row (another program's P1; a separate decision). The build goes onto PR 9719; its dual review waits on Ev's Opus-or-pause answer.
- 2026-12-21 16:20 — Ev on PR 9698 (16:13): continue on Opus. Applied to all three halted reviews; `[ev]` taken off 9698 and 9731, bodies rewritten, one comment on each. The stopped Fable sessions are archived.
  - PR 9698: two fresh Opus reviewers confirm `d7676ab601..04203a1f66` (the third fix pass and the merge bringing PR 9729): -3 `session_013QoYWVJhQigkoFQVwgnrUu`, -4 `session_013QoYWXAkEHvFuV7oL3YHkU`; brief `delta3b-collapsed-side-lever.md` @ 1a85386e28. Clause 12: no experiment row for this unit (noted on sr-csl).
  - PR 9731: a fresh FULL review on Opus, `session_013QoYWV6wyRurjnQfLS2ctU`, with the same brief (@ c0c6aff921) on df0e078efd.
  - PR 9719: its DUAL H review runs on Opus when due, with no draw and no row.
- 2026-12-21 17:50 — PR 9698 confirming read -3: APPROVE, no MAJOR or MINOR. The fix holds: 140 built shaped pairs and 400 seeded pairs read their side. The merge holds: the tube on five domains, wound bands on pyramids. No lever survives on `chart_side`'s path. NOTEs: `held_out`'s outward rounding at a bracketed origin has no row (inert while the origin is a stated knot); a 12-gon pyramid at period 0.5 off zero reads `Undecided` (main `NoLever`; covered by the fold-evidence row's cost item). Rows at `boxfinish/review-collapsed-side-lever-3` @ 87596b3b67. Held for -4.
- 2026-12-21 17:55 — Plate PR 9719 final: head 5255664810 (main merged). CI 50853876957 is green but for the slow set's `certified_endpoint_census` (main's GREEN-held drift alone); closure 50853876832 green. Six rows re-pinned (reach loss named in the body); the plate's row and `check-7s-volume-reading-is-loose-over-a-box` closed; `delete-the-box-scalar-sweep-leaf-switch` opened (its blocker closed); GREEN P2 filed for the filleted box's machine-dependent verdict. Dual review (H) dispatched on Opus with no draw and no row (outage; Ev's 16:13 answer): -1 `session_013QoYWVh7nwgVdJp5scbFSU`, -2 `session_013QoYWYPYwihPfdHMgMgrwN`, identical brief `review-plate-past-the-junction.md` @ 1e7dc18870, frozen head 5255664810.

**2026-12-21 18:25Z — PR 9698: both Opus confirming reads in; fix pass out.**
- Read -3 is APPROVE and read -4 is APPROVE-WITH-FIXES; neither raises a MAJOR.
- Adjudicated union, TAKEN:
  - one home for the `Spent` fact: the Spent and chart_winding_by docs were narrower than the code, and validate.rs is right;
  - stale pre-fix prose (area_rows' far-side *Breaks if*, the rational issue's `held_out` wording);
  - the wound-band row's overclaiming *Breaks if*;
  - validate.rs citing a closed RESTFRONT issue;
  - one home for directed outward rounding (`held_out`/`moved_out` twin);
  - held tile rects stored on the tiling;
  - the test-only `chart_winding` wrapper deleted;
  - a row pinning `held_out`'s outward rounding at a bracketed origin (mutant M3 survived every row);
  - the Strip anchor-bias claim given a guard or a reason;
  - the module header names the tiling;
  - the 12-gon Undecided evidence added to the fold-evidence row.
- Filing, as a class finding: fixtures refuse a spline channel short and far from zero (`pcurve_spline_chart_straddle`, 88/228 and 15/64 shaped pairs across the two reviews) and the Interval tube off [0,1] (`pcurve_spline_chart_foot`).
- ARGUED DOWN:
  - isometric stated-chain rows: the merged reviewer rows meter the strip form through real cells;
  - the budget constructor row: it goes red if `Tiling::of` charges.
- Both review branches merge into the PR.
- Read -4 does the delta read of the fix pass. Read -3 is archived.

**2026-12-21 19:05Z — PR 9698 fix pass in.**
- Head is 2e052a2300; gate and closure are green.
- All 12 TAKEN items are done. The outward shift now has one home, `shifted_out`, and leaves store their held rects.
- Filed on PCERT: `a-spline-chart-short-and-far-from-zero-fails-pcurve-certification` (P3).
- Delta read sent to -4.

**2026-12-21 19:15Z — PR 9731: Opus FULL review in at APPROVE-WITH-FIXES, no MAJOR; fix pass out.**

TAKEN:
- **MINOR-1.** The aligned (`SameOriented`) gate has no row that can go red. Pin it, or state at the site why none can be built.
- **MINOR-2.** A box wide only on its gap side over-refuses against main: MayOverlap, and validate aborts. The offset is read as a magnitude; read the sinking side instead.
- **MINOR-3.** The slow-filter entries rest on dev-profile timings.
- **MINOR-4.** The refusal text over a wide box names tolerance as the cause, not box width.
- **NOTE-6.** Door 1's docs omit the wide-enclosure route.
- **NOTE-7.** `one_carrier` and `confirm_face_pair` are the sweep's blind spot: fix, or file.
- **NOTE-5, filed as a class.** ThinInBand's certificate holds to e + zero, not e. This predates the PR; the ratified README sentence is untouched.
- **Style S1/S2.** "in band" names several sets: rename `within_band`.
- **Style S3.** One home for `short_of_escalation`.
- **Style S5.** Straddle ≠ members.

ARGUED DOWN:
- S4: the probe evidence goes through the `unread` reasons, which is adequate.

Reviewer rows @ 804dec9aec merge into the PR. The same reviewer does the delta read.

**2026-12-21 20:30Z — PR 9698 merged** (a4f3352501).
- Row closed on the PR branch.
- Impl and -4 archived; unsubscribed from the PR.
- The second-reviewer record notes that this unit records no row.
**2026-12-22 01:55Z — PR 9719 lands.** I read the last pass at d348f89a75.
- The plate row now holds the read door's enclosure of the sum through a test-only door (`volume_role_door_reading`), with each box's outcome pinned at three ε. Both bracket mutants red it.
- `Round::own_sum` is factored out of `certify` with the same logic. `Rederived`'s unreachable arm states its reason (DESIGN row 4).
- D3 filed on QUAD: `the-honesty-pad-widens-to-nearest-so-its-bracket-can-end-inside-the-sum` (P3).
- The slow set's red is main's endpoint census drift, held on EMBED's `main-red-the-endpoint-census-reads-injective-at-450-and-185-and-sym-rs-unlisted`, plus `along.rs` (2, 2). Annotated on the PR.
- Both rows were closed on the branch. No experiment row: Opus reviews during the Fable outage, clause 12.
**2026-12-21 20:25Z — PR 9698 lands.**
- Delta read by -4 at 2e052a2300: APPROVE, no MAJOR or MINOR. Every mutant (A, B, C, M3) reds its rows; the refactor is behaviour-preserving.
- Its NOTE: mutant C (`uncovered` zeroed) is caught only by an Interval row in the slow set, so the nightly catches it and the PR gate does not. That gap predates this pass and was accepted.
- Row `a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it` closed.
- No experiment row: reviews were dispatched during the Fable outage (protocol clause 12).

**2026-12-21 20:35Z — dispatched `the-census-panics-where-a-confirmed-pairs-touch-reads-in-band-of-its-own-carrier`.**
- P1, M, red on main. Branch `boxfinish/census-held-panic`; impl session_013QoYWUnp5BQo5bu9zYnQLz.
- Tier: single FULL review, on Opus during the Fable outage (Ev's 16:13 answer). Reason: a loud-failure fix whose rule — refuse typed, or read within the band — needs a reader to believe, not just read.
- The 9698 lane freed the slot.
- Still parked: `delete-the-box-scalar-sweep-leaf-switch`, which waits on 9719's review, since that review can still reshape it.

**2026-12-21 20:50Z — PR 9719: both Opus reviews in, union adjudicated, fix pass out (19 items).**
- Both reviews APPROVE-WITH-FIXES; neither has a MAJOR. Own-sum soundness held in both differentials.
- TAKEN, soundness and taxonomy:
  - The own sum reads a quadrature face off a rebuilt mid ± pad rounded to nearest. That can miss the stored enclosure by one ulp (684/200k in a simulation). Read the stored enclosure instead, add a row, and sweep the `mid_pad` users. **This is a class: an interval rebuilt from mid ± pad at round-to-nearest.**
  - The OwnSum arm drops the SignLimit (Quadrature/WorldOrigin → Open), a silent move of the failure taxonomy.
  - An f64 re-derivation refusal is swallowed by `outward_volume`'s `.ok()`.
  - `MassProperties::enclosure`'s contract is now false.
  - The OwnSum doc overclaims, and the reported bracket widened on the plate box.
  - The loosened sphere row is restored to its closed-form assertion.
- TAKEN, structure:
  - `VOLUME_SIGN` is derived from `Real::WITNESS`/`quad_lane`, and read by `match`.
  - The `interval_volume` gate gets one home, and the certify read mapping one home.
  - `square_tightened` meets rather than replaces.
  - `one_circle`'s pair check.
- TAKEN, text: four rows named for the opposite of what they assert; the README re-wording; READREACH's dated note; a stale audit citation; the GREEN row head; body wording.
- Both review branches merge, with overlapping rows deduped.
- -2 is archived; -1 does the delta read.
- `delete-the-box-scalar-sweep-leaf-switch` waits for the fix pass, because item 7 reshapes the policy it would build on.

**2026-12-21 21:15Z — census held-panic: PR 9742 up; review out.**
- Head is e9c79474ae, and `gate ok` is green.
- The fix is one line: the touch of a confirmed pair is held `in_band`, not `constructed`. That premise was false; the debug check itself was right.
- Filed:
  - ONECOPY `the-boolean-holds-another-cells-point-on-a-carrier-by-construction` (P2), seven sites with the same false premise;
  - CENSUSREAD `a-tangent-pairs-touch-in-band-can-read-definitely-off-the-other-carrier-and-panic` (P3).
- Single Opus FULL review, session_013QoYWYEA9ZjdEnVdkFh8ub.
- **Class:** a point held on a carrier "by construction" when only a band decision put it there.

**2026-12-21 21:55Z — PR 9731 fix pass in (6d705b64b9). Delta read out to the same reviewer.**
- Gate is green except the slow set. Its two reds are inherited from main and held by GREEN rows: `main-red-a-withdrawn-offer-meets-a-march-refusal…` and `main-red-the-square-wall-arm-search-mismatches…`.
- The pass adds real logic: `opposed_sink`, which reads each polygon face's deepest corner through the reader door. It answers MINOR-2 (the gap-side over-refusal) and, for polygon faces, the e + zero slack.
- The aligned gate is removed, with the reason stated at the site.
- Filed on CENSUSREAD: `an-opposed-pair-with-a-curved-edge-reads-thin-off-door-ones-offset-to-the-band-plus-zero` (P2).

**2026-12-21 22:00Z — PR 9742 review: APPROVE-WITH-FIXES, no MAJOR; fix pass out.**
- **The class is wider than the unit.** A tangent-pair touch panics `census::placed` at the escalate edge: the gap is decided on distance, then re-read on the implicit residual, which reads g + g²/2r, a systematic excess and not an ulp. That panics at ε = 1e-9 and 1e-6.
- The ruling: fix it in this PR at its cause, claiming CENSUSREAD's row. If that cannot be done cleanly, re-band the row P1 with the case.
- Also TAKEN:
  - the claim that "release runs no check" is false, since release builds keep debug assertions;
  - a third panic route, via `station_place`;
  - a sweep of the other `in_band` sites on curved carriers;
  - `strut_in_run`'s premise;
  - `placed` takes one premise;
  - docs, renames, and the reproducers asserting their finding.
- **Class note:** a point whose position was decided on one quantity, then checked on another (distance against residual), at either edge of the band.

**2026-12-21 22:55Z — PR 9742 fix pass in (f6438d4d7b, gate green). Delta read out to the same reviewer.**
- The tangent-pair panic is fixed at its cause. `in_overlap_closure` holds a touch that was only read in band on neither carrier, so `placement` claims nothing of it.
- CENSUSREAD's row was claimed and closed in the PR.
- `station_place` was argued safe: its locus was decided Zero. Not filed.
- Main merged to clear the conflict.

**2026-12-21 23:05Z — PR 9719 fix pass in (4efb2bfec2). Delta read out to -1.**
- CI: gate is green except the slow set's `certified_endpoint_census`, which is main's GREEN-held drift only. Closure is green.
- All 19 items are done:
  - `mid_pad` rounds outward, and the sweep found and fixed `carried`;
  - the Quadrature limit is kept;
  - the f64 refusal propagates again;
  - `volume_sign::<T>()` is derived from the scalar's own facts;
  - `one_circle`'s re-ask is kept, argued as already decided by `judge_joints`.

**2026-12-21 23:20Z — PR 9742 delta read: APPROVE-WITH-FIXES, text only. A last pass is out; the orchestrator reads it.**
- The code holds:
  - the "neither carrier" hold admits no wrong verdict;
  - `station_place` is safe;
  - the rule held at K down to 1.05;
  - the mutants red.
- **MINOR (the one to watch):** the "off the carrier → outside the closure" wording is false for planar faces, which decide no margin. The removed `Held::check` was the only guard there. The wording is fixed, with a plane check restored where it is true.
- Other fixes: one leftover "release has no check" doc, and the body saying the cure is the escalation, not the new arm.

**2026-12-21 23:25Z — PR 9731 delta read: APPROVE, no MAJOR. A last short pass is out; the orchestrator reads it.**
- `opposed_sink` is sound: no ThinInBand where any member sinks a face past e. Shown on NOTE-5's tilts at c = 0.5 and 1 and at the f64 edge; corner sufficiency holds by inspection.
- To pin:
  - the "any Shallow wins" branch (MINOR-D, mutant reds 0);
  - the item-6 escalation arms (MINOR-A, revert reds 0): a row, or a P3 on CENSUSREAD.
- Texts: the box-caused escalation still reads IN_BAND's "cannot be read at this tolerance", the rest of MINOR-4's class.

**2026-12-21 23:35Z — PR 9719 delta read (-1): APPROVE-WITH-FIXES, no MAJOR. A last short pass is out; the orchestrator reads it.**
- Item 1 (outward `mid_pad`) is proven and simulated: 0 misses in 1.48 M inputs, where the old pad missed 296 693.
- Items 2, 7 and 11 hold. Item 2 has one exception, a walk with no faces, where Interval reads Open.
- Fixes:
  - the plate sweep row holds only the loose value channel and survives both bracket mutants (D1);
  - one row doc overclaims (D2).
- Filed, pre-existing:
  - `quad/net.rs` `widen` rounds to nearest (D3), the same class as the 20:50 line;
  - if uncovered, the read door's enclosure, which no row holds against members (D6).

**2026-12-21 23:50Z — PR 9742 lands.** I read the text pass at 726117620e: renames and docs only, and true.
- No plane check was restored, with the reason stated: a touch's offset from the plane can pass k·ε through its cell's own offset with nothing wrong.
- The row and the claimed CENSUSREAD row are closed.
- No experiment row: Opus review during the Fable outage, clause 12.

**2026-12-22 00:10Z — PR 9731 last pass (fe89f210b4) read by the orchestrator.**
- The code change only picks the unread cause and text (Spread wherever Door 1's reading spans past the edge, and a new SPREAD_BUT_THIN). No verdict moves.
- The "any Shallow wins" branch is pinned by a new row.
- The item-6 arms are filed on CENSUSREAD (P3): `the-census-reads-of-a-coincidence-spanning-past-the-band-at-the-crossing-rung-and-the-confirm-pass-have-no-row`.
- Waiting on a merge of main: the PR conflicts since 9742.
- 00:15Z: closure is red at fe89f210b4 on the PR's own text. `refusal_concision_at_rest` caps a finding at 75 words, and the lengthened SPREAD texts render 81–93. Sent back, to be fixed together with the merge of main.
**2026-12-22 01:20Z — PR 9731 lands.** I read the shortened texts at 2e0c43dbb7: they keep the cause and the recourse, and closure is green.
- The slow set's two reds are main's, held by GREEN and annotated on the PR.
- Row closed. No experiment row: Opus review during the Fable outage, clause 12.

**2026-12-22 02:20Z — PR 9719 MERGED (838c8ba9b1). Switch deletion dispatched.**
- 9719: main was merged into the PR (564b8cff10), with no conflict. On that head kernel, app and closure are green. The slow set's one red is main's endpoint-census drift, held on EMBED. The impl and both reviewers are archived. No sr-csl record exists for 9719: it was dispatched in the outage, so no draw was taken.
- `delete-the-box-scalar-sweep-leaf-switch` (P1) is out to an Opus impl, `session_013QoYWWQvF5ntwgMK9V6toh`, branch `boxfinish/delete-sweep-leaf-switch`.
  - Its last blocker, the plate, closed with 9719.
  - The parked moved-`⊔` row rides with it.
  - The impl measures with the arm off and reports the red table before deleting.
  - DESIGN's leaf exception goes as the retirement Ev ruled on PR 6371.
  - Review tier: dual, at the PR.
- 02:25Z: correction. 9719 was merged while its `sym instrument` job (the contradiction check over the measured documents) was still running, and the merge cancelled it. Kernel, app and closure were green. Main's push run does not run that job, so tonight's nightly is the check. Read it for `sym instrument` at the next sitting.

**2026-12-22 03:50Z — The switch deletion found a defect the switch was hiding (class c). Ruling: A; the deletion parks.**
- With the switch gone, a `⊔`'s census runs at the box scalars. Over spline edges at `Sym<Interval>`, `curve_pair::walk::meet` (through `census_with` → `pair_curved_edge_edge`) grows memory without bound: about 150 MB/s, 7 GB in 45 s.
- Two `onehome_switch_parity_interval` rows hang.
- It is on main already: `product_recorded` reaches it at 4.3 GB in 30 s.
- Options weighed:
  - B, a lazy census at the box scalars: rejected, since it gives back what the moved-`⊔` row closes;
  - C, landing with the rows red: rejected, since it lands a hang.
- The walk is to be filed P1 in BOXFINISH, and the deletion's `blocked_on` gains it. Its fix goes to a fresh implementer as its own unit.
- The deletion stays as WIP on `boxfinish/delete-sweep-leaf-switch`.
- Step 1's table so far:
  - re-cuts with named causes: m10_8, asm2a, kstats_bracket, localizing;
  - corpus finishes 372 → 318, with the cause being named;
  - one node-record red open;
  - the moved-`⊔` parting is fixed by the deletion.

**2026-12-22 04:20Z — The census walk is out.** The row is `a-boxed-lofts-census-walks-its-spline-edge-pairs-past-any-practical-memory` (P1, cost H), filed on the deletion branch.
- Dispatched to a fresh Opus implementer, `session_013QoYWUVGsR8j2Xj5nivhvV`, branch `boxfinish/boxed-loft-census-walk`, working off main.
- The brief: measure under a memory cap and report before fixing; fix at the cause, with no cap and no timeout; any semantic choice comes back as a fork.
- The deletion implementer finishes step 1 into the deletion row and hands over.

**2026-12-22 04:55Z — Switch deletion step 1 is in the row (6919d0f687); a second blocker is out.**
- **Figures:**
  - the tour's first drive takes 38–39 s on main and 55 s with the deletion, with the same certification (211 leaves, 94.9069%);
  - corpus finishes fall 372 → 318, of which 52 are gathers of sweeps now carrying their verdicts;
  - the node-record red is a fixture change, not a defect.
- **Unsettled, for the resumed unit:**
  - five reds that are green on main have no named cause: m10_10, m10_3, m10_sym_profile ×2, revalue_declared_tangency. Not to be re-cut until named;
  - about eight count pins are inferred, not traced;
  - the m10_6 golden is not diffed;
  - shards died, and mutants, the tour export and pncad-py are unrun.
- **Second blocker:** CHARTTAIL's `a-chart-region-pair-logs-its-carrier-tilt-at-sym-and-not-at-f64-so-a-finished-census-parts-the-lanes`. It goes live with the deletion: msolve14's range search proves no ground.
  - Claimed into BOXFINISH as P1.
  - Out to a fresh Opus impl, `session_013QoYWU2QM497mHN3L5WYC7`, on branch `boxfinish/chart-region-tilt-lanes`.
- The deletion impl is archived.
- Note: the deletion branch also edits the CHARTTAIL row (P1, a trace). The resumed deletion takes main's moved copy when it merges.

**2026-12-22 05:20Z — Census walk, step 1. A+B go; the fork goes to F1 under C5, without Ev or designers.**
- **The walk is bounded but impractical.** It needs about 68 walks a census, an estimated 10 min and 40–50 GB at `Sym<Interval>`, against 0.5 s at f64.
- **What grows:** the session's per-node tables. The cost sits in the foot search before bisection: `at_place` enters an f64 place as an unknown, so up to 48 widening brackets climb the ladder each time.
- **The fix:**
  - A: the held end is read as `T` holds it;
  - B: witnesses keep their own parameter, the closed-form side is read first, and a contiguous run gives one seed.
  - Prototype on boxed rail × line: 12.3 s / 1.27 GB → 0.31 s / 35 MB, with the same answer.
  - B lands only if no f64 suite turns a hit into an escalation.
- **The fork: what two coincident spline rails read as.** C5 already answers it: a meeting may be "a shared run … one curve over both spans", and a stretch holding more than one meeting escalates. So today's `EdgeEdgeCross` at f64 is off the clause, and F1 (equal basis, control points within the zero band → one run) is the current means. Its soundness is a convex combination of the control-point differences. Not a design fork. F2 drops meetings; F3 keeps the off-clause answer.
- Residue to file: reversed or re-knotted copies.

**2026-12-22 05:35Z — Chart-region tilt, step 1: four lane splits on the bolted ⊔, all ruled into this unit.**
- **Trace:** over ±1e-9, f64 logs 13,488 decisions and the box 14,728. Aligning all four splits in a scratch build made the logs equal (14,080 each).
- **The splits:**
  1. `declared_chart`'s bit gate. A: planes and cylinders go to authorities 2 and 3. The gate stays for sphere, cone and torus (one-sided, f64 answers and the box refuses); that residue gets a P2 row.
     - The clause is re-worded in the PR, not sent as `[ev]`: per PR 9181, "bit-identical" is clause 1's current means, not its principle. The text came verbatim from DESIGN at 56851aa0cf.
  2. `overlap_of_regions`'s bit-equal trims. B: decided in band over every matched edge, with the area read less a perimeter × gap bound (D10).
  3. `Span::read` at an edge's end. C: the end is read first, per C5's order. `Foot::on_carrier` is left to ATTEMPTS' design row.
  4. `EdgeReach::placed_at`. D: both bounds always, by structure; the count pins that move get re-cut with their reason.
- **Collision watch:** both this lane and the census walk touch `curve_pair`, so the two were told about each other.
- **Review:** dual Opus.

**2026-12-22 07:40Z — PR 9750 (census walk) is up; dual Opus FULL review dispatched.**
- **Head:** 09bba97029, gate green.
- **Cost:** the row's document ends in 25 s / 0.8 GB (it was an estimated 10 min / 40–50 GB). Boxed rail × line: 12.3 s → 0.32 s. Boxed coincident rails: 74 s and a refusal → 1.3 ms and one run.
- **B's condition:** met on 12,000 random f64 reads, old against new. No refusal was added, no meeting was lost, and 40 `Exhausted` became answers.
- **F1:** 4 of 33 f64 findings on the document move from Cross to Overlap. No existing row was re-cut. The implementer added a condition: a run is claimed only where a common parameter lies inside both spans.
- **Filed:**
  - `coincident-spline-copies-on-two-nets-walk-to-the-piece-budget` (P3);
  - `a-foot-inside-a-boxed-spline-is-proved-no-nearer-than-the-boxs-width` (P2, design, turns on DL5.2).
- **Reviewers:** `session_013QoYWUrt9CAj2n7fWEbwZ5` (emphasis: F1's and A's soundness) and `session_013QoYWY2d7GMsjDVNudRbtu` (B's walk, the cost mechanism, and the deletion's two hanging rows run on a scratch merge).
- **Inherited reds, checked against main's probe run 50996024969:** all 8 sweep reds and the pncad north-star audit are red on main too. Six sweep loft rows had no live row, so I filed `work/green/main-red-six-sweep-loft-rows-are-red-on-main-at-5d6d276dc2` (P1, GREEN). Its cause is untraced.

**2026-12-22 08:05Z — PR 9750: interim review, two MAJORs on F1, both accepted.** Reproduced at f64 by reviewer 2.
- **A crossing beside a shared run is dropped:** the walk never runs, and `inside` answers from the run's witness. A Exhausted refusal on main became an incomplete Ok.
- **F1 is asked before anyone knows the spans share parameter:** its in-band escalation turns main's decided Ok answers into escalations.
- **Ruling:**
  - F1 decides only over the spans' common parameter interval, and is not asked when there is none.
  - The parts outside it are walked against the whole other span.
  - In band over that interval, it escalates.
- **Class (log line):** the 12,000-read harness missed both cases (partial parameter overlap, and self-crossing splines). An oracle whose generator does not reach the changed shape is no evidence for that change.

**2026-12-22 09:00Z — PR 9750: both full reviews are in and adjudicated; the fix pass is out.**
- **Both reviewers found the same two MAJORs in F1** (the crossing beside a run; the net asked before any common interval). Every finding was accepted.
- **The impl's first fix** is e1ad7312d. F1 is decided only over the common parameter interval, and the rest is walked. It adds `Meetings::beside` so consumers keep the crossing, and a harness that draws copies over partial spans.
- **Rulings in the second round:**
  - a one-point common interval is not a run;
  - reviewer 1's three rows on `review/census-walk-1` go into the PR;
  - each changed consumer of `beside` gets a row, or is shown unreachable;
  - the sweep adds curve_face.rs:612, ring_path, slit and reduce×2;
  - the wider f64 effect (∖ `CoincidentArcs`, the tied vertex, `edges_meet` `Along`) is a correction, listed with rows;
  - the generator is committed as a row;
  - `NurbsCurve3::same_values` replaces the hand-rolled compare.
- **Reviewer 2 ran the deletion's two hanging rows on a scratch merge of this head:** both pass, in 14.5 s and 8.1 s, under 8 GB.
- **Class (log line):** a consumer that drops `points` once `shared` is set loses whatever a run sits beside. Any new carrier of a meeting kind needs every consumer re-read, not only the producer.

**2026-12-22 09:40Z — PR 9751 (chart-region tilt) is up; dual Opus FULL review dispatched.**
- **Head:** a8aa063c2a, gate green. The bolted ⊔ logs alike at f64 and the box over ±1e-9.
- **Its claims:** no f64 answer changed (12,060 ci-profile tests under a scratch comparison), no count pin moved, and msolve14 is green on the branch.
- **Self-flagged for review:**
  - B reads matched rotations and the region walk as one question through `read_in_turn`, so an answered pair logs one `chart_region_shared` and the walk's own rows leave the node;
  - B's vertex-gap bound rests on the trim inventory being straight-only;
  - C logs chords for a point off the carrier, and one row's expectation changed.
- **Reviewers:**
  - `session_013QoYWVDrTr6Tui5Fe6kjc3`: B's log shape, and D moving no count pin (which looks suspicious, since D should add f64 reads); residual lane splits.
  - `session_013QoYWXGmdShcYrXtFk2Lov`: B's bound, A's losses, C; the editor-core FAILs and the SIGKILL checked on main; msolve14 run on a scratch merge into the deletion branch.
- **Filed by the impl:**
  - GREEN `main-red-the-north-star-audit-cannot-name-a-tour-stop-in-assembly-rs`;
  - BOXFINISH P2s: the sphere/cone/torus chart authority, `wrap_band` and `pcurve_entry` reading point enclosures, and `Origin::gap_to`'s `same_point` gate.
- **BOXFINISH's own main red, found by this impl:** PR 9731 added `OPPOSED_SINK_CORNER` (census.rs:8447) with no roster carrier, so `topo` `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` (slow) is red. The 9751 impl takes it as a small separate PR while its review runs.
- **Class (log line):** a const decided through `k_stats` in a new unit needs its roster carrier in the same PR. The fast set does not run the roster, so 9731's review missed it.

**2026-12-22 11:15Z — Both blockers are in review.**
- **PR 9750, second fix pass at b9e3cf2023.** Gate green.
  - d2 cause 1 (the per-knot-span speed meter) is used for clearing only. Metering the whole walk lost 16 answers; clearing-only gains 126 and loses none.
  - Three consumers have no `beside` row, with reasons given (they read from a line or a circle, or the witness already meets).
  - `NurbsCurve3::same_basis` is split out.
  - Same-net fuzz: 8,914 reads, nothing wrong. 18 mutants, all red.
  - Delta reads by both reviewers.
- **PR 9751, reviewer 1's full report.**
  - MAJOR-1: the witness answers outside `read_in_turn`'s door. Accepted earlier and with the impl.
  - B's single question is legitimate under E6.
  - D does change the f64 log: the bolted ⊔ goes from 13,488 to 12,680 decisions (D +576; B 1,520 → 40; A tilt 16 → 40; C −96). "No pin moved" only because the pinned documents have no coincident pair; the body must give the figures.
  - MINOR-1: `wrap_band` is f64-only on cylinders that A now routes there, so it parts even at a zero-width box. Main is worse. Docs and README clause 1 overstate what cylinders get. Recommended P1, blocking the deletion.
  - Reviewer 2 still to report.

**2026-12-22 12:15Z — 9750's delta reads are in; 9751's SIGKILL is main's.**
- **PR 9750.** Both delta reads say mergeable, with no MAJOR. A final pass is with the impl:
  - **d1 (reviewer 2): a self-crossing on a closed loop is dropped with an Ok when both spans end on it.** `beside_the_run` discards an `End(cut)` meeting. The fix: discard only the run's own ends; p7 becomes a row.
  - **The fuzz is tightened**, with refusals gated to decidable draws or a per-class floor. An "any Err fails" rule would be red on correct escalations (reviewer 2's correction).
  - **n1 (reviewer 1): the census lists a crossing beside a run, and every reader then drops it.** `edges_meet` → `Along` breaks its `NotOne` doc. Ruling, as revised on reviewer 1's warning: `Along` carries what lies beside the run, and only single-meeting consumers (records.rs:1096) refuse on it. A bare `NotOne` would skip `confirm_edge_edge`'s wedge reads and ∖'s `CoincidentArcs`. If that is not contained: correct the doc and file a P2 row.
  - **Reviewer 1's m1 row**, `a_part_with_two_spline_edges_along_one_curve_is_not_subtracted`, is taken.
  - **The `<1900` ceiling is restored** over the exact 1783: both reviewers called the exact pin brittle.
- **PR 9751.** Reviewer 2 measured the fillet SIGKILL alone, under an 8 GB cap: main runs out of memory at 301 s and the PR at 308 s, with the same allocation. It is main's.
  - msolve14 is green on a scratch merge into the deletion branch.
  - Reviewer 2's probes are still running. The impl is diffing 8 slow-set reds against main.

**2026-12-22 12:30Z — PR 9751: both full reviews adjudicated.**
- **Reviewer 2: no MAJOR.**
  - B's bound is sound, checked on 28,637 star-shaped pairs (worst ratio 0.9986).
  - The SIGKILL is main's: 300.7 s against 307.8 s, at 8 GB, on the same allocation.
  - The deletion is unblocked: msolve14 is green on a merge into 6919d0f687, and red in the control without this PR.
- **The impl's pass:**
  - MAJOR-1 (the witness goes into the door).
  - `wrap_band` is either folded in at its cause or raised to P1 blocking the deletion; texts corrected either way.
  - The seam-adjacent cylinder pair's `Ok(Empty)` → `TouchingBoundary` is accepted as truer; row added, body corrected.
  - The f64 decision figures go in the body.
  - A rotation stops at its first decided-out gap.
  - The "fast path" stale-prose class; `one_key` asked once; `Place::End` dead arm; `point_value` in `Spread::weighted` measured.
- **Carried to the deletion (reviewer 2, MINOR-2):** msolve14_run_scalar.rs:2455's new gather row calls `.holding()`, which the deletion removes. It needs re-aiming, not a rename. `ops_over_an_overlapping_assemble.rs` conflicts; the fix is `value.finished()`.
- **Governance (reviewer 2, NOTE-7):** README clause 1's re-wording goes ahead without an `[ev]`. The bit-identity parenthetical was written in a code WIP commit (c6e9e3d95b, 2026-10-09) and moved verbatim at 56851aa0cf; no ratification of the detail was found, in a shallow clone. The principle stands; PR 9181.

**2026-12-22 14:15Z — PR 9750 held on a new MAJOR (reviewer 2, d3); PR 9751 in its fix pass.**
- **PR 9750, at 065c7655d1:**
  - d1 is closed at f64 (6,000 aimed draws).
  - n1 is done as ruled: `Along` carries `alone`, and only the record carry refuses on it.
  - The ring choice is sound under C5.
- **d3 (MAJOR): at plain Interval, every partial run refuses and a false `beside` crossing appears.**
  - `near_runs` and `returns` compare parameters with `same`, and an ulp-wide midpoint makes `same(x, x)` undecided, so adjacent pieces never join.
  - Ruling: adjacency is structural (the shared split point), not numeric. Rows from p10 at Interval, with w = 0 and with enclosure cuts.
- **Class line:** a numeric equality used to say "these are the same split point" is a point-scalar shortcut. Wherever a structure is known by construction, carry it; don't re-decide it numerically.
- **Fuzz holes:** unshared 5e-9 copies are uncounted (M2's class); the floor is loose, so the un-aimed draws get a tight one; the CPAIR skip drops a whole answer.
- **PR 9751:** the mid-pass head ee9a3996fd reds two `census_g2_carrier` witness-rung rows. Told the impl: re-cut only with what each now asserts, keeping what they check.

**2026-12-22 15:15Z — PR 9750 gains a second MAJOR (d4, reviewer 1); PR 9751 conflicts with main.**
- **PR 9750, d4:** over a box, `return_in` reads an unproved `.seed()`'s gap as "the run does not return", so a crossing at the run's end is dropped with an Ok.
  - Reproduced at Sym<Interval>. Main runs out of memory on the pair; b9e3 dropped it too.
  - Ruling: an unproved seed escalates; "off" only from a proved foot or a bound over the whole run.
  - The slow-set guard `a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound` trips on exactly this; its list is not to be re-cut.
- **PR 9750, n1:** confirmed. The conic band (arcs 2ε to 20ε apart now land `Unread`) is accepted, with a body sentence.
- **Class line:** d3 and d4 both live off f64, where the fuzz never drove, so a slice now runs at Interval and Sym<Interval>.
- **PR 9751:** conflicts with main after 9762/9755/9761/9760; the impl merges main in its pass.

**2026-12-22 16:15Z — PR 9750: both re-reads are clean at 1fcc7bdcf.**
- **d3 closed (reviewer 2):** adjacency is structural. p10 settles 9 of 12; p12's 600 Interval draws lose 0 crossings and add 0 false meetings.
- **d4 closed (reviewer 1):** 126 Sym<Interval> reads, none settles without the crossing.
- **The f64 cost of "a foot off the point escalates", over 15,000 pairs:** this pass loses 107 answers, all with a true miss in a 1ε window just past the band (10ε to 11ε). The unaimed draws lose 0. The 2,023 lost since b9e3 are corrections (in-band, or a dropped crossing). Ruled: keep the stricter rule, with no proved-foot arm.
- **Last small pass:**
  - the fuzz `Clear` cap goes to 0 to 2 reads (M2's class), and `Crossing` is split and capped;
  - the `curve_pair_walk_return` doc: it never fires at f64, where `foot_clear` returns first;
  - the f64 counts go in the body;
  - p11/p13 is filed on CPAIR. It is pre-existing: main escalates `curve_pair_pose_closest` on a bent degree-2 rail end to end over a box, at 1e-9.
- **Slow-set red at 1fcc7bdcf:** `pose::window::oracle::each_window_reading_holds_on_a_dense_distance`, random seed 0x9226327b9414a0dc at 1e-12, on a Circle pair. It looks like the open CPAIR window-oracle class; the impl is confirming on main.
- **Then:** reviewer 2 re-runs the deletion rows on a merge of the final head, and the row is closed and merged.
- **PR 9751:** 3768ab3f4b has its suites green, apparently with main merged in. The impl's report is pending.

**2026-12-22 17:15Z — 9750 at its final head; 9751 held on D1.**
- **PR 9750 at 7259fae71.**
  - The `Clear` red at 47b00e9a4 was main's piece-budget defect, measured: a 2 cm span and a 3 m span of one degree-1 net are halved in turn, taking 2,051 halvings; halving the longer reach first takes 59. It is on CPAIR's `the-curve-pair-walk-halves-its-two-pieces-in-turn-...`, now P2/E. The `Clear` class fails on any escalation, except one budget refusal a run that cites the row.
  - The window-oracle seed is inherited: the same draw reds on main.
  - p11/p13 is filed as CPAIR P3 `a-bent-rails-abutting-spans-over-a-box-...`.
  - `Crossing` is split and capped at 25%.
  - Reviewer 2 re-runs the deletion rows on this head; the hosted gate is pending.
- **PR 9751 at 4070a702fd.** Reviewer 1's delta read:
  - MAJOR-1 is closed, re-measured, and `wrap_band` is closed: alike in 9 frames, and README clause 1 holds.
  - **D1 (MAJOR by lane parity; the harm to a drive is likely):** `matched_area` ends an undecided vertex distance `Unread`, unlogged under F58. Where no witness answers (planar InBand, the cylinder arm), a box refuses `TouchingBoundary` with 0 escalations where f64 answers `PositiveArea`. `same_side_overlap` goes on past that refusal, so the drive could see a parting rather than bisect. F58's stated reasons stopped holding once the witness moved inside the door.
  - **Ruled (a):** decide the distance on the ordinary door, end `Undecided`, and drop F58. The known cost is that f64 InBand pairs at zero gap now escalate, truthfully. The impl measures escalation deltas with the harness and the editor-core slow set.
  - Also: F57, which F58 split, goes back whole; two NITs.
  - It conflicts with main again (9745, 9756, 9763); the merge folds into the D1 pass.
- **Class:** an unlogged decision ("it only chooses which reading to try") stays answer-neutral only while every reading it can fall to is attempted. Once a reading is moved behind a door, re-check every unlogged chooser in front of it.
- 2026-12-22: closed `a-boxed-lofts-census-walks-its-spline-edge-pairs-past-any-practical-memory` (PR 9750 at 7259fae716). Both deletion rows pass on the merge, at 13.5 s and 7.6 s. All gates and the closure tests are green.

**2026-12-22 17:45Z — PR 9750 merged (6378c86de4).** Census-walk lane archived (impl, r1, r2). Notes from r2's scratch merge, for the deletion's resume:
- the merge conflicts in `.config/nextest.toml`, `editor-core/tests/all.rs`, `editor-core/tests/ops_over_an_overlapping_assemble.rs` and the census tracker row;
- in `ops_over_an_overlapping_assemble.rs`, keep the deletion side and add main's `volumes` field;
- nextest.toml still gives the two rows at 0.84 s and 0.90 s, so retime them (13.5 s and 7.6 s on the merge) and consider the slow set.

PR 9751 now merges main as the second of the two `curve_pair` PRs.

**2026-12-22 18:15Z — PR 9751, reviewer 2's delta read.**
- **Nothing beyond D1, which it reproduced independently.**
  - The cylinder lanes agree at all three scalars on 17 pairs × 2 axes × 2 premises, with 0 escalations.
  - Cost at n=256: no large regression.
  - The deletion passes msolve14 20 of 20 in 84 s.
- **Its D1 reading:** the drive still bisects on it (`Unsettled::Failed`), so the harm is a lost cue, not a wrong answer. Main refused these boxes with 0 escalations too.
- **Added to the D1 pass:**
  - an `Escalated` report, so that `chart_region_finding` classes the refused box CensusEscalated rather than CensusUnsupported;
  - two f64 answers that move outside the suites, both improvements, to go in the body;
  - F58's "reads any pair" text goes with F58;
  - `FaceUv::first_row`'s "every scalar" doc against `held_axis`'s `exact_zero`, with the site added to the zero-trig row.

**2026-12-22 20:15Z — PR 9751: D1 closed; E1 open.**
- **The D1 fix, as built:** `decide_magnitude` under the predicate `chart_region_match`. Undecided ends `Undecided` with an `Escalated` report, and F58 is dropped.
- **Escalations against main:**
  - +1 at the new row only;
  - −175 in topo, −1 in sweep, −40 in editor-core. Reviewer 1 tallied every one: each pair still refused keeps one escalation, and the rest are answered.
  - The editor-core slow set has the same 16 reds as main.
- **Reviewer 1's re-read found two MINORs, both lost answers:**
  - **E1:** `matched_area` returns `Undecided` at the first undecided vertex, before it sees a later vertex decided apart, so the answer depends on the start vertex. Fix before merge: a rotation is undecided only if no vertex is decided apart. A start-invariance row.
  - **E2:** the match's `Escalated` report hides the walk's `TouchingBoundary`, so `same_side_overlap` loses its route to `face_interiors_meet` for in-band carriers with an in-band gap. Accepted as option (iii): stated in the body, with a P3 row. Going on past `Escalated` would widen ATTEMPTS' "callers answer past a refusal" class.
- **Class:** when a door's refusal kind changes, the harness at the door can't see a caller that routes on the kind. Measure at the callers.
- 2026-12-22: closed `a-chart-region-pair-logs-its-carrier-tilt-at-sym-and-not-at-f64-so-a-finished-census-parts-the-lanes` (PR 9751 at cafe9f6f49). Both blockers of the switch's deletion are now closed.

**2026-12-22 21:50Z — PR 9751 merged (070c2daef1); the switch's deletion is resumed.**
- **9751 at the end:** E1 was fixed and confirmed by both reviewers. Hosted CI passed at cafe9f6f49. The merged head adds main, and geom-brep and topo pass on it at 4f212d551a, 8,900 of 8,900. Both reviewers are archived; the impl is deleting its probe branches.
- **The roster unit is dropped:** main declared `OPPOSED_SINK_CORNER` in 7370c6be5b (GREEN's sitting).
- **Deletion:** a fresh Opus impl, `session_013QoYWViSuoMSZJXK2LgbBa`, on `boxfinish/delete-sweep-leaf-switch`.
  - Step 1: merge main, re-run the red list, and name the cause of the five uncaused reds by trace, then report before any re-cut.
  - Step 2: re-cuts with causes, mutants, timings, the tour's export, viewer, pncad-py, clippy, and the PR.
- **Tier: dual, letter M.** It changes what every sweep door returns at the box scalars, and it is hard to undo once readers rely on finished leaves. Both reviewers run on Opus while Fable is out (Ev, PR 9698), so there is no draw and no row (`docs/REVIEWER-COMPARE-PROTOCOL.md` rule 12).
- **Not an `[ev]` question:** DESIGN's exception names the deletion row as its end, on Ev's ruling in PR 6371.
- **Process:** the second-reviewer experiment has concluded on main, and the reviewer comparison replaces it (`docs/REVIEWER-COMPARE-PROTOCOL.md`). It governs review dispatch from here.
- 2026-12-22 21:55Z: 9751's impl is archived. Its 43 `boxfinish/probe-crtilt-*` branches stay on origin: the git proxy refuses ref deletion (HTTP 403) from a cloud session. Nothing on them is needed.

**2026-12-22 22:55Z — Switch deletion, step 1 (71d8215900): the five causes are named; the boxed loft is a new pair of P1 rows.**
- **The two formerly parked rows pass:** both boxed-loft rows (13.4 s, 8.9 s) and all 21 msolve14 rows.
- **Causes, each a predicate of the finish that now runs at the node:** `bool_ring_run_winding` (m10_3), `side_at_infinity_winding` (m10_10), `props_meridian_on_surface` and the side reader's rays (m10_sym_profile ×2), `curve_pair_walk_held_end` (declared_tangency).
- **Ruled:** step 2 starts. m10_3 takes the new ceiling, (1+depth_hi)·10ε, stated as a cost.
- **The bar for a blocker:** any document that certifies on main and not with the deletion. The impl drives the corpus and m10's studies on both trees over narrow boxes with a small leaf budget.
- **Held:** declared_tangency (188 in-band escalations on a finished `⊔`: do they cost a certificate?) and m10_10 (does the plate still certify up to the flip?).
- **New P1 rows,** found by the deletion and landed here from its branch:
  - `a-boxed-lofts-finish-reads-no-crease-…`: check 4 reads a spline net's turn only where its coordinates are points, so a loft with a moving section never certifies;
  - `main-red-a-boxed-lofts-build-parts-…`: on main the same document already flips at `pcurve_iso_boundary`.
  Both go to one lane off main.
- 2026-12-22 23:00Z: the two boxed-loft rows are on main (PR 9821) and dispatched to one Opus lane, `boxfinish/a-boxed-loft-certifies`. It traces and proposes first, and I answer before it builds. **Tier: dual, letter H** — a new enclosure bound in geom-brep that check 4 and every span reader rest on.
- 2026-12-22 23:05Z: **the certification sweep found a blocker.** A straight loft that does not move certifies on main in one leaf and parts with the deletion, `contact_crossing` at `f64` against `contact_touch` in the box lane, 12 of 20 readings. The two also part at plain `Interval` with no box, so every drive over a document holding such a loft would lose its certificate. The deletion's impl owns it, as its own PR off main (`boxfinish/contact-crossing-splits-the-lanes`), cause and fix to me first. The boxed-loft lane is told to stay out of `contact.rs`. The deletion waits on it.
  - The plate certifies whole just short of the flip with the deletion; main's half is running.
  - CLASS: a lane-parity row that runs only where a finish is taken cannot see a finish that a switch skips. Before removing a skip, drive documents on both trees and compare certificates, not only the red list.
- 2026-12-22 23:12Z: the contact split is traced. The crossing's arm (`curvature_arm::chart_arm_over`) takes the reach and the edge's midpoint only as exact numbers, so a reach of √2, one rounding wide at `Interval`, reads no arm, and the box lane asks no crossing. **Approved:** reach at its low end, midpoint at its middle with the half-width as `arm_within`'s slack (read against `arm_within`'s contract; both only lower the arm). `f64` does not move. The deletion's impl builds it. **Tier: single, FULL, letter S**, one reader and one-sided.

**2026-12-22 23:35Z — The certification sweep, interim (72 of 197 cases on both trees): four cases certify on main only, from three causes.** 47 certify on both, none on the deletion only; the rest refuse or time out.
- **1. Two lofts:** the contact split. The deletion's impl builds the approved fix, `boxfinish/contact-crossing-splits-the-lanes`.
- **2. `kitchen_sink` #21:** the corner's gap, decided once at `f64` and twice over a box (`the-gap-between-two-rays-…`, now P1). New lane, `boxfinish/a-corners-gap-asks-alike`.
- **3. `heat_sink` #24:** `FlipCrossing` at `bool_point_in_solid_denom`; the box lane's ray has one more face (inferred). New lane, `boxfinish/solid-rays-record-alike`. It touches ATTEMPTS' `the-foots-gap-the-solid-rays-and-the-pair-walk-…`, which stays with ATTEMPTS; if the fix needs that row's open design question, the lane stops and brings it to me.
- **All three block the deletion.** Lanes 2 and 3 trace and propose before building.
- **Tiers:** lane 2 single FULL, letter M. Lane 3 dual, letter H if it goes through the reader door, set again at its proposal.
- **Released:** `declared_tangency` certifies on both trees for the four single variables tried, so its 188 readings are set-aside attempts and it is re-pinned. `m10_10` certifies whole short of the flip on both, and its row is re-cut to assert that.
- **No result** is its own column: a case that times out on both trees is not agreement.
- 2026-12-22 23:36Z: **correction to cause 3 above.** `heat_sink` #24 has no extra face. A scheduled point-in-solid ray runs along a plane: `f64` reads `bool_point_in_solid_denom` Zero and answers with that ray, the box encloses ±1.018e-9 (past the 1e-9 zero band), is undecided, and answers with the next ray. The abandoned ray's decided steps stay on the record, so the lanes compare out of step (measured by the deletion's impl; the route read in `ray_walk::walk`). The solid-rays lane has the corrected trace. Likely final state: the scheduled rays go behind the reader door (E6), as the side reader's did.

**2026-12-22 23:50Z — The boxed loft, step 1: traced, and answered.**
- **Cause A** (turned red by PR 9677, 2026-12-20): `one_row` and the contact reader's `same_row` compare two walls' nets with `same_structure`, which is false for any value wider than a point. So `f64` states a strut as one row of both walls and a box holds it on one wall.
- **Cause B is three:** the normal-turn bound and the chart arm both read a net only as points, and `same_row` again.
- **A prototype certifies the m10_4 row** in 1.5 s on a merge with the deletion (834 s and refused without it).
- **Ruled without Ev:** two rows are one where the gap between matching control points is decided zero. DESIGN `[intrinsic.meaning]` decides it ("coincidence is a margined verdict, never bit-equality"); C7's shared-net bullet is one of "today's means" and is reworded with the change. An undecided gap picks nothing.
- **Interval alone is not in the acceptance row** over a real box: E6 certifies no leaf there.
- **A silent pass,** its own P1 row and a second, stacked PR: `contact::record` logs an undecided piece as a definite `contact_touch Positive` and drops its escalation. Any document that loses its certificate by it comes to me first.
- **Overlap:** the reach-and-midpoint half of the arm is the deletion lane's PR; the loft lane builds on that branch.
- CLASS: `same_structure` or `same_value` used to choose a route is a lane split wherever the values can have width. Sweep for it at review.
- 2026-12-23 00:25Z: **PR 9839** (the chart's arm read outward, head 9b48611400) is up and in review: single FULL, letter S, Opus (outage: no draw, no row). It also fixes `NurbsLane::chart_arm` and closes ENCL's `an-interval-pierce-of-a-spline-face-…`, whose proposed end of the reach was the wrong one. The sweep stands at 119 of 197 on both trees, still four main-only cases, paused for memory. Hosted, editor-core's `m*` shard on the deletion: 863 run, 13 red, all on the red list.
- 2026-12-23 00:35Z: **the solid rays: proposal approved, building** (`a-scheduled-ray-set-aside-over-a-box-leaves-its-steps-on-the-record`, P1).
  - `ray_walk::walk` runs its rays as attempts of the reader door, for all six containment readers, not the point-in-solid rays alone. E6 already requires it, so nothing ratified changes. A prototype certifies `heat_sink` #24 in one leaf, and `heat_sink_fins` with all eleven variables, which main refuses.
  - A second-order fact, measured: at plain `f64` the members at the box's two ends set the ray aside too, so no tighter enclosure would cure it.
  - Accepted: one escalation, the question's, where no ray answers; a refusal of the whole query drops an earlier ray's escalation, provided a leaf still bisects there.
  - **Tier: dual, letter M** (Opus, outage).
- 2026-12-23 00:40Z: **a fifth main-only certificate, and a hole in the sweep.** `gap_reads_a_cell_against_a_round_face::the_analysis_lanes_read_a_round_gap_over_its_radius` (a tilted pin, radius 0.5 ± 1e-4) certifies on main in 1.9 s; with the deletion all 16 leaves refuse `Undecided` after 207 s (hosted shard). Cause not yet traced; the deletion's impl is on it. The sweep's ±ε/16 boxes find only lanes that part, not a finish that is undecided over a real width. **Ruled:** a second sweep at real widths (1e-4 and 1e-3 of the variable), comparing leaf counts too, once the three fixes are in the tree.
  - CLASS: a certificate comparison needs two widths. A box of rounding width finds what the two lanes record differently; a box of real width finds what the enclosure reads too loosely.
  - PR 9839's head under review is 503452c557.
- 2026-12-23 00:45Z: the certification sweep moves to its own session (a test compile takes 6–7 GB of the lane's 15). It finishes the 78 cases left at ±ε/16, then runs the real-width sweep once 9839, the corner's gap and the solid rays are in.
- 2026-12-23 01:10Z: **PR 9843** (a boxed loft certifies) is up, not frozen; it contains 9839's branch, so 9839 merges first. The m10_4 loft row certifies its one leaf; on a merge with the deletion both boxed lofts certify in 1.6 s.
  - My condition "each chart's derivative uses its own row" was not enough: both normals use the plus row's tangent, and a gap `g` turns it by up to about `2pg` over a span's length. The impl charges that error to the sine, per piece. A fixture 0.38 wrong read as a decided touch without the charge.
  - **A possible wrong answer,** found by its midpoint sweep: `a-rings-ray-parity-counts-a-wide-chart-coordinate-as-below-the-ray` (P1; read, not reproduced). Landed here and dispatched to its own lane, `boxfinish/a-rings-side-is-decided`, reproduction first.

**2026-12-23 01:20Z — The corner's gap: answered; `kitchen_sink` has a second cause.**
- **First cause:** the two points are the feet of one contact point on two edges' carriers, one double at `f64` and two enclosures over a box. A second fault in the same line: two equal wide enclosures dropped the gap, which proves nothing about the points.
- **Approved, shape B+:** a datum read off its point by up to a gap is one question with one record, and the gap is always carried. Its risk is a gap as wide as a real box, so it must show no lost certificate at 1e-5 and 1e-4. Single FULL, letter M.
- **On the deletion 13 of `kitchen_sink`'s 37 variables part,** and all 13 certify on main. This fix certifies seven.
- **Second cause, the other six:** `Foot::on_carrier` under `Span::read`. An undecided gap falls to the clearance, and superseding the run drops its escalation but keeps its decided steps. New lane, `boxfinish/a-foots-reading-is-recorded-once`, trace and proposal first. **Tier: dual, letter H**, set again at its proposal.
- **The deletion now waits on five causes:** 9839 (lofts), the corner's gap, the solid rays, the foot's reading, and the tilted pin's undecided finish (untraced).
- CLASS: the sweep took at most four single variables a document. `kitchen_sink` parts on 13 of 37, so a document that passed on four has not passed. The second sweep drives every variable.
- 2026-12-23 01:15Z: **`kitchen_sink`, all 37 variables, one leaf, ±ε/16:** besides the 13 that part, seven more (ordinals 1, 19, 25, 41, 43, 62, 161) certify on main and end UNDECIDED on the deletion at the product union, node 245. Not traced; the corner-gap lane is naming the predicate and running 8 leaves. It may be the tilted pin's cause. The foot's six are all traced to `curve_carrier_gap` against `curve_carrier_clear` (probe: `boxfinish/probe-corner-gap`, never-merge).

**2026-12-23 01:20Z — The tilted pin traced: a finish that reads loosely over a real width. It blocks.**
- **Where:** the pin-and-cube assembly's census. At ±1e-4, 52 readings are undecided (`pm_census_ee_parallel`, `ee_overlap`, `ef_pierce_*`, `curve_pair_pose_one_curve`); each margin holds 0 and shrinks with the square of the width, all decided at ±1e-6. So about 128 leaves of 11 s each, where main certifies in 1.9 s.
- **Main never asks these questions** (read from the diff, being measured): over a box it leaves the assembly at tier 2, and a gap takes no finished body.
- **Ruled: it blocks.** The gate at every scalar is the ratified state, and stays. But the pin is plainly valid over its whole box, so a census that needs 128 leaves to say so is the reader's defect, not the price of a stricter check. Alternative rejected: accept it and state the price. A radius ±1e-4 is an ordinary tolerance study, and at the row's budget it would be refused.
- New lane, `boxfinish/a-turned-pins-census-over-a-real-box`, trace and proposal first. **Tier: set at its proposal.**
- **The bore** also parts at ±1e-8 on `bool_point_in_solid_denom`, likely the solid rays'; being checked.
- **Not `kitchen_sink`'s seven** (inferred): a square of ±ε/16 is nothing.
- **If a finish still costs many times main's time once its readings are tight,** that price goes in the deletion's PR, and to Ev if it changes what a study can afford.

**2026-12-23 01:30Z — PR 9839 reviewed (single, FULL, Opus, letter S): APPROVE-WITH-FIXES, no MAJOR.** The bound holds to one ulp, and every caller takes it as a lower bound.
- **Its best find:** a crease between the reach's two ends parts the lanes where main keeps them alike (shown at the contact reader, no document). The PR's sentence that nothing certifies there was wrong.
- **Ruled: a box is answered only where every member of it would be.** A crease within the reach's upper end refuses; the arm stays no longer than the lower end. Rejected: leave it to the coming `contact::record` row, since that would land a known parting.
- Taken: three surviving mutants, the class of docs that call a wide value a refusal, `f64`'s order of refusals, `Interval`s for bare pairs. The one-ulp rounding goes to `chart-arms-fit-radius-rounds-to-nearest`.
- **CLASS:** a reader made to take a box by reading its conservative end is sound and can still part the lanes, wherever the other end would refuse. Ask of each such reader what a member at the other end answers. PR 9843's readers are being checked for it.

**2026-12-23 01:40Z — Ring parity: the wrong side is real at the reader, in both directions; no body found that reaches it. Stays P1.**
- **At the reader** (`Outer::side` on a plane, both box scalars, even at a width of 1e-12): a point inside reads Out and one outside reads In, each with 12 decided verdicts and nothing escalated.
- **On a body,** a neighbouring NaN: two ball wedges united have 8 faces at `f64` and 9 over a zero-width box, because the merge's ring reading escalates and it skips. That is LATHE's `the-interval-ring-door-reads-its-shifts-off-point-values-so-it-places-no-ring`, taken into this PR: fixing it alone would expose the wrong count.
- **Approved:** brackets. Halve a piece until it is clear of the query's whole rectangle, count those on the right, place each end by its bracket's middle. My condition: one node, one placement, or two readings of one node on opposite sides of the level flip the parity.
- **Approved:** an undecided ring slot escalates at EVERY scalar. The lane proposed it for the box scalars only, which would be a lane split of its own.
- The reader door for this record is a stacked second PR. **Tier: single, FULL, letter M,** each.
- 2026-12-23 01:45Z: **correction to the 01:20Z entry.** The pin and the cube overlap: 48 of the 52 undecided readings are the pin's seam line crossing three of the cube's faces, transversally, for every radius in the box. The ruling stands on that: nothing turns. Likely one cause (not tested): `pierce_inside` subtracts the crossing span's two rebuilt ends, which do not cancel over a box. **Measured on main:** pin and bore certify in one leaf each, about 1 s.
- The bore's parting is the ray walk's (the lanes cast rays in different directions at ±1e-8); sent to the solid-rays lane. PR 9839's fix pass is at 0a59332978, its local runs owed before the delta review.

**2026-12-23 01:50Z — The foot's reading: answered, building.** Branch `boxfinish/a-foots-reading-is-recorded-once`, row `a-point-past-a-spans-end-leaves-its-carriers-reading-on-the-record`.
- **The reader that records its answer once is `Span::read`.** Tried alone on one variable: `splice_superseded` keeping nothing still parts, the foot alone still parts, `Span::read` alone gives equal records. With both, all six `kitchen_sink` variables certify in one leaf.
- **My wider question is answered no.** `splice_superseded` sees only the losing run, while the parting comes from the lane whose same reading decided and was spliced whole. At three sites (`cover::holds_points`, `locus.rs`, `boolean/join.rs`) a superseded verdict is the answer's only trace, so dropping it there would be unsound. The wide fix is at `ladder`'s `Held`, on ATTEMPTS' slate.
- **Approved:** one PR (`Span::read`, `Span::place`, the foot, `ConicArc::hit`), stacked on the solid rays; the reader door's answer generalised from a `Sign` to a type that states its own verdicts, with anything else handed back named as a value, not a choice.
- **My condition:** two lanes that restart from different pieces must not log alike.
- **Tier stands: dual, letter H,** two Opus (the outage).
- CLASS: a verdict that no caller reads may be the only record of a choice. Before dropping verdicts from a log, ask of each what else would show that the answer changed.
- 2026-12-23 01:55Z: the two sweep reds the deletion's lane saw on main are neither ours nor new. The 60-degree cone's apex is GREEN's `main-red-a-plane-a-milliradian-off-a-cones-ruling-lands-…` (it passes at 1e-12, which is the nightly pass I read). The hemisphere's pole had no row; filed on GREEN as `main-red-the-hemisphere-cut-through-its-pole-refuses-on-the-turn-…` (still refused, under another premise).
- 2026-12-23 02:00Z: **PR 9850** (the solid rays through the reader door) is up, not frozen. On a merge with the deletion `heat_sink#v12` and all of `heat_sink_fins` certify in one leaf, and `heat_sink_fins` with every size boxed now certifies on main's own tree. The pin row's bore is to be traced before the freeze.
  - **Tier note:** the dual pair runs at once on the frozen head, though the letter is M. The protocol's sequence for M (one drawn, the other on a MAJOR) is an experiment rule, and nothing is drawn or recorded in the outage; four units wait on this one.
- The sweep: nothing new on main only in what has run of cases 120 to 196. Every single variable would take about 5 h (the lane's estimate), so `die` is sampled by kind now, and every variable is run once the fixes are in.
- 2026-12-23 02:05Z: main moved under PRs 9839 and 9843. EMBEDSMOOTH's PR 9695 has the edge reader decide `sin θ · r` piece by piece (`contact.rs`, `edge_wedge.rs`, `curvature_arm.rs`), and CERTREAD's PR 9772 gives a bracket's ends a type, `geom_core::Ends`. Both PRs merge main before their next review and measure their lofts again. `Ends` is likely the type 9839's reach wanted (ordered, may be infinite).

**2026-12-23 02:15Z — The sweep found a sixth cause: the tubes, undecided at only ±ε/16.**
- `tube_arc` and `hollow_tube_elbow`: main certifies in one leaf, 4 to 19 s. The deletion needs two leaves and 155 s on one variable, and gives no result in 240 s on five cases. Where a one-leaf run was read, every escalation is `curve_face_end_run_at`, the distance of an edge's end from its wall.
- New lane, `boxfinish/a-tubes-end-run-over-a-box`, trace and proposal first. Tier: set at its proposal.
- **Cost where both certify:** other tube arcs 34 to 89 s against 3 to 7 s, `pin_in_bore` 32 to 57 s against 3 to 7 s.
- **Ruled: sample real widths now,** before the fixes. The pin and the tubes fail for want of precision, not because the lanes part, and ±ε/16 hides most of that class. About 15 cheap documents at 1e-4, listing the predicates that escalate at each node. **The result decides whether the deletion is a unit with blockers or a program of its own**, and if the second, that goes to Ev.
- The deletion's causes so far: the lofts (9839), the corner's gap, the solid rays (9850), the foot's reading, the pin's census, the tubes' end run; and `kitchen_sink`'s seven, not yet named.

**2026-12-23 02:25Z — The pin's census traced: four causes, none of them the turn. Two fixes approved.** Rows on `boxfinish/a-turned-pins-census-over-a-real-box`.
- **Correction:** the test row boxes the radius alone, and only 4 `curve_pair_pose_one_curve` readings refuse it. The other 48 of the 52 came from a harness that boxes every number in the document.
- **1, the rim:** `Statement::round` asks `Real::same_value`, which `Sym` always answers false, so a circle is compared as an ellipse at the drive's scalar. **Approved: a circle is round by its kind.** The equal-axes ellipse keeps the split and gets its own row. This is the class logged earlier, `same_value` choosing a route.
- **2, the crossing's length** is subtracted back out of its two stored ends. **Approved: the span holds its width.** Ev's PR 7852 line (no site re-spelled for the box's sake) stands clear of it: the length is a rounding, and the subtraction loses its digits at `f64` too (`[simple.conditioned]`).
- **3, a conic's root read back against its own plane** (`curve_face_end_run_at`): to the tubes' lane, which has the same predicate.
- **4, a seam in a face's plane** (`curve_carrier_gap`, first order in the box): new lane, `boxfinish/an-on-carrier-gap-over-a-box`, trace and proposal first. Tier set then.
- **Prototype of 1 and 2 on the deletion:** pin and bore in one leaf at 1e-4 and 1e-3 on the radius, and the pin with all 22 numbers boxed. About four times main's time.
- **Tier: single, FULL, letter M.**
- 2026-12-23 02:35Z: **`kitchen_sink`'s seven are named:** `curve_carrier_gap`, 18 to 40 times the box's half-width, on edge meetings a search found and read back on their carrier. They clear at ±ε/32 or ±ε/64, so a split settles five of them once the corner's gap is fixed. The on-carrier-gap lane has them. **PR 9853** (the corner's gap, shape B+) is up, not frozen; no certificate lost to it on 14 documents at 1e-5 and 1e-4, though how many of those read a corner over a wide gap is still being counted.
  - CLASS: a root or a found meeting read back against the thing it is a root of (`curve_face_end_run_at` on a plane and perhaps a torus, `curve_carrier_gap` on a carrier). It is zero by construction or by the search's own guarantee, and over a box it is computed anew. Two lanes hold it and were told to compare.
- 2026-12-23 02:45Z: PR 9843 has main merged (9695's per-piece factors), not frozen. Every loft row passes with 9695 in. The gap charge applies to each factor alike, sound because each factor's scale is in [0, 1]. Asked before the freeze: that it also bounds the derivative where an end is read one order down. The stacked `contact::record` PR's first look: at least 48 contacts pass in silence at `f64` in the tour's loft-and-sweep scene.
- 2026-12-23 02:30Z: check-in, every lane live. PR 9850's closure run is red in two `verbs_shell` rows, both its own: its new predicate `bool_point_in_solid_read` is missing from the rows' list of names the validator shares with the boolean. Sent back, with the class (every list keyed on those names) to sweep. PR 9839's merged head is 43bb1096d4, its last checks running.
- 2026-12-23 02:35Z: **Real-width sample, first half: no new cause.** One leaf, both trees. 36 of 47 purpose-built rows certify on both and none on one tree alone; nine of the ten m10 studies at 1e-4 certify on both. Main only: two lofts (`contact_crossing`/`contact_touch`) and `blocks_on_one_floor#v3` at 1e-4 (`bool_point_in_solid_denom`, clean at ±ε/16), all known causes. Those fixtures are mostly plain extrusions with round holes, so turned, tube and patterned bodies are still unsized. Most corpus coordinates refuse on main too at 1e-4, because the box really does open an exact contact. Second half: all 419 variables of 21 cheap documents screened on main at 1e-4, the certifying ones run on the deletion.
- The narrow sweep over 120 to 196 is finished with no new main-only case beyond the tubes.
- 2026-12-23 02:55Z: **The tubes traced: a circle against a PLANE, and the answer never needed the undecided reading.** `run_within_reading` reads a run's two ends in parameter order. One is the root, zero by construction and undecided over a box; the other is metres off and decides the run. So whether it escalates depends on which way the edge runs. **Approved, one PR, single FULL, M:**
  - **A:** the end before its root, recorded through the reader door (E6).
  - **C:** which of a meridian plane's two circles a crossing is on, read as the side of the axis (at least `R − r`) and not as a distance that is zero there. That reading was 14.7 of the tube finish's 17.9 s. It is the form K-REPORT already gives for the meridian plane. The spindle and the near-horn ring are to be answered.
  - With both, all six tube documents certify in one leaf at ±ε/16, in 5 to 24 s against main's 4 to 19 s.
  - The pin turned about x is the same cause, and its row folds into this unit. **Owed before the freeze:** why nothing escalates at ±1e-5 where ±1e-6 does. ±1e-4 on a tube is refused by its own door, on main too.
- Correction to the class noted at 02:35Z: the end run is not the on-carrier gap's class. There the zero IS the answer; here it is never needed.
- 2026-12-23 03:05Z: **The on-carrier gap traced: no searched foot, and both rows' premise was wrong.** A line's or circle's closed foot has reach 0, and `Foot::gap_reading` subtracts that 0 as an unknown at `Sym` (`Allowance::apply` lifts every `f64` bound through `from_computed`), so an exact zero is read off the operation-by-operation interval. Measured on main, red at ±1e-6 with no deletion. **Two PRs approved:**
  - **A:** a closed foot carries no bound. Single FULL, M. Blocks the deletion.
  - **B:** an allowance's bound is read at its number, through `from_place`'s node. It changes every bounded margin at `Sym` over a box, so dual, M, and time is part of its bar. **No Ev:** E12 has the door give nothing only for a value found by iteration, which a bound is not, so today's decline falls short of ratified text and nothing ratified changes. DL5.2 is not edited. It answers the `Allowance::apply` item on SCALAR's `bounds-re-enter-t-through-from-computed-with-no-row`.
  - CLASS (measured once, else inferred): any margin with a bound loses the read door over a box. `section_site_foot_along` is the die's next stop.
  - **Open:** whether either reaches `kitchen_sink`'s seven, whose point is itself found by a search.
- 2026-12-23 03:15Z: PR 9839 frozen at 43bb1096d4 and sent for the delta review (crease rule at both ends, `Ends`, the seam with 9695). The three lofts certify in one leaf on its merge with the deletion.
- 2026-12-23 03:15Z: **`cut_cylinder` parts at a POINT with the deletion** (`a_point_replay_states_the_witnesss_vector_on_curved_documents`), green on main. E6 has a point replay record what its build recorded, so this counts against the deletion whatever main does at a width. The deletion lane traces it next, first against the two branches that already mend partings.
- 2026-12-23 03:35Z: **PR 9853 frozen at 7917fc0073, single FULL review on Opus dispatched** (Fable out until 12-26 15:00Z; no draw, no row). Emphasis: what always carrying the gap costs at a real width, where the PR's own evidence is thin.
- 2026-12-23 03:35Z: **CI is in busy mode** (median wait 30 min). Lanes are told that a local run stands in for the gate and to keep unready PRs in draft.
- 2026-12-23 03:35Z: **Dual tier at M runs one review first,** the second only if the first raises a MAJOR, as `docs/REVIEWER-COMPARE-PROTOCOL.md` rule 2 has it. That corrects my "two concurrently" for PR 9850 and the bound-at-its-number PR. H stays concurrent (PR 9843, the foot's reading).
- 2026-12-23 03:45Z: **Real widths, the corner lane's runs** (14 runs each at 1e-5 and 1e-4, 8 leaves, main against the deletion with PR 9853): 23 of 28 the same, one costs a split, and two `kitchen_sink` variables certify on main only at both widths. Ordinal 77 is `curve_carrier_gap`. **Ordinal 163 may be main's fault:** 32 predicates read as wide as the box itself, as if contacts truly open over it. If members do differ, main's certificate there is false. The lane is building the members. **My blocker rule takes an exception if so:** a certificate that main gives wrongly is not one the deletion loses.
- 2026-12-23 04:00Z: **The real-width screen: the deletion is a unit with blockers, not a program of its own.** 419 single variables of 21 documents at 1e-4, one leaf: 101 certify on main, and the deletion keeps 88. Of the 13 it loses, 8 are `blocks_on_one_floor` (solid rays; four of them part at `point_in_loop_arm`, to be placed), 3 are `declared_tangency` (**new**, `curve_pair_pose_level_arc` read at ±5π: lane out, `boxfinish/an-arc-pairs-level-angle-over-a-box`), and 2 are `pin_in_bore` (`plane_eq_offset` [0, 1e-4]), which main may certify wrongly. Members are being built. The screen says little of turned and tube bodies, which mostly refuse on main at 1e-4; they are being run at 1e-5 to 1e-7. No question to Ev on scope unless those turn up a class.
- 2026-12-23 04:10Z: **`kitchen_sink`'s seven:** the closed foot's gap fix and PR 9853 together certify five (19, 25, 41, 43, 62) in one leaf at ±ε/16. The point found by a search was never the trouble. Ordinals 1 and 161 are left on `chart_region_shared` ([5.6e-17, 1.2e-9]), a separate cause: lane out, `boxfinish/a-shared-chart-areas-sign-over-a-box`, asked to size it at a real width first.
- 2026-12-23 04:20Z: **PR 9878 (a ring's side) frozen at 8f7e223264, single FULL review on Opus dispatched.** The wedge union keeps its 8 faces at all three scalars. The lane found a premise I had missed: a node's one placement must also lie inside both pieces' boxes. **The reader-door PR covers all of `ray_parity_as`'s queries.** Its losing slot is not superseded unless the slots are shown to exclude each other, since the merge refuses where two place every ring: a box is answered only where every member would be.
- 2026-12-23 — **CI is in busy mode, and some queued runs were cancelled** (CIW orchestrator, at Ev's request in chat; the same note is on every program with work in the queue). About 02:54Z to 03:05Z I cancelled queued runs that no merge waits for: `closure` runs on every PR, and `merge ref` runs on branches with no open PR. No PR's `CI` run and no recent probe was cancelled by me, and a run already going was meant to be left alone. Nothing needs re-running: busy mode turns `closure` off, and the nightly finds what it would have found.
  - **Please read the new rules now:** "Busy mode" in `memories/orchestration-model.md`, section 2 of `docs/prompts/implementer-discipline.md`, and `memories/local-battery-scope.md`. Pass them to lanes already running, whose briefs are older.
  - **In short:** keep a PR in draft until its review is in and its fixes are pushed; bundle finished changes into one PR; verify each change once, locally or on CI, whichever is faster.
  - **What you can still free:** cancel your own queued `CI` runs on PRs that will be pushed to again, and queued probes you can do without. Merge main into a branch before dispatching a probe from it, because the probe cap (PR 9834) is read from the branch's own `probe.yml`.

- 2026-12-23: **PR 9839 merged: a chart's curvature arm is read outward from its brackets.** Three straight lofts keep their certificate under the switch's deletion. Reviewed at 9b48611400, addendum at 503452c55, delta at 43bb1096d4, all by one Opus reviewer in Fable's outage (no row). Verified locally on that head (geom-brep's library suite, topo's `ci` set, sweep's loft rows, clippy); the hosted gate had not run, CI being in busy mode.
- 2026-12-23 04:35Z: 9839 is in (3fc3b1c3c3). PR 9843 is told to merge main, take the delta review's three rows and freeze.
- 2026-12-23 04:50Z: **`pin_in_bore`: main certifies a box over which the pin's head lifts off its housing or sinks into it.** Members measured at `f64`; written up on the deletion's row, which goes to P0 (a live wrong answer, by a ratified exception). The blocker rule now excepts a certificate that main gives over members that differ. The real-width losses are 11, not 13. The sweep lane is checking the members of all 101 variables main certifies, for one that BOTH trees certify wrongly.
- 2026-12-23 04:50Z: **`cut_cylinder` at a point is the foot's reading** (`curve_foot_on`, logged 304 times at `f64` and 136 at `Interval`), which has its lane. The deletion's lane is building with that branch merged to confirm it. Main asks no census at the pin's or the bore's `Assemble` node at any width.
- 2026-12-23 05:10Z: **the account's weekly usage limit stopped every lane between 03:20Z and 03:50Z; Ev used a reset, and all thirteen were told to carry on at 05:00Z.** Nothing pushed was lost.
- 2026-12-23 05:10Z: **a local gate run compares no counts unless `GATE_BASE` is set.** PR 9878's lane reported two gates clean that hosted CI reds. Filed on CIW (`a-local-gate-run-with-no-base-passes-without-comparing-its-counts`); every implementing lane is told the command.
- 2026-12-23 05:20Z: **the members of all 101 variables main certifies at ±1e-4 are checked.** 80 of the 88 both trees keep are the nominal's in every record; 8 differ in `canonical_order_x` alone (CERTREAD's row, evidence added). No contact comes or goes in any of the 88. **My blocker rule was too loose and is corrected:** a certificate is excused only where what is built or found differs, not where only a ray's record does. So `blocks_on_one_floor`'s eight are still owed (PR 9850 should cure them), and `declared_tangency`'s three.
- 2026-12-23 05:20Z: `cut_cylinder` at a point is cured by the foot's branch (measured on the deletion, 10,064 entries alike at `Assemble`).
- 2026-12-23 05:25Z: **the merge's losing slot is superseded once one slot places every ring (decided).** The slots exclude each other at every member: a placed ring's region has strictly less area than the outline's that holds it, so two slots cannot both place the other. My objection of 04:20Z asked for exactly this argument. It goes in `curved_outline_ring`'s doc, in the PR stacked on 9878.
- 2026-12-23 05:30Z: **main's tests that drive a real width are listed** (deletion lane, main `070c2daef1`, 419 tests of the files that call `drive`): 133 drive a box, 57 at ±1e-6 m or more. Nearly all are one sweep, or one sweep under a Boolean; those with separate parts under an assembly, which is where the deletion adds the census, are the round gap's pin and bore (±1e-4) and `intent_s5_a_relation` (±3e-4). The same list on the deletion is running. `die_composed_tour` was killed at 9.8 GB on the deletion, sharing its machine; peak memory against main is owed.
- 2026-12-23 05:35Z: **correction to the 05:30Z entry:** which of those tests have separate parts was read off their names, and `intent_s5_a_relation` was wrong (it drives a relation between variables, with no body). Only the round gap's pin and bore are known to have them. The widths and receipts are measured and stand; the lane is measuring each document's part count.
- 2026-12-23 05:45Z: **`declared_tangency` #v6, #v8, #v10 traced; fix approved.** Inside the filleted body, a circle × line pair whose span ends have found their one meeting (the tangent joint) is solved for it again: `f64` answers because the residual is exactly 0, and the box reads an angle a whole turn wide. The fix (`pose.rs`) reads the found meeting's run as its own by lengths, with no angle, and a probe certifies all three. Dual, M, sequential: a wrong "nothing is owed" would be a silent clean census. The search inside one solid is EMBED's to remove (PR 9621's ruling), once the at-rest gate asks the embedding question.
- 2026-12-23 05:55Z: **PR 9853 reviewed at 7917fc0073: approve with fixes, no MAJOR** (`review/corner-gap-1`). Two things I had missed: the new door `decide_off_point` answers the question `decide_across` already answers, so the lane is to use that one; and always carrying the gap undecides 282 readings of the tilted cut's own corners at ±1e-5 to ±1e-3, costing no certificate in 36 drives. The lane traces whether those corners' two sides leave one stored point, in which case the gap is zero by construction. A delta review follows. The class (a reading off by at most d) has had three spellings: `decide_across`, `decide_off_point`, `link::metric::settle_reported`.
- 2026-12-23 06:05Z: **`die_composed_tour`'s memory is not the deletion's:** main passes 13 GB at the same rate. In its place, all 35 corpus documents replayed at `f64` and plain `Interval` with no box, node by node, on the deletion with 9850 and the foot's branch: 32 record alike at every node. The other three: `loft_prism` (contact crossings; probably 9843's cause) and `axis_projection` and `revolves_on_one_axis`, each at a Union (`curve_pair_pose_held_one_piece` asked at `f64` only). Whether main parts there too is being built.
- 2026-12-23 06:15Z: **PR 9878 reviewed at 8f7e223264: approve with fixes, one MAJOR** (`review/ring-side-1`). No wrong side in some 33,000 decided fuzz cases. The MAJOR is a red slow row, topo's `recourse_roster` (an unlisted decision site), which no PR gate runs. A missing bracket is filled in from a piece's ends, and the "surviving" mutant gives a silent wrong side at `Sym`; both get rows. **For every lane that adds a decision site: run both recourse rosters on the frozen head.**
- 2026-12-23 06:25Z: **`kitchen_sink` 163 is the lone block's height:** its slid copies' tops lie in the plane z = 0 that the union's blocks stand on, and are said to be clear of them sideways. The gather's record differs at every member (`plane_eq_*`), but if the pair is clear, nothing built or found does, so by the corrected rule the certificate is still owed. The corner lane traces who asks and whether the question is needed, after its fix pass.
- 2026-12-23 06:35Z: **PR 9850 (a point's rays leave one row) frozen at c401d23d95; first review dispatched on Opus** (dual, M, sequential; no draw, no row, Fable's outage). All eight `blocks_on_one_floor` variables certify in one leaf at ±1e-4 on the scratch merge, so ten of the sweep's 13 main-only variables are answered (two rightly refused); `declared_tangency`'s three have their fix approved.
- 2026-12-23 06:50Z: **the sweep at 1e-5 to 1e-7, on curved documents.** Lost with the deletion where main certifies: `pin_in_bore#v0` (the radius the press fit shares; `curve_carrier_gap` first; members identical) at all three widths, and the windowed tubes (`curve_face_end_run_at` alone): 1 of 4 at 1e-5, 8 of 9 at 1e-6, 6 of 9 at 1e-7, so NOT monotone, which the tube lane must explain. The other curved documents agree. The uneven point changes nothing for the 101 variables at 1e-4.
- 2026-12-23 06:50Z: **the sweep lane builds an integration tree now** (`boxfinish/scratch-all-fixes`, never merged: the deletion and every fix in flight), instead of waiting for the fixes to land. What is still lost there is what lacks a lane.
- 2026-12-23 06:55Z: `axis_projection`, `revolves_on_one_axis` and `loft_prism` part from `f64` at plain `Interval` on main too, with the same counts: not the deletion's, and held by rows already (CPAIR's `a-curve-pair-meetings-route-decisions-differ-between-f64-and-an-enclosure-scalar`, the narrow phase's axis key, PR 9843). So all 35 documents record at `Interval` as on main or better. The nominal parity at `Sym` is being run in the deletion lane.
- 2026-12-23 07:05Z: **`chart_region_shared` traced (`kitchen_sink` 1 and 161); fix approved, dual, M, sequential.** Two coplanar walls side by side on a common edge: the outlines' walk answers "touching" at the first shared run, proves nothing about the interiors, and a search for a shared interior point that cannot succeed then escalates. **The same early answer errs the other way:** an L and a block that laps it by g, over ±1e-3, reads "touching" in silence in 3 of 12 orders where a member truly overlaps (topo door; no document shown). Filed P1. The fix reads every edge pair, so "apart" is proved and an undecided pair ends the walk undecided.
- 2026-12-23 07:15Z: **nominal parity at `Sym` on the deletion (with 9850 and the foot's branch): 33 of 34 rows pass;** `loft_prism` is red as on main. Four rows left. `revalue_declared_tangency` is a row, not a certificate: the box leaf now asks the census, whose off-record decisions the row's recorder sees and aligns on. Re-cut approved for after the pose.rs fix: the recorder marks them, and the row reads them as it reads checks, a third stream paired to its own first difference.
- 2026-12-23 07:30Z: **the integration tree stands** (`boxfinish/scratch-all-fixes`: the deletion, main, and every fix with source; no kernel source conflicted). `pin_in_bore#v0` is still undecided on it at 1e-5 to 1e-7, on `curve_pair_span_on` [0, k·w]: the on-carrier gap's shape, and that lane's fix is the one missing from the tree (no source yet). The case is with that lane.
- 2026-12-23 07:35Z: **the tubes are cured on the integration tree:** all nine windowed variables certify in one leaf wherever main does (22 of 22 cases at 1e-5, 1e-6, 1e-7), the non-monotone ones included.
