# Review: PR 10892, `scalar/the-last-numbers-with-no-tangent`

**Verdict: APPROVE-WITH-FIXES.** The code does what base did: every compared image and decision record is bit-identical. The fixes are to the reason given for admitting a line (finding 1) and to the lift that the new door lets out (finding 2).

**Hash.** The dispatch's `6ac750375f16` does not resolve. I reviewed `6ac750375f1055a385cf55982f7d0dd16fb9a624`, the only commit with the prefix `6ac750375`. It is the PR's head, and the branch tip was still there when I finished. Base is `69a2beeaa57a`.

**Rows.** Pushed on `scalar/review-last-numbers` at `3537788c0e`, in two commits with no trailers. All five pass:
- `crates/topo/src/pcurves/measured_line_rows.rs`: four rows
- `crates/geom/src/curves/periodic_nurbs.rs`: one row

## Findings

**1. MAJOR, DEMONSTRATED, sure. A line is admitted on three points, and readers use it before any certificate, or without one.**
- **What the PR says.** `admit_line`'s doc (`crates/geom-brep/src/edge_nurbs.rs`, above line 1745) justifies the plain value with "the row's certificate checks it over the whole span". The PR body says the same. The PR retires `computed_foot`'s owed marker on that argument.
- **Why it is false for some readers.** These take the derived line uncertified:
  - `pcurve_of` (public, `topo/src/pcurves/mint.rs:461`), then `seam_face_at`, which places a seam's face at the point it is handed, with `FitAllowance::of_image` = `None` for an iso line
  - `edge_wedge.rs:45` `spline_image`
  - `pcurves/tier3.rs` `image_of`, where no row is stored
- **Row.** `an_admitted_line_is_off_its_carrier_between_the_probed_points_at_{f64,interval}`. The chart's moving map is exact at the three probed stations. The admitted column is within the band there and 0.0625 m off its edge at the middle, and `seam_face` hands out that middle point with `allowance: None`.
- **The certificate does not rescue it.** In the same row the certificate refuses the line while `admit_general_image` certifies a general image for that carrier. By reading, the mint refuses there and does not fall through to the general lane.
- **Not a regression.** Base has the same probe and the same readers. What is new is the claim, and the closed marker.
- **The door's bound is not used.** `Probed::across` is always `band.zero()`, and its only production caller drops it (`into_parts().0`). DL5.2 says a value "claims what was checked and no more"; here that is three points.
- **The page has no line.** DL5.2 names two checks, a number's and a fitted image's. A three-point probe of a line is neither.

**2. MINOR, DEMONSTRATED, sure. `decide_admit_line` hands out a `NetLift`, so a fitted net can enter `T` with no certificate.**
- **Demonstration.** I put a production function in `edge_nurbs.rs` that calls `decide_admit_line` with `entered(image, lift)` as the builder and a constant zero probe. It returns a bare `NurbsCurve2<T>`. `cargo check -p geom-brep` passes and `from-computed-sites.sh` stays green. (Reverted.)
- **Why nothing catches it.** The gate censuses callers of `admit_net`, not of the new door.
- **Texts now false:**
  - `geom-core/src/solved.rs:541`: "which only this entry constructs"
  - `edge_nurbs.rs`, `entered`'s doc: "which only the entry constructs" and "Only `admit_net` builds a `NetLift`"
  - the gate's header, line 74: "a lift only it constructs"
- No code in the PR misuses it.

**3. MINOR, DEMONSTRATED, sure. Nothing pins the `carrier_span` half of the PR.**
- With the old `T::from_computed` lift put back at run time, these all pass: `geom-brep` 4031/4031, my 324 selected `topo` rows, and the 133 selected `sweep` tests, with all 122 dumps unchanged.
- With the old line and its owed marker put back in the source, the gate is green too (75 sites, 66 owed), because the row it names is still open.
- So the change could be undone with nothing red. I did not run the slow symbolic rows, the likeliest place for a difference.

**4. MINOR, DEMONSTRATED, sure. The order "stated feet before the closed-form schedule" is pinned by no assertion.**
- Moving `at_feet` after the schedule changes 34 dump entries and fails no test. In the 12 differing files I looked at, the answer is the same and only the record differs.

**5. NOTE, DEMONSTRATED, sure. What the 38-line table leaves out (claim 7).** None of this makes it wrong for generic production calls.
- **A 39th line.** `Sym`'s own impl (`geom-core/src/sym.rs:5759`) is generic over `T: Real`, so it reaches `Sym<Dual>` and needs its own answer before `from_computed` can leave the dual by type.
- **Ten test lines:**
  - `editor-core/src/mate/value.rs` 3119–3121, 3137, 3166
  - `geom-core/src/predicate/allowance_rows.rs` 105
  - `geom-core/src/spline/plan_inputs.rs` 1043, 1217, 1224, 1230

**6. NOTE, DEMONSTRATED, sure. A red row that is not this PR's.** `encl_curved_loft_shell::review_a_twisted_lofts_cap_moves_inward_by_a_few_eps` fails on head and on base alike. It is filed under `work/shell/`.

## Claims

1. **The line's admission: falsified in part.** Finding 1. The door does run the probe inside, and it is closed to a dual (the compile-fail doctest passes).
2. **Three picks are one ladder: held.** `three_picks_answer_and_record_as_one_ladder_at_{f64,interval}` covers every run of up to four candidates (on, in band, off, poisoned), cut into three groups every way. Answers and records are equal.
3. **Same bits: held** on what I compared:

   | Scalar | iso | branch | general image |
   |---|---|---|---|
   | `f64` | 6769 | 1947 | 2687 |
   | `Interval` | 2249 | 8 | 11 |
   | symbolic | 320 | – | – |
   | dual | 202 | – | – |

   - That is 122 per-test dumps with zero differences in result or record. A measured line wins 116 times at `f64` and 22 at `Interval`.
   - The comparison can see a change: the order mutant in finding 4 moved it.
4. **No symbolic identity lost: not settled.** By reading, each place reading feeds one distance, box or seed, and carrier and image meet only in `middle()`. The 320 symbolic iso reads match. No symbolic general image appears in the dumps, and the slow symbolic rows were not run.
5. **"Held" against "place": falsified as wording.** `CarrierSpan::station` returns `Station::Held(chosen_station(…))` for interior stations, and `ssi/certify.rs` wraps `T::from_f64(tb)` the same way. Both are places the code chose, both keep an owed marker, and both read as constants at `Sym`. Behaviour is as before.
6. **Closed to a dual: held**, by reading the bounds, plus the compile-fail doctest.
7. **38 lines, all owed: held.** I redid the draft independently: 38 lines, the same split by item (6/2/7/4/8/3/7/0/1) and the same marker counts. See finding 5.
8. **Why `restated` stays owed: held.** `an_end_that_moves_over_poles_cut_at_a_constant_is_not_the_loop` shows a false velocity above 0.1 at a fixed parameter, where a still loop has 0.
9. **The tests would catch a reversion: falsified for two of eight mutants.**

   | Mutant | Red in `sweep` | Red in the 324 `topo` rows |
   |---|---|---|
   | 1. old `carrier_span` lift | **0** | 0 |
   | 2. stated feet dropped | 3 | 0 |
   | 3. stated feet after the schedule | **0** | 0 |
   | 4. axis swapped | 6 | 3 (one is the PR's own row) |
   | 5. held boundary ignored | 1 | 0 |
   | 6. column at `foot.y` | 3 | 2, both mine |
   | 7. measured order reversed | 1 | 0 |
   | 8. measured lines dropped | 6 | 2, both mine |

## Style

Questions exercised: Q1, Q2, Q4, Q7. The first two matter most.

- **Q1, sure. Two `Station` types in one crate.** `carrier_net.rs:909` adds `Station<T>` beside the public `dihedral.rs:773` `Station<T>`. One is built by `Station::on(carrier, t)`; the other is read by `station.on(carrier)`. Same name, same verb, opposite roles.
- **Q2, sure. An invariant held only by prose.** `mint.rs`, at `measured_pick`: "No lane measures no foot, so there is then none to judge." If a measured line ever arrives without a lane, `T::fitted_lane()?` drops it silently, in a kernel meant to fail loud.
- **Q1, likely. `CarrierSpan::station` nearly repeats `held_station`** (`certify.rs:5163`). Both say "the ends as held, `chosen_station` between", with different end tests: an index in one, a share in the other.
- **Q1, likely. `MeasuredLine::entered` respells the map from two ends to `at0` and `rate`** that `Pcurve::iso_row` and `iso_column` already build. The operation order matters for the bits, and nothing ties the copies together.
- **Q1, likely. `CarrierSpan` is already a name in `topo`**: `census.rs:334` imports `curve_pair::Span` under it.
- **Q4, sure. `docs/predicate-dimension-audit.md` is stale.** The four `pcurve_iso_*` rows credit measured maps, and three of them the start's foot column, to `probe_pick`. Those are now decided in `decide_admit_line`.
- **Q7, likely. One call passes through four layers**: `measured_pick`, the lane's `admit_line`, `edge_nurbs::admit_line`, `decide_admit_line`. The bound is lost at the third.
- **Q7, unsure. `iso_schedule` is a very long closure**, and the shared-row arm builds its input with `stated.held.insert(0, …)`, so priority depends on a vector position. Each pick also re-evaluates the carrier's three probe points, up to three times per edge.

## What I executed

- `geom-core` and `geom-brep` fast sets at unmodified head: 5689 passed, 839 skipped.
- `solved` doctests, `from-computed-sites.sh`, and `work.py lint` at head: all green.
- My five rows: the geom row at head, the four topo rows on the instrumented head. After that run I removed one unused import from the topo file and did not rebuild.
- `sweep` on instrumented head: 357 selected tests. 341 passed, 1 failed (finding 6) and 15 hit my 40 s cap, so those 15 are not results.
- Base against head: 133 of those tests at a 90 s cap on head, none timed out. 132 passed and finding 6 failed, on both sides.
- Eight mutants over those 133 and 324 `topo` rows; mutant 1 also over `geom-brep`.

**A trap I hit.** My first "base" binary had linked head's libraries, because both worktrees shared one target dir. I checked its symbols before using it, threw it away and rebuilt base in its own dir. Every comparison above uses the rebuilt one, which contains none of the PR's symbols.

**Not run:** the slow symbolic rows, the full `topo` suite (stopped at 100 s, so I claim nothing from it), `sweep` tests outside the 357, clippy, and hosted CI. All `topo` and `sweep` runs used my instrumented tree at opt-level 1.

## Deviations

- **Disclosed: `restated` left owed.** Justified (claim 8).
- **Disclosed: `knot_lines` not read.** Fine; the row stays open.
- **Silent: the door is `decide_admit_line`, a third kind of admission that DL5.2 does not describe.** Needs a sentence on the page, or framing the line as an image whose certificate is the check. If that sentence changes what the clause decides, it is Ev's to sign off.
- **Silent: `NetLift` now has two constructors.** Finding 2.
