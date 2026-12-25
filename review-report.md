# Review of PR 11061 at 86366678bd

One session, correctness and style. **APPROVE-WITH-FIXES**: no false pass
and no lost body found; one refusal over a box is no longer honest, and the
PR introduces it.

## MINOR

**1. Over a box, the new door takes a definite sign from the stretch's upper
end, where main left it undecided.** `Margin::metered_sup_at`
(`crates/geom-core/src/predicate.rs`) decides `span · hi` alone. `hi` is a
bound for the box, so it settles `Zero` for every member and settles nothing
past the band. Main read `span · [lo, hi]` and answered undecided where the
ends part. The callers act on the sign, so the refusal is definite and not
open:

- `IsoImageRead::Domain`, three sites (`collapsed_column`, both limbs of
  `seam_envelope`), and `Boundary` for the arc rim's knots
  (`iso_arc_envelope`): `IsoUnsupported`.
- `PcurveJointRead::Continuity` and `FitGap`
  (`crates/topo/src/pcurves/decision.rs`): `PinMiss::Discontinuity`.

Reproduced at `PcurveCache::certify`, for the first `Domain` limb (a line).
A bilinear wall has `sup |S_v|` = w, and the column image runs half the
band's zero past the domain:

| w | main | head |
|---|---|---|
| 1 (`f64`) | certified | certified |
| 100 (`f64`) | `IsoUnsupported` | `IsoUnsupported` |
| [1, 100] (`Interval`, `Sym<Interval>`) | undecided at `Domain`, open | **`IsoUnsupported`** |

Row: `review_11061_bounds::a_box_whose_members_part_is_undecided_and_not_refused`
(`crates/geom-brep/tests`), green on main and red on the head. The joint
gap is reproduced too (`crates/topo/src/pcurves/review_11061_rows.rs`): the
member w = 1 closes, and over [1, 100] the head says `Discontinuity`; main is undecided, and the row is green there.
The other sites are by reading.

What it costs: a drive bisects on an undecided reading, and refuses a leaf at
once where a decision's sign turned from the witness's
(`crates/editor-core/src/drive.rs`, `difference`). By reading, such a box is
refused whole where main splits it. No body that I built reaches it: minted
slacks are zero. It needs an image or a knot that is off by a part of the band
(an imported wall) and a stretch that is wide over the box.

DL5.2 asks for this ("an upper bound past the band shows nothing"), and the
two-ended reading exists: `Margin::levered_between` over an `ArmEnds`, which
decides by its one number where both ends are equal, so no bit moves at `f64`.

**2. The PR body's list of what takes the side the bound does not show is
short.** It names `AxisU`, `AxisV` and `SeamSense`. The sites in 1 do too, and
so do `SideEnd`, `PoleJoint` and `VStretch`. And
`work/scalar/a-margin-less-a-bound-answers-the-side-the-bound-does-not-show.md`
says of the scaled doors that "each caller claims the side that its arm or gap
shows"; this PR adds a scaled door for whose callers that is false, and leaves
the sentence.

**3. The closed tracker row is not done by its own words.** "No spline
chart's stretch is a `T` in a certificate or in a decision on one."
`geom_brep::iso_boundary_row` (`crates/geom-brep/src/nurbs_iso.rs`,
`IsoRow::AtDomainEnd`) still meters `at − end` by the `T` stretch, reached
from `replace_face.rs`. It is the shape this PR cures, and neither the body
nor the row names it. The body does disclose `Period::decide`.

**4. More refusals lost their finality than the body says.** It says two, both
`VStretch`. In `geom-brep`'s fast rows alone 73 that main calls final are open
here: 70 at `IsoImageRead::Boundary` and 3 at `Domain`, all at `Interval` with
nothing to split. Open is the safe side, and `Term::Scale` is never final by
its own doc, so the cost is splits spent on a true near-coincidence. A
two-ended reading (1) would keep them final. The sentence needs correcting.

## NOTE

- **`AxisU`, `AxisV`, `SeamSense` (question 4): no wrong answer, on main or
  here.** They cannot give a false pass. The envelope is an upper bound
  whichever sense is chosen, since the hull and the parameter slack are formed
  for the same one, and a positive answer does show `rate · span ≠ 0`, which is
  all that the division by `rate` needs. A direction that does not move is
  refused before them, by the carrier's own span (check 2). Probe `still`: a
  column of 0 to 1e-6 m in a wall of sup 1, both senses, right and wrong. Up to
  2e-9 m it is undecided at `ParamSpan`; from 1e-8 the right sense certifies and
  the wrong one refuses at check 3. Main answers the same. What is off is the
  record: "moves" is shown by check 2, and not by the sup.
- **"A stretch that is no finite number refuses, also beside a slack of zero"
  holds for a slack whose number is 0.** At `Sym<f64>` a gap that is zero by
  identity but whose number is 1.1e-16 reads `Positive` at an infinite stretch
  through `metered_sup_at`. Main's door does the same, and it is a refusal at
  the sites that meter a gap. NaN refuses throughout, and the envelope is
  undecided at both.
- **Rounding at `f64`.** `stretch_sup` and the product round to nearest, and no
  allowance pays for it. `Held`'s doc says so for the arithmetic; `ceiling`'s
  "certified sup rate" does not hold at `f64`. As on main.
- **CI has not tested the head.** The PR is a draft: "gate ok" is green with
  the test, lint, interval and slow jobs skipped. The evidence is the lane's
  local runs and what is below.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Most important first.

- **Q1/Q7, a second door for a question that had one** (sure).
  `Margin::levered_between` and `ArmEnds` are "an arm over a box that decides
  both ways", and `metered_sup_at` is a one-ended sibling of it. MINOR 1 is
  what came of that. Same class: `levered_at`, `bound_levered`,
  `metered_bound`; I would look at their callers' definite signs next.
- **Q4, the predicate audit is stale** (sure).
  `docs/predicate-dimension-audit.md` still gives `metered_sup`,
  `chart_u_arm` and `v_meter` for `spline_gap_closes`, `pcurve_loop_pole_joint`,
  `pcurve_loop_v_stretch` and the iso rows.
- **Q3, no row holds the new door where its two ends part** (sure).
  `allowance_rows.rs` compares `metered_sup_at` with `metered_sup` at a point
  rate only, where they cannot differ, so it could not see MINOR 1.
- **Q5, the door's doc is one line and says no direction** (likely).
  `metered_sup` says "overshoot-and-escape"; `metered_sup_at` does not say which
  sign its caller may act on.
- **Q1, three names for one quantity** (unsure): `ceiling`,
  `stretch_ceilings`, `net_ceilings`, beside `nurbs_stretch_bounds` and
  `chart_stretch_sup`, which are the same numbers in `T`.
- **Q2, `mint.rs`'s "in both of its two uses"** (likely): the sentence now
  covers readers through two functions, and there are more than two.

The README's text (DL5.2) needs no change; it is the code of MINOR 1 that does
not meet it.

## What ran

Dev profile, ε 1e-9, main `a7b7a3b22` against the head, every decision of the
funnel logged with its sign, margin and finality (the instrument is in this
branch's history and reverted at its tip).

| what | decisions on the head | differences |
|---|---|---|
| `geom-brep` fast rows, 3,349 that both trees have, one fuzz seed | 21,127,094 | points: **0**. Enclosures: 583 margins moved with the same verdict, 73 no longer final, 1 sign (the row of MINOR 1) |
| lofts at `f64`, 3 | 41,055 | 0 |
| lofts at `Sym<f64>`: bulges 0/0 and 0.4/0.3 straight and turned, 0.2/−0.3, 1.0/0.9, 3.0/2.9 | per loft below | 0, proofs included |
| a turned loft, 3 extrusions and a revolve, each united with and cut by a block, `f64` | 696,852 | 0 |
| straight-sided lofts at `Sym<Interval>`: height, scale or turn boxed, up to ±0.9 | 6 bodies | all build on both; equal counts of every verdict, margins moved only |

Proved / numeric zeros, equal on main and head: 0/0 764/50, turned 740/33;
0.4/0.3 771/142, turned 756/133; 0.2/−0.3 771/142; 1.0/0.9 910/190; 3.0/2.9
1075/228. Nothing was proved here that was not proved on main.

- Unions and cuts of three lofts with arcs (0.4/0.3, 1.0/0.9, 0.3/−0.2) end alike on both.
  Their logs were cut off at 100 s and agree as far as main's reached.
- Every `geom-brep` fast row passes on the head but my own.
- **Is the bound a bound**: 400 random walls and images off by parts of the
  band in every parameter, run either way, some nearly still at the column: 97
  certify, and each envelope holds a dense sampling of the miss.
- **The performance row fails on the old code**: the same loft takes 68.3
  million operations on rationals on main and 2.88 on the head, against a limit
  of 10. Time, dev at opt 1: 75 s and 4.5 s.

**Faults planted** in `pcurve_cache.rs`, over the 217 `geom-brep` rows that
read an iso image or name one:

| fault | rows red (mine left out) |
|---|---|
| the stretch's lower end | 1, `a_stretch_is_read_at_its_upper_end_and_meters_outward` |
| the stretch halved | 11 |
| a poisoned stretch reads zero | 1, `a_stretch_that_is_no_finite_number_refuses…` |
| every slack times the stretch reads zero | 10 |
| the seam's parameter slack dropped | 2 |
| the seam's domain slack dropped, spline limb | 1, `a_map_that_leaves_its_charts_domain_in_band_is_gated` |
| the same, line limb | 1, the same row |
| `u` and `v` stretches not swapped for a row | 2 |
| the low side's snap slack dropped | 3 |

## Not run

A fault in `topo`'s doors; the slow rows and the performance row itself (its
loft was run by a probe); `topo`, `sweep` and `editor-core` suites; other ε;
a dual, but for the PR's own rows; clippy and the gates, but for
`span-end-gap-sites.sh`, which passes. A boxed loft with an arc refuses at both
before its walls, and one at scale 1.25 ± 0.6 runs out of time or memory at
both, so wide boxes over curved walls are untested.
