# Review of PR 11714: a cone cut in a hyperbola reads back

Head `d5dbd13af`, against its merge base `d08eb4fd7`. One full review.

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The speed bound held under every
attack, no wrong body came back or passed because of this PR, and no outcome in
my draw is worse than on main. Two MINORs: `cut_to` can move an end by any
distance where the curve's speed is zero, and the row on what stays exempt
leaves out most of it.

The verdict rests on the author's local runs, as the body states them, and on
the probes here. **CI's test gate has not run on this draft**, and its one check, "merge ref", is
red: the branch conflicts with main now, in `.config/nextest.toml` and the row
that it closes. I did not run the
suites again, except the new file `conic_cut_cones_read_back`.

## Your questions

**1. Is the bound never low?** I found no case. (Demonstrated and read; sure.)
- *Read:* the numbers are included exactly, each step is outward at `Interval`,
  a denominator that reaches zero gives no finite bound and so `None`, and
  `sup_between` takes every span that the stretch touches, both beside a knot.
- *Drawn:* about 50,000 nets, 33,000 of them on the PR's exact code in the two
  long runs. Degree 1 to 12, weights over up to 150 orders, repeated knots,
  knots one float apart, knots at 1e9, points up to 1e8 from the origin. Ends
  were on a knot, one float off it, and inside. None low; the tightest reads
  1.0000000000000002 of the speed. About a third have no finite bound, which
  claims nothing.
- A periodic curve is polynomial, so it has no weights to spread. It is read at
  its scalar, as the type says. Read only, not drawn.

**2. Can a wrong body import, or pass tier 3?**
- *The reading:* about 37,000 random spline edges, rational and plain, with the
  point 0 to 1000 ε beside them, at the three ε. Curves that come back near the
  point are among them, but I did not aim for them. No edge within ε read as
  clear, and none past ε read as on.
- What passes is what does not settle: see MINOR 2. Import refuses that case.
- *Whole bodies:* in every plain file that came back with the same cells, each
  vertex and edge lies within ε of the native one (0.82 ε at most).
- Not tried: a wrap edge aimed at each carrier kind in turn, and an edge tangent
  beside a pole on a whole body. The draw read each file a second time with
  its seams taken out, so wrap edges landed as they came.

**3. The volumes outside the pads.** **They are right to within ε, and main reads
the same ones the same way.** (Demonstrated; sure.)
- The cut passes the apex at a distance d under ε. The native body then has a
  volume in closed form, so its pad is zero, and import puts the edge on the
  apex. The edge moves by up to d, and the volume by about 0.222 · d · r · h.
- I saw 158 such readings, over the runs at 1e-9 and 1e-6. The largest d is
  0.33 ε, the farthest edge measured 0.20 ε, and the largest volume 0.022 ε over
  the body's area. DESIGN `[tolerance.boundary]` asks for a body
  within ε, and this is one.
- Against the exact volume, the native body is right to rounding and the
  imported one is off by the amount above.

**4. `cut_to`.** Topo's callers get the same function (the same expressions, moved).
Import's use is right on a regular curve. MINOR 1 is where it is not.

**5. `RationalUnderASide`.** Silent at rest: tier 3 reports nothing for a pole or a
side in this state (`validate.rs`, `None => {}`). It is said in the
not-yet-checked list there and in the RESTFRONT row, which is where it should
be. Import's singularity pass reads spheres and cones alone, so it never meets
it. (Read; sure.)

**6. My own draw.** Each case built, written and read back on both trees with one
seed, at the three ε. Plain files; "refused" is the import.

| ε | came back on both | refused on main, back here | refused on both | did not build on either | worse here |
|---|---|---|---|---|---|
| 1e-9 | 129 | 85 | 11 | 37 | 0 |
| 1e-6 | 480 | 132 | 27 | 136 | 0 |
| 1.37e-12 | 19 | 15 | 8 | 14 | 0 |

- The families: a cone cut by a plane near its apex and anywhere, by a rod, a
  ball, a torus and a lofted (spline) wall; a ball cut by a rod near its pole.
  Whether a case builds was the same on both trees every time.
- **Thin at 1.37e-12:** one ball, one rod, and no torus or pole finished there.
  At 1e-9 the torus has 6 and the pole 19, of which 17 do not build.
- **A cone cut by a lofted wall mostly still refuses**, 32 of the 45 that build,
  the same on main ("winding ... cannot state"). That looks like the marched
  edges of PR 11562. Likely; not traced.
- Four bodies at 1e-6 (a cone less a ball, a cone less a torus) build and
  are refused at rest from their own file, on main as here: "two parts can be
  neither examined nor cleared". No row that I know of; see NOTE 3.

**7. Time.** Nothing measurable. An n-sided bar pointed by a cone, n hyperbolas on one
face; at rest again on fresh curves, best of 7, two runs each, quiet machine:

| n | edges | main | here |
|---|---|---|---|
| 6 | 20 | 18.6, 18.9 ms | 18.4, 18.7 ms |
| 24 | 74 | 33.6, 35.0 ms | 35.2, 36.5 ms |
| 48 | 146 | 64.1, 66.0 ms | 66.0, 68.9 ms |

**8. Simplicity, and the two rows.** The shape is good: one bound, one cutter, two
gates gone. On main 10 of the 12 new rows fail and those two pass, as the author
says. `a_cone_cut_in_a_parabola_reads_back_with_its_apex_cut_away` is not owed:
the knot row already reads the same cut back in two poses.
`a_frustum_cut_parallel_to_a_generator_reads_back` is the one row on a frustum
cut in a parabola, and at half a second I would keep it.

## MAJOR

None.

## MINOR

**1. `cut_to` moves an end to a knot any distance away where the speed there is
zero.** `crates/geom/src/curves/nurbs.rs:2491`. Demonstrated at the function; sure.
- "A rounding off a knot" is read as `speed · |near − value| ≤ rounding`, with the
  speed at the end alone. At a cusp that is zero for every knot.
- Witness: `(1 + (t−0.4)², (t−0.4)³)` on `[0, 1]`, cut to `(0.4, 1)`. It answers the
  whole curve from 0, and the start moves 0.17 m.
- Topo's callers cut exact conics, whose speed is never zero, so they are safe. The
  move makes it a public door on any spline, and import calls it on every spline
  that is not a wall's own iso (`crates/step-import/src/build.rs:3801`). I found no
  file that reaches it, and `read_back` runs after the cut and may refuse it.
- The doc says that the two "are then one point of the curve". Measuring the
  distance between the two points would make that so.

**2. The row on what stays exempt leaves out the widest case.**
`work/restfront/a-sampled-edge-the-chart-singularity-reading-cannot-settle-is-exempt.md`,
"What is left". Demonstrated; sure.
- It says that a pole or apex is read against a rational spline edge "as against
  any other", and lists a slow conic and the collapsed side.
- A rational spline with widely spread weights also spends its budget, and tier 3
  then passes the face without a word, even with the edge through the apex.
  Main passed all of these, so nothing is worse.

| weights spread over | read | budget spent | spent with the change below |
|---|---|---|---|
| equal | 4821 | 0 | 0 of 6264 |
| 1e2 | 2321 | 20 | 0 of 3040 |
| 1e6 | 1278 | 1084 | 240 of 3061 |
| 1e12 | 508 | 1834 | 1384 of 3065 |

- **A cheap cure for much of it.** The bound is already computed on 32 pieces of
  each knot span, and `proved_speeds` (`nurbs.rs:2517`) keeps only their greatest.
  Keeping the pieces gives the last column, with nothing low in 16,000 nets and
  no wrong placement. `pieces.patch` is that change, as an experiment.
- It is also what the new row on 1.37e-12 asks for ("a bound that follows the
  curve inside a knot span"). I did not try it on those bodies.

## NOTE

1. **"Within the two bodies' pads" is a loose test of a round trip.** The pads come
   from a resolution of 1024 ε, so at 1e-9 a body can read 64 ε out and count as
   back. I took the two worst again at a resolution of ε: they agree to 0.02 ε, and
   their edges to 0.000 ε. So the table's claim holds, on better evidence than it
   gives. `reads_back` in `conic_cut_cones_read_back.rs` has the same width; a check
   of vertices would cost little. Demonstrated; sure.
2. **The missing bound is reported as something else.** `singularity.rs:688` answers
   `unsettled_edge` ("distance ... does not settle") where an edge has no speed
   bound to size the ray by. No distance was read. Read; sure.
3. **Bodies refused at rest from their own file at 1e-6** (question 6). The thin
   parabola slice's row is a neighbour with another verdict. Worth a row, or a line
   on that one. Seeds: `ball 21`, case 26; `torus 21`, case 4. Demonstrated; sure
   that main does it too.
4. **In a symbolic session the bound is recomputed on each read**, since the memo is
   not filled there: once an edge for every singular point. Cost not measured. Read;
   likely.

## Style

Questions exercised: Q1 to Q8.

- **`chord_join::cut_arc` is gone, and rows still send a reader to it** (Q4). *Matters
  most.* `work/scalar/a-place-entered-through-from-f64-reads-as-a-constant-at-sym.md:81`
  and `work/oneround/site-rounding-charges-owed-a-re-posing.md:582` list it as a site
  that owes a cure, and the code's own `owed(...)` note points at the first.
  `work/splice/joining-a-spline-carrier-is-unbuilt.md:54` and
  `work/tesslane/a-spline-edge-is-chorded-at-its-fastest-spans-step.md:55` name it
  too, and `work/sect` and `work/quad` have more. Sure.
- **"Proved at every scalar" is true of one arm** (Q5). `ProvedSpeed` says so of a
  spline and then that every other carrier is short by rounding at `f64`.
  `chart_singularity.rs`, `speed_bound`, says it of every carrier. Sure.
- **A rule about bodies sits in the reader** (Q7). `place_on_boundary` takes the kind
  of singular point only to skip one pair (`chart_singularity.rs:916`), for a reason
  that belongs to tier 3's caller. The caller could drop it. Likely.
- **The skip comes before any distance is read** (Q7), so a rational edge plainly far
  from the side is also "unsettled", and the face passes unread where it could be
  read as clear. The row says why it waits; the code does not. Likely.
- **The comment on `cut_to` is still about sections** (Q2): a site, a cone's seam, an
  open conic. It is now the rule for every spline import cuts. Unsure.

## The probes

`probes.patch` adds a crate `probe/` to sit at the root of a checkout.
- `speed SEED [SECONDS]`: the bound, and the cusp.
- `place SEED`, `place2 SEED`: the reading beside an edge; the second by weight spread.
- `draw FAMILY SEED N [CASE]`: the round trips. `RES` sets the volume's resolution and
  `APART=1` measures vertices and edges. `cmp.py` compares two trees' output.
- `timing`: question 7.

ε is `CAD_TOLERANCE_EPS`. Runs were cut off by time, so the counts vary with the
machine and the cases do not. On main, `place` takes the point without its kind.
