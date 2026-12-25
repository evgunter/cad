(review 10837) APPROVE-WITH-FIXES

Read at d609f605cc. The proof holds, and I found no enclosure that misses.
The fixes are one row, stale docs and a tracker row.

## MAJOR
None.

## MINOR
1. **One planted fault that makes the bound unsound survived every row of
   `spline::derivative` that I ran it on** (sure). In `cell_whole`,
   `along_v` asked of the first column alone in place of all: a cell whose
   first column of weights is constant and whose others are not is then read
   off its first row, which is another surface. `a_cut_quotient_holds_...`
   draws weights that vary fully or along one axis, and
   `a_weight_is_read_at_the_degrees_it_varies_on` puts one weight apart in
   the rows' case only. The exchanged direction needs the same.
   `one_axis_weight_oracle`, pushed here, covers it and goes red.

## NOTE
2. **What is left has no open row** (sure). The point, second-order and
   measure quotients still raise both ways, and the only record is a "Left"
   section in the row that this PR closes
   (`work/nurbs/a-weight-that-does-not-move-...`). A closed row schedules
   nothing.
3. **The gate has not run**: "gate ok" is a success with every test, lint and
   tools job skipped, the PR being a draft.
4. **`row` is not a body of this branch** (likely). The probe's `row` is
   built in "form 2", a switch in `sweep::skin` on `lathe/loft-probe`, so
   its -19 % is of a wall that main does not make. The circle's figure I
   reproduced.
5. "Never tighter" (module docs) is of exact arithmetic; rounding can move
   it either way by ulps (sure). A word would do.

## Claim 7, the proof
(a) Holds. `stated_point` answers at `Interval` alone, for a certified finite
number whose two ends are one bit pattern; `f64`, dual and `Sym` answer
`None`. It is asked of the weights as given, before they are divided by
their greatest, and of the cell's window only. A refused weight states
nothing, so no refused column can hide behind a certified one. `==` takes
0 and -0 for one, which is right.
(b) Holds. `sum_j N_j(v) = 1` is an identity of polynomials, so it holds for
every member of a box of knots and past the span, where `carried` reads.
Positivity is not checked here, before or now: the carrier's door does it
(`Weights`), `quotient_weights` and `certainly_positive` again. A weight of
zero or a box that touches it does not pass the door. An enclosure of W^2
that touches zero makes the ratio refuse, as before.
(c) Holds, and for the last sentence of the clause. Computed columns need
not stay equal, and the code never forms the others: the one column's
outward enclosure holds beta'_k, which is b_kl exactly for every l. The f64
ratios enter in `split_restrict` as outward intervals, so nothing is rounded
to nearest. Along the constant axis a line of one coefficient passes
restriction, halving and carrying untouched, and a cut off the span refuses
it as it does the numerator.
(d) Holds: `line` takes the first row, `axis` is `av`, and the derivative is
`wv`'s. The faults below show that each is pinned.

## Claim 8
An oracle of my own, on exact rationals and with no tolerance: de Boor over
the whole vector on value-and-derivative pairs, then the quotient rule. In
release, 54000 readings of S_u and S_v, 9000 for each of six shapes of
weight (along u, along v, both, one column apart, one weight an ulp off,
equal): degrees to 11 each way, up to four spans, spans to 1e-9 wide,
weights over 10^-6 to 10^6, whole cells, cuts to 1e-12 of the span, cuts to
a point, halved or not. 0 outside, 0 refused, for the ratios' box and for
the norm's sup.
That run had no weight apart in a constant column. The pushed row draws eight
shapes with it, at a smaller count, and is in the slow set.

## Claim 9
No: nothing is recorded that an operation could break. The shape is made in
`cell_whole`, and the quotients made of it can only be restricted, halved or
carried, each of which keeps one coefficient at one. There is no insertion,
product or exchange on a `Raised`. The area, the second order and the
measure read the full `w`, `wu` and `wv`.

## Claim 10
It pays on the circle loft, notched: 33.82 to 27.25 x 10^9 instructions
(-19 %, building the body included), a fall of 6.6 against the PR's 6.4. The
circle loft whole and measured: 15.76 to 15.57. A polygon loft (integral
walls), notched: 9.66 to 9.72 (+0.6 %), the cost where it does not apply.
Volume, pad, area and stop print the same, to 17 digits, on circle lofts of
3 and 5 sections and on a loft of arcs. I did not count cells apiece, so "no
reader needs more" rests on those totals.

## Planted faults
| Fault | Lane's rows | My oracle |
|---|---|---|
| weights compared within 1e-12 | red | survives, inside the rounding |
| weights an ulp apart taken as equal | red | survives, inside the rounding |
| only the first row asked | red | red |
| only the first column asked | **survives** | red (after I added the shape) |
| the last weight of a row not asked | red | red |
| the first line taken as a column always | red | red |
| the A*W_d term dropped | red | red |
| the derivative row's sign | red | red |
| denominators paired with another row | red | red |
| W^2 not cut | red | red |
| W^2 not cut where it is narrow | red | red |
| equal weights read at the lower degree | red | survives, being sound |

"Lane's rows" are `spline::derivative`'s unit tests.

## Slow rows
On this head, with `read-pins-testing` on, picked by name for spline walls.
- `topo`: 135 run, 133 pass. The two red are `review_cleave_nurbs_lane`'s
  M7-8 cube rows, red on the merge base 3f1bfd0b36 too, and filed.
- `sweep`: 270 run, 266 pass. None of the four red comes from these PRs:
  `a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed`,
  `a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form` and
  `lofts_sharing_a_wall_subtract_and_do_not_overlap` are red on the merge
  base with the same refusal, and
  `every_op_of_a_spline_operand_refuses_typed_or_builds_right` stopped at a
  wrong Boolean that the merge base gives too
  (`work/splice/a-point-on-a-round-lofts-axis-read-outside-it.md`). PR 10861
  closed that one, and the row is green to its end on main 907688377.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7.
- **`derivative.rs`, `cut_pieces`' docs (Q4, sure, matters most)**: "each
  numerator is raised to W^2's bidegree when formed (`Raised::of`), so both
  share W^2's grid shape" is no longer so. It is the stated reason that one
  axis never refuses alone, on which the `unreachable!` in
  `patch_bound.rs`'s `Parts::read` stands. The conclusion still holds, since
  both numerators are raised to one `to`.
- `derivative.rs`, `CellFirstQuotients`' docs (Q4, sure): "each raised to
  W^2's bidegree", the same.
- `derivative.rs`, `Homogeneous` (Q7, likely): `unit` and `one_axis` are one
  question with three answers (varies, along one axis, equal) held as a bool
  and an option, and `cell_whole` asks the weights three times for them.
- `OneAxisWeight::along_u` (Q7, unsure): true where the weight varies along
  u, while the local `along_u` in `cell_whole` is commented as "each row
  states one number". Both are right, and it took me two readings.
- "Is this weight constant along an axis" now has a second home (Q1,
  likely): `PatchNet::weights_constant_along_v` in `props/quad/net.rs` asks
  it of a whole net on `f64`, and this asks it of a cell on stated points.
- `cell_whole` still forms the full W, W_u and W_v grids of a narrow cell
  (Q7, sure), which `first_raised` then does not read. Only the area and the
  second order do.
- `QuotientPiece::over` (Q2, unsure): it repeats any one-coefficient axis,
  so a shape error that `new` refused before can now be taken for a constant
  one.

## Not checked
- The lily and `row`. Readers' cells one by one. Dual and `Sym` end to end.
- PR 10431's merge with this, beyond what the body says.
