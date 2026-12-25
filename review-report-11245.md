# Review of PR 11245 at 49e5d7559d

One session, correctness and style, against the merge base `2fa11a0216`.
(The branch's tip `6af5b81b12` differs only in the tracker row.)
**APPROVE-WITH-FIXES**: no `f64` answer moves, and no reader took a wide weight
for a number. What is left is text, one claim in the plan, and two things that
step (b) will meet.

## MAJOR

None.

## MINOR

**1. "Nothing reads a weight as one number without a refusal beside it" is held
by review and not by the type.** The plan's `HeldWeight<T>` would have held it.
`held_weights()` hands out a plain `&[T]`, so a new reader still can, by the
public doors, and nothing says so at compile time or in a gate:

```rust
let ends = |w: &T| w.structure_ends().map(Ends::pair);
let constant = w.iter().all(|x| ends(x) == ends(&w[0]));      // "constant"
let weight = ends(&w[0]).map_or(f64::NAN, |(lo, _)| lo);      // one number
```

It compiles, and over four weights in [0.5, 1.5] says `(true, 0.5)` (probe
`rvw silent`, door open). The tree has the first line already, in
`props/quad/cover.rs`, where it is right. The gate that counted weight readers
no longer does: `knots-f64-interim.sh` dropped the name. The body says "any
other reader has to say which of the three it means"; that is a name, and no
refusal. Either the row's "Done when" says so, or a gate lists the callers of
`held_weights()` that compare.

**2. Docs that still say what this PR changed.**
- `crates/geom-core/src/spline/weights.rs`, module docs: the door admits points
  because "its knot algebra and certificates read that vector". Certificates no
  longer do.
- `crates/geom/src/net.rs`, `weight_channel`: "C6's interim: the knot algebra's
  plans, the certificates". The same.
- Open rows that send a reader to `weights_f64_interim`:
  `work/ssiarith/ssi-certify-refined-net-takes-a-curves-parts-beside-its-vector.md`,
  `work/nurbs/weights-from-point-parts-mints-certified-weights-unchecked.md`,
  `work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md`.

**3. The surface's knot algebra refuses a weight it can never be given.**
`NurbsSurface::u_column` (`crates/geom/src/surfaces/nurbs.rs`) now returns a
`Result` for `CarrierWeightNotAPoint`. Every caller is bounded on
`ProjectiveScalar`, which no enclosure scalar has: `insert_knot_u` on a
`NurbsSurface<Interval>` does not compile. So the body's table row "refuses,
naming the weight" describes an arm that nothing reaches, and no row can test.
And the curve's knot algebra, which IS open at `Interval`, is not in the table:
it does not refuse, and is sound (below).

**4. Two of the comparisons this PR rewrote have no row in `geom-brep`.**
Planted, each left every fast row green, and the slow rows that name a seam, a
reversal, a net or a weight (17 rows timed out at 30 s and say nothing):
- `seam_envelope`: the carrier's weights compared forwards on an edge that runs
  its column back. It would take a pair whose weights do not match there, and
  the hull would then compare two bases; the rows that run back hold unit
  weights (`run_back_rows.rs`).
- `run_projected_checks`: a stored net's weights not compared with the
  carrier's.
Main's comparisons had no such row either, by the same reading. The answers did
not move. `topo` and `sweep` were not run under these faults.

## NOTE

- **For (b): a face over wide weights can panic.** With the door open, the
  second round of the rectangle or trimmed lane tripped `debug_assert_area_gauge`
  (`crates/geom-brep/src/props/quad/area.rs`) on 1 net of 30 at weights ± 1 %,
  seed `0xfe052db59f6b56fa`: "the certified area bracket is wider than the A2
  tripwire allows". The release profile keeps debug assertions, so there too. My
  probe accepted at round two, which a caller does not; whether a real drive
  gets there I did not show.
- **For (b): the wide lane is wide.** At ± 1 % the flux bracket of a 2 × 1.5
  patch is 1 to 5, at ± 1e-5 it is as at points.
- `PatchNet::enclosed` admits a bracket that reaches +∞, which the carrier's
  door refuses (by reading; a curve's `enclosed` operand checks both ends).

## The questions

**1. Bit for bit: nothing moved.** Merge base against head, every decision
logged with its sign, margin and finality:

| what | decisions | rows that differ |
|---|---|---|
| `geom-brep` fast rows at ε 1e-6, 3,379 rows | 22,814,409 | 0 |
| the same at ε 1.37e-12, 3,380 rows | 27,640,330 | 0 |
| `geom-brep` slow rows whose name says rational, weight, spline, patch, wall and the like, default ε, 325 rows | 89,296,703 | 0 |
| `step-import` fast rows, 423 | 5,908,705 | 0 |

16 more of the slow rows ran past my 120 s limit and are left out. The logs
are compared as multisets, one fixed fuzz seed.

Volumes and pads agree to the last bit: lofts at `f64` (straight 0/0, 0.4/0.3,
a turned 1.0/0.9, three sections at v-degree 2), at `Sym<f64>` (0.4/0.3 with the
bulge a symbol, a turn as the symbol), at `Sym<Interval>` over a boxed height,
and at `Interval` with a wall held as points (0.4/0.4, 0.4/0.3, 1.0/0.9). At a
dual, three bodies print byte for byte the same.

**2. With the door open** (a scratch copy, weights only, knots shut), random
nets, weights wide by ± 1e-13 to ± 0.15, against members of the box:

- *Surfaces*, 150 nets, four members each: `eval`, `ders` to second order,
  `rect_enclosure`, `rect_box`, `deriv_box`, `speed_sup`, `stretch_sup`,
  `stretch_floor`, `area_floor`, the transpose, the reversal and the boundary
  rows hold every member.
- *Curves*, 300 nets: `ders`, `span_enclosure` with and without its memo,
  `span_deriv`, the speed, acceleration and length bounds, and the knot algebra
  (`insert_knot`, `split_at`, `elevate_degree`, `remove_knot` with its bound)
  hold every member.
- *Volume lanes*, 60 nets: rectangle and trimmed flux and area hold every
  member. This is weak where the weights are narrow, since the brackets were
  taken at round two and are wide of themselves.
- *Refuse*: `interior_iso_u`, `ChartArmCells::at_own_count`,
  `constant_weight`, `point_weights`. An iso image of a wide row under its own
  carrier never passes: at ± 1e-13 "not the chart's own column", wider,
  undecided incidence.
- *Lofts*: 0.4/0.4 builds at `Interval` and at `Sym<Interval>` over a height of
  ± 0, 1e-9, 1e-3 and 0.1, each volume holding its members'. 0.4/0.5 refuses at
  the seam's shared row, as the table says it does until (b).

*Readers not in the table*: the curve's knot algebra (MINOR 3), and those that
ask `constant_weight()` (`loop_area`, `edge_nurbs::edge_piece`, `offset_meters`,
`offset_fit`, `patch_bound`, `speed`, `speed_net_search`, `second_derivative`).
A wide weight answers `None` there, so each takes its rational arm or refuses.
The rest of the tree reads weights at `f64` alone (`mesh`, `step-export`,
`step-import`, `offset_fit`, `patch_carrier`).

**3. The seam's kept row holds.** At a knot of multiplicity `p` a degree-`p`
span has `p + 1` active functions, and the last of a lap's span, which is the
first of the next lap's, is the seam's row; every other is the lap's own. So a
span reads the kept row and one lap. For a member, the lap before needs its end
row `(P, w)` and the lap after its start row `(P', w')`: the kept points are the
hull of `P` and `P'`, and equal brackets put `w` and `w'` both in the kept one.
Nothing needs `w = w'`, as no function spans the seam. The case with a knot that
drifts does need one spline, and it asks `constant_weight()` first, which a wide
weight fails. Not shown by a run: no closed wide wall was built.

**4. "Constant along v" is false for every wide weight.** It needs `Ends::point`
of each weight, so `lo = hi`, and a bracket with one number holds one weight for
every member. `is_rational` is true there, by the same read. I found no other
way in: `trimmed` and `patch` ask these two and `weights_constant_along_u`, which
is the transpose.

**5.** MINOR 1.

**6. Cost: none seen.** Best of two or three, seconds, main and head, build then
volume: 0.4/0.3: 0.057 0.386, 0.065 0.414; 1.0/0.9 turned: 0.101 1.63, 0.127
1.61; three sections: 0.159 0.676, 0.130 0.515; at a symbol 5.99 0.57, 5.80 0.56.
Other builds ran beside these, so differences of a third are noise.

**7. Faults planted**, 14:

| fault | rows red |
|---|---|
| a bracket's lower end not checked | 1, `a_composite_over_wide_weights_holds_its_members` |
| wide weights scaled by their lower ends | 1, `enclosed_weights_scale_as_their_numbers_or_not_at_all` |
| the composite reads a weight's lower end | 1, `a_composite_over_wide_weights_holds_its_members` |
| `certified_weights` an ulp wide | 25 |
| `PatchNet` takes a lower end for a number | 1, `a_row_of_equal_brackets_is_not_constant_along_it` |
| "constant along v" always | 1, the same row |
| the seam's weights always shared | 2, `r1_c2_shared_space` |
| the span memo's key leaves the weights out | 1, `the_span_memo_serves_a_repeated_read…` |
| `interior_iso_u` calls every net constant along `v` | 7 |
| the repeated seam's weights always one | 1, `a_weighted_wall_whose_knots_round_refuses` |
| the refined net without its weights | 3, `refined_net_encloses_the_exact_refined_net` and two beside it |
| the seam's weights compared forwards on a column run back | **0** (MINOR 4) |
| a stored net's weights not compared | **0** (MINOR 4) |
| the seam's positive-weight licence dropped | 0: the carrier's door refuses such a weight first |

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Most important first.

- **Q7, the wide weight as a type was given up for names** (sure): MINOR 1.
- **Q1, one question asked five ways** (likely). "Is this weight one number?" is
  `point_value()` in `skin` and `interior_iso_u`, `as_points`/`point_weights`,
  `ends().and_then(Ends::point)` in `certified_weights`, `quotient_weights` and
  `unit_scaled`, and `one_number` in `PatchNet`. They agree today.
- **Q1, `boundary_iso_*` refuses by index in three places** (likely): the first
  wide weight is found by `first_wide` in one and by hand in `interior_iso_u`.
- **Q3, `first_wide().unwrap_or(0)`** (likely): in `u_column` and
  `interior_iso_u` a fallback names weight 0 where the code has just shown that
  some weight is wide. It cannot run, and would name the wrong one.
- **Q2, the paragraph in `cover.rs`** (unsure): the comment says that equal ends
  need show no one weight. The reason, that no function spans the seam, is in
  the PR body and not at the code. It is the part that a later reader needs.
- **Q5, `held_weights`'s doc states a duty** ("has to say what it does where the
  answer is unsure") that nothing asks for (sure).

## Not run

With the door open: `contact`, `section_bounds`, `spline_incidence`,
`composite/walk`, `spline_face`, `rational_rim`, `inversion`, `nearest`,
`cover/readings`, `spline_trim`, `offset_derive`, a trim image and
`part_on_one_basis` were read and not driven on their own; a loft reaches only
some of them. A closed wide wall, a wide wall under a boolean, and a drive in the
editor over one. Whether a wide loft leaves the `f64` record, by its choice of
the general lane, which a drive compares. `topo` and `sweep` at another ε and
their slow rows, the lane's own suites again, clippy, the gates, the Python suite
and the demos.

Everything ran in dev, with the instrument that logs decisions; it, the probes,
the patch that opens the door and the faults are in `review-11245/`.
