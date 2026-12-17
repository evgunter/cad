MERGE ADDENDUM (R2): PR 8408 near-run, the chain from e921a69dc6 to merge dd74f2d819 (main cf50f8350f), then df018f986d and 2910fc0200.
## Verdict: APPROVE-WITH-FIXES
- The resolutions change nothing fix pass 2 decided, and drop nothing of main's code.
- No body main certifies refuses on the merged tree among the rows I ran. No crossing certifies.
- One coverage finding, m1: three of main's rows lose their pins of main's own bracket reading, and nothing re-pins it.
## Executed on 2910fc0200 (clean worktree, gate profile)
- **Census** (`--run-ignored all --ignore-default-filter`): PASS. `clearance.rs` reads 61/19, which is main's 60/18 plus this unit's `part_gap` (+1/+1), as claimed.
- **`scripts/run-gates.sh`** (`GATE_BASE=cf50f8350f`): pass, so the three `question-mark: not-a-search` markers satisfy the gate.
- **Rows, ε 1e-9: 27 run, 27 passed:**
  - `share_nothing_rows`: all four, including main's two crossing rows and the re-pinned slit ring;
  - `narrow_faces_rows`;
  - the revolved notch's convex corners, thirtieth-band crossing and the hold row;
  - the near-run bodies' fast and medium rows, the fast cap row, and the `part_distance` rows.
- **Not run:** the 2500 s in-band notch row, the other two ε, sweep, and the hosted run.
## The author's account, item by item
1. **Held.** The three markers sit at `by_placement`'s three `?`. Each is a true fallback: `None` hands the part to the cell reading.
2. **Held.** `EngineRefusal` keeps `Sliver{near}` beside main's `BandGap`/`BracketBudget`, in payload and in Display (`git show --cc`: both sides intact).
3. **Held.** `shell.rs:877` splits `Sliver{near: None}` from `Sliver{near: Some}` beside main's `BandGap` arm.
4. **Held** (census above). The roster note keeps both readers.
5. Not re-read beyond the census and gates; the sweep gap row is not in my run.
6. **Held.** The slow-set filter keeps both blocks, and main's needle-fillet and near-tangent-pierce entries are intact.
7, 8, 9. **Held as to verdicts.** Where main refuses by `BandGap`/`BracketBudget`, the merged tree refuses by the unit's held `Sliver{near}`. 2K·ε stays `Embedded`. That follows Ruling B (a held ask refusal outranks every walk refusal but a crossing).
## MINOR
**m1. Main's bracket reading loses its body pins on the merged tree.** Three of main's rows were rewritten to the unit's refusal:
- the dip (`narrow_faces_rows`);
- the 0.3-band notch's whole body (`revolved_notch_bodies`);
- the slit ring (`share_nothing_rows`).

On cf50f8350f these were main's only body rows that reached `EngineRefusal::BracketBudget`: the turned dip, and the notch at Interval mirrored or off-dyadic. On 2910fc0200 no body row asserts `BracketBudget` at all. `git grep 'EngineRefusal::BracketBudget'` over rows and tests leaves only editor-core's display test, plus the notch's matcher arm, whose `at_budget` flag is now always false.
- `BandGap` keeps its turned-slab rows and the notch's `P`/`T` pair read alone.
- Under this unit's asks those bodies can no longer reach main's bracket. Main's bracket budget is now pinned by no body, and a regression in it would go unseen.
- Owed:
  - read the dip and the notch pair alone where the asks do not preempt (`P`/`T` already is), and keep main's `BracketBudget` assertion there;
  - or file a row on main's program, which owns that reading.
- **The slit-ring rename.** Main's "reads its slit by one bracket per pair" is replaced by "is refused by the cap's edge across its slit". The new name says what the row now asserts, so it is honest, but it says less about main's reading, which it no longer exercises on this body. It also rewrites a row EMBED does not own: main's program should be told.
**m2. The re-pinned assertions are weaker than main's.**
- The K·ε slit now also accepts `Budget{RunCuts}`, an undecided reading, where main pinned a bracket across the band's edge.
- `Reads::PartInBand` (notch) checks only `length.1 < band`, where main's `InBand("P", …)` named the face.
- The dip's arm names no part.

Neither weakening hides a certification; both assert less than their docs say ("naming the edge", "the rim's part").
## NOTE
- `a_proved_crossing_outranks…` still stands down with a print below ε 1e-10, as in my last report.
- Wall clock about 35 min (00:49–01:22Z). No token figure is shown to me.
