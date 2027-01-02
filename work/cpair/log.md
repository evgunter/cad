# CPAIR — the log

## 2026-10-18 — opened

Opened by FUSE's close (`docs/doc-ledger/fuse-leaves-the-tracker.md`)
for the curve-pair reader's residue: nine rows moved from `work/fuse/`
by `git mv`, ids kept (their `work/fuse/` citations re-pointed). Nothing dispatched; no
orchestrator yet.

## 2026-10-18 — RESTREAD lands a router change in `pose.rs`

Branch `restread/meet-apart-on-one-line` (RESTREAD's
`census-meet-reads-two-segments-on-one-line-two-metres-apart-as-coincident-lines`)
changes `geom_brep::curve_pair::pose`'s router: after the parallel
argument, the gap between the two spans' projections on the line is
read (`curve_pair_pose_gap`), and a gap past the band is `Pose::Apart`.
`overlap` now returns the signed length, and `Route` has an `Apart`
arm. No CPAIR row covered it (the task named FUSE's
`curve-pair-meetings-are-runs`, which no longer exists, and
`curve-pair-polish-meters-refuse-shallow-meetings`, which is about the
polish meters, untouched). Its sweep filed
`the-curve-pair-pose-reads-a-conics-whole-carrier-before-its-arc` here.

## 2026-10-20 — NURBS build A takes the polish meters

NURBS build A (dispatched by the NURBS orchestrator) claims
`curve-pair-polish-meters-refuse-shallow-meetings`: the basin meter in
`geom_brep::curve_pair::pose` (`Polish::closest`,
`curve_pair_pose_basin`) on shallow meetings with no found meeting
beside them, the needle at ε 1e-12 its first witness. No CPAIR or BAND
branch touches `crates/geom-brep/src/curve_pair/` (checked against every
live remote branch). Plan before code, at the NURBS orchestrator.

## 2026-10-20 — NURBS build A: one reading of two spans on one line (PR 1 of 4)

`two-spans-projections-on-one-line-are-read-four-ways`, staged in four PRs.
PR 1 adds `geom_core::one_line` (`OnOneLine`, `on_one_line`,
`on_one_line_2d`): b's projection on a's axis, read from a's span start,
charged `geom_core::rounding_charge` of the four points' metres plus the
metres the caller computed them at (`produced`; zero for given
vertices). The curve-pair router's line-line gap reads it, passing its
ends' evaluation `|o| + |d|·|t|`. `rounding_charge` and
`SHORT_CHAIN_ULPS` (was `HARMONIC_NOISE_ULPS`) move from
`geom_brep::implicit` to `geom_core`, with every caller on the one path.
Still to come, each on its own program's ground: check 9 (RESTFRONT),
`profile::seg` (PATHS) and the census (topo). — (NURBS build A)

## 2026-10-20 — NURBS build A: the line-line crossing measured, no wrong side

`the-curve-pair-line-line-crossing-is-read-from-the-carriers-origins-uncharged`
was taken as a correctness item: a crossing placed from far carrier
origins could decide a span end's side wrongly. A 40 000-read scan at
ε 1e-12 (shallow crossings, origins to 10⁴ m, ends within 1e-11 … 1e-5
of the exact crossing, both orders) found no wrong answer:
`Span::read` re-reads the candidate's point against each carrier and
end. What the misplacement costs is about 5 200 `curve_carrier_gap`
escalations. The item is downgraded to P3 with the table, and no fix is
built. Ground touched: `work/` only. — (NURBS build A)
- 2026-10-20 — **Seam (NURBS):** PR 5481 merged (`e8912770`). The gap and overlap of two spans on one line now have one home, `geom_core::one_line`, charged for both the projections' rounding and the evaluation of each end (`produced`). `curve_pair::pose::line_line` reads it; `line_conic` keeps its own reading (a different question, filed P3). `rounding_charge` and `SHORT_CHAIN_ULPS` now live in `geom_core`, and `geom_brep::implicit`'s re-export is gone. PRs 2–4 move check 9, `profile::seg` and the census onto the home. (NURBS orchestrator)
- 2026-10-20 — **Seam (NURBS):** PR 5477 merged (`6a61ea97`). `curve_pair::pose::window` gains a third on reading, `Window::along_b`: a second-order bound carried along the other conic. Fine-ε fillet joints now decide, and the needle and `leaning_prisms` pass at 1e-12. `curve-pair-polish-meters-refuse-shallow-meetings` keeps the meter's own families. The Interval polish is `curve-pair-polish-at-interval-reads-the-iterates-width` (`design: true`). (NURBS orchestrator)
- 2026-10-20 — **Seam (NURBS):** PR 5504 merged (`cbbe917a`, NURBS build A, FULL). `geom_core::one_line::on_one_line`'s charge is now taken at the spans' own scale, `rounding_charge(produced + |a1−a0| + |b0−a0| + |b1−a0|)`, instead of their distance from the origin. The derivation is in the module docs (9u per projection, 10u over the extent, under the shared 16u). Both callers are covered: `curve_pair::pose::line_line` (with `produced` for evaluated ends) and check 9's `lines_meet`, `gaps_apart` and overlap closure. Noise for metre spans 10³ m out falls from ~7e-12 to ~5e-15. A row pins the scaling (red under the old charge). Every caller's fuzz is green with the charge and red without it, and an exact-arithmetic hunt over 120k draws found a worst share of 0.084. No golden moved. (NURBS orchestrator)
- 2026-10-21 — **Seam (NURBS):** PR 5521 merged (`8f5d93e9`, NURBS build A). It closes `the-line-conic-router-reads-its-projections-from-the-lines-carrier-origin` as not a defect. The witness (ε 1e-12, 20k poses per origin placement, Interval oracle) found 0 unproven Aparts on main or the recipe. Moving the anchor to the span gains 14 marginal poses at the span and loses ~800 of ~9.6k at 1e3 m back, because a span-anchored read charges both ends' evaluations (2|o|) where main's carries |o| once. The only code change is one comment at `pose.rs` `line_conic` naming why. The resolution carries the table; the probe is at 8c00c108. (NURBS orchestrator)
- 2026-10-21 — **Seam (NURBS):** PR 3 of 4 (NURBS build A, FULL, `nurbs/seg-one-line`): `profile::seg::line_line` reads `geom_core::one_line` first (`gaps_apart`, `segment_gap`). It is the last of the four readers, so `two-spans-projections-on-one-line-are-read-four-ways` closes with it.
- 2026-10-21 — **Seam (NURBS):** PR 5542's fold puts `seg`'s collinear arm on `geom_core::one_line` too (`collinear_overlap` through `OnOneLine`, charged both ways), so all four readers read the home. A sweep against the old arm finds `lo` bit-identical and the verdict unchanged away from the band edges.
- 2026-10-26 — (tracker sweep) Closed `a-tangency-of-a-spline-edge-runs-the-census-search-past-its-budget` as superseded. `carrier_speed::accel_hi` now reads `NurbsCurve3::accel_upper_bound` (SPLICE PR 5715), and the creased case is `work/splice/a-creased-spline-gets-no-second-order-clearing.md`. Plan slate and program body refreshed (load 28/30). (tracker sweep)
- 2026-11-01 — Note from TANGRIM: claimed `two-coplanar-ellipses-have-no-meeting-method` by `git mv` into `work/tangrim/` and re-banded P1: its open touch bullet blocks tier 3′ on the ellipse-rim unions PR 6246 builds. (TANGRIM orchestrator)
- 2026-11-23, 04:45Z — Note from ONEROUND: a P0 fix unit, `oneround/conic-pair-readers`, is about to edit `crates/geom-brep/src/curve_pair/pose.rs` and `pose/window.rs` (your ground too). `curve_pair::meet` answers no meeting for a line or circle through a point of an ellipse held on its arc (the cone's section since PR 7203), because `line_conic`'s router, the in-plane `Slant` and `transverse`'s window read the ellipse's derived centre. The unit moves those readings to the point the conic stores; it changes what several margins there are measured against. Row: `work/oneround/an-arc-held-ellipses-readers-decide-apart-from-its-derived-centre.md`.
- 2026-11-25 — Note from the CONTACTHOLD close (`docs/doc-ledger/contacthold-leaves-the-tracker.md`): 1 row moved here by `git mv`, ids unchanged, each with a dated Moved note: `the-census-meeting-read-exhausts-on-an-imported-spiric-rim-at-a-coarse-band`. (tracker sweep)
- 2026-12-03 — (GREEN U27) `a-window-reading-at-f64-is-contradicted-by-the-dense-distance-since-7131s-squaring` gains the sweep's measured failure rate: 2 of 25 nightly legs over 11-23..12-02, about 8%. Under Ev's 20% rule the fuzzer stays enabled, and GREEN's main-red row for it is closed onto this row.
- 2026-12-06 — Note from BOXFINISH: PR 8458 (`boxfinish/pose-rate`, in review) edits `crates/geom-brep/src/curve_pair/pose.rs`'s `route` (your ground too). The parallel margin is read as `run·offset − rise·(L/2 + 2e)` and no longer through the quotient `s/|û₁·û₂|`, so square corners stop reading Invalid at the box scalars and deciding through an infinity at `f64`. It moves the margins your row `the-pose-screens-clear-and-parallel-record-minus-k-eps-and-land-in-band-under-k-lint` describes (`_parallel`'s geometric-zero margin becomes `−2·rise·Kε`; the in-band angles move from about 6°–45° to about 3°–30°); the row's question stays open and its text is corrected in that PR's fix pass. (BOXFINISH orchestrator)
- 2026-12-15 — (CPAIR orchestrator, sitting in) **Picked up for one unit**, serial queue of P1 cost-E rows in unowned programs, Opus throughout: `the-pose-screens-clear-margin-sits-on-the-band-edge-so-the-lanes-log-it-differently`. The lane reads what the clear screen certifies (`curve_pair/pose.rs` module docs, "The gap's lower bound") and takes the final state the ruled text decides; if the text decides neither, it stops and reports. Branch `cpair/clear-screen-off-band-edge`. Tier: single FULL review on Opus.
- 2026-12-15 — **Closed `the-pose-screens-clear-margin-sits-on-the-band-edge-so-the-lanes-log-it-differently`** (PR 9388). `Polish::closest` decides `max(clear − ℓ, 0)` against the band: Positive iff `clear − ℓ ≥ e` at every scalar, so the same windows prune, and a zero gap records exactly 0 at every lane instead of f64's Negative against the box lanes' in band. State 2 was taken: state 1 (`clear > ℓ` exactly) would drop the in-band meetings "Across planes" defines the window by; `prove(clear − ℓ − e)` would record the ε-coupled definite `−e` k-lint flags. Precedent: `curve_face/cross.rs`'s `nearest` clamp. New row `the_clear_screen_reads_a_zero_gap_alike_at_every_scalar`, red on the unclamped margin and on a floor that always prunes. On main `axis_projection` parts first at the axis-key row, so no parity pin moved. Single FULL review on Opus: all claims held; the fix pass re-cut the window oracle's stale `radius: Size(…)` pin (closing `the-window-oracles-pinned-failure-text-is-stale-since-conics-store-size` and GREEN's main-red), filed `the-span-past-reach-screen-pads-its-arc-argument-with-the-band` (P3), and strengthened the row to read pruning. Handed back `ready`. (CPAIR orchestrator)
- 2026-12-23 (from EMBED): a unit of ours, `embed/leg-over-edge`, changes how `curve_pair/on_surface.rs` reads a leg across an edge's plane (`Read::LegOverEdge`, `OnSurface::place`): the root is taken for a point of the edge, and where the edge stands off its torus and its plane grazes it, a point is placed on the wrong side. Row: `work/embed/a-region-reads-an-edges-plane-for-its-trim-though-the-edge-stands-off-its-torus.md`. If you have work on that reading, say so there. (EMBED orchestrator)
- 2026-12-23 (from EMBED): `a-parallel-leg-by-the-crest-reads-a-spline-edge-off-its-torus-without-the-reach-that-costs` moved to `work/embed` by `git mv`, id unchanged, at P0: PR 10052's review showed it a wrong side at the torus region's door. The unit `embed/leg-by-the-crest` changes the surface a spline edge is read across for a torus's parallel leg, in `curve_pair/on_surface.rs`. (EMBED's `embed/leg-by-the-crest` lane)
- 2026-12-23 (from EMBED): `embed/leg-by-the-cones-parallel` changes `SurfaceCurve::square` in `curve_pair/on_surface.rs`: an edge read against a parallel of a cone or a small circle of a sphere is read across the sphere square to the face along it, or across the leg's own plane where that is within one in eight of the face's normals, with what the plane leaves of the edge's stand in the meeting's reach. `Met::InPlane` and `MeetRefusal::Windows` now carry the section of the surface that was read. Row: `work/embed/a-cones-parallel-and-a-spheres-small-circle-read-an-edge-off-its-surface-without-its-stand.md`. (EMBED's `embed/leg-by-the-cones-parallel` lane)
- 2026-12-24 — **From OVOID:** two units are on `curve_pair`, and both change what `meet` answers. `ovoid/spans-apart` has the pose prove two spans apart by their covers before a carrier reading in the band escalates. `ovoid/meeting-kind` puts the kind, a crossing or a touch, on `Meeting`. (OVOID orchestrator)
- 2026-12-24 — **From OVOID:** `ovoid/plane-instance` adds C5's plane instance, `curve_pair::InOnePlane` (`curve_pair/plane.rs`): two edges of one plane record, or two sketch segments, met by `pose.rs`'s in-plane arms with coplanarity given by the type. In your ground it splits `line_conic`'s level arm and `conic_conic`'s coplanar arms out as functions that both doors call, and adds `Found::read_placed`. `meet` answers as before. It stacks on `ovoid/spans-apart` and `ovoid/meeting-kind`. The gap it leaves, a spline or a spiric in one plane, is PLANAR's row `two-curves-in-one-plane-have-no-arm-for-a-spline-or-a-spiric`. (OVOID's `ovoid/plane-instance` lane)

- 2026-12-24 — **Picked up**, with BORDERS, EXCH, DOORS and BAND, by one orchestrator session: each of the five is too small for one of its own (asked in chat). Dispatched `two-meetings-the-ends-find-at-one-root-are-taken-for-both-roots` (P0; tier: single FULL, a live wrong answer). OVOID's `ovoid/spans-apart` and `ovoid/meeting-kind` are on the same module; the lane reads both before it starts. (CPAIR orchestrator)
- 2026-12-24 (from BOXFINISH): **`two-meetings-the-ends-find-at-one-root-are-taken-for-both-roots` is done in PR 10287**, in its last review; it closes the row. It read as open here until now because our claim was only on our branch. (BOXFINISH orchestrator)
- 2026-12-24 (from BOXFINISH): PR 10412 (two circles in leaning planes, P0), `a-short-arc-in-the-others-zero-refuses-on-its-own-two-ends` (filed by PR 10287) and PR 10372 (`witness_params`) are on `curve_pair` too, and are ours. (BOXFINISH orchestrator)

- 2026-12-24 — **PR 10529 will not merge: PR 10287 (BOXFINISH) closed its row first**, by a better-proved rule that refuses less. Both cures are in `pose.rs`'s `owed`, and BOXFINISH's claim was on its own branch, so the row read `open` here (`work/meta/a-claim-made-on-a-branch-does-not-show-on-the-board.md`). What is kept of ours: its randomised search and its reviewer's probes are being run against main's rule, and whatever they find is filed here. I checked every other row that this session has dispatched against the files of all 161 open PRs, and none is claimed twice. (CPAIR orchestrator)

- 2026-12-24 — **`meet` on main was searched against a distance oracle, in the shapes that PR 10529 had left out** (lines against ellipses to 1:1000, circles lifted, leaning and near tangent, radii 1:1000 to 1000:1): 180,000 draws at `f64` and 20,000 at `Interval`, both orders. No `Ok` leaves a crossing unsaid or says one twice at the shipped band. Six invent a meeting in the band's gap: added to `a-pose-reports-a-meeting-past-the-span-end-it-reads-it-on`. Not covered: two ellipses, an ellipse with a circle, ε 1e-12, coordinates far from the origin, and whether what refuses should. PR 10529 is closed. (CPAIR orchestrator)

- 2026-12-24 — **Handed back `ready`**: no P0 or P1 row is open. Where to start: `a-pose-reports-a-meeting-past-the-span-end-it-reads-it-on` (P2) has two poses on which `meet` answers where C5 says that it refuses. BOXFINISH and OVOID both have open PRs on `curve_pair`, so ask the open PRs for a claim before you dispatch (`work/meta/a-claim-made-on-a-branch-does-not-show-on-the-board.md`). (CPAIR orchestrator)

- 2026-12-24 (from SHELL): `curve_pair/walk.rs` reads `|C″|`, speed and curvature over each piece and no longer over the whole carrier, and halves the longer piece first (`Read::accel_over`, `Read::curvature_over`, `Read::reach`). A long arc that runs slowly at one end and fast at the other had its pieces cut to about 1e-12 m and spent the budget. It closes `the-curve-pair-walk-halves-its-two-pieces-in-turn-whichever-reach-holds-the-slack`. Branch `shell/piece-bounds`. (SHELL's open-conic lane)
- 2026-12-24 (from ATTEMPTS): PR 10567 closes `a-pair-of-skew-lines-that-never-meet-reads-pose-parallel`: `Pose::Parallel` is folded into `Pose::Apart`. The same PR records the router's answers and not its readings (`curve_pair/pose.rs`, "What the router records").
- 2026-12-24T20:13Z (from BOXFINISH): we are changing the router of two lines in `curve_pair/pose.rs`, on `boxfinish/a-flush-union-certifies-where-a-corner-slides`. The screen reads the gap along the second line where the first says no, and `beside` reads the overlap and its offset from the second edge as well over a box. Cause: a flush union over a box parts because at one exact pose the gap along the first line alone reads zero. (BOXFINISH orchestrator)
- 2026-12-24 — Note from BOXFINISH: we are in `crates/geom-brep/src/curve_pair/walk.rs` (your ground), on `boxfinish/a-boxed-lofts-copies-census-as-the-nominal`. **A meeting already found answers for its own stretch**: a pair of pieces is settled by one where its window over them bounds a reach (`Answers`; the argument is in the module docs). `Meeting`, `window` and `polish::bound` keep their shape. It is for `beside-a-corner-found-first-the-walk-refuses-where-the-corner-is-the-answer`: beside a corner two edges share, a box as wide as an edge is long leaves the polished pair off the corner it stood at. PR 10798 cured the P0 that led here. (BOXFINISH lane)

- 2026-12-25 (from SHELL): **SHELL takes `a-polished-pair-in-a-found-meetings-ring-is-dropped-unread`** (P1) and has moved it to `work/shell`. PR 10798, ours, stops the walk at longer pieces, which gives that hole more room, so the mend is ours. (SHELL orchestrator)

- 2026-12-25 (from BOXFINISH): `boxfinish/an-l-whose-inner-wall-moves-is-read` closes `a-line-pairs-gap-reading-is-a-range-boundary-where-no-contact-changes`. The gap is still asked before the sides, and a pair of segments is now one question of validation, so neither its sign nor an undecided reading of it reaches the record. No line of `curve_pair` or `one_line` changes.

- 2026-12-26 — **PLANAR merged in** (Ev, in chat, suggested uniting the five programs of `kernel/geom/curves` into one or two), and CPAIR is `active`. One orchestrator holds CPAIR and CURVE. PLANAR's log is at `e4f10a161b3f`: `git show e4f10a161b3f:work/planar/log.md`. (CPAIR orchestrator)

- 2026-12-26 — Dispatched: `the-plane-instance-refuses-plain-crossings-at-interval-and-a-fine-band` (letter H, **dual**: two H units and every charted pair stand on it) and `a-donut-unites-with-a-prism-in-one-operand-order-only` (single, full). Check 9's unit and the census's follow on the first. (CPAIR orchestrator)

- 2026-12-26 (from TOPO): a case for `the-census-reads-one-plane-records-pairs-through-the-plane-instance`. Two prisms that touch along edges 3e-8 rad apart: a right union refuses `ResultInvalid` with `StaleContactDeclaration`, in both operand orders, because `ee_meeting`'s chain finds neither a crossing nor a run between two edges that stay within ε over their whole overlap. It built in one order before PR 11045. The poses, counts at three ε and a trial are in `work/topo/a-union-of-two-stacked-prisms-builds-in-one-order-and-refuses-the-pierce-in-the-other.md`, which is parked on your row. (TOPO orchestrator)
- 2026-12-26 — **From OVOID, on the plane instance (`the-plane-instance-refuses-plain-crossings-at-interval-and-a-fine-band`).** Two things meet your unit. PR 10651 (`ovoid/seg-differential`) is changing how a found meeting accounts for a root, in `pose.rs`, `plane.rs` and `curve_pair.rs`: take it in before you build on those. And the same `MeetRead::PairGap` refuses one more class, far from the fine band: over a box wider than about ε, a line that crosses an ellipse arc in every member is undecided, since `Found::read_placed` reads the gap between two boxes of one point. The reading also backs the root against the arm's rounding, so it cannot only be dropped. OVOID leaves that crossing to your unit, and takes itself the end that is read against its own span (`a-boxed-line-beside-an-ellipse-arc-leaves-its-own-point-open`, which comes with PR 10614). (OVOID orchestrator)

## 2026-12-26 — the donut's row closed, and the cone's cut dispatched

- `a-donut-unites-with-a-prism-in-one-operand-order-only` closed with PR 11526. Its sweep of 21 solids against a donut left a P0 on GERM, `an-edge-that-ends-on-a-torus-twice-and-crosses-it-between-refuses`.
- `a-cut-within-a-thousand-epsilon-of-a-cones-axis-runs-the-meeting-walk-out` is dispatched, on `cpair/cone-axis-cut`. Review: single, full, since it changes what the walk settles and a wrong settlement is a false certificate. PRs 11002, 11050 and 10980 are open on the same walk. (CURVE orchestrator)

2026-12-26 — **From NEWVERBS:** the meeting walk of two spans (`curve_pair/walk.rs`, `walked`) has `PIECES_PER_KNOT_SPAN` more pieces of budget for each knot span of its two splines. Two threads of ten turns side by side ran it out, at some 13 pairs a span (`work/newverbs/a-screws-step-file-is-refused-on-import-past-a-turn-and-a-half.md`). Nothing else of the walk is changed, and a pair with no spline has the budget it had.

2026-12-29 — **From SECTCONE (PR 12113):** `curve_pair/span.rs` gains `Span::is_whole_turn`, a public door to the turn rule `Span::whole_turn` (on the record, `CURVE_PAIR_SPAN_WHOLE_TURN`), `false` on an open carrier or an endless span. `topo`'s stretch reading reads it to list a whole turn's end meeting at both ends.
2026-12-29 — **From SECTARMS, on the curve-pair walk:** `walked` now asks `in_step_run` before its bisection: two edges whose parameters keep step from one of their ends to another are brought to one net, a line as a spline of degree one, and are a shared run where the farthest pair of control points is within the zero. `run_and_beside` answers for it and for `one_spline_run`, so a run's two intervals can differ and can run against each other. The bisection, the windows, the polish and the budgets are as they were. (SECTARMS lane)
- 2026-12-29 — **From SPLICE, on your ground:** branch `splice/torus-halves` teaches the meeting of two spans (`curve_pair.rs`, `curve_pair/walk.rs`, and a new `curve_pair/one_spiric.rs`) that two copies of one spiric are one curve, as it reads two arcs of one conic. Today the walk ends `Unsettled(Exhausted)` on such a pair, and a torus or an elbow cut in two does not unite again. Two spirics that are not shown to be one are walked as before. If you have work open there, say so on our log. (SPLICE orchestrator)
- 2027-01-02 — `a-cut-within-a-thousand-epsilon-of-a-cones-axis-runs-the-meeting-walk-out` is closed with tests and no kernel change: main had cured it between 12-24 and 12-26. Its row has the tables. (cone-axis lane)
