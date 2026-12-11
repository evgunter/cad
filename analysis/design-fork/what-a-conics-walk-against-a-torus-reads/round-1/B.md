## For Ev

**Recommendation.** Every one of these readers reads the conic's residual **at a point of the conic, as a distance from the surface's spine** (a sphere's centre, a cylinder's axis, a torus's core circle): `hypot(ρ − R, h) − r` on a torus, `|⊥q| − r` on a sphere or wall, written `(D − r)(D + r)/2r` where the linearized residual is wanted. It is the function `curve_face::pose::culled` already reads for the whole conic. No reader takes a *value* from the harmonics (the residual's Fourier coefficients about the conic's centre) or from the torus's quartic `F`. The harmonics keep only what cannot cancel: amplitudes (how far a derivative can go) and phases (where an extreme sits). The constant term `c₀` stops being a field anything holds.

Whether it is a question: **the function has one plainly right answer**, and the README already states it ("A formula that loses digits where its result is decided (a squared residual over a small `2r`) is re-posed (as a distance)"). **The torus walk's remainder is a real fork** with two defensible answers (below); I lean (b).

**The walk's two parts, and its meter.** A *cell* is a piece of the conic's parameter; the walk proves each cell clear of the surface or holding one root.

1. *The function*: the distance and its slope at the cell's middle, plain values. Exact at `f64`, an enclosure at `Interval`. No `Rounded`.
2. *The remainder*: a bound on how far that same function moves over the cell. It is a mathematical bound, not a rounding bound, so it is a plain value at every scalar and nothing sends it to `Interval`. Against a sphere, a cylinder or a cone's form the residual is a trigonometric polynomial, and the bound is the amplitudes' `Σ k⁴Aₖ`, as `curve_pair::pose::window` already reads its own (jet read locally, uncharged). The torus is the fork.
3. *A root's placing*: `|distance at the root| / least slope`, with no rounding term (at `Interval` the enclosure supplies it). What the rounding term caught, a crossing too shallow to place, becomes the tangent pose reaching as far as the README's *rounding reach* (the admission rule read as a length, through the one `Tolerance` door), as the least turn's pole does.
4. *The half-angle ladder stops running* in these doors (the quartic in `tan(θ/2)` built from the harmonics). Its answers are already dropped; it is kept only to escalate, in a metric the band does not speak (`work/hone/half-angle-ladder-escalates-in-its-own-metric.md`). Once the walk reads at the point it is the walk doors' last reader of `c₀`, and its noise meter decides on a rounding bound at `f64`.

**The other harmonic readers, by the same rule.**
- A first harmonic's two extremes are the distance read at the two points its phase names, each within the second harmonic's swing. That swing is a real bound and stays; it is not a rounding charge. `c₀ ∓ A₁` is never formed.
- A bound over the whole turn (`conic_form_sup`, the cone's floor, `conic_axis_distance_floor`) is the value at one point plus or minus the amplitudes.
- A cone's form is read at the point as its product `(ρ cos α − |h| sin α)(ρ cos α + |h| sin α)/R`.

**Premise check.**
- "For an ellipse no product form is in the tree" is true of the whole-turn extremes and is the wrong thing to want. The residual at any one point has a product form; an extreme is that reading at the extreme's point.
- `conic_torus_jet` is not a well-conditioned formula carrying a pad. It expands `F = P² − 4R²(S − h²)` about the torus's centre and loses `R/2r` digits beside the tube. Its own pinned row says so: with its charge cut to 0.07×, a pose with two true crossings is a certified miss (`a_thin_torus_is_answered_truly_or_not_at_all_inside_the_box`). So deleting the charge without re-posing the formula is unsound.
- The ellipse × torus walk does not read the jet at all: it reads `F`'s values off the harmonics, the reading the circle's walk left for its noise.
- Several readers the question lists have no production caller, and a deletion unit already covers most of them.

**The fork: the torus walk's remainder.** `F = 2r·res·Q`: the residual times a factor `Q` that is positive on a ring.

(a) *Keep `F`, for the cells only.* `F`'s jet is formed from the two factors' jets, each read as a distance; its remainder stays `F`'s harmonics' `Σ k⁴Aₖ`.
- Makes true: fourth-order cells with an exact, global bound; the shared walk keeps its shape.
- Leaves: two functions (the residual for signs, `F` for cells) kept in step by a floor, a ceiling and a reach on `|F|` per metre; `ConicTorusHarmonics` stays; the jet goes through `ρ`, so it is singular on the torus's axis where `F` is not, and cells there need (b)'s value-only test anyway.

(b) *Drop `F`.* The remainder is the distance's own: its second derivative is at most `speed²/ℓ + bend`, `ℓ` the least over the cell of the distance to the core circle and to the axis (the least radius of curvature of the surface's offsets), `speed` and `bend` the conic's. Where `ℓ` is not positive only the value is read: `|d(middle)| − speed·halfwidth`, the cull's test on a cell.
- Makes true: one function for signs, cells and roots, in metres. Nothing converts `F` to metres, so `ConicTorusHarmonics`, `ring_floor`, the ceilings and their pads, `conic_torus_jet` and `conic_torus_implicit` go. The remainder names no kind of conic, so it serves any carrier with a speed and a bend.
- Leaves: second-order cells, so more of them; and the walk's contract becomes "the door supplies a cell's bounds" where today it is "a jet and one global fourth derivative".
- Reversible: (a) can be added later as a tighter cell bound; going from (a) to (b) removes more.

I lean (b): `F` is itself the squared form the README says to re-pose, and under (a) the tree keeps two descriptions of one zero set.

**Worked example** (measured: `f64` against 80-digit arithmetic on the same inputs, points within 1e-7 m of the tube).
- Torus `R = 100`, `r = 0.001`: the expanded `F` is off by 2.1e-9 m, 187 000 roundoffs of the coordinates. The distance form is off by 1.4e-14 m, 1.2 roundoffs.
- At `R = 1`, `r = 0.25` both are within 7 roundoffs, which is why the defect hides.
- Ellipse `a = 1000`, `b = 2` against a sphere `r = 0.001`: the harmonics' value at the vertex is off by 6.1e-8 m; the distance at that point by 6.8e-14 m.
- A prototype of (b)'s walk at ε = 1e-9, K = 10 placed the roots in 18 to 110 cells (a tilted circle, an ellipse, a circle through the torus's axis, a thin torus, kilometre circles dipping 1.6e-8 m and 1e-6 m) and refused an in-band graze, against a budget of 4096.

**Consequences.**
- Thin tori and large or far conics are answered where they now refuse on noise; the ellipse × torus walk gains what the circle's has.
- Shallow crossings: at ε = 1e-9, K = 10 the reach is about 5 070 km, so a crossing refuses as a tangency when its sine is under (coordinate scale)/reach: 2e-7 for coordinates of a metre, 2e-4 at the box's edge. By my estimate today's running bound refuses at the same order, so the answered set moves little. At ε = 1e-12 the reach is 5 km and a crossing at the box's edge needs a sine of 0.2.
- Rows that pin a ladder escalation move to the walk's rows.

**Ratified text.** Nothing ratified is contradicted. I would add one sentence to the README's "Re-posing, never charging", since two families were built against its parenthesis: *"A function of a carrier's parameter is read at the carrier's point, as a distance; its expansion about a centre gives amplitudes and phases, and no value."* The parenthesis it rests on entered in the `[ev]` commit of 2026-11-02 that the companion table cites as PR 6329; I did not open that thread, so I cannot say whether the words are Ev's. `crates/geom-brep/README.md`'s "the half-angle ladder is its general lane" is re-worded by the change that retires the ladder; what it decides (the lane choice) stays.

**Confidence.**
- The function is the distance at the point: sure.
- `conic_torus_jet` loses `R/2r` and the harmonics' values lose `a²/r`: sure (measured).
- (b) over (a): likely. Its cell counts are a prototype's, not the kernel's.
- The shallow-crossing meter as the tangent pose's reach: likely. Which lever it reads (the extent in hand, else the box) is the README's existing rule and I did not settle it per site.
- `Interval` answers these poses once the formula is the distance: likely, not run.
- Retiring the ladder breaks nothing but the rows that pin its escalations: likely, from the open row and the code, not from a run.

## For the orchestrator

**What I ran.** Three Python probes (`f64` against 80-digit `decimal` on identical inputs) in a directory of my own under `~/.local/share/cad-work/`, now removed. No worktree, no cargo build, nothing at `Interval`. I read `origin/main` at `c997c9e46f`.

**Errors and gaps in the brief.**
- `TorusPose` is not in `curve_face/pose.rs` on `origin/main`, nor anywhere but as a suffix (`PlaneTorusPose` and its siblings). I designed without it. If it lives on an unmerged branch, a pose about a core-circle point is the same idea as (b)'s reading, and worth a second look.
- `conic_residual_extremes`, `circle_residual_extremes`, `conic_arc_residual_range`, `circle_arc_residual_range` and `circle_residual_curvature_bound` have no caller outside `implicit.rs`, tests and the `lib.rs` re-export. U0 (`uncalled-rounding-doors-readers-and-the-door-gate-are-deleted`) names `conic_residual_extremes`, `circle_residual_extremes`, `conic_arc_residual_range`, `harmonic_curvature_bound` and `sample_rounding`. It does not name `circle_arc_residual_range`, `circle_residual_curvature_bound`, `arc_curvature_bound`, `torus_curvature_bound`, `scan_arc`, `ArcScan`, `arc_sample` or `ARC_RESIDUAL_SAMPLES`, which then have only tests. `conic_residual_harmonics` and `ResidualHarmonics` die with them. `chord_dip_charge` keeps one caller, `pcurve_cache.rs`.
- I did not check the site counts (twenty-five, eighty, thirty-five).

**Order hazard.** The jet's charge is load-bearing today. A unit that deletes charges "on well-conditioned formulas" must not take `conic_torus_jet` for one. Re-pose first, then delete.

**Formulas checked** (finite differences at 90 digits; `q` the point less the torus's centre, `w` its part square to the axis, `ρ = |w|`, `h` its height, `d = ρ − R`, `t̂ = â × w/ρ`, `q_s = d·w/ρ + h·â` the point less its foot on the core circle, `a` the conic's `speed_hi`).
- `G = d² + h² − r²` is `2r·res`. `G′ = 2 q_s·C′`. `G″ = 2|C′|² + 2 q_s·C″ − 2(R/ρ)(C′·t̂)²`.
- `|G‴| ≤ 4a² + 2a²(1 + g/ρ) + 2ga + 4Ra²/ρ + 4Ra³/ρ²`, `g = hypot(d, h)`. The largest ratio seen over 1 500 samples was 0.56. Over a cell read `g` from above and `ρ` from below by `a·w`.
- Distance form `δ = g − r`: `|δ″| ≤ a²/min(g, ρ) + a`. This is the bound the prototype used. `Taylor::over` asserts `N ≥ 3`, so it needs `N = 2`, or use `G` with the `G‴` bound at `N = 3` as `pair_section::gap` does.
- Rounding as measured: `G/2r` within 3 `u·|q|` at every aspect tried (`R/r` from 1.001 to 1e5). `G′` and `G″` are off by `u·|q|/r` relative to their natural scale: the normal's direction at a point moved by `u·|q|`. That is the pose's conditioning, not the formula's.
- The identity that replaces `c₀ − A₁ − A₂`: with `θ₋ = φ₁ + π`, `c₀ − A₁ − A₂ = res(θ₋) − A₂(1 + cos(2φ₁ − φ₂))`, exact.
- Why amplitudes are safe and `c₀ − A₁` is not: each coefficient is exact for a conic moved by about `u` of its size, but each by a different move. A sum of bounds tolerates that; a difference of two large coefficients does not.

**Assumed or not checked.**
- The distance at a point inherits the conic's own point rounding (`u·a` for a conic summed from a far centre: 493 `u·|q|` at `a = 500`, `R = 1`). I took that as the conic's stored form's debt (`a-conics-point-is-evaluated-from-its-far-centre-not-its-vertex`), not this question's.
- The walk takes a `Band`; the reach is read from a `Tol`. `geom_core::linalg::rigid_motion`'s `least_turn` passes `Some(tol.rounding_reach())`; whether the walk's callers hold a `Tol` I did not trace.
- The first-harmonic lane's consumers (`Graze`, `kappa`, `FirstHarmonic`) need the extremes and `A₁`; I checked that the point readings supply them, not each consumer.
- `certified_subdivision_touching` reads `bend_drift`, a third-order quantity. Its callers are in `curve_pair::pose`, not these doors, so (b) does not touch it; under a contract of "cell bounds" its door supplies that bound itself.
- (b)'s walk should decide on `δ`, as `culled` does. `res = δ·(g + r)/2r`, so a clear margin read in `res` overstates the distance outside the tube; that is what the frame's `r/2` cap is for today.
- The comparison of the reach rule with today's meter (same order) is arithmetic on the two formulas, not a run.

**Defects off the question.**
- `circle_torus::parallel_roots` forms `(contour² − offset² − radius²)/(2·radius·offset)` and takes its `acos`, charged `rounding/sin spread`. It is the same class: owed the half-angle form from products of length differences, and its vanishing sine is the tangent pose. It belongs on `site-rounding-charges-owed-a-re-posing`.
- `circle_torus::meridian` charges `rounding_charge(|C| + |c| + R)`, a world-origin term on a formula that differences first. It belongs with `rounding-pads-on-well-conditioned-formulas-are-deleted`, once someone confirms the difference is formed before anything is squared.
- `CircleSphereHarmonic::frame_error` is a measured rounding bound held at `f64`. The README's "a conic is the curve its stored numbers state" seems to retire it, but a design-fork branch on stored frames exists that I did not read.
- `conic_torus_jet`'s doc says every term is "no larger than `F`'s own scale there". That is true of the terms and silent on the cancellation; it goes with the function under (b).
- `curve_pair::pose::Level::jet_at` is the same class and has its row (`the-windows-level-jet-is-read-exact-where-its-rounding-grows-with-the-aspect`).

**A possible cut.**
1. The walk's contract: the door supplies a cell's bounds, each door at first wrapping what it reads today; `Terms` and `noise` leave `half_angle` as the doors below stop needing them.
2. The quadric doors: jets at the point on `window.rs`'s `local_taylor` pattern, extremes at their points.
3. The ladder's retirement (the `hone` row), after which `c₀` and `terms` leave `ConicHarmonics`.
4. The torus under (a) or (b).
5. The meter's reach, which must land with or before the unit that drops the root slack's `Rounded`.
