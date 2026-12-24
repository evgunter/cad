Review report, PR 10222

**Verdict: APPROVE-WITH-FIXES.** No wrong certificate found; the proof holds by enclosure. The fixes are rows for guards that nothing pins (all in the certifying direction), one over-refusal, and stale prose. Head 82b5fed178, tree restored, nothing written to GitHub.

## Findings

**MINOR 1 (claim 7). Six mutants of mine survive all twelve rows; each makes certifying easier, so the must-pass body cannot see them.** Sure, run (env-switched in one build).
- depth read off the *greatest* bend, not the least (`quadric.rs:271`): 12/12 green.
- rate on the edge read at the stretch's middle only, `turn·step` dropped (`quadric.rs:235-236`): green. A scratch row of mine (walls opening as a twist, `s·x·(y−½)`, 4 bands of depth at the stretch's ends) reads `Undecided` at head and `Parted` under the mutant: a wrong certificate no row catches.
- height's linear term dropped (`quadric.rs:234`): green.
- curvature not divided by `|∇ψ|·|Φ_w|²` (`quadric.rs:264`): green; every wall has unit chart speed.
- `smooth` asking the across-axis knots only (`quadric.rs:151`): green; my row with a crease along the edge's run catches it.
- across axis forced to `U` in `off` (`quadric.rs:254`): rows green and the body row green too (15 s, run). So no row reads a V side. Every row presents `Side::XLo` (`rows.rs:96`). My scratch rows on `YLo`, `XHi` and mixed pairs read as `XLo` does, so the code is right, only unpinned.
The body's table entries I re-ran (edge height, two ways) do go red.

**MINOR 2 (claim 2). The pair concedes two depths and two edge heights, one of each per face, against the chosen ψ.** Sure, run. The PR's own passing case (`the_depth_of_a_rate…`, share 0.999, slope toward) certifies two walls that cross each other 1.998 bands deep off the edge (b above a by `s²` at `x = 2s`, crossing back at `4s`). With both heights the bound between the faces is 4ε; the carrier arm concedes about ε + ε/4K. README says "one distance… conceded within ε" and the edge "separately"; whether that is per piece or per pair is a ruling, unsure. `SELF_INTERSECTION_END_DEPTH`'s doc (`injective.rs:477-481`) says "onto the other face's side": it is onto ψ's other side.

**MINOR 3 (claims 3, 6). `smooth` asks the whole surface's knots, not the cell's** (`quadric.rs:149-156`, `parted` :328). Sure, run: a crease at x = ½ refuses the cell x ≤ 0.1 `Never`, where the quadric alone parts it. So a refusal at once of pairs a depth could settle, including any wall with a structural double knot far from the seam. Not a regression (all refused before). Undisclosed as whole-surface, and no row filed. `NurbsBoxes::first_order_continuous_in` (`enclose.rs:2256`) already asks it per window.

**MINOR 4 (claims 3, 8). `spline_jet`'s doc over-promises** (`ssi.rs:4826`): "a partial with a jump at a knot of the rectangle is enclosed on both its sides". Sure, run: on a line or point lying on a knot only the upper span's across-across partial is read (1,820 misses in my sampler, all `duu`/`dvv`), as `NurbsBoxes::jet`'s own doc says. Harmless to the proof: `on_edge` reads continuous channels only. But the point-first reading takes its bend at such a point, so an edge on an interior C¹ knot line under `XHi`/`YHi` reads the far span there (wrong `Never` possible; unsure it is reachable).

**MINOR 5 (claim 8). Stale prose.** Sure, inspection. `EndRead::Parted` "some face's carrier" (`injective.rs:3014`); "refuses at once where the edge… has no analytic carrier on either face" (:22943); the comment at :23373; public `CertificateArm::SecondOrder` "no analytic carrier" (`clearance.rs:1975`); sibling row `two-spline-walls-tangent-along-a-non-planar-edge…md:32` "No second-order arm… the End arm never see such an edge". `common`'s "which point is found decides nothing" (`quadric.rs:299`): it decides refusing at once versus on budget (the PR's own row: WHOLE `Never`, (0.4, 1) `Undecided`).

**NOTE (claims 1, 4).** Not falsified. The proof uses neither the class nor the zero's truth: height, rate and bend are each enclosed, lines across stay in the rectangle, windows off the knot domain return `None`. Same cell against itself cannot read opposite signs. A seam call never reaches the arm (`ended`, :3091). By inspection, plus sides/poses/scales (1e-3, 1, 1e3) run.

**NOTE (claim 3).** `spline_jet` enclosed every sample over 2,400 windows: rational and polynomial, 1e3 off the origin, random frames, rectangles/lines/points, ends on knots. `Seat::along` encloses one orthonormal frame. I did not audit the net arithmetic to the ulp. The door has no row of its own in geom-brep.

**NOTE (claim 5).** Holds by inspection: the walk ends at its first finding, and only the two-spline `Never` branch changed. Cost: such a pair can now split to budget where it refused at once.

**NOTE (claim 6).** The mean and bisector are optimal for both the band and the depth at a point, so the point reading refuses nothing a different ψ would settle, apart from MINOR 3 and 4.

## Ratings
- Idiom and structure: 4. Small module, proof stated beside the code; a second separator type beside `Psi`.
- Test quality: 3. Rows are exact and two-posed, but six certifying mutants live, one side, unit speed.
- Honesty of docs and comments: 4. Module docs match the code; five stale sentences and one over-promise.

## Style
- ★ Q1 `Quadric::{value,rate,second,gradient_norm}` (`quadric.rs:181-215`) parallels `Psi`'s (`injective.rs:21002-21299`), and `off` parallels `curving` + `side_on`; the row planned `Psi::Quadric`. Likely.
- ★ Q2 `quadric.rs:268-273`: the strict sign rests on `curves_off`'s internals; `else Negative` would name a zero-straddling bend if PR 8634 changes that comparison. Likely.
- ★ Q3 the survivors above; class: every guard whose removal only widens `Parted`.
- Q1 `form` (`quadric.rs:133`) re-derives fundamental forms beside `geom-brep/shape_operator.rs`, "the one home". Likely.
- Q1 `smooth` beside `first_order_continuous_in` and `KnotVector::c1`. Sure.
- Q2 `depth_within`'s contract "already found to hold zero" (`order_two.rs:27`) is not met by this caller; harmless. Unsure.
- Q3 the Interval pin matches a Debug string (`self_intersection…rs:1130`). Unsure.
- Q6 split counts (295, 1,675) and timings rest on measurement with no pin; the row prints its receipt and asserts none. Likely.
- Q7 `between_splines`' tuple-packed parameters and the type-ascription shim (`injective.rs:3136`); `parted` reuses `Never` for "not read". Unsure.
- Q8 the half-closed row is retitled while its id still says "certifies a declared wedge-0 edge". Unsure.

Exercised: Q1 to Q8.

## Not checked
The body's fast/slow counts and the three-ε runs (default ε only here); the body row without the quadric; the carvetail fold at 1e-6; `embedgate` rows; `Presented`'s contract for spline cells (trusted); the whole-cell-rate mutant; topo's full fast set (only the quadric rows and the body row were run; no reds to compare with base).
