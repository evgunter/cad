# Review of PR 11730 at ba055bd20f

**Verdict: NOT-MERGEABLE-AS-IS, for a test alone.** The kernel change is sound in everything I could drive. One row that the PR changes goes red about 1 run in 15 (M1). With that fixed it is APPROVE-WITH-FIXES.

Base: 9a7dc95c25, the head's second parent. Probes and outputs: `probe/11730/` on `review/a-touch-is-one-question`, at 330db06879.

## MAJOR

**M1. `a_box_and_its_member_that_cross_record_alike_over_rulings_and_norms` reds at random.** DEMONSTRATED, sure. (Sent early.)
- Its new last line asserts `touched.iter().all(|&n| n > 0)` over a seed that varies. Touches along no ruling are rare in its draw.
- 12 of 177 seeds red at effort 1, ε 1e-9. At 1e-6 and at 1.37e-12, 3 of 60 each. Replay: `CAD_FUZZ_SEED=2002`, `1002`, `6` or `36`.
- No product defect is behind it: green at effort 40.
- It is in the slow set, with no pinned seed and no nextest retry. `implementer-discipline.md` §8 forbids the mix.
- It also shows how little the row says of touches along no ruling: the count is often 0.

## MINOR

**m1. A refusal does not come back "unchanged": a straddle is logged under another name.** DEMONSTRATED, sure.
- The caller gets `TouchStraddle` and the log holds `Touch`, on the same margin. On main both are `TouchStraddle`. The door records under its own name (`read_in_turn_with`, `Indeterminate { predicate: name, .. }`).
- So the body's point 2 is false for a straddle, and so is `record`'s doc in `contact.rs` ("an undecided piece's cause is one the log holds").
- Little rests on it. Finality and margin agree in all I drove, and a drive does not carry the name of a refinable escalation.
- The PR's own row asserts that the two names agree, and passes only because it never draws a straddle: K is 10, its covers reach 6 times the points and its arms 5. At `CAD_AMBIGUITY_K=3`, `CAD_FUZZ_SEED=1` it reds with `[Touch]` against `[TouchStraddle]`.

**m2. Two of the brief's four mutants survive.** DEMONSTRATED, sure. All 101 `contact::` rows ran, and the `edge_wedge::` and `reach::` rows for these two.
- **`FoldBinds`' escalation kept on the log: survives.** The row's points, arm and cover are constants and do not move with the box, so the weighing is never open. That is the case the body's point 1 is about. My draw, whose lengths move with the parameter, kills it.
- **The identity's refusal handed back in place of the bound's: survives.** No row draws an identity that fails to prove. My draw does not either.
- Killed: `asked_bare` left out (2 rows red), the identity asked first (at least 5 red).

**m3. The new P2 row's cause is incomplete, and a document reaches it.** DEMONSTRATED, sure. Old: main does the same.
- The row (`a-folds-arm-near-its-points-…`) says "by reading, no document seen". Document: a 45° turn filleted at 0.5 m, extruded 0.2 m, its flat side short enough that the walls' points reach k radii from the seam (`near<k>` in `r11730_docs.rs`).
- k = 1.0: records part at ± 1e-3, ± 1e-6 and ± 1e-9. This is the row's cause: `FoldBinds` is Zero at the nominal and open over the box.
- k = 0.9: `Parted` at ± 1e-3, alike at ± 1e-5. k = 0.5: records part at ± 1e-3, alike at ± 1e-6. Here `FoldBinds` is decided alike. What parts is `CoverRead::HoldsPoint`: a wedge's reading leaves 4 of its 8 open and silent over the box.
- So it is any fillet longer in radius than its walls' reach, and not only one near it. The row's "Done when" (a box across the crossing) would miss that. The priority may want another look.
- k = 1.1 at ± 1e-3 is `Parted` on main and certifies here.

**m4. A row is closed with its "Done when" unmet.** Document DEMONSTRATED, likely; the rest BY-INSPECTION, sure.
- `a-touch-decided-by-its-identity-…` asks that its document (a tangent arc of 1 m ± h) certify at ± 1e-3. Its closing note says the document "needs the tangent arc's own reading as well", and names no row for that. None is on this head that I found; `log.md` cites `a-radius-typed-with-a-tolerance-…`, which is not in the tree.
- As I author it, it certifies at ± 5e-6, and is undecided at ± 1e-5 and ± 1e-3 with one leaf. At ± 1e-5 the extrude refuses on `MappedSource`, on main too.

## The claims

1. **Holds** at `touch`. In 131k checks of a Zero over a box against a member, none was unsound against the longest the reach can be there; 31k had the arm within a width of the points. Same at the other two ε. NOTE, BY-INSPECTION, likely, old: a cover whose own `holds_points` is open over the box is taken as holding, so "a bound from above at every member" rests on the vertices being on their surface.
2. **Holds.** A touch on main could leave `Touch`, `FoldBinds`, `TouchStraddle` and, by reading, `HoldsPoint`. The last was already off: `explore` reads the cover first, in a run that is dropped, and `EdgeReach` keeps it. The nominals agree: 8 steps fewer (4 `Touch`, 4 `FoldBinds`), `HoldsPoint` 8 on both trees.
3. **One escalation, once, with main's finality, but see m1.** The callers that pass over a refusal read the value handed back, which is main's, and drop or absorb the log as before (BY-INSPECTION).
4. **Holds.** A missing or infinite reach from above gives no Zero, and a reach of zero gives one. That a norm may vanish I only read; two existing rows hold it.
5. **Holds** by reading: `bound_or_identity` is untouched. The new row drives width 0 only, so no box over the band's outer edge has a row.
6. **Holds.** A touching cover leaves exactly one `Touch` Zero, by the one decision or by the first piece's. The author's row at effort 40 found no counterexample. The line drawn in `a-contact-reads-mixed-…` is right.
7. **Holds where it could be tested.** `f64`: 30 drawn rounds of six documents, all valid and bit-identical to main. Drives, one leaf, ε 1e-9:

| document | main | here |
|---|---|---|
| 45° ± 2e-5 | certified | certified |
| 45° ± 1e-3 | `Parted` | certified |
| 135° ± 1e-2 | `Parted` | certified |
| near 1.1 ± 1e-3 | `Parted` | certified |
| near 0.9 ± 1e-3 | `Parted` | `Parted` |
| near 1.0 ± 1e-6 | `Parted` | `Parted` |
| plane and cylinder wall ± 1e-5 | undecided | undecided |

   No width that I tried on main was lost. Two gaps:
   - Plane and cylinder stops in the profile, so it says nothing of the touch.
   - "Tangent at one member and not another" certified nowhere (four boxes about a bulge), but the witness records no touch, and most leaves stop before the contact. That case rests on the drawn rows.
   - NOTE, unsure: my square turned by 0.3 rad at ± 1e-3 is undecided in the profile with one leaf, where the table has "whole, in one leaf". I may have authored it otherwise.
8. See m2 and M1. `proved > 0` is also a floor on a varying seed (§8), but was green at 400 of 400 seeds.

## Style

Exercised: Q1 to Q8. The first two matter most.

- **Q1, Q7, sure: the question has its reading's name.** `ContactRead::Touch` is both the door's name and the predicate decided inside it. `read_in_turn`'s doc warns of just this ("a caller names its question for itself"). It is the cause of m1. `crossing_sign` does it too, and argues it.
- **Q4, sure: `reach.rs`, `ReachBounds::above`** still says "This verdict is the answer's only record: a splice that dropped it would let two runs answer differently unseen". `touch` now drops it. The code is right and the sentence is stale for this caller. `cover.rs` `holds_points` has the same sentence.
- **Q1, likely: three layers, none idle.** `bound_or_identity`'s two `sealed` runs are still needed, or an escalation would stand beside the answer. But it is a hand-held "try these in turn" inside the door that exists for that (`ask_in_turn`), and under `touch` its choice between splicing and dropping verdicts does nothing. Only `on_plane` needs it.
- **Q1, sure: `Magnitude` and `Sign` are mapped by hand** three times in `touch`, and once more in its test. `Sign::Negative` has to be given a meaning that it cannot have. `Magnitude` is no `Answer`.
- **Q4, likely:** ledger F84 says the answer stands "by its own record", which for a touch is now the door's. The audit's table lists other reader-door questions, and not this one.
- **Q3, sure:** `a_pair_that_misses_asks_no_identity` has a case that touches and one that does ask.
- **Q5, likely:** the body opens with "A round whose radius has an everyday tolerance certifies". Not where the radius is longer than its walls' reach (m3).
- **Q8:** the new prose in `decide_cover` and `touch` is short, and true but for m1.

## Ran and read

- **Ran:** the `touch` harness on both trees; the mutants; the seed counts; the documents on both trees at ε 1e-9.
- **Only read:** the callers, `k_stats`, `classify_replay`, `vdiff`, the ledger, E6. E12 I did not read in full.
- **Not checked:** the body's price table, its cells at the other two ε, the hosted runs.
