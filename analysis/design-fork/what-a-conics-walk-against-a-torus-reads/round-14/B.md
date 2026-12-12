## For Ev

**This replaces my round-13 section. Nothing is yours to rule on either point; one line is added to what choice 1's alternative costs.**

**1. An arc whose end stands on the surface.**
- *Terms:* a *stretch* is a longest interval of a span nowhere definitely off the other object; a *meeting* is a longest interval everywhere definitely on it. Within ε is on; beyond Kε is off.
- The contract (C5 in `crates/geom-brep/README.md`): a stretch holding exactly one meeting is reported as that meeting; one holding none, or more than one, refuses. You approved these definitions on PR 5214.
- The end rule, which you approved on PR 7887: a crossing joined to an end by a run everywhere on the surface is that end's meeting, whichever side of the end it lies on.
- So such an arc is owed a meeting at its end, or a refusal where the reader cannot decide. It is never owed "no meeting".
- Measured on 864 arcs that start within 1e-5 m of a shallow crossing:
- 22 rows: main answers "no meeting", the recommended state answers the end's meeting. The state is right.
- 2 rows: main answers "no meeting", the state refuses. The refusal is admissible; main's answer is not.
- 74 rows: main and the state both answer "no meeting" with the arc's start within ε of the surface. Both are wrong there; the state inherits it from main.
- Corrections to the main section: on these edge rows the state answers 22 differently from main, each a correction, and refuses 2 that main answered wrongly. On the two batteries nothing changes.
- To be filed as one defect, not ruled: the curve-against-surface reader answers "no meeting" for an arc whose end stands on the surface when the crossing lies just off the arc (98 rows on main, 74 under the state).

**2. The 16 values are read in double-double, whichever way you answer choice 1.**
- At `f64` the amplitudes' sum cancels: its rounding measured 2 to 31 times past the admission floor on ellipses against nearly closed rings, on either side of the true value. An understated bound is not a bound.
- The text that admits the double-double sum is already in "Float rounding", on main and on the PR 8299 branch:
- "A formula that loses digits where its result is decided … is re-posed."
- An error-free transformation is a listed production reason; the gate names "a compensated sum or product, which reads the unit roundoff to compute exactly, not to charge".
- Nothing there excludes it. The sentences you affirmed exclude a rounding *bound* held, read or decided at `f64`; this sum holds none. Rounded once, it is an ordinary `f64` value with one final rounding.
- Choice 1's sentence is different in kind. It lets a *sign* be read at double-double precision off a value that can be arbitrarily near zero, which no precision makes well conditioned. Declining it does not touch the sum.
- **So the cost of declining choice 1 is the 17 carriers and nothing else.** The sum does not move to `Interval`.
- The walk's sentence, true under either answer: "On a torus the walk steps the surface's polynomial, formed at the point from that distance; its amplitudes are interpolated from values at points round the turn, the values and their sum computed in double-double because the sum cancels: rounded once at `f64`, enclosed at `Interval`."

## For the orchestrator

**The split, from the text.** I hold that the sum stays.
- "Float rounding" opens: "every computation is posed well-conditioned where its result is decided, and at `f64` is then computed as if exact". The re-posing sentence and the backstop's "error-free transformation" are on main (about lines 608 and 628 of `crates/geom-core/README.md`) and unchanged on `oneround/ev-no-rounding-bound` at `81f4003ac4`.
- `scripts/gates/bare-rounding-allowlist.sh` defines `exact-arith` in the words quoted above. `bare-rounding-sites.tsv` has one production row of that kind: `ssi/compensated.rs`.
- **What the tree does where a sum cancels.** `ssi/compensated.rs` evaluates a NURBS point's rational sum in double-double, with Joldes–Muller–Popescu bounds per value, and hands back an *enclosure*. It serves an `Interval` read.
- **There is no production precedent for a bound-free double-double sum rounded once on the `f64` lane.** `geom_core::exact::two_sum` is exact. Every other `Dd` is a test oracle (`conic_oracle::exact`, `profile::dd`, `ssi::residual::polar_truth`).
- So the text admits it, and practice has only the enclosed form. That is why the sentence names both lanes: at `T = Interval` the walk's sum is an enclosure, and `compensated.rs` is the pattern for it.
- The other report's "cannot be read in double-double either" would follow only if choice 1's sentence were what admits double-double arithmetic. It admits a sign read past a floor.
- One limit to state in the unit: rounded once, the sum is well conditioned while its cancellation stays under about 1e16. The lane measured final rounding only on every row; that is its figure.

**The 74 rows and the issue.**
- The file I was given (`other-report-round-13.md`) speaks of 24 rows and two issues; it does not mention the 74. If its reading is now that the 74 are the same missed end meeting, I hold that.
- I hold one issue, not two: the reader answers "no meeting" where an end stands on the surface and the crossing lies just off the arc (main 98, state 74), with the state's 2 refusals noted in it.
- I do not hold that the 2 refusals are "short of the contract": C5 lets a reader refuse what it cannot decide.
- The 17 rows with the start in the band's gap, both answering "none", go in the same issue as a question.
- The other report's caution stands: that the run is decided on the surface is assumed, and `run_on` on those rows would confirm it. My reading does not need the run, since the end itself is within ε.
- My round-13 "no approval found" for the end rule was the shallow checkout; PR 7887 settles it.

**Re-run or taken.** No cargo. I read "Float rounding" on main and on the branch, the gate script and its register, `ssi/compensated.rs`, `geom_core::exact` and `profile::dd`. No scratch directory; one scratchpad copy of the branch README was made and is not in the repository. `/home/user/cad` is untouched apart from `FETCH_HEAD`.
