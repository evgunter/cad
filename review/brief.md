You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/10332 (draft), branch `ovoid/meeting-kind`.
- **Frozen head: `108c4161cf147e606cc03beba43d2609d3cfd06a`.** Review that commit, against its merge base with `origin/main` (`0e1abbc94e`). Check it out by hash.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the spec `work/ovoid/a-touchs-crossing-or-side-is-re-decided-from-tangents-at-its-one-point.md`, `crates/geom-brep/README.md` "Two curves", and DESIGN's `[verdicts]`, `[simple.conditioned]`, `[assertions]` and `[one-way.readings]`. Then `crates/geom-brep/src/curve_pair/kind.rs` whole, and the changed parts of `pose.rs` and `walk.rs` beside it, `crates/topo/src/ring_path.rs` and `crates/topo/src/census.rs`.

## What the change is

`curve_pair::meet` answers where two curves meet. Two curves that touch stay within the tolerance over a short arc, and the meeting is reported as one point of that arc, which point being arbitrary. Three readers used to decide again, from the tangents at that point, whether the curves cross there and which side each face lies on. The change puts a kind on the meeting (`Crossing`, `Touch { arc }`, `AtEnd`, `Along`, `Undecided`), decided once, and those readers read it.

The danger is a wrong answer without a word. A touch counted as a crossing flips a parity, so a point outside reads as inside. A kiss read as shared material drops a contact that should have been reported, and the opposite mistake refuses a valid body.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **Nothing that is a touch within the band is ever `Crossing`.** Attack `walk::crosses` most of all: the constant in `r = 4(σ + e)/g`, the use of `polish::bound`, whether the curvature bound covers the whole stretch (past a span's end, over a knot, near a cusp or a slow parameter of a spline), and a sine or a curvature that is zero, NaN or infinite. Search for a counterexample with a generator of your own.
2. **Nothing that crosses is ever `Touch`.** `Root::Contact` is taken as it is. Look at a pair whose two close roots are read as one touch, a curve that crosses at third order (an inflection tangent), and a contact at a conic's vertex.
3. **`Root::Crossing` is a crossing wherever a pose says it.** Check each place that makes one, two crossings close together included.
4. **A touch's arc ends where it says.** The two places stand about twice the escalation apart, on the right sides of the touch, with nothing but the touch between. Look at an arc that would run past a span's end, past the other curve's end, round a small circle to its other side, over the seam, or onto another meeting; at nested circles and at a line and conic; at curves that never part by that much; and at `beside`'s choice of turn. Check all three constructions: closed form for a line with a conic, closed form for two circles, and the bisection.
5. **`touch_shares` reads the sides rightly**, for both facings, either half of each edge, a touch from inside and from outside, the crescent, a seam edge, faces on curved carriers (where `axis` is the normal at one point only), and with the two edges in either order. Then: is it right to use `axis`, read at the point, at the arc's ends?
6. **The swap is complete.** Every place that swaps two spans' roles swaps the arc with them, and `edges` and `kind` name the same first edge in `Spot`.
7. **An undecided meeting is refused or left unsaid, by name, and nowhere guessed.** Say how often it occurs on bodies that used to validate or build: does any ordinary model now refuse? The PR says that no other suite row changed its verdict. Check that by a comparison of your own on some population.
8. **The moved verdict is a sound one.** `spline_crossings` now says nothing where the sine is definite but the crossing is not proved. The PR's example (sine 6e-3 on the old cubic) was worked out and not run: run it. Is an answer lost that a user would notice?
9. **The reader audit is complete.** Repeat it with a sweep of your own over every caller of `meet` and `Meeting`, and look for a reader that decides a crossing, a touch or a side from directions at a meeting's point. Check that the three residues filed are real, and that no fourth was missed.
10. **The ATREST row is right**: the two poses named read wrong on main before this change and after it, and the other four read right.
11. **The rows can go red.** Run mutants of your own choosing. `crossing_reach_rows.rs` was deleted: did a contract that it held go with it?
12. **The merge of main (`2e0fef358f`) is mechanical**, and `f64` and `Interval` agree wherever both decide.

## How to work

- Build and test locally. Wrap heavy cargo commands in `local-scripts/with-build-slot.sh`. Split slow commands and run the independent parts at the same time where the machine allows it.
- Put your probes and mutants on your own report branch, named below, and never on the PR's branch. Do not comment on the PR.
- **Lane isolation.** Another review of this PR may be under way. Until your report is delivered, do not fetch, check out or read any other `ovoid/review-*` or `analysis/*` branch, nor new PR comments. If you see anything of it by accident, say so in the report.
- **No report, commit or branch says which model wrote it.** Your commits carry NO Co-Authored-By trailer; this overrides the harness's convention. Never rewrite history.
- If you hit a limit or an outage, say what was cut short.

## The report

Commit it as `review/report.md` on your report branch and push it.

- **Verdict**, one of: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS, REJECT.
- **MAJOR, MINOR and NOTE findings**, each with `file:line`, the failing input and what happened, and marked DEMONSTRATED (you ran something that shows it) or BY-INSPECTION. A MAJOR is a defect that should block the merge.
- **Each claim above**: held, broken or not settled, and what you ran.
- **Spec deviations**, those that the PR reports and any that it does not.
- **Rubric**, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); honesty of docs and comments.
- **A `## Style` section**, as `reviewer-style-lane.md` asks.
- **What you executed**, and what you did not.

Then send the session that created you (`send_message`, session_id `session_01EdpJs562v2P8w7MtXQoJxo`) a short message: the verdict, the counts, each MAJOR in one line, and the branch and commit of the report.
