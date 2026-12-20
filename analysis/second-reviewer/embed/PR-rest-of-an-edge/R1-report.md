9669 REVIEW R1
**Verdict: APPROVE-WITH-FIXES.** Head `b1804a8b4eb`. Probe branch `embed/rest-of-an-edge-review-35e4ab` @ `e11d64fe16` (no PR).
The reading is sound on everything I could throw at it and the stall only ever refuses. The pins are the problem: no asserting row reads a rest, a NoRest or the level, and five semantic mutants survive them. Fix M1 before merge; m1 is the top text fix.

## MAJOR
**M1. The pins can pass nearly empty (claim 7 FALSIFIED). DEMONSTRATED. Test gap.**
- No asserting row reads `RestRead.rest`, `Split`, or `NoRest`. The four `rest_rows` rows assert head lengths only: one edge on the neck, two per `s` on the pyramid. The cube, the tongue, "40 Clear + 8 InBand" and the ratio 1.0000 exist only in the two `#[ignore]`d prints. The neck row runs "in band" and "clear" through identical assertions, so the pinch (the unit's own subject shape) is never asserted refused.
- Mutants, as runtime switches (`REVIEW_MUTANT=…`, `part_distance::review`), against `rest_rows` + `near_run::rows`:
  - author's: `head_never_stops` RED (4 rest rows); `rests_shared` RED (near_run row, 2 neck rows); `rests_off` RED (near_run row, 4 rest rows); stall removed: below.
  - mine, **SURVIVE all 9 rows**: `carrier` (plane-cell and station taken without the trim test); `reach_half`; `level_band` (drop +ε; the rows take the level from `head_level` itself); `norest_always` (every split NoRest); `norest_near`, `rest_on_touch`; `foot_unclamped` (boundary edge continued past its ends); `convex_any`.
  - mine, RED: `reach_zero`, `rests_swapped`.
- What the survivors do, by my oracle on the author's own fixtures: `carrier` → heads 9.1e7 × the level on the pyramid, 8 false NoRest per `s`; `foot_unclamped` → 1.17 × (pyramid), 1.67e6 × (tongue); `reach_half` → 1.016 × (cube), 1.29 × (pyramid); `norest_always` → 708/708 NoRest; `level_band` → cube 32 of 48 rests InBand.
- The soundness bound `len <= 1.05 * plane` carries 5% slack, half an ε-step of the level.
- A ready pin: `rest_review_probe::heads_and_rests_against_the_closed_form_distance` (closed-form distance to a plane polygon, every head and rest sampled). It kills `carrier`, `reach_half`, `level_band`, `norest_always`, `foot_unclamped`. 23 s for the six fixture bodies, so slow-set or cut down.

## MINOR
**m1. The wired stall refuses with text that is false for its pair. BY-INSPECTION, sure. Contract.** `ask` runs only where `!sh.is_empty()` (`clearance.rs:2978`), so its new `BandGap` (`part_distance.rs:2033` on the probe branch) always names two faces that share an edge or vertex. Both renderers say otherwise: `clearance.rs:1645` "…which share nothing, lies in […]" and `shell.rs:885` "two walls that share nothing may stand within the ambiguity band's width". The field doc calls `separation` "the two faces' least distance"; here it is one part's distance (the faces' own is zero). The variant doc was extended, the words were not.
**m2. `STALL_CUTS = 256` is pinned by nothing near it. DEMONSTRATED. Test gap.** `REVIEW_STALL=n`, topo fast lib set (4,341) + the whole-slit-ring row: n=2, 4 → 2 fast rows red (`clearance::part_distance::rows::the_witness_search_finds_the_point_over_a_hole`, `share_nothing_rows::a_turned_slab_a_hair_over_the_band_refuses_at_its_caps_across_the_edge`); n=8 → the first of those; **n=32 → all green, slit ring 12.3 s against 19.0 s**; n=4096 → slit ring red. So real asks do sit idle 8+ cuts and then decide; where the longest such run sits between 32 and 256 is unmeasured. The constant's doc argues from prose, with no measurement.
**m3. The near_run row says it builds "an edge with both ends on what they share" and does not. DEMONSTRATED. Test gap.** Its `two` fixture shares v1 and v3; no edge joins them, and the expected vector holds no `[true, true]`. My `rest_review_probe::listed::…` builds four cases it lacks, all read right: v1+v2 without edge 1 → `[true, true]`; a second edge between a shared edge's ends → `[true, true]`; a closed edge on a shared vertex → `[true, true]`; a seam at a shared vertex → listed. No real body in any row or probe has a both-ended rest (0 of 1,452), so two heads meeting is exercised nowhere end to end.
**m4. Claims in the PR body and filings. Doc or claim only.**
- "Rows: … head and rest on the cube, the slotted pyramid, the neck and the tongue": see M1.
- Mutant 3 "misses its time bar": on my run it goes red on its refusal assertion (`Budget RunCuts`, `share_nothing_rows.rs:324`), in 10.5 s.
- The unit item says it owes "the stall stop for rests that end at RUN_CUTS". The stall shipped does not stop them: the 4 pyramid rests at s=1e-6 (and 4 at s=1e-5) still end `Undecided Cuts`, because the high end keeps creeping and resets the count.
- The P1 trim row's line cites are off: `ask` is `part_distance.rs:1821` (cited 1774), its `distance_to_face` call 1884 (cited 1821), `distance_to_face` 631 (cited 640).
- Blockers 2 and 3 have no row of their own; they live in the unit item's section.

## NOTE
- **N1. The dispatch's DESIGN quote is superseded.** "followed … to where it first leaves the band" is not in `docs/DESIGN.md` at this head; PR 9619 replaced it with head/rest text. It survives in the PR body's Why, the fork log and work files. Claim 4 answered against the text as it stands.
- **N2.** `foot_on` clamps to the middles of the span's end enclosures (`place_mid`), so at a body held as enclosures a foot can lie past a member's true end by half the enclosure's width. Rounding-size on every fixture; unbudgeted. unsure.
- **N3.** `split` drops `Within.stop`. A head ended by `RunStop::Cuts` hands over a rest that starts inside the band, which then refuses as InBand: a gap named where a budget was the cause (blocker 2's shape; `refusal-text-is-not-cause`). likely.

## Claims
1. **Head within `head_level` from above: HELD.** By inspection every convex set is on the trimmed face (a boundary vertex; the segment between two clamped feet on a straight edge; one point of a curved edge; a station the point door places In; the segment between two feet in a plane cell decided Inside), and the Lipschitz arm is a triangle inequality on the piece's enclosure radius, stronger than half-length, bounds taken `hi` and summed outward. By run: oracle over 1,452 rests (cube, pyramid s=1e-3…1e-6, tongue, 16 thin prisms): worst head sample 1.000000 × level, 0 unsound, chord/true-leave 0.9995–1.0000 (my ladder's step). f64 only for the oracle; at Interval I re-ran the author's measurement (same outcomes).
2. **`rests_beside`: HELD** (m3's cases included). Not built: an edge stored against its curve's sense (`Rim.ends` is documented start-then-end).
3. **NoRest: HELD.** Parameters are exact f64s and pieces closed, so `start >= end` is coverage. 40 NoRest on thin prisms, none with a point past the level. Two heads meeting: not exercised (m3).
4. **Matches DESIGN: HELD, conservative.** A head stopping short only starts the rest inside the band and refuses; nothing concedes a stretch past `head_level`. Wired, it would certify: every head point ≤ K·ε+ε, every rest point past K·ε, no length gate. A head can be long: thin triangle, 0.5 m within the band, Clear rest; that is what the text grants, with wholeness the backstop. Valid edges refused: only the 8 disclosed `Undecided Cuts`.
5. **Stall: could not falsify.** Shadow mode (stall noted, reading run on as main's): 0 stalls in the fast set; in 31 slow part-ask rows (near_run_bodies f64, cap_rows, tongue f64 less far-corner, revolved notch, narrow faces, depth, lens pencil, share-nothing) stalls occur only in the whole slit ring at exactly K·ε, and every one ends `Undecided(Cuts)` on main's reading, never Clear. Slit widths 1.001–3 band (f64, 16 asks; Interval, 6): Embedded both ways, 0 stalls. Verdicts by name: identical but the slit ring's reason. By inspection "idle" resets on any strict move of either end, so slow bracket progress is safe; a plateau of more than 256 pairs tied at the least low with the high still would be cut off. None found.
6. **Nothing wired moves elsewhere: HELD.** Only `rest_reads` calls `split` and `rests_beside`. Expects are per item. I did not build the no-feature lib to see them fulfilled.
7. **FALSIFIED** (M1, m2, m3).
8. **Measurement: HELD.** f64: cube 48 Clear; pyramid 1e-3 144 Clear, rests 1.70 s; pyramid 1e-6 140 Clear + 4 Undecided, 4.24 s; neck 100 → 48 Clear; neck 0.5 → 40 + 8 InBand; tongue 84 Clear, 1.09 s; ratios 1.0000.
9. **Cost: HELD.** Alone, best of 3, opt 1: neck rows 0.088 / 0.101 s; pyramid rows 0.084 / 0.118 s; near_run row 0.007 s; slit pair row 0.155 s. Whole slit ring 19.0 s. Filings: m4.

## Style
Exercised: Q1 (prose and constants greps, own reading), Q2, Q3 (mutants), Q4 (grep of `BandGap`, `RunCuts`), Q5, Q6, Q7. Q8 not done: `clearance.rs` is 16,955 lines; I read its diff and spots.
- `part_distance.rs:791-806`, `geom-brep/src/descent.rs:1-45`. A hand-rolled stall (own counter, own constant, both ends) beside `Descent`, the declared one home of "the stop rule of a certify-and-refine loop", whose census of loops is not updated. The inline comment names the share-nothing stall as its twin. They differ: that one refuses only where `in_band(lower)`, else Open; this one whenever idle, low of zero included. sure.
- `part_distance.rs:1-45`. Module doc still says "the two asks", and "refined … until its low end passes the band or its high end falls inside it, under RUN_CUTS"; no head, rest or stall. sure.
- `part_distance.rs:1925-1940`. `ask`'s doc lists what it can return and omits `BandGap`. sure.
- `.config/nextest.toml:39-49`. Still "29.8 s … readings that run to RUN_CUTS"; the PR moves it to ~19 s by a stall and does not touch the file. sure.
- `part_distance.rs:1046-1063`. `within_band_from`'s doc lists the convex sets and omits the plane cell decided Inside, which the code and the PR body have. For two feet on a straight edge it does not say the set is the segment between them. Otherwise the argument checks against the code. sure.
- `part_distance.rs:892-898`, `:905-993`, `:200-203`, `:811-815`. A thread-local override inside production `head_level`, a `cfg(test)` field on `Pair`, a tally call in the hot loop, `probe::rate`. Measurement kit woven through the wired path; it reads as scaffolding. sure.
- `clearance.rs:412-712`. `rest_reads` carries seven `cfg(test)` / `cfg(not(test))` pairs; half of `RestRead` and `RestLine` is "test builds; None elsewhere". The `feature = "test-support"` arm has no caller outside the lib's own tests, so `pub fn rest_census` and `pub struct RestLine` are public API for nobody. likely.
- `clearance.rs:470-472`, `:621-623`. "// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing" on two measurement functions reads as a pasted justification. unsure.
- `rest_rows/rows.rs:242-330` and `:383-470`. Two ignored measurement rows over the same bodies, with `report` / `report_f64` / `door_secs` near copies. likely.
- `rest_rows/rows.rs:243`. "`[topology.tiers]`'s proposed two levels": status scaffolding after ratification. `part_distance.rs:945`: "(Designer A's sign check)", a process reference in code. sure.
- `rest_rows/mod.rs:8-43`. `time_the_part_asks` times part asks, not rests, and four items in `tongue_rows` and `vertex_alone_rows` went `pub(crate)` for it. likely.
- `part_distance.rs:1229-1269`. A fourth `foot_on` in the workspace, an eight-step Gauss–Newton beside `geom_brep::stopped_foot::foot_on` and geom's foot doors; the 8 and the probe's 0.01 are bare. unsure.
- `part_distance.rs:861-873` and seven more. The same seven-line `cfg_attr(expect(dead_code))` eight times. Reasons are true; "a follow-up" names no item. likely.
- `share_nothing_rows.rs:283-284`. The new arm takes any `BandGap` with `lo <= k`, zero included, where the arm beside it asks `zero < lo`. likely.
- `near_run.rs:354-355`. The comment of m3. sure.
- Not in this diff, met on the way: the module doc's "A station of a cell not decided inside is never taken as on the face" against `place`'s undecided arm (`part_distance.rs:716-730`). unsure.
- Class: text that cites the old budget stop or "share nothing". I swept `BandGap` and `RunCuts` in `crates/topo/src` and `.config`; not the READMEs past a grep, nor `sweep`.

## Spec deviations
- Author's: the ask is unwired (three blockers); two rows' reasons ride the wiring; the trial wiring is reverted in the net diff, and the body's account of it matches the unit item.
- Not reported: `BandGap` reused with its text (m1); the owed stall not delivered for rests (m4); `rest_rows` asserting less than the body says (M1).

## Rubric
- Idiom and structure: 3. A sound, small core; a second stall beside `Descent`, and instrumentation through the wired loop.
- Test quality: 2. Five of ten semantic mutants survive; nothing asserts a rest or a NoRest.
- Doc and comment honesty: 3. Site docs match the code; module and `ask` docs, the nextest note and the refusal text lag; one row comment names a case it does not build.

## Executed, against read
- Executed, gate profile (opt 1, line tables; incremental on, so timings are not the gate's to the digit): the six new rows timed alone ×3; the author's measurement row at f64 and Interval; 16 mutants × 9 rows; the oracle as built (1,452 rests) and under 6 mutants; the listing probe; the neck at 12 pinches (InBand below the band, Clear from 1.0 band up); fast lib set ×9 (as built, shadow-logged, `stall_1`, `stall_off`, n = 2, 4, 8, 32, 4096); the whole slit ring ×8; the slit-width sweep; 31 slow rows ×2. Not run: tongue far-corner rows, Interval slow rows, sweep, `topo::all`, clippy, the no-feature build. Hosted CI not read.
- Read: the unit's diff whole; `near_run.rs` whole; `rest_rows` `mod.rs`, `at_f64.rs`, `rows.rs` whole, `neck.rs` in part; `part_distance.rs` lines 1–154, 560–1361, 1925–1965 and the diff's other hunks, about half the file; DESIGN `[topology.tiers]`; PR 9619's body and comments; both new rows and the unit item.
- Wall clock: about 65 minutes.
