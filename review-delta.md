# Review of PR 10431, second round: the fix pass

Head read: `a02769403`, against its merged main `8c8754a71`. The later `2c5210dcf` changes one
fuzz file and the slow list only, so this holds for its shipped code too. Release builds,
4 vCPUs that were often shared, so costs are CPU seconds. Round one is `review-report.md`.

**Verdict: not ready. Two MAJOR, one of them new.** M1 and M2 are fixed, and the bounds are now
sound and tight. What is left is what the fix for M3 brought in, and what it does not bound.

## MAJOR

**D1. A measurement says `Met` at up to 23 times the width that was asked for. New in the fix
pass.** Sure. Past degree 11 a rim's piece is read off the span's whole hull
(`props/rational_rim.rs`, `span_jets`), which is very wide on few pieces. At 16 pieces the unit
quarter's area is 4.1 wide at degree 21 (the power form: 0.085), 60 at 29 (0.94), 2900 at 57.
The volume then settles on the first rounds, because a cap at z = 0 adds no flux, and that
cap's area stays as wide as it began.

| wall | 11 | 21 | 25 | 29 | 57 |
|---|---|---|---|---|---|
| surface area read (truth 6.35) | 6.35 ± 0.10 | 8.0 ± 2.0 | 20.7 ± 14.7 | 41.5 ± 35.5 | **1806 ± 1800** |
| width in length over the true area, m (asked 1.02e-6) | 9.0e-7 | 9.7e-7 | 1.10e-6 | 1.40e-6 | **2.3e-5** |
| `stop` | Met | Met | Met | Met | **Met** |

- `mean_boundary_displacement` (`quad/run.rs:963`) divides by the area's **midpoint**, so a wide
  area loosens the resolution. It does so on main too; nothing on main made an area this wide.
- Python's `MassProperties` prints the midpoint alone: 41.5 m² for a body of 6.35 m².
- At the first head degree 21 read 6.35 ± 0.11. The enclosures hold; the answers are useless.
- Repro: the elliptic solid `(p, 1)`, `import_step`, then `mass_properties` at
  `pinned_resolution`. The body's table has volumes only, so it does not show.

**D2. The degree-64 stop reads `max(p, q)`, and the cost is in both.** Sure. `import_step`, one
elliptic wall, one span, CPU seconds:

| wall | (64, 1) | (2, 64) | (18, 18) | (29, 29) | (40, 40) | (64, 64) |
|---|---|---|---|---|---|---|
| head | 10.9 | 23.6 | 24.7 | **173** | **over 580** | **over 580** |
| main, all refused | 0.04 | 0.02 | 1.1 | 0.01 | 0.02 | 0.05 |

By the row the author filed, (100, 1) would take 17 s and is refused, and (29, 29) takes ten
times that and is read. Stacks sit in `patch_bound::rational_cells` and in
`compose::build_bern_weights`, whose tables past degree 56 are built again on every product.
Many spans multiply it, (29, 1) by 40 spans is 53 s, but main has that shape at degrees it
reads: (5, 5) by 10 by 10 spans is 79 s there.

## MINOR

**d1. Walls that main reads cost 1.75 times more from about (8, 8).** Sure. In alternation, base
then head: (11, 11) 3.0 / 5.3 s, (8, 8) by 4 by 4 spans 18.5 / 33.2 s; (7, 7) and below, and
(11, 2), are no slower. `contact::factor_crosses` used to get no product past row 56; it now
gets one and forms the wall's whole patch bound (`curvature_arm::chart_arm_over`) at import.
**d2. A Boolean on a high-degree wall is slow, and its volume is wide.** Sure. Subtract or
intersect with a brick: 8 s at degree 11 (main the same), 37–55 s at 21, 86–121 s at 29. The
results' volumes hold the truth, but stand up to 5.4e-5 wide at 21 and **1.4e-3** at 29. So
"both floors are gone" holds for whole walls and not for cut ones.
**d3. No row held `span_jets`' mean-value step.** Sure. Leaving out its `k + 1`, which is
unsound, turned nothing red in 89 rows. The shipped code is right:
`a_spans_jets_enclose_the_exact_ones` (on this branch, 0.03 s) holds it against exact
rationals and is red under that fault. Please take it.

## NOTE

- **n1.** Degrees 12 to 28 move from main: `Interval` bounds get tighter, `f64` ones by an ulp or
  few. Through 11 nothing moves. The body should say so, since main reads speeds to 28.
- **n2.** The finite check on `num`, `den` and `terms` (`walk.rs`) can be taken out with all rows
  green; the slope's check catches the same cases first. Harmless, but unheld.
- **n3.** `carrier_net` and `contact` still have no row for a rounded binomial, as the body says.

## The five claims

1. **Holds.** The signed-floor row passes at every degree. A fuzz of conics, cubics and cubics
   that turn back at a touch, against a plane, cylinder, sphere and two tori, and paired with
   lines: 222 carriers, raised to as much as 514, no lost meeting and no answer where the low
   degree refuses. It says nothing of spline faces, which refused every one of these.
2. **Holds.** The same fuzz past the range (240, 254, 300, 505, 514) refuses or agrees. My own
   sweep found three readers that the list omits, `overlap.rs:757`, `stretch.rs:150` and
   `laps.rs:328`; each reads a sup, and I saw no fault in them by reading.
3. **The file is fixed, the class is not** (D2, d1, d2). Degree 200 takes 2.2 s, main 1.0–1.2.
4. **Partly.** One constant in one place, checked against its message; both refusals say what to
   do; nothing that main reads is refused; polynomial and constant-weight walls are not caught.
   But 64 is not where the cost is (D2).
5. **Holds through degree 11.** 129 STEP files at three tolerances: 387 of 387 identical in
   outcome, volume, area, pads and text. Curve and patch bounds are bit-equal to 11.

Bounds: 54 curves to degree 150 and 32 patches to 64 against exact rationals, no miss.

## Planted faults, again

| Fault | Red |
|---|---|
| the shared `binomial_pairs` at `f64` | 3 rows; `line_patch`'s own stays green, as it says |
| `compose` weights at `f64` | `every_product_weight_encloses_its_exact_rational` |
| `tensor` forming its own at `f64` | none (it now takes the shared ones) |
| `carrier_net`, `contact` rounded | none |
| `span_row` by differences at every degree | `a_high_degree_row_is_as_tight…` |
| the rim as power forms at every degree | `a_high_degree_rims_reading…` |
| the slope's finite check out | `a_composite_past_the_range…` |
| the rows' finite check out | none (n2) |
| `span_jets` without `k + 1` | none in the PR; the row on this branch |

## Style

- **Q3 (matters).** `a_high_degree_rims_reading_is_as_tight_as_a_low_ones` raises by a constant
  for its tight half, where every high difference is zero, and allows 1e-2 for the uneven
  factor, at 64 pieces. It could not see D1, which is at 16 and under. Sure.
- **Q5.** "It is a limit of time" (`patch_bound.rs`, `RATIONAL_DEGREE_MAX`) names a time that the
  constant does not bound. Sure.
- **Q1.** Three switch degrees for one idea, 11, 11 and 28 (`DIFFERENCE_STEP_MAX`,
  `POWER_DEGREE_MAX`, `LEVELS_DEGREE_MAX`), each with its own reason. Fine, but nothing says
  they were weighed together. Unsure.

## Not done

The Python door, spline × spline faces, and `Interval` as the body's scalar were not run. CI on
`a02769403` was red: three rows over the time bar, and
`a_boxed_query_of_a_thin_slab_answers_as_its_points` at ε 1e-6, which I did not look into.
