# Review of PR 10371 (`onecopy/walk-touch-spread`) at `d16c60b0382`, against `108c4161cf1`

## Verdict: APPROVE-WITH-FIXES

The bound and the new curvature reading are both sound: I derived the first, and could break neither by fuzzing. One fix is owed before merge (MAJOR 1): the hold now refuses wide crossings on a spline that nearly stops but keeps a small *positive* proved speed floor. That is the same hazard the PR cured for a floor of zero, the body does not list it, and a six-line change cures it.

No other review of this PR, and no other session's branch or notes about it, was read.

**The gate.** Hosted CI at this head ran nothing: every suite job is `skipped`, and `gate ok` is green over skipped jobs (`gh api .../commits/d16c60b0382/check-runs`). So the verdict rests on the author's local runs as the body describes them, which I did not repeat.

## What became of each claim

1. **The bound is right: held.**
   - Derived independently, constants included. The convexity step is the first-order condition at a minimiser over a rectangle that holds 0, so it holds at a span's end and at a box side. `w·J₀x ≤ σ_w·|J₀x|` holds because `J₀x` lies in the plane of `u` and `v`. Where `y = 0` the claim is `μ|x| ≤ 0`, so the division loses nothing.
   - Checked numerically outside the repo: 23,240 random pairs of arc-length circles and lines in 3D, with clipped boxes, a projected Gauss-Newton minimiser from 11 starts. No violation; the worst ratio of true `|x|` to the bound was 0.9998.
2. **One reading to two: held.**
   - The "within `e`" premise can be weakened. If each reading lies in the other's box (they are within about `2e − z/2`), both box minimisers have equal gaps and the bound places them together. Readings further apart than that are two stretches, which is the stretch rule's question.
   - Probe through `meet`: 1,500 shallow crossings, four spans each, both operand orders, gaps up to 0.9 zeros, ε = 1e-6 and 1e-9. Of 9,594 answered readings, no two `Undecided` readings of one meeting lay more than 0.914 zeros apart.
   - Not settled: a reading snapped to a span's end against an interior reading of the same meeting from the adjacent span. I did not construct one.
3. **The code computes that bound: held, by reading.** `Along::beside` (`polish.rs:214`) is the formula with `ρ = 2e`, and `placed` holds `2r`. Charging nothing for rounding matches `[simple.conditioned]`. But see MINOR 3 on its second sentence.
4. **`SpeedNear` is a true bound: held.**
   - Fuzz of `Read::curvature_near` against sampled true curvature: 5,000 random splines of degree 2 to 4, up to five spans, simple, multiple and crease knots, 40% rational (weights 0.2 to 5), slow spots and turn-backs, `u` on and beside knots and ends, reaches 1e-9 to 0.3, all three `Arcs`. Of 13,711 finite bounds read by `SpeedNear`, none was below the truth.
   - A zero or near-zero speed at `u` is not proved (NOTE 3 has the one degenerate exception).
   - Its four readers: a bound too small would let `crosses` call a touch a crossing, let `window` prune a meeting, hand `angle_past_turning` a wrong tangent, and let `placed` answer off the band. None was seen.
5. **`C′` is continuous across every knot not reported as a crease: held, by reading.** A crease is an interior run of multiplicity at least the degree (`knots.rs:588`); below that the basis is C¹, and a rational spline is too while its weights are positive. I did not check that the constructor refuses a non-positive weight.
6. **Holding only the walk's `Undecided` meetings is enough: held as ruled; the row's numbers are instances and not a ceiling.**
   - My probe found two proved `Crossing` readings of one meeting 5.99 zeros apart, limited only by the offsets I chose. The exposure is `z/sin φ` wherever curvature is small. The row's 2.04 zeros is one test's figure.
   - I did not retake the row's count over 1,447 pairs.
7. **The plane hold can fire on a true pose: held at `Interval` only.** Mutant B (hold removed) turns the pin red. I found no `f64` pose that fires it. "Refuses nothing it should answer" is not settled: the arm is reached only where both curves are nearly tangent to each other's planes (my wide-angle attempts on a thin ellipse's flat side all read `Pose::Generic`), so I could not exercise it broadly.
8. **The outcomes that moved are those listed: broken.** MAJOR 1 is an unlisted one.
   - On the crease: tier 3 refuses any edge whose `Nurbs` carrier holds a crease anywhere (`topo/src/validate.rs:8833`, `CreasedCurve`), the loft cuts walls at creases (`sweep/src/loft.rs:1138`), and an import splits there. So no edge of a finished body can reach it. I did not build bodies through the public doors, for that reason.
   - No one cheap bound is missing for the crease. One is missing for the small floor.
9. **Each pin goes red for the reason named: held, and the first pin is worth its place.** Mutants on this head:

   | mutant | red |
   |---|---|
   | A: walk's hold removed | the escalation pin, the cross-plane touch pin, the crease pin |
   | B: plane hold removed | the plane pin |
   | C: `SpeedNear` removed | the cusp pin, the crease-window unit test |
   | D: plain derivative for a one-sided window | the crease-window unit test |
   | J: hold `4r` instead of `2r` | **the first pin**, and the plane pin |
   | E: no doubling | the plane pin only |
   | F: gap term `G·K/μ` dropped | nothing |
   | G: turn term `K·ρ/√2` dropped | nothing |

   So the first pin does go red when the hold is too strict. See MINOR 2 for F and G.
10. **The decision log: one case is not right, by reading.** See MINOR 4.

## MAJOR

1. **A wide crossing on a spline with a small positive speed floor now refuses. Demonstrated.** `walk.rs:258-268`.
   - `curvature_near` reads `SpeedNear` only where the floor is not proved positive. A floor that is proved but small gives `K = A/lo²` over the whole run, which is no better than none.
   - Probe: the body's own cusped cubic with its third control point moved to `(η, 1)`, crossed at `t = 0.2` at the pin's wide angle.

     | η | proved floor | ε = 1e-6 | ε = 1e-9 |
     |---|---|---|---|
     | 0 (a true cusp) | 0 | Crossing | Crossing |
     | 3e-2 | 5.8e-3 | refuses, `TouchSpread` | Crossing |
     | 1e-2 | 8.7e-4 | refuses | Undecided, answered |
     | 3e-3 | 1.4e-4 | refuses | refuses |
     | 3e-4 | 9.9e-6 | refuses | refuses |

   - With the walk's hold removed (mutant A) every refusing row is answered as `Undecided`, which is what the base did. So these are right answers lost by this PR, on a smoother curve than the cusp it answers.
   - **The cure, tried:** read both bounds and keep the smaller where the floor is proved. Every row above then reads `Crossing` in both orders, and `placed_rows`, `kind_rows`, `truth_rows` and `walk::tests` stay green (38 passed).
   - The body's "Outcomes that moved" and `work/onecopy/a-touch-point-…md` ("Without it the hold refused wide crossings on any spline that nearly stops somewhere") should say what is true after the fix.

## MINOR

1. **The crease row overstates its reach. Read.** `work/onecopy/a-crossing-at-a-splines-crease-refuses-on-its-spread.md` names "a polyline, or an import with full knots at its corners" as the shape that reaches it. No finished body's edge can hold such a carrier (claim 8). The row should say which callers of `meet` pass a creased carrier at all, or its priority should fall.
2. **Neither curvature term of the bound is pinned. Demonstrated.** Mutants F and G leave all 40 tests green, the grid test included (`placed_rows.rs:228`), though the body's table says it "checks the bound itself". My own fuzz found no case that needs either term while the full divisor is positive, so I cannot say a term is necessary, only that nothing would notice its loss.
3. **`beside` and `curvature_near` divide by a quantity that can vanish before its sign is decided. Read.** `polish.rs:225` (`/ least`), `walk.rs:276` (`reach / half`). `[simple.conditioned]` says such a quantity is "a pose decided before anything divides by it". Parallel tangents give a NaN or `−∞` margin, and the result is then an escalation or a refusal by accident of float arithmetic. The divisor multiplied through by `μ` needs no division.
4. **`SpeedFloor`'s undecided reading is always superseded, and the outcome can rest on it. Read.** `walk.rs:258`. At `Interval`, with a floor that straddles zero and `SpeedNear` definitely negative, the whole carrier's bound `[x, +∞]` is returned, `Placed` reads definitely negative, and the pair refuses as `Unsettled::Meter` with no escalation in the log. A narrower box could have proved the floor. The `why` ("the speed at the parameter is read next") covers only the case where the next reading answers.

## NOTE

1. **Two operand orders report points on two carriers.** `curve_pair.rs:580-581`. They differ by the gap as well as by `r₁ + r₂`, so two held readings can be up to about 1.4 zeros apart in space. The older section says so for coplanar touches (`pose.rs:386`); the new "Two readings" paragraph (`pose.rs:437`) reads as if the points themselves were within the zero. Read, not produced: my probe's worst was 0.914.
2. **Hosted CI ran no suite on this head** (above).
3. **A spline span collapsed to a point reads a curvature bound of 0** from `SpeedNear` (speed about 1e-17, `A = 0`). Demonstrated in the fuzz, on carriers that are invalid anyway. The bound covers a stretch of no length, so nothing rests on it.
4. `eta = 0.1` at ε = 1e-6 in the MAJOR's probe refuses as `Exhausted` with and without the hold. Not this PR's.

## Ratings

- **Idiom and structure: 4.** `beside` sits with `Along`, and `placed` is one function for both holds. The floor-or-near choice in `curvature_near` is an either-or where a minimum was wanted.
- **Test quality: 3.** Seven of eight pins go red for the stated reason, and the first for a stricter hold. But the bound's two curvature terms and the positive-floor case are unpinned.
- **Honesty of docs and comments: 4.** The proof is right and the limits are named. The moved-outcomes list misses one, and the crease row's reach is overstated.

## Deviations from the rulings

- **Disclosed:** the crease loss, filed as a P2 row as the ruling allows; the plane hold shown to fire at `Interval` with widened inputs only; crossings at a proved angle left to a row; the row's `m₋` premise corrected.
- **Not disclosed:** MAJOR 1. Also that the hold's refusals are logged under a row whose words are about a touch (Style 2).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `walk.rs`, `polish.rs`, and the touched sections of `pose.rs` and `curve_pair.rs`.

**Matter most: 1, 2, 3.**

1. **Two `curvature_near`s for one question (Q1).** `pose.rs:1458` reads a conic's curvature over the angles near a parameter. `walk.rs:251` reads the whole conic's `a/b²` for the same carrier, and the plane hold (`curve_pair.rs:562`) goes through the second for a pose the first just read. On a thin ellipse the two differ by the cube of the aspect ratio. Probably one of several: `window` and `crosses` on conic carriers read the loose one too. *likely*
2. **`EdgePairPose::TouchSpread`'s words are "The points a touch may lie at are one"** (`pose.rs:910`), and it now refuses crossings: an undecided wide crossing, a crossing at a crease, the MAJOR's cases. A user is told about a touch that is not there. *sure*
3. **`spread_held(None)` refuses on a meter with no measurement (Q7).** `pose.rs:3090`. "No bound exists" and "the bound is past the band" are one `Unsettled::Meter` on one row, so a reader cannot tell a crease from a wide spread. *likely*
4. **`two` does two jobs in `placed`.** `walk.rs:689-690, 701`: the box `ρ = 2e` and the doubling `2r` share one binding. `kind.rs:92` (`arc_level`) spells `2e` again for another purpose. Three spellings of one value with no shared name. *sure*
5. **`placed` lives in `walk.rs` and is called for a closed-form pose** (`curve_pair.rs:562`), because `Read` is private there. The core sits inside one of its two users. *likely*
6. **The proof in `pose.rs:402-455` is about 55 lines for 12 lines of code (Q2).** Its premises are met by the code, except "two readings within `e`", which nothing enforces and which claim 2 shows is weaker than needed. *sure* on the fact, *unsure* whether it matters.
7. **`docs/predicate-dimension-audit.md` has no row for `TouchSpread`**, the row both holds decide on. The PR adds rows for `Placed`, `SpeedFloor` and `SpeedNear` beside the gap. The omission predates this PR and is widened by it. *sure*
8. **`curvature_near`'s doc is now longer than its body**, and its first paragraph ("the whole carrier's, since `u` need not lie on the span") describes only the first branch. *likely*
9. **The grid test's name promises more than it asserts (Q3).** It checks the larger of `|α|` and `|β|`, not `|x|`, and skips every pair where the divisor is not positive, which is where the curvature terms act. *sure*
10. **`a_window_held_at_a_crease…` asserts `bound < 10 × truth`**, an upper limit with no stated reason for 10. It would go red on a sound but looser bound. *unsure*
11. **The module doc of `placed_rows.rs` says the meetings "read as before"**, which is true of none of the refusing pins. *likely*
12. **`walk.rs`'s module doc gained "What is answered is held"** but its earlier sentence that a creased or floorless spline "bounds no finite curvature" (`walk.rs:42`) is now only half true: a floorless one does, by `SpeedNear`. *likely* (Q4: the text went stale, the code is right.)
13. **The crease row's cure is unscheduled beyond the row itself (Q6)**, which is enough; the proved-crossing row gives a way to retake its measurement, which is good practice and worth keeping. *sure*

Nothing was pushed or posted. The working tree is clean at `d16c60b0382`; my probe sources are kept outside the repo in this session's scratchpad (`probe_rows.rs`, `probe.rs`, `py/bound3.py`, `mut/run.py`).
