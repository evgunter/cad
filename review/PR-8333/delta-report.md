# Delta read of PR 8333 (`oneround/link-departure`) after the fix pass

Frozen head read: `4f8e88c5a0c53132fa96536c2c54c709848bd775`, detached, in worktrees of my own; no branch of the lane's moved. First report: `report.md` beside this file, on `09db691351`. Base for every comparison: `2417cd6b9a`.
Isolation: no other review branch, scratchpad, CI artifact or PR comment of this unit was read or glimpsed. I read the PR body (the lane's account) and the orchestrator's message.

## VERDICT: NOT-MERGEABLE-AS-IS, on one finding

The fix pass is good work. All four MAJORs of my first report are fixed or fixed in the part that mattered, the far-side reading survives two new differentials I wrote to break it, the merges and the move-only commits are clean, and the gates pass. One thing stands in the way: a second class of bodies the base decides and the head refuses, which the lane's battery could not see because it is my first battery, whose seed the fix pass was measured against. A freshly seeded battery finds it, and I have its cause.

## Findings

### MAJOR

**D1. A second class the base decides and the head refuses: bodies the base read only at the far parity reach.** `crates/topo/src/link/picture.rs`, `impl Picture<T> for Dir<T>`: `const REACHES: &'static [ArcReach] = &[ArcReach::Near]`. On the point picture a parity arc is read at the probe's distance and, where that reads nothing, again with the reference out at its own reach (`ArcReach::Out`: "it adds readings and takes none away"). The direction picture has only the first. So a link whose probes stand very near the point (edges of 1e-4) and whose references reach far (an edge of 30) refuses in band on the head where the base decided at the far reach. Confidence: sure of the class and of the cause. **DEMONSTRATED**, three ways:

1. A second battery (`probes/battery2.rs`: the first battery's generator with another seed, other lifts and other edge lengths; 3,800 bodies), base against head:

```
3800 bodies, 36 verdicts differ (probes/delta-battery-two-moves.txt):
  34 Unread(InBand) -> Crossing
   2 Rest -> Unread(InBand)          Thorn#231, near the origin and 1 km off
```

2. That body and ten variants on both trees (`probes/thorn.rs`). Edges `e0 ≈ 8e-5` long, `e1 ≈ 29.5` long, `e2 = (−1e-4, 0, 7e-10)`:

```
variant        base   head            variant        base   head
as found       Rest   InBand          e1 /100        Rest   Rest
e2 lift 0      Rest   InBand          e1 /1e4        Rest   Rest
e2 lift 3e-8   Rest   InBand          e2 x100        Rest   Rest
e1 x = -1e-3   Rest   InBand          e2 x1e4        Rest   Rest
e1 x = 0       Rest   InBand          e0 x100        Rest   Rest
                                      e0 x1e4        Rest   Rest
```

It does not depend on the lift; it depends on the ratio of the long edge to the short ones (about 3e5 as found; gone at 3e3).

3. The cause, by experiment on the head: a logger at `metric::settle_at_sides` shows the refusals are `link_wedge` and `link_plane` readings of 1e-9 to 4.4e-9 m, all at exact reaches (every edge here is a line): readings that are honestly in band at the probe's own tiny extent. Giving the direction picture the second reach (`REACHES = [Near, Out]`, `carried` returning the reference at its own extent for `Out`) turns `Thorn#231` back to `Rest`. I did not measure what else that edit moves; it is evidence of cause, not a proposed fix.

The unit's row planned this ("one reach (no `Out`: a direction has no distance to carry it to)"), but that reason no longer holds on the head, where a reference has an extent of its own and `carried` already moves it to the probe's. Neither the row nor the PR body states what dropping the reach costs, and the body's "Nothing else the base decided refuses: … nor in the rest of the battery" is true only of the battery it was tuned on. This is a class for Ev alongside Arc #157, or a fix; either way it is not in what Ev is being shown.

### MINOR

**D2. Six re-planted mutants survive the topo `ci` set (5,014 tests); one is filed, five are not.** `probes/mut2.py`, results in `probes/mut2.log`. Confidence: sure. Each planted alone on the frozen head:

| mutant | result |
|---|---|
| a departure fed its bound from below alone / from above alone | red both ways: `departure_feed_rows` (was a survivor) |
| a face's reach from above alone / from below alone | red both ways: `a_whole_balls_tangent_plane_is_read_at_both_bounds_of_its_reach` (was a survivor) |
| `cusp` at `d0`'s arm; `thorns` at its first horn's arm | red (were survivors) |
| `Dir::side` reads its bound from below alone | red: `dir_rows` |
| a lone vertex passed over in `face_reach_below` | red: 4 rows |
| `crosses` never clears on the extrapolated point | red: `crosses_rows` |
| `kind` at its first end's arm | **survives**; filed (`a-lens-kind-at-its-first-ends-arm-has-no-row`), accepted as a scheduled follow-up |
| `Dir::against` (every turn, lead and side along a ray) reads its bounds from below alone (`exact` forced true) | **survives** |
| `Dir`'s `clears` reads from below alone | **survives** |
| `Dir`'s `offset` read from above instead of from below | **survives** |
| `Dir`'s `carried` is the identity (the reference at its own extent) | **survives** |
| `Dir`'s `cut` at the lesser reach of the wedge's rays and the cutting ray (the withdrawn rule) | **survives** |

The lane's M3/M4 drop a bound inside the agreement itself, which every reader shares, so one `Dir::side` row kills them. Dropping it at one *site* is a different mutant: for a turn, a lead, a side along a ray and an arc's clearance, "read at both bounds" is still held by review alone. The cut is the arm ruling's own sentence ("a cut as a piece's end stands at that far side") and has no row that tells it from the rule it replaced. The first report's M4 is fixed in part.

**D3. The far side's precondition (`wᵢ ≥ 0`) is not held by every caller.** `crates/geom-brep/src/extent.rs` `LeverBounds::far_side` (doc: "`wᵢ ≥ 0`"); `crates/topo/src/link/picture.rs` `Dir`'s `between`, reached from `meet_to_clear` with `t` outside `[0, 1]`. An extrapolated point has a negative weight, so `Σ(wᵢ/lᵢ)` is no longer monotone in each reach and can pass through zero at the bounds from above (it is exactly 1 at the bounds from below, by construction). "All-below and all-above bound it" does not hold for such a direction. The only consumer is `rest::crosses`' note clearing, which needs the point placed decidedly outside at *both* sides, so a sign flip at one side refuses and the note stays: the failure is toward a refusal. Nothing asserts or documents the exception at `between`. Confidence: sure of the arithmetic, likely harmless.

**D4. `Dir::drawn` panics in production past eight rays.** `crates/topo/src/link/dir.rs` `drawn`: `assert!(n < 8, "a direction drawn from more than eight rays")`, over a fixed `[Option<Part<T>>; 8]`. By my count of the readers the deepest composition today is three or four parts (a probe of two against a carried reference of one), and neither battery panicked more on the head than on the base. But the bound is a property of the readers' composition that nothing states, and the repo's rule is fail-loud by typed refusal, not by a panic inside a verdict. Confidence: sure it is there; unsure it is reachable.

**D5. The PR body lists three inherited red source walks; I see four.** On the head, of the 21 slow walks I ran before: 17 pass, 4 fail (`pcurves::lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch`, `live::tests::production_reads_an_edges_curve_only_through_the_view`, `face_normal::tests::no_source_file_folds_the_bit_by_hand`, and `euler::tests::a_fan_mev_rebases_…`, which the body omits). All four were red on `2417cd6b9a` in my first run. Both recourse rosters pass. Confidence: sure.

### NOTE

**D6. Arc #157 (the class going to Ev): the refusal is what the head's own rule gives.** Read, and reproduced in both batteries' first: `Crossing → Unread(InBand)` at both placements, nothing else toward a refusal in battery one. A half plane's direction stands at the face's reach, the base drew its rim 9% past the face, and the deciding reading sits between the two. I did not re-derive the 9.6e-9. Confidence: likely.

**D7. The pinned in-band piece (`rest::crosses_rows`).** The pinned reading is the base's: the row asserts the point picture first and the direction picture alike, and my mutant that never clears turns it red. On "a wrong decided answer rather than a missed refusal": clearing a note can only turn `InBand` into `Rest`; `crosses` returns `true` only where the ends were decided apart, which the extrapolated point never serves. So the worst it gives is a `Rest` for a piece lying in band over a face, which is a missed refusal by definition, and the base's. `meet_to_clear` is called by `rest::crosses` and by `Dir`'s own `meet` and nowhere else. It is filed. Confidence: sure.

**D8. The mutants argued equivalent.** M16 (`second`'s charge from below at both bounds): accepted. With the reading `|k|·l²/2` against a charge `c·l`, definite at the lower bound means `|k|·l/2 > c` there, so the margin rises from there up under either charge; and a Zero is read off the band alone. I worked it and agree. M14 (`parts` with the arm not lowered): accepted on reading only; I did not plant it. M15: accepted as filed. Confidence: sure, likely, sure.

## 1. My first report's findings, each against the code

| first report | on `4f8e88c5a0` |
|---|---|
| **M1** a face with no boundary edge refuses | **fixed.** A lone vertex is read as the point of the face it is (`cover::Boundary::EdgesAndLoneVertices`). My three whole-ball bodies read `Rest / Crossing / Crossing`, as the base. A face with no loop at all would still answer `NoEdge`; I do not know that this kernel can hold one. |
| **M2** corners a few escalations off newly refuse | **fixed for the class found.** Battery one: the 12 `Rest → refusal` are gone, and so are the 30 `InBand → Rest`; my `Corner#135` table reads `Rest` at all twelve settings. A different class remains (D1). |
| **M3** the roster walk red | **fixed.** Both `recourse_roster` rows pass on the head. |
| **M4** the acceptance unpinned | **fixed in part** (D2): the feed's two bounds, the face's two bounds, `cusp`, `thorns` are pinned; five site mutants survive. |
| 5 `Dir::side` at its own arm | **resolved by saying so**: the reader's doc and the PR body now state it, with the reason (a plane carries no arm). |
| 6 the base was not main | **fixed**: the body re-takes every figure against `2417cd6b9a`. |
| 7 the door takes bare vectors | **fixed in part**: `of_dir`, `of_dirs`, `of_chord` take `Dir`; `rise_sign` still takes vectors; filed (`a-sectors-outward-and-a-sheets-directions-are-held-as-bare-vectors`). |
| 8 `settle_at_bounds`' doc overclaims | **fixed**: the doc now names the three callers of `agreed`. |
| 9 `on_carrier` silent | **fixed**: disclosed, pinned both ways (`on_carrier_rows`). |
| 10 three deferrals unfiled | **fixed**: the bare-vectors row is filed; the second unit's acceptance names the two-cubes body; `depth_rows` exists (and the centre is now drawn at `l·cos α`, so the deviation itself is gone). |
| 11 decision counts by reader absent | **not fixed**: the body still gives verdict counts only. Small. |
| 12 no oracle fuzz on the direction picture | **fixed**: `link::dir_fuzz`, at exact unit reaches. My two below go further. |
| NOTEs 13 to 18 | 13 named on the two-doors row; 14 moot (centre at `l·cos α`); 15 moot (`zero_over` gone, `off_reach` one provided method); 16 the picture now declares its reaches and reads nothing twice; 17 in the body (D5); 18 unchanged and right. |
| Style 1 (two octagons), 2 (straddle names), 3 (`let _ = rd`), 4 (`of_tangent` generic), 10 (`rise_sign`/`toward`), 11 (two bools) | fixed: one octagon builder; six constants declared once in `link.rs`; gone; `of_tangent` and the tangent pieces on `Dir` alone; one `metric::rise_sign`; one enum. |

## 2. The fix pass itself

- **The far-side reading: monotone as claimed, where its weights are non-negative.** `of_dir` is `N/S` with `N` free of the reaches and `S = Σ(wᵢ/lᵢ)` falling in each; `of_dirs` is that times the lesser of two terms each rising in every reach; `of_chord` is the distance from the point to the segment between two far points, which does not fall as either moves out (worked: where the foot is interior the derivative is positive, elsewhere it is the nearer end's length). Executed, two differentials on the head (`probes/fuzz2.rs`):
  - one cone in both pictures with every ray at its **own** exact reach (1e-2 to 1e2) and the probe at its own: 15,690 probes read alike, 0 differ, 0 decided by one picture alone, 310 by neither;
  - every reach known only within `[l/3, 3l]`: of 10,734 probes the directions decide, the point picture at lengths all-below, all-above and three random mixes reads alike 53,667 times, refuses 3 times, and **never reads otherwise**.
  The second is the claim the first design failed, and it holds. The exception is D3.
- **From below and from above at each mint**: `of_departure` takes the edge's reach whole; `on_face` takes `Between { face_reach_below, face_reach_from }`; `lesser_of` folds `LeverBounds::min` (each bound the lesser of the two's); `drawn` carries its parts' reaches and takes the side at the reading. `between` and `offset` read from below *on purpose* (to fix a probe's direction once and to place a meet); mutating `offset` to from-above survives the suite (D2), so that choice is unpinned.
- **`meet_to_clear`**: clears only where the point places decidedly outside (`if place != Some(Place::Outside) { notes.in_band = true }`), and only `rest::crosses` reaches it besides `meet` (D7).
- **The merges of main**: `git diff --name-status bdc488b88d 4f8e88c5a0` adds only the unit's own files; nothing main deleted comes back. Main's `reads_given_departed` and `reads_tied_departed` are generic over the picture and unchanged in logic. `scripts/gates/lever-doors.counts` is gone with main's replacement; the unit's two moved sites carry `// census-origin:` markers (`link/picture.rs:11`, `cover.rs:794`). `GATE_BASE=origin/main scripts/run-gates.sh` exits 0 on the clean head.
- **The move-only commits** (`5e094287c6`, `9ec7f42140`, `6947b43a9a`): move-only. Compared as line multisets, what differs is `mod` lines, `use super::*`, three visibilities raised to `pub(super)`, `super::` paths one level deeper, and rustfmt's re-wrapping. The third also teaches the doors row to read `link/rest/apex.rs`, which the move requires.

## 3. The battery, both directions

Battery one (the first report's, 3,800 bodies; the lane's 3,812 adds twelve): **49 moves**, as the lane reports.
- toward a refusal: 2 (`Arc#157`, `Crossing → Unread(InBand)`, both placements);
- between two decided answers: 0;
- toward a decision: 45 `InBand → Crossing`, 2 `Curved(Unreadable) → Crossing`.

Battery two (new seed, 3,800 bodies): **36 moves**.
- toward a refusal: 2 (`Thorn#231`, `Rest → Unread(InBand)`, both placements): D1;
- between two decided answers: 0;
- toward a decision: 34 `InBand → Crossing`.

Panics (the fixtures' own, on degenerate generated corners) are equal on base and head in both.

## 4. Style, on what the fix pass added

Questions exercised: Q1 (read for a second spelling in `dir.rs`, `picture.rs`, the metric door), Q3 (fifteen mutants), Q4 (the dropped reach's stale reason), Q5 (docs against code in `dir.rs` and `extent.rs`), Q6 (each disclosed change and filed row), Q7, Q8 (`dir.rs` end to end; `picture.rs`' `Dir` impl end to end; `link.rs` not).

1. `dir.rs`: `spread` and `spread_at` are one function under two names and two visibilities, the second a one-line forward of the first. sure.
2. `dir.rs`: `Dir::on_face`, `Dir::ruling` and the test-only `Dir::at` have one body (`Self::one(u, reach)`). The names carry the meaning and the type carries none, so "only named constructors mint a direction" is a convention a fourth caller can pick from freely. likely; taste.
3. `dir.rs` `drawn` merges two parts where their units are equal component by component (`told_reading()` on each of x, y, z, spelled out three times in a closure). Two rays a rounding apart stay two parts, which is sound but is what fills the eight slots (D4). unsure it matters.
4. `picture.rs`: the reason for `REACHES = [Near]` on `Dir` is in the unit's row ("a direction has no distance to carry it to") and no longer true of the code beside it, where `carried` moves a reference to the probe's extent. A premise the fix pass invalidated and nothing re-read (Q4); it is D1's cause. sure.
5. `picture.rs` `Dir`'s `carried` ignores the reference's own extent entirely: `lesser_of(self.unit(), q, [])` is "this unit at `q`'s extent", not the lesser of anything. The name `lesser_of` with an empty `more` reads as a fold over one. sure.
6. `Dir`'s `cut` clamps `alpha` and `beta` at zero (`.max(T::zero())`) with no sentence on when either would be negative; its caller has already decided the ray strictly inside the wedge. A guard without a stated case. likely.
7. `extent.rs`: `settle_at_sides` takes `exact: bool` from its caller, who computes it separately from the closure that reads the sides. Forcing it `true` at `Dir::against` is the surviving mutant; the flag and the reaches it describes can disagree and nothing ties them. sure.
8. `Picture` still has one-sided methods: `ball_of` and `near` (nothing and `None` for `Dir`), `meet_to_clear` (the same as `meet` for points). Fewer than before (`point_ball`, `zero_over` gone). sure.
9. `crosses_rows` pins a reading its own doc calls "a point of no standing … not as a claim". Honest, and filed; a row that pins a known wart needs its file to be picked up or it becomes the contract. sure.
10. The PR body's mutant table and the rows' docs name mutants by number (`M19b`, "the re-planted mutant") that live only in the PR body; a row's doc that says which mutant it pins will not be readable once the PR is merged. likely.
11. `self_touch_curved.rs` grew by 254 lines of rows built from battery body numbers (`Corner#135`, `Arc#157`). They are good rows; they are also the battery's seed frozen into the suite, which is how D1 was missed. Where else: any future fix pass measured against a reviewer's fixed-seed battery. likely.

## Rubric (the fix pass)

- **Idiom and structure: 4.** One octagon, one rise, constants once, the tangent pieces on one picture by type, `Dir` in its own file with a real invariant; the eight-slot array and the `exact` flag are the rough edges.
- **Test quality: 3.** Most of what survived last time is now red, and the both-bounds claim holds under my differential; five site mutants still survive and the suite was tuned on one seed.
- **Doc and comment honesty: 4.** The body corrects its base, discloses the class for Ev, files what it leaves; "nothing else the base decided refuses" overreaches.

## What I executed

- Battery one on the head against the base's log: 3,800 bodies. Battery two on both trees: 3,800 bodies each.
- The whole-ball probe (3 bodies) and the `Corner#135` table (12) on the head; the `Thorn#231` variants (11) on both trees; a trace of its refusals and the far-reach experiment on the head.
- Two two-picture differentials on the head: 16,000 probes; 10,734 decided probes against 53,670 point readings.
- Fifteen mutants, each against topo's `ci` set (5,014 tests): 9 red, 6 survive.
- The 21 slow source walks on the clean head (17 pass, 4 fail, all four red on the base); `scripts/run-gates.sh` (exit 0).
- Three move-only commits compared as line multisets.

Not executed: ε other than the default; the `Interval` lane for my own bodies; sweep, verbs, pncad; the suite-wide verdict logger on this head (the lane's table is its own; my battery and differentials stand in); M14; hosted CI was not read. `link.rs` was read in the parts the fix pass touched, not end to end.
