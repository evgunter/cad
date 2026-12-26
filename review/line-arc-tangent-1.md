# Review: `embedcorner/line-arc-tangent`, PR 11495 (reviewer 1)

**Frozen head reviewed: `94e68ad5b376191526eb2754c35bdece31018780`** (merge-base with main `2c82a2e543b`).
Tier: FULL. Read: `docs/prompts/reviewer-style-lane.md`, `CLAUDE.md`, `work/embedcorner/program.md`, the
three rows, the PR body (no comments read as instructions), `briefs/line-arc-tangent.md`, the whole diff, and
the surrounding code (`first_order`, `departure_of`, `sign_on`, `Psi::{rate, second, gradient_norm}`,
`beside_contact_and`, `tied_flat`, `zero_of`, the plane quadrant, `wedge_holds_tied`, `tied`, DESIGN
`[topology.tiers]` item 3).

**Verdict: APPROVE-WITH-FIXES.** Counts: **MAJOR 0 · MINOR 5 · NOTE 6** (+ style).

The reader's certificate is sound: I could not make it certify on the fact alone (claims 2–5 hold by
inspection). What fails is the finality of its refusals at a quadrant corner (claim 6, demonstrated), which
also makes its outcome depend on which of the plane's two corner sides the edge is, so a mirror can change
it. The rest is pinning and conformance with Ev's ruling.

Runs of mine (all MEASUREMENT ONLY, branches `embedcorner/review-line-arc-tangent-1-probe-*`):

| run | branch / what | result |
|---|---|---|
| 51950594168 | `-probe-zero`: a Zero bend refuses (`Cross`) | topo 7000 run, 5 red (MINOR-2) |
| 51952213234 | `-probe-rows` `0dc8e675565`: 4 probe rows | 4/4 pass as predicted (MINOR-1, MINOR-3) |
| 51965873035 | `-probe-beside`: `beside` drops `f(c)` and `behind` | 22/22 pass (NOTE-5) |
| 51950596288 | `-probe-sweep-slow` = head, sweep with slow set | 5541 run, 27 red; none names the new refusal (NOTE-6) |
| 51950598388 | `-probe-topo-ec-slow` = head, topo + editor-core with slow set | **not run**: runner shut down mid-build; the rerun waited 70 min for a slow slot and I cancelled it |
| 51970329341 | `-probe-base` = merge-base, the 3 head-only sweep reds | **not run**: waited 45 min for a slow slot, cancelled |

## Claims

| # | claim | verdict | evidence | confidence |
|---|---|---|---|---|
| 1 | no junction verdict moves from `Crosses`/pinned refusal to `Embedded`; only the 20 `Departure` asks move | **HOLDS** (on the three junction tests) | DEMONSTRATED. I re-tallied the raw job logs of runs 51923193800 / 51923195664 (main + instrument, ε 1e-9 / least ε), 51926498920 / 51926500836 (measure2) and 51939572458 / 51939574737 (measure3 on `84cc66915d6`, which differs from the head only by decision words and the torus test). Position by position (ask order is stable: `at_rest` and `turned` read 0 differing positions), the inflection ruling differs from main in exactly 20 positions, each `Uncertified Departure at vertex 24v1` (8) / `25v1` (12) → `Embedded`; `at_rest`, `turned`: 0 differences; measure2 vs measure3: 0 differences at both ε. The hosted ε 1e-9 re-measure 51939572458 has landed and reads as measure2. Beyond these tests: the sweep slow set (NOTE-6): no failure names the new refusal; 3 reds not on the nightly baseline look unrelated; topo and editor-core slow sets not run | sure (junction), likely (elsewhere) |
| 2 | the reader's Within does not rest on the fact | **HOLDS** | BY-INSPECTION. `into_corner_apart` (`injective.rs:4058`) certifies only when every piece reads Within: a no-zero piece by `sign_on`, whose `definite_as` returns only a sign decided past the band (any sign: F lies on ψ's zero set, so either sign keeps G off F); a piece through the vertex by `beside_into_corner`, whose every test is an enclosure strictly of `toward`'s sign (`g_b` at `c`, `C` over the cell, `H_aa` at `c` and over the hull through `beside_contact_and(.., Some(toward))`). The fact chooses `σ` and nothing else; `m1` (the lane's) shows a wrong `σ` falls back | likely |
| 3 | the Taylor grouping is exact with each `H` enclosed over the hull | **HOLDS** | BY-INSPECTION. G is a plane and `Map` is `Chart` or `Affine` (`injective.rs:6179`), so `f = ψ∘Φ` has Hessian `Φ'ᵀHψΦ'` and `psi.second(whole, v, still)` with zero acceleration is `vᵀHψ v` over the box `whole ⊇ hull(rect ∪ c)`. Lagrange's form uses one `ξ` for the whole quadratic form; the grouping `b·C(ξ)` is algebraic for that `ξ`, and each entry lies in its own enclosure | likely |
| 4 | the polarised `H_ab` encloses the mixed derivative | **HOLDS** | BY-INSPECTION: `(H[u+w] − H[u−w])/4 = H[u,w]` at each point; the difference of two separately enclosed boxes holds it for every `ξ` | sure |
| 5 | for plane/cylinder/sphere/torus `∇ψ` is the chart normal; a cone is excluded | **HOLDS** | BY-INSPECTION: `implicit_of` (`injective.rs:25887`) is `n = frame.axis()` for a plane and a distance less a radius for the other three (gradient radially outward); `Surface::normal` is `du × dv` (`crates/geom/src/surfaces.rs:1349`), which for the cylinder, sphere and torus jets is the outward radial and for the plane `u_ref × (n × u_ref) = n`. The cone and spindle are gated out at `injective.rs:4086`. Only the cylinder is exercised by a row | likely |
| 6 | a Refuse at the vertex's point is final | **FALSIFIED** | DEMONSTRATED (probe run 51952213234, rows on `0dc8e675565`). See MINOR-1 | likely |
| 7 | `Cross` is never raised on a valid body | **HOLDS, with a gap** | BY-INSPECTION. The local argument is right (the edge dips below F at second order inside F's corner while a face of it rises at first order, so that face passes through F near the vertex). Two levers are weaker than the argument: G's rise is levered at the *edge's* extent, not at how far G runs off the edge (NOTE-3); and the `tied` guard that keeps a tied side out of this reading is unpinned and is not implied by the inside test (MINOR-3) | likely |
| 8 | a Zero bend keeps no fact and refuses nothing | **HOLDS** (as stated) | `tied_vertex.rs:1091`. Whether that is within Ev's ruling: MINOR-2 | sure |
| 9 | the fact is invariant under rigid motion and reflection | **HOLDS** | BY-INSPECTION: `IntoCorner` holds keys, an end flag and a side about the outward normal; `moved`/`turned` clone it, `graft_in` remaps edge and face keys (`rest_facts.rs`). The *reading* of it is not mirror-invariant at a quadrant corner (MINOR-1) | likely |
| 10 | with no kept fact the arm returns None and the choice after it is main's | **HOLDS** | BY-INSPECTION: the loop `continue`s without a fact and the arm has no side effects. With a fact it pre-empts items 2–4 of the separator list (NOTE-2) | sure |
| 11 | in band refuses `InBand`, sized; a decided side is decided at a lever no longer than the shortest of the three | **HOLDS** | BY-INSPECTION: `bend_off` folds `(below, above)` to the minimum extent and minimum reach of the edge and the corner's two sides and acts only where both agree; `INTO_CORNER_BEND` sizes by "curvature difference". Rows `a_bend_is_levered_at_the_corners_shorter_sides`, `a_bend_inside_the_band_refuses` | likely |
| 12 | on main no ask of the three junction tests reads `Crosses` | **HOLDS** | DEMONSTRATED by the same tally: runs 51923193800 and 51923195664 read 0 `Crosses` at ε 1e-9 and 1.37e-12 (main `2c82a2e543b`; main has since moved to `c7b82f58de3`, not re-read) | sure |
| 13 | on the turned part-turn torus face every `EdgeIntoCornerUnparted` is a true crossing | **HOLDS** (by the claim-7 argument) | BY-INSPECTION: the finding's criteria are local and geometric and do not depend on the body being valid; turned, the face's corner is the complement sector and the face covers the carrier there. Not executed separately. The test now asserts `contains` + "every other finding is a `Cross` at the face", which still passes if the Cross findings vanish (style S-6) | likely |

## Findings

### MINOR-1 — the quadrant arm's refusal is not final, and its outcome depends on which corner side the edge is (DEMONSTRATED in a model of the arm)

`injective.rs:4118–4128`. For `Zero::Point(s, t, v)` the arm reads side `s`, and if that is not Within reads
`t` with `?`. It never asks which side lies along ψ (the sibling `tied_flat`, `injective.rs:5040`, does:
exactly one of `side_at(s)`, `side_at(t)` must read). On the plane's quadrant (`Map::Affine` along G's two
edges, `Zero::Point(XLo, YLo)`) the wrong side's cross rate `g_b` is the rate *along the edge*, about 0:

- **edge on `t` (second):** `s` reads `None` (g_b ≈ 0), then `t` is the true reading: Split stays Split, a
  point refusal is returned.
- **edge on `s` (first):** `s` is the true reading; if it splits or refuses, `t` reads `None` and `?` makes
  the whole arm `None`, so the refusal is dropped and the pair is handed to the later arms.

A mirror reverses G's loop and so which edge is `to1`; the same pair then reads Split in one pose and is
handed on in the other, and refuses `TangentContact` at once in one pose and is handed on in the other.
Worse, when the stored vertex sits a rounding along the edge, the wrong side's `g_b` is certified with
`toward`'s sign half the time; its point reading then fails (its rate is the face's full sine) and, as the
second side, refuses through `?`: a **final** `TangentContact` from a reading that is not the contact's,
in a cell where the true side only split and a smaller cell holding the same point reads Within. That
falsifies claim 6. No soundness is lost (a refusal), and none of the 20 junction asks hit it.

Probe rows on `embedcorner/review-line-arc-tangent-1-probe-rows` (MEASUREMENT ONLY), `injective::into_corner_rows::review_probe_*`,
which call `beside_into_corner` on a plane quadrant `[0, h]²` and apply the arm's `Point` match verbatim:
run 51952213234 (topo, nextest filter `test(review_probe)`, branch head `0dc8e675565`), all three
**pass**, that is, each predicted outcome happened:

- `review_probe_the_point_arm_depends_on_which_side_the_edge_is`: cylinder `r = 0.2` tangent to the plane's
  side at the vertex, `toward` Positive, cell side `h` over `[0.02 … 1.6]`. At some `h` the edge on the second
  side gives the arm `Some(Split)` and the same geometry with the edge on the first side gives `None`.
- `review_probe_the_point_arms_refusal_depends_on_which_side_the_edge_is`: the parting (centre across, `toward`
  Negative), `h = 0.02`. Edge on the second side: the arm refuses. Edge on the first side: its own side
  refuses (`s = Refuse`) and the arm still returns `None`.
- `review_probe_a_refusal_at_the_point_that_a_smaller_cell_does_not_make`: edge on the first side, vertex
  1e-9 along it. `h = 0.02` reads Within; at a larger `h` the right side reads Split and the arm returns
  `Refuse` (from the wrong side). The arm reads it as final, while a smaller cell holding that point reads
  Within.

Limits: the rows build the cell with `Map::Chart` on the plane's own axes and call `beside_into_corner` for
`XLo` and `YLo`, then apply the arm's `match` as written. They do not build a body, so they show what the
arm does on such a cell. They do not show that a body produces such a cell (the real quadrant is
`Map::Affine` along G's edges, where `to1`/`to2` order is the loop's). No body found among the junction asks
does. **Fix**: choose the side as `tied_flat` does (the side whose `side_at` reads, or the edge's own side
from the fact), and read only that side.

### MINOR-2 — a Zero bend refuses nothing: within Ev's ruling only for an edge that lies on the face (Ev's call)

`tied_vertex.rs:1091`. Ev (PR 9070): "A bend inside the band refuses, naming the contact"; DESIGN
`[topology.tiers]` item 3: "the body is legal there only where that reading decides (the tangency is
jet-determinate)", with the single exception of two edges along one carrier, a coincidence. The PR refuses
an undecided bend (`InBand`) but reads a Zero bend at both bounds as "lies along the face" and passes it.

- That is the coincidence exception widened: Zero at second order holds for an edge *on* F's carrier (a line
  on a plane, a ruling on a cylinder, a circle of a sphere — Meusnier) and also for one that merely matches
  F's normal curvature and leaves it at third order (a circle osculating a torus's normal section, a
  zero-curvature spline). The second kind is not jet-determinate at the orders read, passes tier 3 silently,
  and is refused later by the departure path (fail-closed, as on main). The sibling tie refuses exactly that
  case (`TieRefused::HigherOrder`) but for two straight edges.
- **The four rows a refused Zero bend turns red** (my mutant: Zero refuses, probe run 51950594168, topo, 7000
  run, 5 red, one of them the unit row `a_bend_inside_the_band_refuses`):
  1. `topo::all three_wedges_on_a_slabs_top_one_past_the_others_start_unite_in_both_orders` — slab ∪ lumps
     (line edges on a plane), valid;
  2. `topo::all three_solids_on_one_line::the_plate_joins_an_edge_lying_in_a_face_as_one_body` — valid;
  3. `topo::all split_through_a_union_pinch::no_tilt_in_the_band_reaches_the_cone_corner_escalation` — the
     unions with a tilt of 0.5–30 ε stop building: these edges are *within the band of* the face, not on it;
  4. `boolean::node_probe_rows::the_bicylinder_built_by_hand_is_a_finished_body` — red on its **inside-out**
     half (`finish(bicylinder(false))`, pinned to refuse with `CurvedSenseInverted` lunes only): an extra
     `EdgeIntoCornerUnparted` joined the refusals. **Correction to the PR body**: not four valid bodies; three
     valid ones and one invalid body whose refusal list is pinned.
- So refusing every Zero would refuse valid in-band bodies, and the PR's reading is defensible; what it
  departs from is the letter of "a bend inside the band refuses" for edges that do not lie on the face. A
  middle reading is available (refuse a Zero bend unless the edge lies on F's carrier to the band over its
  arm, as `on_plane`/check 5 already reads for a plane), but which one stands is Ev's. The deviation is
  disclosed (design question 2) but no row schedules it.

### MINOR-3 — the `tied` guard (m4) is load-bearing for the producer; pin it with a row, do not remove it (DEMONSTRATED at the reading)

`tied_vertex.rs:1007`. The PR files m4 as "a scope guard … by claim 2 it carries no soundness". Claim 2 is the
reader's; the guard protects the *producer*. `tied` levers the sine at the shorter extent from below;
`wedge_holds_named` levers `before_arriving` at the bound's own reach. So a short edge within the band of a
long corner side's ray is tied to it and also reads strictly inside the corner. Without the guard such an
edge gets an into-corner reading — a kept side, an `InBand` refusal or a `Cross` — while it is a tie that
`read_tie` reads, and a `Cross` there would rest on "inside the corner" that is only in band: a possible
finding on a valid body (claim 7). Probe row `tied_vertex::into_corner_rows::review_probe_a_side_tied_to_a_bound_can_read_strictly_inside`:
with a long bound `b` along `y`, a short side `d` at angle `θ = 4·escalate` off it into
the corner, and `d`'s extent `0.1·zero/θ`, `tied(d, b)` is true **and** `wedge_holds_named(INTO_CORNER, …)`
reads `Ok(true)` (strictly inside). Run 51952213234 passes it. So without the guard, such a `d` goes on to
`bend_off`/`crossed_by`. That a `Cross` then follows on a valid body is BY-INSPECTION. The lane's m4 shows
no row does this.
The row the guard owes is a body (or a `side_of` row) with that shape: a short edge leaving along a long
corner side, inside it by first order at the side's lever only.

### MINOR-4 — the 20 asks' move to `Embedded` rests on a measurement nothing re-takes (Q6)

The PR's headline (the inflection ruling's 20 `Departure` asks now `Embedded`, 335 s → 27 s) is read off the
gate-log instrument on MEASUREMENT ONLY branches. The lane's own m1 shows `a_box_along_an_inflection_ruling`
passes either way. No row goes red if the arm stops certifying them, and no register re-takes the count; so
a later change can send them back to 40-level `Departure` refusals unnoticed. (A per-pair verdict assert on
one of the 20, or the instrument's count as a register, would hold it.)

### MINOR-5 — no row exercises `into_corner_apart` itself

The reader rows call `beside_into_corner` on a hand-built `Presented` (`Map::Chart`, `Zero::None`); the
producer rows call `bend_off` and `crossed_by`. Nothing below the sweep body rows exercises the arm's own
logic: the fact lookup, the surface gate, the `Zero::None`/`Through`/`Point` dispatch, the order of the two
orientations, the outcome's shape. MINOR-1 lives exactly there, and so do the guards of `side_of`
(`IntoCornerRise`, `tied`, `wedge_holds_named`), which only the mass reds of m2/m3 (77 and 57 unrelated
rows) pin.

### NOTE-1 — the first orientation's `return None` stops the second (`injective.rs:4084–4102`)

When the fact names `x`'s face but `x` is a cone/spline, `y` is not a plane, `implicit_of` fails, the vertex
is missing or `y`'s presentation is `Err`, the arm returns `None` without trying `(y, x)`. Liveness only.

### NOTE-2 — the arm's place differs from the list that says it is "the one place they are listed"

`departure`'s doc (`injective.rs:25952`) lists the arm in item 5 with `tied_apart`, "in the order tried". The
code asks it in `first_order` right after the carrier arm (item 1), before `cut_apart`, the stuck checks and
`pieces_parted` (items 2–4) (`injective.rs:26258`). With a fact present a Split from this arm pre-empts the
planes and graphs at that level; the Gordan argument covers the piece holding the vertex, not the pieces
with no zero. Liveness only; the doc's order is stale.

### NOTE-3 — `Cross` levers G's rise at the edge's extent, not at G's own run off the edge

`crossed_by` (`tied_vertex.rs:1105`) decides `n_g × travel · n` at `d.extent`. How far G passes through F is
G's width off the edge times that sine. A sliver G passes through F by less than the band and is still a
defect finding. Probably never on a real body.

### NOTE-4 — the fact lookup takes the first fact only

`injective.rs:4079–4083` takes the first `IntoCorner` at `v` naming `sep.face` and an edge of `other`. Two
of G's edges tangent into F's corner with opposite bends read with one side. Liveness only.

### NOTE-5 — the vertex's own offsets are unpinned (DEMONSTRATED for the default set)

`injective.rs:4243`: `beside(cross) = ((σ·f(c))⁻ + b⁻·|C|)/|∇ψ|`. Mutant `embedcorner/review-line-arc-tangent-1-probe-beside`
(both terms conceded nothing) run 51965873035 (packages topo and sweep, filter `test(into_corner) | test(a_torus_is_claimed_once)`, default set):
**22 run, 22 pass**. Every `into_corner_rows` row in both modules and the whole torus test pass with the
mutant. The junction tests are in the slow set and the slow slot queue held them over 2 h, so I cancelled
that run (51952264676) and did not run them with the mutant.
They are rounding-sized terms that soundness needs at the band's edge, which no row places a vertex at.

### NOTE-6 — slow sets on the head

Run 51950596288 (head, `sweep`, slow set, ε default): **5541 run, 5514 pass, 27 red**. Baseline: nightly
51902506956 on `8ac85a28f17`, an ancestor of the merge-base 557 commits back, default-ε shards 1–3. It has 26
sweep reds. 24 reds are in both runs. The nightly has 2 reds the head does not. The head has 3 reds the
nightly does not:

- `a_corner_where_an_arc_ends_past_the_turn_is_on_no_record::a_corner_of_two_arcs_undecided_past_the_counts_turn_is_on_no_record`:
  a point-containment record gains `geom::CarrierRead::Clear`;
- `a_ruling_lying_on_a_wall::two_rims_the_band_reads_coplanar_are_one_curve_only_within_it`: `t ∪ b` at
  k = 80 escalates with `CurvedPierceUnsupported` at the boolean's pierce;
- `crossing_equal_rods::a_pair_equal_to_within_the_band_escalates_on_the_partner_wall`: `PierceOnFace`
  escalates on `FaceNormalRead::OnChart`.

None of the 27 failure outputs contains `EdgeIntoCornerUnparted`'s words (searched for "leaves a vertex along a
face" and the variant name). None of the three is a tier-3 refusal or a departure verdict: one is a containment
query, two are pierce planning. So BY-INSPECTION I read them as main's own drift across the 557 commits, not
this PR. *likely*, **not demonstrated**: the merge-base run of these three (51970329341) never got a slow
slot and I cancelled it. The topo and editor-core slow sets were **not run** on the head (51950598388: the
runner shut down, then the rerun waited for a slot until I cancelled it). Claim 1 beyond the junction
tests rests on the default sets the PR's own CI ran, plus this sweep slow run.

## Weighed, for the orchestrator

- **Ev's ruling and the Zero bend**: MINOR-2. My reading: the PR's InBand refusal is within the ruling; its
  Zero pass is within it only for an edge that lies on the face, and the four rows (three valid, one inside-out
  pinned) are all that kind, the union pinch's within the band rather than exactly on. Whether a
  third-order-leaving Zero edge should refuse at tier 3, as the sibling tie's `HigherOrder` does, is Ev's.
- **m4**: a row, not removal (MINOR-3).
- **The hosted ε 1e-9 re-measure** (run 51939572458) has landed: 434 `Embedded`, 20 `TangentContact` (the
  filed P2), 0 `Departure`, 0 `Crosses` on the inflection ruling; 346/6 on each box test; position by
  position identical to measure2 and to the least-ε run.

## Corrections to the dispatcher's and the PR's claims

- "refusing it red four valid topo rows": three valid bodies and the inside-out bicylinder, whose pinned
  refusal list gained an entry (MINOR-2).
- "By claim 2 it carries no soundness" (m4): the guard carries the producer's (MINOR-3).
- Claim 6's "every cell that holds the point fails the same reading" does not hold at a quadrant corner
  (MINOR-1).
- The departure doc's order (NOTE-2).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. **Marked: S-1, S-2, S-5.**

- **S-1 (Q1, Q7) — the `Point` side choice is a second spelling of `tied_flat`'s.** `injective.rs:4118`
  against `injective.rs:5054`. The tie arm picks the one side of a corner that lies on ψ; this arm tries both
  in a fixed order and lets a `None` from either decide. Two rules for "which side of a corner is the
  contact's" in one module, and the new one is order-dependent (MINOR-1). Likely others: `contact_depth`'s
  corner case (`beside_contact` through `cornered`) reads both sides at once. *sure.*
- **S-2 (Q1) — `bend_off` is the second reading of "an edge's curvature against a face one order down".**
  `tied_vertex.rs:1069` against `geom_brep::enters_material_order2` (the PR's own design question 1). The
  plane case is a special case of `bend_off` at one lever; the two will drift. *likely.*
- **S-3 (Q1) — two more hand-written pose sets with the same constants.** `tied_vertex.rs:1744` and
  `injective.rs:4315` both spell the turn `(0.37, −0.61, 0.7)` at 1.1 rad and the mirror `(0.29, 0.83,
  −0.47)`; `topo::test_support_meeting::poses` exists, and `rg 'fn poses\('` finds about ten private ones
  across `crates/topo/src`. The class, not the instance. *likely.*
- **S-4 (Q3) — the "100 out" pose in the producer rows cannot fail.** `tied_vertex.rs:1755`: a translation's
  `transform_vec` is the identity; the doc says so ("in the rows to show that no point enters them"). It shows
  nothing a row could red. *sure.*
- **S-5 (Q3) — the reader rows never pass a rounded vertex or a quadrant.** All four use the exact origin and
  `Map::Chart` with the edge on the presentation's own side, so the `behind`, `f(c)` and wrong-side cases are
  unreachable from them (MINOR-1, NOTE-5). *sure.*
- **S-6 (Q3) — the torus test got easier as the fact gets worse.** `crates/sweep/tests/a_torus_is_claimed_once.rs:771–786`:
  `contains(outside)` and `rest.all(crossed)` pass if the new `Cross` findings vanish; the doc above it now
  says they are there. *likely.*
- **S-7 (Q2) — the `IntoCornerRefused` disposition paragraph is the `TieRefused` one restated.**
  `tied_vertex.rs:830–840` ("NOT carried … as [`TieRefused`] is not, for the same reason"); it is the fourth
  copy of that paragraph in the crate (`SelfMeetingUnread`, `SplineSideWhy`, `TieRefused`). The disposition
  table in `payload-rung-sweep.py` is the third place that lists it. *likely.*
- **S-8 (Q5) — `beside_into_corner`'s `None` means two things.** `injective.rs:4192`: "not this reading" (g_b
  not toward) and "could not compute" (`det`, `speed`, an uncertified `c`), and `into_corner_apart` hands both
  on with `?`. *likely.*
- **S-9 (Q4) — README's list of what the question reads from tier 3.** `crates/topo/README.md:965`: "An
  edge's class, a tied vertex, a pole" — the new fact is read the same way and is not named. *unsure.*
- **S-10 (Q6) — disclosed and unscheduled.** "F on a cone, F a spline, G other than a plane: each still falls
  through" (PR body, Sweep), the Zero bend (design question 2), m4: none has a `work/` row. *sure.*
- **S-11 (Q7) — the `IntoCornerRise` decision words read badly.** `boolean/mod.rs`: "whether an edge leaves a
  vertex in the plane a face it touches there is tangent to". *likely.*
- **S-12 (Q8) — the arm rebuilds its `σ` from a `Sign` by hand** (`at(if toward == Negative { −1 } else { 1 })`,
  `injective.rs:4235`), as several arms around it do. *unsure.*

## Time

- Build slot: waited about 7.5 min (one `cargo check -p topo --tests`, 2.5 min to build). Local test builds
  were abandoned: the disk fell to 4.5 G free with other lanes' targets, so the seeded target was deleted.
- CI waits: from 12:54 to 16:34 UTC, about 3 h 40 min of waiting on hosted runs, with
  several runs in parallel. Most of it was slow-slot queueing: the sweep slow run waited 44 min for a slot,
  then ran 1 h 52 min. About 10 min more went to fetching and re-tallying the lane's run logs.
