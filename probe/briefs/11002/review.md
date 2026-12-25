You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11002, at the FROZEN HEAD `0205dd1fb55f94f154175e90e4217a4a86add82a`, against its merge base with main, `c499183292e66e24d93bf2e05589336e57ae93e7`.

This is a FULL review: claims to falsify, and the style lane beside them.

**The setting.** `curve_pair::walk` finds where two curve spans meet when at least one is a spline or a spiric (conic and line pairs have closed forms). It reads the spans' ends first, then halves both spans: a pair of pieces is dropped where it is proved apart, and otherwise cut until it may stop, where the closest pair is polished and read. This PR adds one exit: a piece pair is settled where a meeting ALREADY found is proved to be the only stretch in it (that meeting's window over the two pieces bounds a reach, its gap taken as at most three of the band's zeros). Every Boolean and every census with a spline edge goes through the walk, so a wrong rule loses a meeting in silence. A box of parameters is certified only where its record of decisions is the one that its nominal member leaves and no reading is left open.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-brep/README.md`: C5 and its stretch rule.
- `crates/geom-brep/src/curve_pair/walk.rs`, whole, the module docs above all; `curve_pair/polish.rs`; in `curve_pair/pose.rs` the module docs' "The gap's lower bound"; in `curve_pair.rs`: `Found`, `read_ends`, `joined_to_ends`, `stretches`, `Meetings`; in `curve_pair/span.rs`: `joined`, `branch`, `contact`.
- `crates/geom-core/src/k_stats.rs`: `step`, `ask`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11002 --jq .body`, `gh api repos/evgunter/cad/issues/11002/comments`), and the rows under `work/` that it changes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **No meeting is lost.** Where the walk answers, every place at which the two spans meet is on the stretch of a meeting that it lists. Compare with your own search on distance, on pairs of your own making: two crossings a few bands to a few millimetres apart, a crossing beside a common end, a spline that comes back to its own start or to the other's end, high curvature, uneven parameters, knots of full multiplicity (a kink), a rational spline, closed carriers and spans over a seam, a spiric.
2. **The proof in the docs, "A found meeting answers for its stretch".** Check each step: that `m` is under the smaller root and so `K·m²/2` under the slack; the second derivative's sign; the way between the two pairs, and that it leaves neither span; what of it still holds one-sided, for a meeting held at an end of each span, and for one held at an end of ONE span alone. **The curvature bound holds on a stretch without a break in the tangent: what of a kink inside a piece?**
3. **"At most three of the band's zeros".** Every way a meeting enters the list the walk holds: an end, a witness, a polished pair, a meeting named at another foot of its point, a point placed on a span by `joined`, one read over a box. Is its gap at the parameters that `a.at(m.on_a)` and `b.at(m.on_b)` give within three zeros in each, at every member? Is the slack rightly capped where the known bound is less than what was measured?
4. **The memo of runs** (`Answers`): what is asked depends on the pieces through one length only, and gets no easier as that length grows. True one-sided too (`curvature_near`, `Arcs::Toward`)? True for a `Sym` or `Interval` run, kept by its upper end?
5. **Which kind of meeting it is stays right.** Whatever the walk used to learn from the pieces that are now settled unread (crossing or touch, a run beside an end, that two meetings are one stretch) is still learned, or was never needed.
6. **A box and its members.** The answer over a box is every member's: the same meetings, or something left open. The exit turns on widths and on the order of finding and leaves nothing on the record: can a box answer for its pieces where a member polishes them and then refuses, or lists one more?
7. **Nothing that main answers is refused or answered otherwise**, at `f64`, over boxes and at the three ε; and the walk is no slower on pairs with many meetings (each piece pair now asks every found meeting).
8. **It is not PR 10798 done twice** (merged in main: a piece is sized by its own speed).
9. **The rows can go red** for what their docs say, and the row that moved from `meet_rows` into the walk's tests lost nothing.

**Weigh in the style lane:** Q1 (`window` beside `window_over`, `Found::placed` beside `Answers`: two ways to say that a pair is a found meeting), Q2 (the module docs: is every sentence needed, true, and in the right place), Q3, Q7 (the memo kept in a list beside `found.points`).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; draws of your own through `curve_pair::meet` in both orders on the merge base and here for claims 1, 5 and 7; boxes with their members for 3 and 6; and the mutants that you find worth it. geom-brep's test build is slow: write one test module of your own and iterate with a name filter. Don't run whole suites: they ran hosted, and the body lists them.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/walk-answers` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a rating from 1 to 5, with one line of evidence each, for idiom and structure, test quality (do the tests pin the real contract?), and honesty of docs and comments; and any deviation from the row's spec that the body does not report;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
