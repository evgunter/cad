## For Ev

**Nothing new is yours to rule on either point.** This replaces two statements I made in the section you hold.

**1. An arc whose end stands on the surface.**
- *Terms:*
- ε is the band; a point within ε of the surface is on it.
- A *stretch* is a longest interval of the arc nowhere definitely off the surface.
- A *meeting* is a longest interval everywhere definitely on the surface.
- **The contract** (C5 in `crates/geom-brep/README.md`):
- A stretch holding exactly one meeting is reported as that meeting; a stretch holding none, or several, refuses.
- The end rule you approved on PR 7887 adds that a crossing joined to an end by a run everywhere on the surface is that end's meeting.
- So an arc whose end lies within ε of the surface is owed a meeting at that end, or a refusal. It is never owed "no meeting".
- **On the 864 edge carriers** (the arc starts within 1e-5 m of a shallow crossing):
- **22:** main answers "no meeting" and the state answers the end meeting. The state is right.
- **2:** main answers "no meeting" and the state refuses. The refusal is admissible; main's answer is not.
- **74:** both answer "no meeting". Both are wrong. The state inherits this from main.
- So main gives that wrong answer on 98 carriers, and the state on 74. It is a defect in how arc ends are read, not in this walk. It is filed as an issue, not put to you.
- On these edge carriers the state does answer 22 differently from main and refuses 2 that main answers, each time where main was wrong.

**2. The 16 values stay in double-double, under either answer you give on the double-double sign.**
- Last round I said that declining that sentence would move these sums to `Interval`. **That was wrong.**
- "Float rounding" already says that "a formula that loses digits where its result is decided … is re-posed", and it lists error-free transformations as a legitimate kind of site.
- The sum is computed in double-double and rounded once. What leaves is an ordinary `f64` value whose error is its final rounding, well inside the `f64` admission floor. No sign is read off a double-double value.
- The new sentence is needed only by the root step's undecided arm. That arm decides a sign far below the `f64` floor.
- **The walk's sentence, true under either answer:** "On a torus the walk steps the surface's polynomial formed at the point from the distance; its amplitudes are interpolated from values at points round the turn, and the values and their sum are read in double-double and rounded once, because the sum cancels; never from an expansion about a centre."

## For the orchestrator

**The split, settled from the text: I move to the other report's reading.**
- **On the `oneround/ev-no-rounding-bound` branch, "Float rounding":**
- Re-posing: "A formula that loses digits where its result is decided … is re-posed."
- The site list names "a formula or a stored form owed a re-posing, an error-free transformation, or test-support code".
- The excluding sentence, "at `f64` nothing reads, combines or decides [a rounding bound]", is not triggered: the double-double sum holds no bound, and every decision on it is an `f64` decision past the `f64` floor.
- **The rest of the tree.**
- `geom_core::exact::two_sum` is "the error-free transform a structural door decides a real identity with" (the README's table).
- `geom_brep::ssi::compensated` evaluates a cancelling NURBS sum in double-double (Joldes–Muller–Popescu), but it also carries an a-priori bound per value. That half is what the rule now excludes, so it is not a precedent for the bound, only for the double-double evaluation.
- **What the new sentence alone covers:** a sign decided on a double-double value below the `f64` floor. That is the root arm's `|δ|`, about 1e-16 m against a floor near 1e-12 m. Nothing in the sums does that.
- **On main** the "Float rounding" text has the re-posing clause and the error-free entry, but not the PR 8299 sentences. Nothing there excludes the double-double sum either.

**The 74 rows: I hold the other report's reading.**
- C5's stretch and meeting definitions (PR 5214) decide them without the end rule. A start within ε is definitely on the surface, so it lies in a stretch that holds a meeting, and "none" is wrong whether or not the run joins the crossing.
- My round-13 count, "main misses 24", was incomplete: it is 98 on main and 74 under the state.

**One issue, as it proposes.** `curve_face::cross` answers no meeting for a conic arc whose end stands within ε of a torus when the crossing lies just off the arc.
- Cite C5's definitions, the end rule, `span.rs`, the lane's files at `4f7509ecc`, and the counts (98 on main, 74 under the state).
- Add the 17 rows with the start in the band's gap as a question.
- I drop my separate issue for the state's 2 refusals: under C5 a refusal is admissible.

**Provenance.** You checked the end rule's approval (PR 7887, Ev's "sounds good!"). The definitions come from PR 5214 (`ffb43b2a02`, `d7da8465aa`).

**Taken, not run.** I read the branch's README through `FETCH_HEAD`, and main's README and `compensated.rs` docs. No scratch directory; `/home/user/cad` is untouched apart from `FETCH_HEAD`.
