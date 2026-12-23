# Fix brief: PR 10173, a value on the allowed side of its bound

The review of `0ecd49c3269` is in: **approve with fixes**, no MAJOR. The door answers as `[verdicts.bound]` says at every scalar over some 700 enclosures, each cell of `Ask::read_at` is pinned, and no definite answer of PR 10161's helper moved. The reviewer's rows are on `scalar/review-allowed-side` @ `bfc7eadcd5c`: one file, four green rows and two ignored ones, red on this head. Take the file.

The hold on your branch is lifted.

## 1. One claim is one decision at every instrument (MINOR, demonstrated)

`classify_bound` calls `sign_within` twice where the first reading is undecided. The log gets one record, and the other instruments get two:

- the **recorder** (`Probe`) keeps `Indeterminate` at 3e-9 for a claim that held, and `Definite(Zero)` at a margin of 0.0 that nothing measured. The nightly's K sweep then counts a refusal for a claim that was answered;
- the **shape report** of `Sym` keeps a blocked decision, and then its answer;
- `Sym`'s counts go up by two, and the second reading mints a `min` node.

No verdict is wrong for it. What is wrong is what the instruments say, and the K sweep is what we read to choose K. So the reviewer's two ignored rows go green, un-ignored (the probe one under its feature), with one for `Sym`'s counts.

**How is yours to choose; here is my lean.** The rule "holds from `−ε` up, fails from `−Kε` down" can be read by each scalar's classifier in one pass, off a band that has one side. Only `f64` and `Interval` classify; every other scalar hands the band on. The side would be private to `geom-core`, set by `classify_bound` alone, so that no caller can hand such a band to `decide`. Then `past_zero` goes, with the second reading and what its doc has to explain. Two places need care: `sym/read.rs`'s `settled`, which reads parts of a margin against the band, and `deferred::defer`. If that turns out worse than two readings with the instruments told of one, do the second, and say why.

Either way, say what a held claim's sample is, for a margin between ε and Kε on the allowed side, and what `tools/k-lint` and `margin_watch` make of it: such a margin is no evidence about K.

## 2. The cue in `eval/wire.rs` (NOTE 2, taken)

The reviewer shows that the old spelling and the new are undecided on exactly the same enclosures, so this is no fix, and the body's "Fixed here" goes. But the comment promises that the cue is "undecided here as it was there", and nothing holds it to that: it is a second hand-written copy of the verifier's margin. Make it the verifier's own reading: `Ask::reading` for that bound, through whatever door `topo::clearance` offers. The mutant "cue removed" stays red.

## 3. Rows read the band and not its numbers (style, taken)

The clause is written with `1.0` and `10.0` in three rows (`k_stats.rs:3580`, `clearance.rs:13958`, `a_claim_is_in_doubt_only_past_its_bound_interval.rs:28`), which holds at K = 10 alone. K is set for each run. Read `band.zero()` and `band.escalate()`, as the reviewer's row does. If one helper can state the rule for all four, one does.

## 4. Small, taken

- `clearance.rs:147` still gives `CLEARANCE_MARGIN` as `d − c` alone.
- `ClearanceBound::zero_discharges` now means "is read one-sided": rename it, or let its doc say so.
- `classify_by`'s header and `decide`'s doc say where a sign is read: true again after section 1, or said as it is.
- A PR number in a test's doc (`m10_5_clearance_interval.rs`).
- **In `work/clear/a-wall-in-the-band-past-its-required-clearance-refuses-by-budget.md`**, one sentence: at a bound exactly ε past the gap, rounding decides on which side of ε the margin falls, and past it the claim costs the whole budget (65,535 splits, blocks 0.4 apart against `0.4 + 1e-9`).
- **The body** describes `b7cd941c775`. Bring it to your new head: the clearance half from PR 10161, what the reviewer did not run (the `sweep` row, the parity rows, anything on the base), and that a claim fails at `K·ε` exactly, as every reading does.

## Not taken

- A gate that holds `decide_bound`'s callers to claims. The doc says who may read it, and the census lists every caller.
- The sliver's sentence chosen by its site's name, `decide_bound_flagged`'s two lines, and `with_material`'s own `Ask`.

## Then

- **Main moves under you.** CIW's first conversion, #9946, is on main; #10061 and #10065 follow. Work on your branch as it is. I tell you when to merge main, and the slow and parity rows run on that merge.
- PR 10161 is still open, with one more commit (`2844a1b8ee2`, a tracker row dropped). Its two rows close with it and not here.
- Before the merge, on your own head: the reviewer's rows, `geom-core`'s fast set with and without `probe`, the 193 `clearance::` rows, your document rows at the three ε, the door's mutants, clippy on what you touched, the gates. If section 1 changes the classifiers, `geom-core`, `geom-brep` and `topo`'s fast sets, and bits must not move for any two-sided band.
- Report on the head. If you take the one-sided band, the same reviewer reads section 1 again.
