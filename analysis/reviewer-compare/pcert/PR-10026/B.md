# Review of PR 10026 at d0b1c6058 (merge base a835d55c0): NOT-MERGEABLE-AS-IS. The fitted door accepts a row whose chart point is 8e-2 m off its edge, and main refuses that row.

Everything else I attacked in the bound held. The defect is one case: an image that lies along a seam.

Two rows, both red on the head, are on `(review branch)` . Its first commit's message says both rows were red on the defect. The geom-brep one was then tripping its own guard, and the second commit corrects that.

## MAJOR

**M1. A span that lies along a seam is charged the other side's row only at its two ends. DEMONSTRATED. sure**
`crates/geom-core/src/spline/compose/tensor.rs`, the "An end on a seam" block in `surface_curve_residual`. The comment says a row "touches it at a row end, or lies on it", so the end value "is all the span owes them". That is false for "lies on it": such a span meets the seam everywhere.

- *Mechanism.* An unmoved break is exact and a moved one is an enclosure. Where the moved break has width and the image's window is exactly the seam, `cover_cells` meets the moved copy's cell in its interior and the unmoved cell not at all. The unmoved cell is the one that holds the image's own chart point.
- *Composite.* Knot domain [0.1, 0.8], image at u = 0.8, carrier the first row, one span: the bound is 8.7e-15. The truth is 5e-4 for a control gap of 1e-3, and 0.22 for a gap in weights only. With 8 cuts the weights-only bound is 0.214, still under 0.224. On [0,1] and [1,2] the case is bounded correctly.
- *Through `certify_stated_image`.* Domain [0.1, 0.75]. The image runs up u = 0.75 and then past it. The wall's two boundary rows agree in control points and differ in one weight, over one piece of v that lies between the 32nds the grid cuts at and the 8ths check 3 samples. Result: ACCEPTED, envelope 2.4e-14, dense scan 8.0e-2 m. On [0,1] the head refuses it.
- *Control gap inside the band.* The same row with a control gap of 0.95 ε is also accepted at 2.4e-14, where the scan reads 4.7e-10. So even an honestly closed net has its gap dropped.
- *Merge base.* It refuses all six variants at `MapResidual`, the good ones included.
- *Reach.* The large miss needs a net that `spline_net_closes` calls closed although its rows differ in weight. That is the known gap in `chart-u-period-folds-an-in-band-net-closure-into-no-period`, and this PR is what lets it certify a row.
- Rows: `a_span_along_a_seam_is_bounded_on_both_sides_rows`, `a_row_along_a_seam_whose_rows_part_between_the_breaks_is_refused`. I did not write or test a fix.

## MINOR

**m1. The sweep of pointwise readers is incomplete. Three more read a row's chart point with no cover read.**
- `geom-brep/src/dihedral_side.rs`, `chart_station_jets` (`chart.ders(u, v)`), reached from `topo::edge_wedge`, which tier 3's check 4 composes. DEMONSTRATED: on the PR's own barrel, the rim over [0.95, 1.3] reads `InBand` at `wedge_chart_span`, while the rim over [0.3, 0.95] reads `Crease, Convex`. At u = 1.3 the extension's normal is about 55° off the wall's.
- `topo/src/sector_face.rs`, `spline_normal`: reads `chart_normal_beside` at a vertex's (u, v), which can be past the domain on a placed row. BY-INSPECTION.
- `topo/src/pcurves/mint.rs`, `seam_face`: reads the span's midpoint, so a placed row is safe. BY-INSPECTION.

What I saw fails safe, and `split` takes finished bodies. I have no wrong verdict to show. A smooth join across the seam is where I would expect one, but the construction doors refused my body (`RechartUnvouched`). I did not trace why the span bound is unreadable there. None of this is in the PR's table or filed, and it opens on the same day as the volume and mesher items. sure (that they read off the domain) / likely (that it matters then)

**m2. The seam-gap rows cannot see half of the mechanism. DEMONSTRATED. sure**
They use the domain [0,1], where every moved break is exact. These mutants survive the 18 rows of `m5_pr7b_tensor_compose` and the 11 seam rows of geom-brep:
- `across_seam` without its `below` arm, and separately without its `above` arm (removing both goes red);
- a moved break read as a rounded point, not an enclosure.

These also survive, each run against its own crate's rows only:
- the ends' hull not widened by the other side's value, and a window over a period answered NaN, not +∞ (tensor rows);
- `Past::wrapped` reading one side of an enclosure astride a seam. That is claim 5 at `Interval`, so it is unpinned (geom-brep rows).

**m3. No row pins the volume pad. BY-INSPECTION. likely**
`quad_lane.rs` widens `chord.env` by `2 * past`. The only row checks what `trim_past_seam` returns, not that the lane uses it.

**m4. "Its C4 states the rule this uses" is only half true. sure**
C4 in the README has the cover. It has neither the knot-domain length as a net's period, nor the principal window, nor placement at the span's midpoint: "principal", "knot domain" and "midpoint" are not in its C4. `chart_cover.rs` cites C4 for all three. The README owes the sentence, or the citation should name where the rule lives.

## NOTE

- **n1.** By the PR's own table no suite ran on d0b1c6058, which merges a large `trimmed.rs` rewrite. At this head I ran only the rows listed under "Executed".
- **n2.** An image that only touches u = hi from inside never asks closure, so it is charged no gap. That is right for the chart's own value, but the module doc's "charges the gap where the curve meets it" reads wider. BY-INSPECTION.

## Claims

1. **Enclosure: FALSE for a channel lying on a seam (M1), otherwise held.** Random rational nets closed in both channels, with uneven weights, gaps of 0, 1e-9 and 1e-3, breaks within 1e-9 of a seam, and images up to four periods off that cross, touch or end on seams. About 17,500 finite cases: 49 under-bounds, every one with a channel constant on some control leg, in the two families built on seam values. An earlier run had domains near 1e6 and of length 1e-4 and 1.3e5. It showed a few under-bounds in other families, and I took those for rounding in my reference scan. So far-off and very long or short domains are not cleared.
2. **Gap never dropped: FALSE (M1).**
3. **Closure asked alike:** held by reading. One home, one band, asked of the whole net. The defect is what "closed" ignores (weights).
4. **Placed copy:** held. Ten splits across two bodies, on, beside and far from the seam, ended with `VolumeUncomputable` as the only finding. Description against row by reading only.
5. **Check 3:** held at f64. The astride case at `Interval` is unpinned (m2).
6. **Volume lane:** held. `trimmed_patch_face_rounds` has one production caller, and every chord there passes `trim_past_seam`. On the merged head the seam-crossing body refuses by name and the one cut on its seam finishes. By reading, main clamped every case now refused, so I found no right answer lost.
7. **Sweep: incomplete (m1).** The mesher does take only `AtRestBody`.
8. **Mutants:** I re-ran "gap dropped" (red as listed). Mine that go red: the foot seed not wrapped, and a closed channel not exempted. `stated.rs` without its placement survives geom-brep; by reading, topo's at-rest rows cover it. The rest of the PR's table I did not re-run.

**Cost on open charts:** not moved. 31 to 39 ms on the head against 35 to 38 on the base, same bound to the bit.
**Filed items:** the volume and mesher items are findable and say which goes first. m1's readers are missing.
**Correction to the brief:** none needed. Its "run along a seam" and "agree as points but not in weights" are together exactly M1.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The first two matter most.

- **S1 (Q2).** The comment in M1 carries a soundness argument that nothing enforces, and the module doc repeats it ("a span that ends on a seam"). Both need correcting with the fix. sure
- **S2 (Q1).** "Take a coordinate back into the domain" now has two spellings: `ChartEscape::seed` (`rem_euclid`) and `Past::wrapped`, beside `CoverCell::moved` going the other way. likely
- **S3 (Q1).** `cover_cells` restates `cells_touched`'s open-else-closed rule over enclosures. M1 lives where the two differ: exact breaks against widened ones. likely
- **S4 (Q1, existing).** `chart_station_jets` decides closure itself (`wedge_chart_closed`), although `spline_net_closes` says it is one rule for every reader. sure
- **S5 (Q7).** `Result<Vec<CoverCell>, f64>` uses NaN and +∞ as its error and folds them with `max_bound`. A two-variant enum would say refused or too wide. likely
- **S6 (Q7).** `chart_escape` learns which channels were asked by looking inside a `LazyCell` afterwards. It works, but "not asked" and "open" become one `false`. unsure
- **S7 (Q3).** `the_bound_dominates_a_dense_scan_in_the_cover` has five fixed images and none lies on a seam. A small seeded fuzzer would have found M1. sure

Q6: the volume refusal is disclosed, scheduled and an improvement.

**Ratings**
- Idiom and structure 4: one reading serves limb 2 and the fitted door, and the cover has its own module.
- Test quality 3: strong at the door, blind where moved breaks are inexact.
- Doc and comment honesty 3: the body is candid about limits, but the key soundness comment is false and the README claim is half true.

**Spec deviations**
- Reported: the volume refusal.
- Silent: "that gap is charged, not dropped" is not met (M1), and the reader sweep is partial (m1).

**Executed**
- Scratch probes: composite fuzz, along-seam table, the row's door on head and base, wedge verdicts, splits, timing.
- At the head: `m5_pr7b_tensor_compose` (18 pass), the seam rows with limb 2's closed-operand row (11 pass), 10 env-switched mutants, `work.py lint` (ok).
- Not run: any full suite, the topo test binary, ε other than the default, `flagged_census`.

I fetched and read no other review branch, and saw none.
