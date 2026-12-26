# Sketch solver spike: measurements
Evidence for DESIGN `[open.sketch-solver]`, and no recommendation. Each claim is marked
**M** (measured here), **S** (read in the source) or **N** (not checked). Raw output is in
`results/`. **own** is the hand-written solver of this crate (`src/own.rs`, about 340 lines with its diagnosis):
damped Gauss-Newton, whose step is the minimum-norm step at the rank a pivoted QR decides.

**Versions.** ezpz 0.2.29 (crates.io, 2026-08-05, MIT, publisher `adamchalmers`, owners include
`github:kittycad:crate-owners`, repository KittyCAD/ezpz, commit 915882cc in the tarball): Zoo's.
The unrelated tool is `ezpz` 0.0.1 alone (another publisher). `kcl-ezpz` (0.2.18, 2026-03-05) is the
same project under an earlier name. faer 0.24.4, libm 0.2.16, rustc 1.97.1.
**Box.** 4 cores shared with other lanes, load 4 to 18. Medians repeated within about 2×.
## 1. The two solvers on well-posed sketches
Sizes: rrect 24 variables, slot 12, bracket 22, chain (line-arc-line-arc-line) 16, triangle 6,
incircle (a circle tangent to three lines) 9, plate (rrect and 25 holes) 99. All square and
regular. Both solvers get the same constraints; one judge measures the residual (lengths, extent 50 to 160).

**Rough starts** (M): every variable moved uniformly by up to the given share of the *extent*.
Meant root / another root / none, of 200 (plate 40).

| | 5% ezpz | 5% own | 10% ezpz | 10% own | 20% ezpz | 20% own |
|---|---|---|---|---|---|---|
| rrect | 200/0/0 | 200/0/0 | 72/127/1 | 65/129/6 | 23/141/36 | 14/139/47 |
| slot | 200/0/0 | 200/0/0 | 189/11/0 | 189/11/0 | 80/120/0 | 76/124/0 |
| bracket | 200/0/0 | 200/0/0 | 165/35/0 | 163/36/1 | 92/103/5 | 82/110/8 |
| chain | 200/0/0 | 200/0/0 | 170/30/0 | 166/34/0 | 77/123/0 | 73/127/0 |
| triangle, incircle | all | all | all | all | all | all |
| plate | 24/16/0 | 24/16/0 | 3/37/0 | 2/38/0 | 0/40/0 | 0/40/0 |

The other roots are real solutions: a tangency said as "radius ⟂ line" admits the arc on either side,
and 10% of rrect's extent is its whole corner radius. Section 6 has pictures.

| | ezpz default | ezpz tight¹ | own to 1e-9 | own to the floor |
|---|---|---|---|---|
| worst residual (M) | 1e-8 (its target; **misses 1e-9**) | 2e-14 | 1e-9 | 3e-14 |
| iterations at 5%, median (M) | 3 to 4 | 4 to 200 | 3 to 5 | 4 to 5 |
| iterations, exact start, one dimension ×0.7 to 1.3 (M) | 1 to 4 | | 1 to 4 | 1 to 6 |

¹ tolerance 0, step 1e-15, 200 iterations: chain then never stops by itself. Own polishing of ezpz's
answers reaches 1e-14 or better in 2 to 4 steps (M).

**Time** (M), µs, median, with ezpz's residual re-judged. own is dense and unoptimised.

| | rrect | slot | bracket | chain | triangle | incircle | plate |
|---|---|---|---|---|---|---|---|
| ezpz, rough 10% | 165 | 38 | 48 | 69 | 14 | 24 | **323** |
| own to 1e-9, rough 10% | 159 | 31 | 111 | 60 | 8 | 17 | **8100** |
| ezpz, one dimension ×1.1 | 48 | 22 | 36 | 29 | 12 | 20 | 126 |
| own to 1e-9, ×1.1 | 34 | 8 | 26 | 26 | 8 | 17 | 1450 |

**A dimension in steps** (M). Started from the last answer or always from the first, both solvers keep the
meant root up to the true end of the family (triangle base 75 = 40 + 35; rrect r = 30 = h/2), and then
say none. On the last step before that end ezpz gives none in 3 of the sweeps where own converges. Flips: chain's
angle from a fixed start at 1.0 flips at 2.58 rad in both; bracket's fillet radius past 45, where an
edge has shrunk to nothing, flips ezpz from 46 and stops own when each start is the last answer.
## 2. Ill-posed variants of triangle, slot, rrect, chain (M)
| Variant | ezpz | own |
|---|---|---|
| under (one dimension dropped) | solves; `solve_analysis` lists the free **variables**, correct in all 4 | solves; the same list, and the count (rank) |
| over, agreeing | solves; **says nothing** of redundancy | solves; names a dependent set of 4 to 7 constraints |
| contradictory by 5% | `converged: true` at a least-squares compromise, 22 to 34 iterations; `unsatisfied` lists every constraint missed by over 1e-4: 4, 6, 8, 7 of them | "stationary" in 1 to 3 iterations; names 4, 6, 14, 7 there, and **4, 4, 4, 7** if asked at the old solution |
| triangle, c = a + b | solves to 7e-9, position off by 7e-4; no word of it | solves to 7e-15, off by 7e-7, 21 iterations; rank 5 of 6 at the exact point, 6 in general |
| slot, length 0 | solves to 5e-9; warns "degenerate" | **fails** (5e-2 after 100 iterations) |
| rrect, r = h/2 | at the exact point "satisfied" with 5 warnings, width unenforced; diverges from a rough start | **fails** (its derivative there is NaN) |
| triangle drawn flat | stays flat, `converged: true`, 3 unsatisfied | stays flat, "stationary", rank 5 of 6 |

- rrect at r = h/2 is badly posed as given: its width is dimensioned from an edge that has no length.
- **Tangency said as "line tangent to circle, with the end on the circle" is singular at every solution**:
  distance to the line ≤ distance to the point, with equality at the solution. Rank 14 of 18 for chain. ezpz then
  is off by 5e-4 at residual 5e-9, own takes 27 iterations, and no certificate is possible (section 4).
  ezpz's tangent constraint takes a circle with a radius variable, so it invites this for a line that ends on its arc.
- ezpz gives the ids of constraints but no dependency between them, and has no "conflicting set" (S).
- Matching on the constraint graph alone found full rank in all of these: it sees neither
  the redundancy nor the contradiction as located, only the surplus or shortage of equations (M).

**Redundancy** (M): every constraint said 2 and 4 times. ezpz moves by at most 2e-8 and takes 0 to 2 more
iterations; own by at most 1e-14 and none more.

**Scale** (M): ezpz's constants are absolute (1e-8 residual, 1e-4 "satisfied", 1e-4 "degenerate", S).
At extents near 1e-4 (the sketches ×1e-6) it returns the rough start as satisfied, 20 of 20. At ×1e-5, 0 to 19
of 20 are right; from ×1e-4 up all are, to 2e-6 relative or better. own was right at every scale, but its own
1e-9 test is absolute too and rejects some at ×1e6.
## 3. Determinism, scalar, build
| | ezpz 0.2.29 | own |
|---|---|---|
| Two runs (M) | bit-identical | bit-identical |
| Constraints shuffled (M) | differ, by up to 3e-14 (1 of 350 identical) | differ, by up to 1e-14 |
| Variables renumbered (M) | differ | mostly identical (277 of 350; plate never) |
| native x86-64, valgrind's CPU, wasm32 in node (M) | **bit-identical** on all 7 sketches × 20 starts | bit-identical |
| Transcendentals (S) | `libm` crate; std only for `sqrt` | the same |
| Hash maps (S) | a `HashSet` of priorities, sorted before use; `HashMap` only in the text parser | none |
| Threads, clock, randomness (S) | none (a `Mutex` round warnings; no rayon) | none |
| CPU detection (S) | faer's `pulp`/`gemm` choose code by CPU, with fused multiply-add. Not seen to matter at ≤ 99 variables; larger, or its dense analysis, N | none |
| Rejected steps (S) | undone by subtraction, so not exactly | keeps the old point |
| Scalar | `f64` throughout, constraints included (S): generic only by rewriting | equations generic over `f64`, interval and dual; the search is `f64` |
| Licences (M, crate metadata) | MIT; all dependencies MIT, Apache-2.0, Zlib, BSD-2, Unlicense or Unicode-3.0. **No copyleft** | none |
| Dependencies (M) | 51 crates with itself, 46 s (wasm) and 81 s to build | `libm` |
| wasm32-unknown-unknown (M) | builds; 570 kB with this crate; no imports | builds |

`src/constraints.rs` of ezpz has the doc comments of `Vertical` and `Horizontal` swapped; the code is right (S).
No licence file is in the tarball, only the field (S).

**Vocabulary** (S). ezpz has: distance, horizontal/vertical distance, horizontal, vertical, fixed, scalar equal,
coincident, circle radius, arc radius, arc, equal length, midpoint, point-line distance (signed; also horizontal and
vertical), symmetric about a line, point on arc, arc length, arc angle, angle of two lines or three points (so parallel,
perpendicular), line-circle and circle-circle tangent. Side of a tangency is given or read from the draw.
It lacks: ellipse and spline, anything tangent to an arc as such (own radius variable needed), point on circle and on
line except as a distance, equal angle, equal radius of arcs except as equal lengths, collinear, and inequalities.
The angle of two lines accepts the direction reversed too. Priorities and weights exist and were not tried (N).
## 4. The certificate: Krawczyk about the solution (M)
Hand-made outward-rounded intervals. Largest cube half-width at which `K(X) ⊂ int X`:

| rrect (100) | slot (72) | bracket (80) | chain (88) | triangle (50) | incircle (50) | plate (160) |
|---|---|---|---|---|---|---|
| 0.12 | 0.19 | 0.25 | 0.088 | 1.1 | 0.41 | 0.09 |

It succeeds down to about 1e-12 about own's answer, and to about 5e-9 about ezpz's default answer.
One test costs 9 to 140 µs, plate 3 ms. Hansen-Sengupta: N.

- **Over, agreeing:** not square. With one dependent equation left out it certifies over the same range, and the one left out is
  only *enclosed*, in ±2e-13 to ±2e-12: it is never proved to be zero. Which one to leave out is a choice.
- **Under:** with one variable held (pivoting chose it) it certifies over the same range or more.
- **Near degenerate:** triangle with base 75 − δ: largest half-width 0.35·√δ, smallest 3e-13/√δ, so they
  meet near δ = 1e-12. At δ = 0, for the tangent-as-distance chain, slot at 0 and rrect at h/2: never.
- **One box holding both the old and new solution** (W2 as written), grown to fit: works for a change of one
  dimension of up to 0.15% to 3% (plate, rrect), 0.5% to 1.4% (chain), 1.1% to 10% (slot, bracket), 6% to 21% (triangle, incircle).
## 5. Later questions, 1 and 2
**What is left after exact elimination** (M). Unknowns, and the largest strongly coupled block (at a general point):

| | rrect | slot | bracket | chain | triangle | incircle | plate | chain, tangent as distance |
|---|---|---|---|---|---|---|---|---|
| nothing eliminated | 24, 20 | 12, 4 | 22, 4 | 16, 4 | 6, 2 | 9, 3 | 99, 20 | 18, 4 |
| equations linear as written | 18, 16 | 9, 4 | 12, 4 | 13, 4 | 3, 2 | 6, 3 | 28, 16 | 13, 4 |
| and those that become linear² | **0** | 8, 4 | **0** | **0** | 2, 2 | 4, 2 | **0** | 4, 3 |

² once a line's direction is known, length, tangency, distance and angle on it are linear, up to a sign taken
from the meant solution. Where 0 are left the closed form is right to 4e-14. So the *signs* are then the whole choice of root.

**Following the path with proof** (M). Each piece is a Krawczyk test over a time interval on a box carried
along the tangent; its end is enclosed and must lie in the next box. One dimension edited (plate: width and height):

| pieces, ms | rrect | slot | bracket | chain | triangle | incircle | plate |
|---|---|---|---|---|---|---|---|
| ×1.01 | 1, 1.3 | 1, 0.6 | 1, 0.6 | 1, 0.5 | 1, 0.04 | 1, 0.1 | 1, 2.4 |
| ×1.5 | 8, 27 | 4, 6 | 4, 5 | 15, 17 | 4, 0.4 | 4, 1.3 | 14, 82 |
| ×3 (or ÷3) | 21, 70 | 12, 19 | 11, 15 | 18, 20 (÷3) | 10, 1 (÷3) | 10, 3 (÷3) | 41, 240 |
| one box: 1.01 / more | no / no | yes / no | yes / no | no / no | yes / no | yes / no | no / no |

- **All dimensions at once**, at random: ±1% takes 1 piece everywhere; one box did for all of triangle, incircle, slot and bracket, 73 of 300
  chain, 32 of 300 rrect, 9 of 200 plate. ±50% takes 4 to 13 pieces (median), ×/÷3 7 to 27; one box: 0 of the 4000 (seven sketches).
- **The piece count is a property of the arithmetic.** With coordinates taken as independent intervals, the same edits took up to
  32 times more pieces (rrect ×1.5: 176; plate ×3: 1329). Values linear in time are what cut it.
- Plain Newton takes 5 to 210 µs on the same edits. The full system was followed, not the eliminated one (N).
## 6. Later questions, 3 and 4: walls, and Newton against the proved path (M)
Cases are 300 for each sketch and size (plate 200). *Meant* is the closed-form solution with the original handedness.
Four sketches were **added to provoke walls**, since the dimensions they allow are not a convex set: arm (two links to a point given by x and y), ssa (a
triangle by an angle, a side and the side opposite), quad (four sides and an angle), jog (two level runs and a riser with a fillet at each
end). *Newton elsewhere*: of the paths that arrive, how many Newton takes to another root / to none.

| Dimension edits | cases | path: meant | other | **wall** | Newton elsewhere | own | ezpz |
|---|---|---|---|---|---|---|---|
| ±1%, ±50%, 11 sketches | 6400 | 6400 | 0 | **0** | 0/0 | 0/0 | 0/0 |
| ×/÷3, 11 sketches | 3200 | 3197 | 0 | **3** (ssa) | 9/0 (chain) | 9/0 | 8/0 |
| ±50% and x, y may change sign: arm | 300 | 192 | 0 | **108** | 41/0 | 0/0 | 41/0 |
| ±50% and the rise may change sign: jog | 300 | 138 | 0 | **162** | 0/0 | 0/0 | 0/0 |

| Rough draws, misfit to zero | cases | path: meant | **other** | **wall** | Newton elsewhere | own | ezpz |
|---|---|---|---|---|---|---|---|
| triangle, incircle, arm, ssa, quad; 2 to 20% | 6000 | 6000 | 0 | 0 | 0/0 | 0/0 | 0/0 |
| the 6 with arcs, 2% | 1700 | 1700 | 0 | 0 | 0/0 | 0/0 | 0/0 |
| 5% | 1700 | 1545 | 154 | 1 | 26/15 | 2/6 | 11/8 |
| 10% | 1700 | 977 | 708 | 15 | 71/76 | 13/43 | 68/35 |
| 20% | 1700 | 406 | 1174 | 120 | 162/195 | 29/102 | 204/113 |
| arcs drawn as by a tool³, 5% | 1700 | 1638 | 62 | 0 | 4/3 | 0/1 | 3/1 |
| 10% | 1700 | 1176 | 519 | 5 | 49/63 | 8/37 | 33/44 |
| 20% (without plate) | 1500 | 566 | 873 | 61 | 110/116 | 15/70 | 84/98 |

³ the ends are off, but the centre is equidistant from them on its meant side of the chord.

**By eye** (`results/*.png`; start, where the path stops, meant, own's answer):

- **ssa, 2 of the 3 walls:** the move passes through dimensions with no triangle (at a right angle), though both ends are plain
  triangles of the same shape. The meant one is obvious, and Newton, own and ezpz all jump to it.
- **jog, side changed:** the rise goes from up to down. The path stops where the riser between the fillets has no length. A person would mean the mirrored jog;
  all three solvers return another root in every one of the 162; the one drawn is a crossed figure with the old fillets.
- **arm, side changed:** the tip passes through a disc it cannot reach. At these walls Newton found the meant one in 3, own in 10, ezpz in 0 of 108. Which elbow is "meant" after a half turn is arguable.
- **Rough draws that end elsewhere are far commoner than walls.** In 4 chain, 2 bracket and 4 jog cases the draw is mostly one that I would read as the meant shape,
  with an arc's centre on the wrong side; the proved path arrives, with proof, at a figure with a cusp, and own ends there too in 9 of the 10.
- **bracket, 2 walls at 10%:** the draw had an edge of almost no length, or a leg drawn inside out; the path stops at once.
- det J has the opposite sign at start and meant solution in 97 of the 202 rough-draw walls: there *no* path without a wall exists. In the others another path may have none.

**Read with this:** walls are stops at a piece below 1e-12 or 5000 pieces; 4 of them stopped with J not yet near singular, and may be the stepper's. An
earlier limit of 1e-7 called a dozen or so good paths walls. The 0 walls in row one
are for families whose allowed dimensions are convex, or nearly, sampled away from their ends (5% margins). How often real edits leave such a family is N.
The path depends on how the equations are written (the misfit is per equation) and on moving all dimensions at once: other schedules N.
## Not reached
Path following on the eliminated system; Hansen-Sengupta; the repo's own `interval-transcendentals`; ezpz above 99 variables and its priorities and
weights; ezpz's behaviour under a real drag; plate drawn as by a tool at 20% (cut off by time); arc length, symmetric and equal-angle sketches; real users' draws and edits: every start here is synthetic noise.

**Run:** `cargo run --release --bin sketch-solver-spike -- <check|rough|redim|sweep|variants|redundant|bits|time|kraw|hull|scale>`;
`--bin follow -- <elim|single|edits|rough|drawn> [sketch] [row] [cases]`; `node run-wasm.mjs <wasm>`; `python3 draw.py`.
