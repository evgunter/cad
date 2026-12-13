
## # Delta review: PR 9120

# Delta review: PR 9120 @ `25e019de00` (since `3b6b60477e`)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No verdict moves against real main `3373a6ba31` in anything I ran. The fixes are two row docs that claim reds their legs do not give (fix item 1(d) is not met at the cap), and one unbuilt row for `ray:mid` that can be built.

Probe branch `embed/widths-as-signs-review-a3f91c` @ `3bfa3c1a8b` (merges the frozen head; pushed). Hosted `gate ok` = success on `25e019de00`.

## Findings by claim

**1. TAKEN items — done, except 1(d).**
- (a)/(b) **held.** Each site fits its kind. The cap's base lean is `positive(base, SELF_INTERSECTION_CORNER)` at the site, a distance in metres (`lean` divides by the normal's length), with its sentence in the comment and the closure doc. NOTE: the table says the base and cap share "nothing (clear)"; in `a_cap_lean_inside_the_band_is_not_read` the cap is a triangle's side and meets the base at the apex outside the cell. It is clear over the reach, which is what the row's doc says.
- Per-θ pins **held**: `acute_in_band` is asserted in all three rows; all three go red under `ray:lever` at ε 1e-6 (4 reds with the spike row).
- `monotone` **held**: two off-centre pole cells, red under `monotone:mid` at all three ε. The "never decided negative" argument is right: the enclosure over the cell holds the centre's value, which is positive.
- Narrow-face row **held**: passes (12 s, debug), table matches the body, three poses, both scalars. The `2Kε` column is not pinned (the body does not say it is).
- **MINOR A (DEMONSTRATED; test/doc honesty) — the cap row's negative legs pin nothing at the cap.** `a_cap_lean_inside_the_band_is_not_read` says "Red if … a lean decided `Zero` is read as clear, or if a decided sign is read as positive whatever it is (`−50Kε`)".
  - Logged leans over the reach: `0.05Kε` leg [5e-10, 1e-3], read undecided (not `Zero`); `−0.05Kε` leg [−5e-10, 1e-3]; `−50Kε` leg [−5e-7, 1e-3]. No negative leg is ever a decided sign.
  - `cap:abs` (any decided sign read positive): row green. `cap:zero` (an enclosure holding zero read positive): row green. `cap:always` (the lean always passes): only the `0.05Kε` leg goes red; both negative legs are still not presented, so something after the lean refuses them.
  - The row is red under flip, mid and read-by-sign. `cap:zero` and `cap:abs` are each red on three other rows (`a_presented_end_holds_the_faces_part_at_random`, `lines_not_of_one_convex_piece_are_local_and_a_rim_facing_a_hole_is_a_strip`, and `an_end_narrower_than_the_band_is_not_read` or `a_cell_past_a_far_edge_facing_away_is_not_vacuous`). The body names none of them; the fix brief asked for the names.
- **MINOR B (DEMONSTRATED; doc) — the strip-end row's straight leg.** `an_end_narrower_than_the_band_is_not_read` says "Red if … a lean holding zero read as a side (the straight one)". Under `strip:zero` and `strip:always` the straight leg stays not presented (row green under `zero`; under `always` only the reflex leg fails). The body's own table has this cell at 0. The reflex leg is real: red under `strip:flip` and `strip:abs`.

**2. No verdict moves against main — held.**
- Fillet model on real main `3373a6ba31` and on the head, both orders: `2v1`×`9v1` `Embedded`, one receipt (13 discharged, 10 splits). Body `Refused` at `2v1`×`12v1`, edge `20v1`, `Departure` on both; discharged 505 → 490.
- Five sweep rows, door logged, head vs real main: `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose` (32 asks), `wedge_end_doors::a_box_over_the_cusp_line_answers_every_op` (24), `a_shallow_dome_holds_at_its_circle::…_at_interval` (15): identical. `a_torus_wall_corner_against_its_cutting_plane::the_fat_rings_narrow_bar_notch_…` (10 asks, 2 receipts move), `pinned_corners_at_the_loft_door::a_circle_elbows_pinched_wall_…` (3 asks, 3 receipts move): no verdict moves.
- Tour: first 48 of 85 bodies (500 s cap), head vs main's readings restored by my switch: all `Embedded`, identical but `rocker/rocker` (246 → 242 discharged). Not against a real main build; bodies 49–85 not run.
- Narrow bodies, head vs real main, both scalars: 54 past the band (1.2K, 1.9K, 3K ε), 0 differences. 36 in the band (3ε, 0.7Kε) on the head: none `Embedded`.
- **Is `fd9ebc138a` enough?** Mostly. The body's sentence is true: main `312fad6da9..3373a6ba31` changes `injective.rs` by one `#[expect]` reason and `clearance.rs` not at all, and the unit's `injective.rs` diff against either base is line-for-line the same. But those 178 commits also change `validate.rs` (96 lines), `geom`'s `conic.rs` (313) and `rim_wedge.rs`, which feed the sites. So the counts (27 receipts, five reds) are the earlier base's; the body should say so. My spot checks above are on the final pair.

**3. Mutant table — reproduced** on 687 rows (my filter, default set; the body's 700 includes slow rows). Reds, flip/mid/zero/abs/lever: leaving 29/3/9/10/1; rise 17/12/12/8/1; column 97/3/3/54/–; line 59/4/5/12/1; monotone 1/1/2/0/1; vcorner 10/0/0/3/0; cap 12/3/3/3/2 (lever = read by sign); strip 8/0/0/3/1; ray 34/0/3/0/1; `quadrant:sign` 3 (6 at 1e-6). Same green cells as the body.
- **MINOR C (DEMONSTRATED at a fixture; test gap) — `ray:mid` can be told apart.** Scan `review_probe_spike_scan`: θ 1e-17…1e-6 by half decades, rims 1e-3/1e-2/1/1e3, cells 0.1/10/1e3 × θ·rim, spike and slit, vertex near or not, ε 1e-9/1e-6/1e-12 (3312 cells).
  - The midpoint differs from the head at 72/78/42 cells, every one `Structural` → `Local`. It never presents where the head refuses.
  - A row: the spike row's `short(1e-2, 3.16e-8, &[vertex(1)])` (and 1e-7) is `Structural` on the head and `Local` under `ray:mid`, at ε 1e-9 and 1e-6. At 1e-12 rim 1e-2 shows no difference; rim 1e-3, slit, θ 3.16e-8 does.
  - Why the per-θ pins miss it: they sample 1e-8 (midpoint not positive either) and 1e-7 at 1e-6 (already signed). The gap is between them.
  - Not a MAJOR: the mutant only renames a refusal. Presentation fixtures are `Interval` only; a body with such a spike is refused by the builder or tier 3 first, at both scalars.
- `monotone:abs`, `ray:abs`: agreed, nothing to pin. `vcorner` mid/zero/lever, `strip` mid/zero: I built nothing new.

**4. Census — held.** Passes at 362/141 on a clean checkout of the head. Against main `3373a6ba31` the unit's whole diff removes exactly the four reads the body names and adds no `.lo()`/`.hi()` in production. Main pins 366/141.

**5. Docs.**
- The four funnel docs: **fixed**, each true on the head. The four audit rows: **fixed**.
- Spike rows: the doc sentences now name `in_quadrant`. Left behind (NOTE): the assertion message still says "a lean at a rounding is no side" (`injective.rs:25138`), and the row and constant names (`…_and_not_at_a_rounding`, `SPIKE_AT_A_ROUNDING`) still tell the old story.
- NOTE: the unit row's 2026-12-06/07 section still reads "A face narrower than the band is not refused at the leans any more … a cap half a band off its base". The cap refuses at the band again, and that width is ε/2. The fix-pass section below it is right.
- `narrow_faces_rows` module doc: "reads a plane corner's sides by their signs alone … so these rows pin what refuses such a face instead". With the cap a distance again the certificate also refuses a narrow strip end itself (`an_end_narrower_than_the_band_is_not_read`). **likely**

**6. Filings.**
- `in_quadrant` issue: corrected as briefed, cost M. It lists three red rows; at ε 1e-6 it is six (the three acute rows too). Its title still says "a rate times an edge's length", which the strip end's same quantity is no longer called. NOTE.
- Strip-middle row closed as no defect: the units argument checks (`|b| = |a|`, so `h·len` is metres).
- Rotation row (P3): it says the lane did not reproduce it. Neither do my 144 bodies (turned 0.3 rad in plane, mirrored): no outcome differs by pose. Fine as filed.
- Twisted loft: **confirmed red on main `3373a6ba31`** and on the head (debug profile), fourth seam 95 discharged at `Interval`, 92 at `f64`, as filed. `work/green`, P2/E: right.
- Hourglass row: not re-run.
- Germ seed: the body says it was not re-run. Fine.

**7. NOT TAKEN — each reason still true.**
- `vcorner`: still only told by flip and abs.
- `leaves_line` mid/zero: `2v1`×`12v1` still refuses on the head.
- Rotation: filed.
- `ray:mid`: the brief's expectation failed, the body says so; MINOR C gives the row.

## Style (delta only)
Exercised Q1, Q2, Q3, Q4, Q5 on every changed hunk of the fix commit `07512223d6`; Q8 not.
- `injective.rs` cap row doc and strip-end row doc — "Red if" lists written from the fix brief's wording, not from the mutants (MINOR A, B). Class: every "Red if" sentence this pass added; I checked these two rows and the monotone row only. **sure**
- `narrow_faces_rows.rs` — the in-band legs pin `Budget { Pairs }` at 4096 as the expected reading, and the doc's "at the door's 65 536 it refuses the same way" is asserted by nothing. A row that goes red when the door learns to decide these. **likely**
- `injective.rs:24165-24181` `acute_in_band` — a test oracle with a hard threshold `θ ≤ 1e-8` standing for two sampled angles; it reads as a rule about angles. **unsure**
- Seven longhand sign reads now go through `enclosure_sign_as`; none left in non-test code. Good. **sure**
- Unit row — "read by sign on the first head, is a distance again after review" narrates history in the landed section. **likely**

## Executed vs read
Executed: topo build with run-time mutants (`WAS_MUTANT=<site>:<flip|mid|zero|abs|always|lever>`, `quadrant:sign`), 46 cells at default ε and the monotone/cap/strip/ray cells at 1e-6 and 1e-12; the spike scan under head and `ray:mid` at three ε; the narrow-face row; the fillet probe, the twisted loft and five logged sweep rows on real main `3373a6ba31` and the head; 90 narrow bodies; the census on a clean checkout; the tour walk (release), 48 bodies.
Read only: the PR body's population counts; `work/` logs beyond the rows named; main's merged hunks outside the turned sites; the hourglass row.

Wall clock: about 1 h 20 min.
