# Review of PR 10431 (FULL, single reviewer)

Head read: `af868747b`. Base: `2b46aa177`. All runs local, release build with debug
assertions unless said otherwise, 4 vCPUs that were often shared between jobs.

**Verdict: not ready. Three MAJOR.** The enclosure work itself is sound: I found no certified
bound that misses the exact value, and nothing moves at low degree. What fails is claims 4
and 5: refusals that stood behind the ceiling are gone, and behind them the curve × face
table now answers "no meeting" where there are meetings, and STEP import runs for minutes.

## MAJOR

**M1. A refused window is dropped where the speed floor is negative, so `cross` answers
`Ok` with no meetings. Pre-existing through degree 28; this PR extends it to every degree.**
Sure. `crates/geom-brep/src/curve_face.rs:516` (`on_span`), `:474` (`window_gap`), `:500`
(`escalation_reach`). They multiply a parameter gap by `span.speeds().0`, the certified
least speed, which is signed. Below zero the reading turns over, every window "misses" the
span, `finish_tracked` finds no window and answers `Ok`. On the base the floor of a rational
carrier past degree 28 is NaN, which keeps the window, and the composite arm refused anyway.
- Repro: `crates/geom-brep/tests/a_refused_window_survives_a_signed_speed_floor.rs` (on this
  branch, **red by design**). A cubic that touches the plane `z = 0`, raised in degree. Lost
  at 3, 20 and 28 on the base; at 3, 20, 28, **29 and 40** on the head. The base refused 29+.
- Not only touches: a conic crossing a 100 m by 0.1 m torus three times (floor −0.30), raised
  to 130, 160, 200, 258 and 300, gives `Ok`, 0 meetings, although the net lies on the conic to
  1e-13 and the residual changes sign three times. At 258 and 300 every row coefficient is
  NaN and the answer is still `Ok`.
- The low-degree half is a bug on main and needs its own row (a cubic is ordinary input).

**M2. At `f64` an overflowed composite row reads as "past the band", and crossings vanish.**
Sure. `composite/walk.rs:636` (`clear`), rows from `canonical_rows.rs` `piece_rows`. The
binomials are finite to row 1029, but coefficient × binomial × binomial is not: the numerator
becomes `+inf`, `inf / d` decides Positive, and the piece is clear. Conic against the
100 m by 0.1 m torus at degree 254: floor +16.3 (so not M1), 59 of 1017 coefficients `inf`,
two residual sign changes, `Ok`, 0 meetings. The same span refused at degree 250. Seen at
254 and 257; at 258 the rows are NaN and it refuses. The base refused all of these. By
the same arithmetic a quadric would meet it near degree 510 (not run).

**M3. Import cost: a 70 KB file holds the importer for minutes.** Sure.
Solid with one spline wall `(p, 1)`, `import_step` alone, seconds:

| wall | 29 | 57 | 100 | 200 | 500 | 1100 |
|---|---|---|---|---|---|---|
| polynomial, base | 0.03 | 0.06 | 0.20 | 1.7 | not run | not run |
| polynomial, head | 0.14 | 25 | 69 | **273** | stopped at 900 | not run |
| rational (ellipse), base | 0.02 | 0.02 | 0.17 | 1.4 | not run | not run |
| rational (ellipse), head | 5.7–9.6 | 3.7 | 9.2 | **57** | stopped at 900 | not run |
| rational cylinder, base | not run | not run | not run | not run | 12.6 | 137 |
| rational cylinder, head | 0.01 | not run | 0.06 | 0.20 | 0.76 | 165 |

Past 29 every head run of the first two shapes ends in a refusal ("the kernel cannot yet
measure a face of this kind"), so the time buys nothing. A stack sample at degree 100 sat in
`rational_rim::piece_form` under `enclosed_winding_with`, which calls `binomial_at` inside its
`O(p²)` loop for every piece (`rational_rim.rs:280`), at a degree where the author's own row
says the form is useless (I measured widths of 1e17 at degree 55). One sample, so the
attribution is *likely*. The cylinder's 137 s at 1100 is on the base too.

## MINOR

**m1. From about degree 30 to 35 a rational curve's bounds are finite and useless, where they
were refused.** Sure. True speed 1.42–1.66 and acceleration
4.5: at degree 29 the bound is 36 on the acceleration; at 33 it is 2.7e4, with a speed sup of
171. `nurbs_chord_count` on one quarter arc at a 1 mm target, measured: 19 chords from degree
2 to 25, 53 at 28, 68 at 29, 339 at 31, **1849 at 33**, and a typed refusal from 34.
**m2. The chord refusal's note names the wrong cause.** Sure. `mesh/chords.rs`,
`rational_carrier_m_bound`: "at high degree a wide weight spread lets the weight power reach
zero". At degree 40 it fires on factors between 0.875 and 1.25; the span blossom is the cause
(the PR's own new row says so). `derivative.rs` "A wide weight spread can refuse" likewise.
**m3. SPLICE's line-patch row is closed on a test that does not hold the fix.** Sure.
Putting the rounded `f64` weights back in `Form::times` leaves
`a_forms_product_encloses_at_every_degree` green (faults E and E2): forms of ones, with
outward rounding, hide half an ulp. The fix is right: 6 cancelling nets, no miss.
**m4. `compose`'s product of two binomials has no row.** Sure. Forming it at `f64` and
entering it as a point (faults M and N) turns nothing red. This is the trap the PR is about.
The same holds for `contact` and `carrier_net` (H, G).
**m5. "Answers at every carrier degree" is not so on a torus.** Sure. The slope row has
degree `8d − 1`, so past carrier degree 128 it is poison: a straight segment through a torus
is refused at 200 and up, and the row tests 7 to 20. The refusal is a touch with an
`Invalid` margin, not `Unread`, whose docs dropped the degree (`composite.rs:69`).

## NOTE

- **n1.** `Sym` holds the integer to about 256 bits: Pascal's rule is the zero polynomial at
  rows 58, 126, 130 and 200, and freezes (undecided, sound) at 300. "The integer at `Sym`"
  wants that limit. Sure.
- **n2.** `summed_row` keeps each row asked for, for the life of the process. My estimate, not
  measured, is tens of MB if a file asks for all of 57 to 1029. Unsure.
- **n3.** `work/splice/log.md:2782-2783`: the merge kept both sides of one bullet, so it stands
  twice, and LATHE's filing is spliced into another orchestrator's entry. Sure.
- **n4.** `l7_` moved to the slow set (0.35 s), so the gate no longer runs it per PR. Sure.

## The author's question: keep a refusal for a torus at f64?

**Not for rounding.** Against exact rationals, torus numerators stand at most 1.55 units off
through carrier degree 29, 1.95 at 60 and 2.58 at 100, and the slope they give at most 0.79 of
the 16 admitted (the slope product's own rounding left out; plain products read 7 units at
row 126, 11 at row 500). 240 random conics on four tori at degrees 2, 8, 20 and 60 agreed at
every one. **Yes for M1 and M2**: refuse typed where a row is not finite or the slope degree
passes 1029, and do not let a floor at or below zero discharge a window.

## Claims

| # | Result |
|---|---|
| 1 | **Holds.** No miss against Python `Fraction`s: `binomial_at` at rows 55–1030 (14 rows, every entry, at most 2 ulps wide); `row_product` and `bern_mul_row` on 27 nets each, degree sums 56 to 500, two thirds cancelling; `centred_power` at 7–200; `Form::times` to 2p = 140; curve speed and acceleration at 30 nets to degree 60; `patch_cells`, stretch and area at 14 patches to degree 29 |
| 2 | **Holds** at `Interval`; at `f64` always the nearest double; dual by the PR's row; `Sym` with n1 |
| 3 | **Holds.** 143 STEP files (all in the tree, and mine to degree 11) at 1e-6, 1e-9 and 1e-12: 429 of 429 same outcome, volume, area, pads and refusal text |
| 4 | **Fails** (M2, M3). Row 1030 itself is poison, with no panic or wrap |
| 5 | **Fails** (M1, M2, m1) |
| 6 | **Holds.** An ellipse-arc wall, own oracle 0.4727997174: head reads 0.47279963 to 0.47279964 ± 2.6e-6 to 2.9e-6 at 2, 5, 11, 12, 13, 21. At 29 it imports and its volume had not answered after 717 CPU seconds, so I have no value there; 25 was not run |
| 7 | **Holds.** Letting a NaN composite through as zero turns `l7_` red |
| 8 | Mostly: see the table, m3 and m4 |

Cost at low degree, best of 60, base then head, ms: forming (2,2) 1.83 / 1.69, (3,2) 3.64 /
3.39, (5,3) 17.9 / 16.7; first order and area on 64 pieces 2.46 / 2.37, 3.81 / 3.70,
12.7 / 12.6. No slower.
It does what a loft needs: walls to degree 21 finish and read a volume at the suites' width.

## Planted faults

| Fault | Red |
|---|---|
| A rounded point in `BinomialRow::at` | `binom_rows_are_points…`, `binomial_is_pascal…`, `a_products_factors…`, `the_power_form_of_one…` |
| B `product` stops at 56 | `the_term_magnitude…`, `a_rows_product…`, `both_bernstein…` |
| C `compose` rows NaN past 56 | 6 rows |
| D last finite row 1030 | `the_last_finite_row…`, `a_rows_product…` |
| L `AxisWeights` pairs formed at `f64` | `a_products_factors…` |
| M `compose` weights formed at `f64` | **none** |
| N `tensor` weights formed at `f64` | **none** |
| E, E2 `line_patch` rounded weights | **none** |
| F `rational_rim` rounded | `the_power_form_of_one…` |
| G `carrier_net`, H `contact` rounded | **none** |
| I integral area floor 0 past 28 | `a_high_degree_certifies_on_both_arms` |
| NaN let through in `try_line` | `l7_…` |

Closed rows: QUAD's two and NURBS's one are closed. SPLICE's is fixed but not held (m3).

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 only through the new tracker rows.

- **(matters most) Q4, a premise somebody leaned on.** The ceiling was doing a second job:
  its NaN was what kept windows (M1) and kept overflow out (M2). The PR's sweep was by
  names and numerals, and neither reader has one. Class: every reader of a floor that used to be
  NaN past 28 or 18. `carrier_speed.rs:287` clamps with `.max(zero)`, `pcurve_cache.rs:10997`
  uses `clamped_floor`, `on_span` does neither. Also look at `pose.rs:950`. Sure.
- **Q4, stale text.** `contact.rs:1166`, "Past the product's degree cap": there is none, and
  the `None` arm it explains is now unreachable. `geom/src/surfaces/nurbs.rs:1934`, "a degree
  past its ceiling". Sure.
- **(matters) Q3, tests that cannot see their subject.** Forms and rows of ones at `Interval`
  pass with rounded weights. The PR's own comment in `derivative.rs` says so of coefficients,
  and `line_patch` uses the pattern anyway. Sure.
- **Q1, one idea three times.** "All pairs of two binomial rows, row-major" is now written in
  `AxisWeights::of`, in `Form::times` and in `build_bern_weights`. Likely.
- **Q7.** `binomial(n, k) -> f64` stays public beside `binomial_at`, with a comment telling
  certified readers not to use it. That rule was broken four times before this PR, and a type
  or a name could hold it. Likely.
- **Q5.** `the_composite_arm_answers_at_every_carrier_degree` and "No degree refuses"
  (`patch_bound.rs`) promise more than they do (m5, m1). Sure.
- **Q2.** `BinomialRow::Past` returns NaN by comment where its neighbours are typed. Unsure.

## Not done

- No boolean was driven end to end into M1 or M2: they are shown at `curve_face::cross`.
- `ell1100`, `poly1100`, base times at 500 for those shapes, and quadrics past degree 60.
- The PR's own two `topo` rows and its wider suites were not re-run. I ran 18 rows of
  geom-core and 5 of geom-brep unmutated, all green. No CI has run.
- Bit identity is through STEP import and mass properties, not through lofts or booleans.
- `contact` and `carrier_net` were read, and not checked against exact arithmetic.
- My own slip: clearing scratch files I deleted two tracked files in
  `crates/step-import/examples/`, and restored them from git before committing.
