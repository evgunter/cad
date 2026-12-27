# Review of PR 11808 at bd0e31d478 (range e7b0488063c..11695c32af, and the merge)

**APPROVE WITH FIXES.** No wrong answer found. Both charges are bounds, the mark holds after every operation that carries it, and both repaired readers hold their members over wide weights. What needs fixing is rows that cannot fail for what they name, one false statement about the skin with a refusal behind it that has no row, and stale text.

"Seen" means run; "read" means only read. Line numbers are bd0e31d478's.

## MINOR

1. **No row asks for either charge where a certificate adds it** (`crates/geom-brep/src/pcurve_cache.rs:13006-13009`, `:12420-12422`). Seen. With the seam's charge removed at its call, all 569 `pcurve_cache` rows pass, and so do the 79 rows of this change's suites. With the arc rim's removed, 568 pass and the one red is main's (`a_cone_sections_form_stays_within_its_bound`, below). `weights_apart_rows.rs` calls the two functions directly, yet its docs say "Breaks if the seam's charge is dropped" and "Breaks if the arc rim's charge is dropped". The seam's charge is needed: without it my probe certifies a seam with an envelope of 0 where two members stand 4.7e-13 apart. For the arc rim that is read, not seen.
2. **The seam charge's own row passes with the charge at a quarter** (`weights_apart_rows.rs:55`, "no more than fifteen times"). Seen: `0.5 * reach * apart / least` in place of `2.0 *` is green there and in all 569 `pcurve_cache` rows, and red in my fuzz (5.83e-7 apart against 4.75e-7). The one net and four brackets it draws reach about a tenth of the charge. Over 4,000 random nets members reach up to 0.45 of it.
3. **The skin does not state the mark, and a loft's arc wall at `Interval` never has it.** The PR body ("The skin and the ruled sheet state it where they write one column to every row") and `work/lathe/a-spline-wall-holds-its-weights-as-enclosures.md:45` both say that it does. `skin.rs:1459-1461` calls `NurbsSurface::new`, which finds the mark only in numbers or in one symbol. Seen, two equal sections with an arc:
   - `f64`: constant along v. `Interval`: no.
   - So the volume at `Interval` takes the lane for weights that vary both ways (read).
   - Moving a cap of that prism inwards by 0.05 builds at `f64` and at `Interval` refuses `NurbsLaneUnsupported { edge: 7v1 }`. The same prism with a straight side in place of the arc moves at both. `translates_along` (`offset_derive.rs:1059`) needs the mark.
   - The branch's next commit, c913e00216, closes the unit and says that what is still refused is "each on a row of its own". This has none. Main refused the loft itself, so nothing that built is lost.
4. **`a_seam_of_equal_weight_brackets_is_open_and_of_one_symbol_closed` passes with the rule that it names removed** (`curve_face/spline_face/closed_wall_rows.rs:524`). Seen: with every pair of non-numbers taken as alike in `ClosedIn::of`, it is green. Its bracket, [1, 1.1], is so wide that `spline_net_closes` already answers open, so the comparison is not reached (that reason is read). A bracket well inside the band would reach it.
5. **The curvature arm's row does not ask for curvature** (`patch_bound.rs:1668`): it compares lengths and areas, not `s_uu`, `s_uv`, `s_vv` or the balls. And with the licence at `:1227` asked of the upper end alone, every row passes. The first is read, the second seen. The arm itself holds (below).
6. **Orientation faults with no unit row.** Seen, planted one at a time:
   - `PatchNet::transposed` not swapping its two flags (`props/quad/net.rs:615`): the net rows, the cover rows and 240 topo rows are green. The flag is taken on trust, so a swapped one picks an exact rule that does not hold.
   - `across` in `translates_along` with its axes swapped, and `one_row` read along the wrong axis (`offset_derive.rs:1059`, `:1000`): 240 topo rows green. sweep's rows may catch these; I did not run them.
7. **Text that is now false** (read):
   - `crates/sweep/src/loft.rs:1221`: an arc, "whose weights are no points", refuses typed.
   - `crates/sweep/tests/a_loft_computes_its_walls_in_t.rs:965-970`: a wide weight "refuses at the door", and red where it "admits a wide weight". The body below asserts the opposite.
   - `work/boxfinish/an-iso-arc-rims-end-reads-through-its-map-at-interval.md:27-35` (open): "no `Interval` arc rim reaches the quadrature today". Its condition for measuring is met by this PR.
   - `work/scalar/spline-skin-and-loft-refusals-state-no-standing.md:17` (open) asks for a standing on a variant that is deleted.
   - `Weights::first_wide` (`geom-core/src/spline/weights.rs:77`) has no caller left.

## NOTE

- **The boxes that certify are far narrower than ε.** 30 random arc lofts at `Interval`, ε 1e-9, half width of each bulge as a share of ε: 0: 6 of 6 build; 1e-3: 5 of 6; 0.03: 0 of 6; 0.3: 0 of 6; 3: 2 of 6, both with a volume of rounding's width, so with no arc in them (inferred). Members build in every case. Most refusals are the profile's own gates (`ArcLanding`, `ArcStartOnCarrier`). One is not: a four-sided loft 0.1 across, unlike bulges 0.10 to 0.76, builds at a point and refuses `JoinUndecidedAtRest` for a half width of 1e-14. The title's "over a box" is true and narrower than it reads. Nothing here is a regression: main refused them all.
- `a_cone_sections_form_stays_within_its_bound` went red in 4 of 8 clean runs here on fresh seeds. It is on main's row `work/green/main-red-a-cone-sections-form-leaves-its-bound-at-a-wide-cones-far-level-section.md`.

## What was asked, and what I found

1. **The two charges.** Derivations checked by hand, and both hold. Random nets of degree 1 to 4, weights 0.1 to 10, relative half widths 1e-15 to 0.95, two seeds: 4,000 nets by 8 pairs of members, and 20,000 arc rows. Reached at most 0.45 and 0.92 of the charge that two members take. Through `PcurveCache::certify`, forwards and backwards, at 1e-9, 1e-6 and 1.37e-12: 400 seams each, 148 certified, and no member pair past its envelope (0.23 of it at most). The rest refuse in the band.
2. **`WrittenAlong`.** 1,500 walls through random chains of transposition, both reversals, a motion, a scale and the memo: the mark is on the right axis each time, and `interior_iso_u` over it encloses its members. `over_rows` is read. Elevation and insertion need `ProjectiveScalar`, which `Interval` is not, so they never see a wide weight; `from_u_columns` drops the mark, and numbers are compared.
3. **`patch_bound` and `spline_trim`.** 400 random patches, half widths 1e-9 to 0.5: 10.9 million partials of members, first and second, are inside their cells (9% of the cells' readings are unbounded and claim nothing), as are the balls and the area bounds. 6,000 cells, quartered and restricted: floor, box and extent hold their members.
4. **What was only read.** 1,500 trim images over wide weights: each piece's box holds its members, 30,000 reads. The quadrature refuses such an image in words (`quad_lane.rs:2186`). `offset_derive`: 3,000 walls, held on all 1,000 marked ones, and never on equal brackets or on weights that vary along the direction. On a body, finding 3.

**`f64` against main.** Each changed branch is the same at `f64` by reading. I compared the bits of volume and area of random arc lofts on fda858234c and on the head: all that finished agree (only 7 records: four bodies, one loft and two cuts that refuse alike). The lane's 195 million decisions were not repeated; its listed differences are each explained.

**A body that builds on main and refuses here:** none found. The merge's two conflicts (`.config/nextest.toml`, `sweep/tests/all.rs`) keep both sides.

**Faults:** 16 planted, one at a time. Red: the mark left on its old axis (geom and geom-brep), equal brackets setting it, one end taken for a wide weight in `patch_bound`, `extent` from the lower ends, `weights_constant_along_v` always true, the area gauge asked over intervals, `interior_iso_u`'s axis. Green: seam charge dropped, arc charge dropped, seam charge quartered, a backward seam's row not reversed (this over-charges, so it only refuses), the licence on one end, the seam's comparison (4), and the three of 6.

**Rows run clean:** 79 of geom-brep's and one of topo's at the three ε; `pcurve_cache` 569 and topo's spline and offset rows 240 at 1e-9; geom's nurbs rows 67. `work.py lint`: ok.

**Not run:** `sweep::all`, `editor-core`, the tour, the slow rows, the gates, clippy.

## Style

Questions exercised: Q2, Q3, Q4, Q5, Q6, Q7. Most important first.

- **Q3, sure. Rows on a function stand in for rows on its use.** Findings 1, 4 and 5. In each the doc names a fault that the row cannot see. This is the pattern most worth a look over the PR's other *Breaks if* lines.
- **Q5, sure. The design's "the skin counts by the mark" became "by one value in every channel".** At `Interval` those differ, and the unit's row was reworded as if they did not (finding 3). `a_wall_row_read_in_band_takes_the_lane_a_miss_takes.rs:82` says it correctly, in a test's comment, which is the only place it is written.
- **Q4, sure.** Finding 7. All are references to the deleted refusal by its meaning and not by its name, which a search for `CarrierWeightNotAPoint` does not reach, save the two tracker rows.
- **Q2, likely.** `PatchNet::with_constant_weights` (`props/quad/net.rs`) takes two bare booleans in the order u, v, and `true` is a claim nobody checks. `weights_constant_along(true)` beside it means u. A swapped pair compiles, and finding 6 shows that nothing notices.
- **Q7, unsure.** `cover.rs`'s `over` turns a net, builds it and turns it back in order to set the mark along u. `over_rows` and `from_validated_parts` carry the mark directly.

## Left in place

Worktree `/root/.local/share/cad-work/review-11808`, with the probes and the planted switches (`RA_FAULT=n`, off by default) uncommitted; main's at `/root/.local/share/cad-work/review-11808-main` (its target directory is removed). Copies of the probes: `/tmp/claude-0/s/048966761900/scratchpad/probes11808/`; the faults: `/tmp/claude-0/s/048966761900/scratchpad/faults.py`.
