(projected-spline-trims implementer) REPORT 2, part A of B: THE PR BODY. To keep this to two messages I send every CHANGED section verbatim and name the unchanged ones; with the body you already hold that is the whole. ORDER of sections: The defect [UNCHANGED] / The cure [below] / What changed in review: the window box became the restriction [below, replaces the old one] / What changed in the delta review: the lever no longer follows the frame [NEW, below] / What moved, and why no other face can [UNCHANGED] / Measured [table replaced, below; the text and the triangles table UNCHANGED] / The lever form alone [UNCHANGED] / MAJOR from review [UNCHANGED] / Rows, each with what breaks it [part B] / The merge of main, and the teapot's two walls [UNCHANGED] / What still refuses [one bullet changed, part B] / Measured and not cured [NEW, part B] / For the reviewers [NEW, part B] / The class, swept [one bullet added, part B] / Tracker [part B] / What ran [part B].

=====
### The cure

- **`geom-brep`, `pcurve_cache/speed.rs`**: a net is read part by part (`net_stretches`). The asked span is cut at the net's knots and at the image's own piece breaks; each part reads its knot span's own `sup|C′|` over the levers of the net RESTRICTED to that part (`part_stretches`, `hull_levers`; `projected::piece_controls` at `Interval`), the quotient in `Interval`; the bound per axis is the largest over the parts.
  - **The lever is the hull's, the box's where the hull gives none.** For a direction `d`, every point of the restricted controls' hull is at least `minᵢ d·pᵢ/|d|` from the axis (in the plane across it) and from the origin (in space); `d` is the controls' mean and the midpoint of the two end controls. The curve lies in that hull because a rational part with every weight positive does, and `piece_controls` keeps a net's positive weights positive; a weight that does not certify positive refuses.
  - **A wide part is halved.** While a part's upper bound on `ρ` stands more than twice (`HALVE_PAST`) above its lever it is halved, to a depth of 20 (`HALVING_DEPTH`); on a torus, on the same terms against the core circle too (`Levers::tube_far` against `Levers::tube`), where no hull lever stands (ρ is not linear in the controls) and it is halving alone.
  - **A part's restrictions are budgeted** (`PART_RESTRICTIONS`, 512): a part that stays wide however it is halved would double its count at every level, `2²⁰` at the depth. Past the budget the rest of the part is read as it stands, which is what the depth does too: no refusal of its own.
  - A conic, a line and a net keep one formula (`Stretch`, `Lever`, `over`), and the carrier each arm handles is in its signature. `Pcurve::speed_bound`'s signature is unchanged.
- **`geom`, `curves/nurbs.rs`**: `span_speed_upper_bounds` (new): each nonempty knot span's held ends and the max of its own pieces' `QuotientPiece::sup_norm`, rational nets included. It, `length_upper_bound` and `speed_upper_bound` read ONE pairing of pieces to spans, `geom_core::spline::speed_pieces_by_span` (new), as the second order's `accel_pieces_by_span` already did.
- **`mesh`, `chords.rs`**: `chart_image` admits a spline's projected image. A line's stays refused. `trimmed.rs` is untouched.
- **Refusals keep their types.** A part that still reaches the singular set reads `NoSpeedBound::ThroughSingularSet` (`ThroughPole` on a chart with singular rows, `UnsupportedCurve` on a torus). `NetUnbounded`'s doc lists its four causes.

### What changed in review: the window box became the restriction

The first reviewed head read the lever off each knot span's `p + 1` controls' box. That refuses a COARSE net wherever one span's controls box the axis, and types it `ThroughPole`: the textbook one-span rational quarter of a parallel of a sphere (which `step-import` mints as a `Curve3::Nurbs` edge) read "passes so near a chart pole" on the equator. Reading the box of the net restricted to each part answered that quarter at the pose the row drew, and only there (next section). Measured for the restriction against the window, before building it: a search of 24,480 asks over drawn nets answered 22,725 against 20,614, neither with an ask under the image's true speed; on 20 bodies of fitted sections (50 section half-edges) the restriction was never above the window's bound (0.991 to 1.000 of it) and the triangle count of all 60 cells of that corpus (20 bodies at δ 2e-2, 5e-3, 1e-3) was the same.

### What changed in the delta review: the lever no longer follows the frame

**The finding.** The one-span rational quarter answered tightly at one pose only. Started at azimuth τ in place of 0 its controls' box starts `sin τ` from the axis with no piece break to cut it, so the box's lever read `sin τ` where the curve stands its whole radius off: a bound `1/τ` times the image's speed. The same on the torus's other lever: a quarter of a meridian circle started at tube angle `s` read `1/s`. `speed_bound(0, 1)` over the sampled speed (1.657), ε 1e-9; the first column is a unit sphere's equator, its parallel at 45° and a unit cylinder's rim alike, the second a torus of major radius 1 (minor 0.3 and 0.05 alike):

| start τ or s | azimuth, box | azimuth, as built | tube, box | tube, as built |
|---|---|---|---|---|
| 0 (the mint cuts it in two) | 1.414 | 1.082 | 1.414 | 1.414 |
| 0.3 | 3.384 | 1.082 | 3.38 | 1.280 |
| 0.1 | 10.02 | 1.082 | 10.0 | 1.561 |
| 1e-2 | 100.0 | 1.082 | 100 | 1.429 |
| 1e-3, −1e-3 | 1000 | 1.082 | 1000 | 1.416 |
| 1e-6 | 1.0e6 | 1.082 | 1.0e6 | 1.414 |
| π/4 | 1.414 | 1.082 | 1.414 | 1.414 |
| 1.2 | 2.760 | 1.082 | 2.76 | 1.265 |

At ε 1e-12 the mint does not cut at τ 1e-9 and the box read 1.0e9. **Not run on a body**: no body with a face bounded by a one-span rational conic edge was built (it needs a STEP fixture; `step-import`'s fixtures hold spline rims of cylinders but none was meshed here). Read from `mesh::chords` and not run: a sphere edge's count past `MAX_SPHERE_EDGE_CHORDS` refuses `SphereTrimShape { ChordBudget }`, so at τ 1e-6 an arc of the equator would read "passes so near a chart pole" under another cause; a cylinder, cone or torus arm has no per-edge budget and would chord a rim a thousand times too fine at τ 1e-3.

**Neither half of the cure does it alone** (the quarter, and 400 drawn arcs at 24 turns each): halving alone reads 1.27 to 1.56 on the quarter; the hull lever alone 1.41, and up to 151 times apart between two turns of one arc.

**The depth is 20 because of a pole's neighbourhood.** The cure was first built at a depth of 6, and a hosted slow-set run drew what my seeds had not: a small circle of the unit sphere passing 0.0018 from the pole axis, sound at every turn, reading 827.7 at one and 1422.1 at another (1.718 apart). At depth 6 a part is at best 1/64 of a knot span, an order wider than that distance. Over 300 seeds at depth 6 the sphere's arcs 1e-3 to 1e-2 from the pole read up to 182.8 apart; at 12, 20, 30 and 40 every band reads alike (table below). That arc is a static row.

**Measured at the shipped depth, 300 seeds** (conic arcs minted through `chart_pcurve`, each at 24 turns about the axis or 24 places round the tube; the largest bound of an arc over its least; nothing refused, nothing under the sampled speed, in 2.4 million asks):

| family | arcs | worst spread | most restrictions a part took |
|---|---|---|---|
| unit sphere, small circles; least distance from the pole axis in [1e-5, 1e-4) | 2 | 1.214 | 47 (all bands) |
| [1e-4, 1e-3) | 54 | 1.275 | |
| [1e-3, 1e-2) | 538 | 1.260 | |
| [1e-2, 3e-2) | 1,213 | 1.265 | |
| [3e-2, 0.1) | 4,320 | 1.272 | |
| [0.1, 0.3) | 12,595 | 1.318 | |
| [0.3, 1] | 41,278 | 1.381 | |
| unit cylinder, plane sections | 60,000 | 1.306 | 47 (with the sphere's) |
| torus (major 1, minor 0.05 to 0.6), meridian arcs, tube angle | 180,000 | 1.497 | 11 |
| cone (half angle 0.15 to 1.1), tilted sections 1e-4 to 1 above the apex | 60,000 | 1.335 | 15 |

The search over drawn nets (24,480 asks) takes 93 restrictions at most; the fitted corpus takes 1 (no part halves). The budget is 512, and a segment through the axis asked whole, the worst legitimate part counted, takes 79.

**The spread rows allow 2.0, and what that gives up.** 2.0 is the halving factor, not a bound: a part short of the depth has its lever within twice its true distance, and the speed charged to it is its knot span's however the span is cut; a part at the depth is outside that argument, so no spread bound is claimed as a theorem. The allowance sits where the rule's own constant does and the measured worsts above are well under it. It would not have caught the seed that found the pole's neighbourhood: that arc read 1.718 at depth 6, under 2.0 (the search at depth 6 did have spreads past 2 in the near-pole bands, 3.8 and 182). The static row of that arc (a stated 1.2 on a measured 1.086) is what holds that defect now, and a drift from 1.4 to 1.9 is one the searches will not red. The residue is filed (`the-projected-speed-bounds-spread-over-chart-turns-is-measured-not-proved`, P3).

**What moves.** On the fitted corpus (those 20 bodies and ball × donut: 58 section half-edges, 72 triangle cells) against the reviewed head `e9e285cdbf14`: the bounds are 0.9945 to 1.0000 of that head's, and 68 of 72 cells are the same. The four that move are the turned ball against the cylinder at δ 1e-3, each fewer: ∩ 2830 → 2826, ∪ 2820 → 2818, cylinder ∖ ball 2910 → 2908, ball ∖ cylinder 2740 → 2736 (the latitude bound reads 6.3201 where the sample reads 6.3201 and the box read 6.3397). Depth 6 to depth 20, and the tube halving, move nothing on that corpus: every bound is bit-identical and all 72 cells are the same. No golden, digest or pinned count in `mesh` moved (the suite passes whole, below).

=====
### Measured (ε 1e-9; δ 2e-2, 5e-3, 1e-3, 2e-4)  [its first sentence and first table, replaced; the rest of the section unchanged]

The bound against a 20,000-point sample of the image's speed, `(s_u, s_v)`; "window" is the first reviewed head's reading, "now" the pushed head's:

| image | before | sampled | window | now |
|---|---|---|---|---|
| sphere, ball across a cylinder's wall | 2.5e13, or refused | 21.067, 6.320 | 21.075, 6.380 | 21.068, 6.320 |
| sphere, the ball's chart turned | refused | 7.412, 3.529 | 7.486, 6.493 | 7.412, 6.364 |
| sphere, a thin rod round the pole | refused | 14.954, 4.002 | 14.954, 4.704 | 14.954, 4.669 |
| torus, donut × rod | 1.377, 36.99 | 1.090, 4.292 | 1.094, 4.344 | 1.090, 4.297 |
| cone, cone × rod | 5.953, 1.193 | 5.927, 1.193 | 5.963, 1.202 | 5.955, 1.193 |
| sphere, ball × donut | refused | 9.902, 5.037 | 9.933, 5.102 | 9.902, 5.037 |
| torus, ball × donut | refused | 6.281, 12.59 | 6.375, 12.88 | 6.296, 12.66 |
| torus, the teapot | refused | 0.162, 6.318 | 1.269, 6.625 | 1.264, 6.378 |
