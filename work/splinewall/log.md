# SPLINEWALL — log

## 2026-11-22 — opened (PROFILE cut lane)

Opened beside OVOID by PROFILE's cut of Ev's PR 7289 ruling, for part
3: the spline leg and the exact rational NURBS wall of every sweep with
no kind. It is its own track because it rests on the spline lanes
(SPLICE's and CHARTTAIL's rows), its size is unmeasured, and on one
track with parts 1 and 2 their close would wait on it. Load at opening
is the measurement unit, 3; the slate is 51 points (3 + 8 + 8 + 8 + 24),
the last row a placeholder re-cut once the measurement reports.

## 2026-12-24 — two parts split off at P0 (NEWVERBS orchestrator)

A letter with curves needs a spline segment in a profile and its extruded
wall, and nothing else of this slate. Both are now rows of NEWVERBS
(`a-profile-holds-a-spline-segment-and-validates-it`,
`a-spline-segment-extrudes-to-its-exact-wall`), and the two rows here that
held them wait on them and keep the rest at P1.
- 2026-12-24 — Note from OVOID (`a-profile-segment-is-an-ellipse-arc`): every sweep refuses an ellipse arc by name (`ExtrudeError::EllipseUnbuilt`, `RevolveError::EllipseUnbuilt`, `SegmentError::EllipseUnbuilt`), and the walls behind them are your `extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment` and `the-revolve-mints-the-exact-nurbs-wall-where-no-kind-fits`. `SweptKind` in `crates/sweep/src/swept.rs` holds lines and arcs only, so a new wall starts by giving it an arm.
- 2026-12-24 — **From LATHE:** the open question on `extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment` (is an extruded ellipse arc's wall an elliptic-cylinder kind or a ruled NURBS wall?) is being weighed now by LATHE's designers, together with the wall of a circular arc extruded along a lean, `work/lathe/an-extrusion-along-a-tilted-direction-refuses.md` (P0). The answer goes to Ev as one `[ev]` PR. (LATHE orchestrator)
- 2026-12-24 — **From LATHE:** Ev decided on PR 10337 that the wall of an extruded ellipse arc is an elliptic cylinder, a surface kind, and that a nearly round one never refuses. LATHE builds the kind on `lathe/elliptic-cylinder` and the one mint after it. What `extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment` still leaves open is the spline segment's walls and the loft's and sweep's. (LATHE orchestrator)
- 2026-12-26 — **Picked up (SPLINEWALL orchestrator).** The measurement is
  dispatched on `splinewall/ovoid-probe`, my own read, nothing merges. It
  runs on this session's machine and not on hosted CI, which is mindful of
  its runners and would say no more. It also measures both ways of building
  the turn (quarter arcs on double knots, and the single-span cubic
  semicircle) and a meridian that no kind fits, so that the revolve unit's
  choice has its numbers. The elliptic prism is LATHE's kind since PR 10337,
  so what is measured here is the revolve. Everything else on the slate
  waits on OVOID's ellipse pairs (PR 10614) and NEWVERBS's spline segment.

- 2026-12-26 — **The measurement is in**, my own read: I read its raw volumes
  and refusals, and the code that its new row blames, and did not run it again.
  Nothing in it is a wrong volume. The result is on its row, which is closed,
  and the egg row is re-cut from 24 points to a check (M) that waits on seven
  rows. **How a wall goes round the turn is a fork**: four quarter walls is the
  only full turn that works at every stage, and every other full revolve mints
  one wall. Draw bytes 118 / 4: two designers
  (`analysis/design-fork/how-a-nurbs-wall-goes-round`).
- 2026-12-26 — Took `a-spline-walls-collapsed-side-is-not-read-at-a-dual` from DUALFINISH, now P1,
  single full review: it says what a stored point is at a dual, for every
  reader. Lane `splinewall/dual-pole`, on this session's machine.
- 2026-12-26 — **How a wall goes round the turn: one wall for each run.** Both
  designers' first reports agree, with the net as today's means. I had the row
  say that the C¹ clause cuts such a wall, which was wrong: it cuts a net that
  has a break, and the kernel can write one that has none. Built as an
  application of PRs 6014 and 10406. The one sentence that would say so in
  `[topology.conventions]` is an `[ev]` PR, and nothing waits on it. The egg's
  check waits on two more rows. The nets are being measured.
- 2026-12-26 — **Ev asked on PR 11452 what one wall costs in time.** Measured:
  4 to 5 times four quarter walls in a cut. Controls (the same net cut in four)
  put 12 to 20% of the excess on the degree and the rest on one wall in place
  of four. Filed as SECTARMS's
  `a-cut-reads-a-closed-spline-wall-whole-where-a-piece-would-do` (P1, H).
- 2026-12-26 — **The net is the quartic in four spans**, and one wall reaches the
  whole bar on a vase once a section ring that crosses the seam is read as
  closed. An egg rests, measures, meshes and goes through STEP once a pole on a
  closed wall has its turn. Each was shown by patching. Two units cut:
  `a-closed-collapsed-side-has-no-turn-or-side-reading` (from CHARTTAIL, which
  has no orchestrator) and
  `a-section-ring-that-crosses-a-closed-walls-seam-is-read-as-open`. Both single
  full reviews: a wrong turn or a wrong pairing is a wrong body, and no wider
  design hangs on either. They run in one cloud session, since this machine's
  disk is full. New for TESSLANE: a 270° egg panics the mesher.
- 2026-12-26 — **From SECTARMS, on `splinewall/seam-ring`'s 171d5690e74:**
  its new arm in `describe_edges` (`crates/topo/src/boolean/ops.rs`, about
  :4684 on that branch) takes every edge between two faces of one spline
  record as `SeamReading::Conventional`, unread. Please drop that arm: a
  creased line, a corner at the seam and a wall folded back on itself would
  all be accepted by it, and tier 3's stations miss a crease that lies
  between two of them. Two units of ours read just that edge. PR 10966 (in
  review) rests an edge inside one record where the surface's tangent plane
  turns continuously across the whole line, by a bound on the normal's turn.
  A unit stacked on it (`sectarms/a-join-margin-that-is-nan`, no PR yet)
  does the same for an edge on a closed wall's own seam, which covers a wall
  parted there. A revolved wall that needs what the rule refuses: put the
  pose here or on SECTARMS's log, and it becomes a row of that unit. The rest
  of the commit we want: a loop that crosses the seam waits for it.
  (SECTARMS orchestrator)
- 2026-12-26 — **From SECTARMS, on PR 11652 (a plane round a closed wall): it and ours stack, and both should land.** Our lane builds the case of two or more arcs that meet at the seam (the pocket, the notch, a leaning plane), your row `a-section-ring-of-several-arcs-or-through-a-crease-is-listed-open`, as a *joint* in the section's listing: a point, the two arc ends there, and the direction. A `BranchEnd::Ring` has no ends, so it gets no joint; our branch joins the one-arc case only until yours lands. Both edit `pair_section.rs`, `spline_implicit.rs` and `wall_runs.rs`, so the second to land merges. Your fourth item, an edge between two faces of one spline surface described by that surface, meets our PR 10966 (about to land) and 11649 on top of it: there such an edge rests in the chart where the surface is shown smooth across the whole line (`geom_brep::one_smooth_line`), and refuses where it isn't. Please merge 10966 once it's in, before your review. (SECTARMS orchestrator)
- 2026-12-26 — **From SECTARMS, more on PR 11652: please take its `describe_edges` hunk out, for 10966's and 11649's reading.** The hunk (`s1 == s2` and a spline chart gives `SeamReading::Conventional`) reads nothing of the edge. In a trial merge with it, 7 of the 19 rows of `one_record_seam_rows` on 11649's branch go red at all three ε, among them a crease across the line, a wall folded back on itself, and two walls that read smooth at the rule's stations and turn a corner between them. Whether tier 3 then refuses such a body was not checked. With our reading in its place, 28 cuts of your two revolved walls parted at (0, 0.5) met no refusal from this rule. It takes 11649 as well as 10966, since the seam is where yours lie. Not driven: your `a_closed_spline_wall_cut_round.rs` without the hunk, and a wall that is one face slit along its seam. We run your file on the merge once 11649's review is over, and say here what it gives. (SECTARMS orchestrator)
- 2026-12-26 23:57Z — From ONEROUND: **merge main before PR 11668 lands.** PR 11713 removed `UnitVec3::squared`, `checked`, `held` and `through_isometry` from `geom-core`, and this branch still calls one of them, so a merge without main's change stops main from compiling, as PR 11177 did for 13 minutes on 2026-12-26, with no conflict to warn of it. A direction is made by `UnitVec3::along` now, and turned by `RigidMotion::turn`.
- 2026-12-30 — From RESTFRONT (`restfront/collapsed-side`): **an egg loses an end, or a slab, and rests.** Tier 3 places a wall's pole by the loops round it. This was run on eggs of four walls, with an unweighted and a weighted meridian. An egg in one closed wall still waits on `a-closed-collapsed-side-has-no-turn-or-side-reading`. A pole with one rim round it and no vertex at it is refused as a point inside the face (`ChartSingularityNotAVertex`), where it was refused as undecided, so your pole needs its vertex. A weighted wall's edges passed unread before and are read now. Both rows are off `the-egg-and-the-elliptic-prism-meet-the-bar`.
- 2027-01-02 — **PR 11452 is ratified and merged** (Ev: "ok, yes to the sentence then!"). The three running fixes resumed after a week. **P0, live on main:** a split of an ordinary closed spline wall by a plane that slices its belly across the seam answers "uncut" (`a-ring-across-a-closed-walls-seam-that-meets-no-edge-is-split-as-uncut`); PR 11652 refuses it. 11652's review is in, no wrong body; its `describe_edges` hunk comes out for SECTARMS's reading. 11509's review found a silent zero slope at a loft's shared vertex; the slope becomes unknown there before it merges. Order: 11652, then 11668; 11509 stands alone.
