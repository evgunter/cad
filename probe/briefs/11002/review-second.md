You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11002, at the FROZEN HEAD `b8c389a48f0467b52830b9d15e0af84d612435a0`, against its merge base with main, `7eee77bcf1c92241b73a1e4ce1eb93130797ed3c`.

This is a FULL review of the WHOLE unit: claims to falsify, and the style lane beside them. It is the unit's second review. The first, on an earlier head, found one MAJOR, and a fix pass followed. You confirm the fixes named below, and you review everything else as if nobody had.

**The setting.** `curve_pair::walk` finds where two curve spans meet when at least one is a spline or a spiric (conic and line pairs have closed forms). It reads the spans' ends first, then points of one span that lie on the other (witnesses), then halves both spans: a pair of pieces is dropped where it is proved apart, and otherwise cut until it may stop, where the closest pair is polished and read. This PR changes two things:

- **A meeting already found answers for its own stretch**: a piece pair is settled where that meeting's window over the two pieces bounds a reach. Only a meeting at a span's end, or proved to stand at its root, answers, and of those only one whose two points are proved within the band's escalation of each other (`Answers::of`). The nearest is asked alone.
- **A witness is polished to its root before it is listed** (`witnessed`).

Every Boolean and every census with a spline edge goes through the walk, so a wrong rule loses a meeting in silence. A box of parameters is certified only where its record of decisions is the one that its nominal member leaves and no reading is left open.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-brep/README.md`: C5 and its stretch rule.
- `crates/geom-brep/src/curve_pair/walk.rs`, whole, the module docs above all; `curve_pair/polish.rs`; in `curve_pair/pose.rs` the module docs' "The gap's lower bound" and "Where the closest pair is"; in `curve_pair.rs`: `Found`, `read_ends`, `joined_to_ends`, `stretches`, `Meetings`; in `curve_pair/span.rs`: `joined`, `branch`, `contact`; `curve_pair/tangent.rs`: `closest_pair`, `placed`.
- `crates/geom-core/src/k_stats.rs`: `step`, `ask`, `proved`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11002 --jq .body`, `gh api repos/evgunter/cad/issues/11002/comments`), and the rows under `work/` that it changes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **No meeting is lost.** Where the walk answers, every place at which the two spans meet is on the stretch of a meeting that it lists. Compare with your own search on distance, on pairs of your own making: two crossings a few bands to a few millimetres apart, a crossing beside a common end, a spline that comes back to its own start or to the other's end, high curvature, uneven parameters, knots of full multiplicity (a kink), a rational spline, closed carriers and spans over a seam, a spiric.
2. **The proof in the docs, "A found meeting answers for its stretch".** Check each step: that `m` is under the smaller root and so `K·m²/2` under the slack; the second derivative's sign; the way between the two pairs, and that it leaves neither span; what of it still holds one-sided, for a meeting held at an end of each span, and for one held at an end of ONE span alone. What of a kink inside a piece?
3. **Which meetings answer.** Every way a meeting enters the list the walk holds: an end, a witness, a polished pair, a meeting named at another foot of its point, a point placed on a span by `joined`, one read over a box. Can one answer that `Answers::of` should have barred, at `f64` or at some member of a box? Is `at_its_root` (the closest pair within twice the escalation) enough where another root stands just outside that ring?
4. **A witness and its root.** The polish can take several steps. Can it end at the root of ANOTHER crossing, or at the same one by way of a place off the spans, and is the crossing that the witness stood by then still found? A witness beside an end, beside a touch, beside two crossings close together, on a closed carrier, and one that an already found meeting "knows": is anything dropped that should be listed?
5. **The memo of runs** (`Answers`), and the nearest meeting asked alone: what is asked depends on the pieces through one length only, and gets no easier as that length grows. True one-sided too? True for a `Sym` or `Interval` run, kept by its upper end? Does asking only the nearest, by middles, ever settle something wrongly (it should only ever cost work)?
6. **Which kind of meeting it is stays right.** Whatever the walk used to learn from the pieces that are now settled unread (crossing or touch, a run beside an end, that two meetings are one stretch) is still learned, or was never needed. `Root::Beside` is gone: whoever leaned on it is served as well by `Root::Unread` or `Root::Crossing`, the derivatives in `tangent.rs` among them.
7. **A box and its members.** The answer over a box is every member's: the same meetings, or something left open. The exit turns on widths and on the order of finding and leaves nothing on the record: can a box answer for its pieces, or name a witness's root, where a member polishes them and then refuses, or lists one more, or names another?
8. **Nothing that main answers is refused or answered otherwise**, at `f64`, over boxes and at the three ε; and the walk costs about what main's does, as the body's table says.
9. **The hole beside it.** With every polish ending at a random place (`polish::wild`, a test switch), the body says that 38 of 48,864 readings lose a meeting, all at a stop where a stray pair is taken for a found meeting whose ring it is in, and none by this PR's rule. Is that sorting right? Above all: can you make this head lose a meeting **with the walk's real steps**, where main refuses? That would be a MAJOR.
10. **The rows can go red** for what their docs say, and the row that moved from `meet_rows` into the walk's tests lost nothing.

## The first review's findings whose fixes you confirm

- **M1 (MAJOR).** A witness beside a shallow crossing was handed out as the crossing, up to 8.4e-4 m from its root, where main refuses, and it answered for the pieces that hold the root. Fix: only an end or a proved root answers, and a witness is polished first. Its probes: `review/walk-answers`, c1392a6f4e (`crates/geom-brep/examples/walk_answers_probe.rs`, `probe/walk-answers/`).
- **m1.** The walk was 1.35 times slower on general pairs. Fix: the nearest meeting is asked alone, and the carriers' speeds are read once.
- **m2.** "The gap is at most three zeros" was a caller's promise. Two ends named to meet with their curves 10 to 18 zeros apart lost the crossing further on. Fix: the gap is measured, and one not proved within the escalation answers for nothing.
- **m4, m5.** No row read where a crossing is named, and two wrong rules left every row green (the run halved, the gap taken as zero). Fix: rows, and the body's table of faults.
- **n1, n2, n3** and the style points (a copy of `golden` and of `over_a_box`, the parallel list, what the four readings of "this place belongs to a meeting" are): reworded or restructured.
- One finding was taken as right by C5 and not as a fault: an end owns a crossing that is joined to it within the zero, however far along it is.

**Weigh in the style lane:** Q1 (`witnessed`, `Found::ring`, `Found::placed`, `Answers`, `joined_to_ends`: is the paragraph on `Found` true, and is one of them needless?), Q2 (the module docs: is every sentence needed, true, and in the right place), Q3, Q4 (what else leaned on "a witness is not at its root"), Q7 (`Listed` around `Found`).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; draws of your own through `curve_pair::meet` in both orders on the merge base and here for claims 1, 4, 6, 8 and 9; boxes with their members for 3 and 7; the first review's probe once for M1; and the mutants that you find worth it. geom-brep's test build is slow: write one test module of your own and iterate with a name filter. Don't run whole suites: they ran hosted, and the body lists them.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/walk-answers-second` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- each of the first review's findings above: cured, or not, and how you know;
- a rating from 1 to 5, with one line of evidence each, for idiom and structure, test quality (do the tests pin the real contract?), and honesty of docs and comments; and any deviation from the row's spec that the body does not report;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
