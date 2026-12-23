# Unit: a length or a clearance on the allowed side of its limit gets its verdict

Row (P1): `work/scalar/a-value-on-the-allowed-side-of-its-bound-gets-no-verdict.md`. It is on the branch `scalar/ev-a-value-against-its-bound` (PR 10110) and not on main yet: read it there with `git show origin/scalar/ev-a-value-against-its-bound:<path>`. Common brief: `briefs/implementer-common.md`. Branch `scalar/a-value-on-the-allowed-side-of-its-bound` from `origin/main`.

**What Ev decided** (2026-12-23, a comment on PR 10110, question 2: "yes, good catch!"). A length or a clearance on the allowed side of its limit is never too close to call. The clause is `[verdicts.bound]` in `docs/DESIGN.md` on that branch. In the words of the band: `≤` holds where the value is no more than ε past its bound, fails where it is more than K·ε past, and is undecided between. Short of the bound it holds, however near. `≥` is the mirror, and `=` is both at once, which is what it is today. A question that Zero and definite answer differently keeps the whole band.

Question 1 of that PR (a volume) is still open and is another unit. **Leave `topo::props::settle` alone.**

**What is wrong today.** A shaft 3 nm under its 10 mm limit gets no verdict, though Zero and definite both say that the claim holds. Over a box of parameters it is worse: a margin that runs from definitely inside up to zero reads as undecided at every point of the box, and no split helps.

- `editor-core` `measure.rs` `decide_assertion`: every undecided margin is `Unevaluated`, on either side.
- `topo` `clearance.rs` `Ask::reading`: every undecided margin is `Reading::Undecided`, on either side, for `Below` and for `Within`. The strict question (`strict: true`, self-intersection) does **not** change: there Zero and definite differ.

## What is wanted

1. **One reading**, in `geom-core` beside the funnel's other doors, that both sites ask. It takes a margin and says holds, fails or undecided. Over an enclosure the claim holds where the enclosure's worst end is no more than ε past the bound, and fails where its best end is more than K·ε past. It is a decision, logged under its site's name. Look first at whether a door that is there can carry it (`decide_passing` already knows the pass set, and is only read by the recourse today). I name no shape: say in the PR body which you took.
2. **`decide_assertion` reads through it.** `Holds { measured, bound }` still carries both numbers, so whoever wants to see how near can.
3. **The clearance reads through it**, for a lower bound, an upper bound and both at once. Which side is the allowed one turns over with the question (`Below` looks for a violation, `Within` for a proof), so write the table down in the doc of the one sign table. `Bound::read` and a verifier's `confirms` both go through it.
4. **The words.** `ASSERT_BOUND_DECISION` and the clearance's refusals speak of an undecided margin that can now only be past the limit. `ERROR-DESIGN` E7 and E10 are changed on PR 10110: do not edit them. Check that the recourse is still true, and that a smaller ε is offered only where one would decide it.

## Watch for

- **What reads an undecided assertion or a `Sliver`** and takes it to mean "within the band": the driver of a parameter box (`analysis.rs`, `clearance::sliver`, `Indeterminate::terminal_sliver`). An enclosure that is wholly in the band, but on the allowed side, is no sliver now.
- **What a cell pair costs.** A lower bound may now certify a cell sooner. No verdict may turn from holds to fails or back: the only moves are from undecided to holds. Show that with a sweep over both sites, both bounds, at `f64`, at a point `Interval` and over boxes, with the margin from 40ε inside to 40ε past, and count the moves by kind.
- **`BoxDependent`**, and the row `work/clear/an-upper-bound-at-the-boxs-true-maximum-refuses-with-a-false-message.md`. Its case (0.4 + gap, `≤ 0.45` over gap ±0.05) should now hold. Run it. If the row is answered whole, say so and I close it; if its message is still false of some pose, say which.
- **Tests that count refusals of `assert_bound`** go down. Each moved count is read, not re-baselined: the new answer is right because the pose is on the allowed side.
- **The document's equality** (`Equal`) and an angle's assertion (flagged `F16`) move by nothing but the one-sided reading.

**Stop and tell me** if a consumer needs to know that a value is *near* its limit and the one-sided reading takes that from it, or if the clearance's sweep cannot take the reading without a change to which cells it splits that costs any pinned verdict.

## Done when

- `[verdicts.bound]` is true at both sites, with a row at each for each side: well inside, 3ε inside, on it, half ε past, 3ε past, 20ε past, for `≤`, `≥` and `=`, at `f64` and over an enclosure;
- each new row reddens under a mutant that you name (the two-sided band put back; the sides swapped; Zero dropped);
- the self-intersection question is shown not to have moved;
- a line in `work/clear/log.md` and one in `work/atrest/log.md` say what moved in their code.

Letter M: one reviewer, a full review, on the frozen head you report. The row stays open: I close it. Other SCALAR lanes running now work in `geom-brep`'s curve pairs and in `topo`'s Boolean, not here.
