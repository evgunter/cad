You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/12452 (draft), branch `ovoid/plane-instance`, base main.
- **Frozen head: `cc3d6772c6aa756032f9dfd12273e1c66106dae0`.** Check it out by hash. The change is `git diff 28c3ef3179..cc3d6772c6`: some 100 lines of source in `crates/geom-brep/src/curve_pair.rs`, `curve_pair/plane.rs` and `curve_pair/pose.rs`, and 180 of tests.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the row `work/ovoid/a-corner-is-read-by-its-carriers-before-its-spans.md`, the module docs of `plane.rs`, `closed_or_parted` and all that it calls (`parted_past_ends` in `beside.rs`, `closed` in `curve_pair.rs`, `one_curve` and `whether_one_left_open` in `pose.rs`), `crates/profile/src/meeting.rs`, and DESIGN's `[simple.conditioned]`, `[scalars]`, `[topology.census]` and `[loud-failure]`.
- **Not findings:** the three tracker rows' subjects; that lines and circles keep the old order.

## What the change is

`InOnePlane` reads where two curve spans in one plane meet. It asked the whole curves (the carriers) first, and the spans only where that refused. Over a box, for two spans that share an end, one of them an ellipse's, and shown to be of two curves, it now asks first whether the spans part past their shared ends; if they do, the answer is the shared vertices' meetings and nothing else, and the carriers are never read. Its callers are a sketch's pair check (`profile`) and whatever else in the kernel reads two edges of a plane face. The dangers: **a pair told clear that crosses or touches, past the vertex's own escalation, at some member**; an answer that loses something a caller used (a meeting beside the vertex, `shared`, `beside`, `took_in`, `undecided`, a tangency of the vertex); two spans of one curve no longer said to be one; a record that leaves out a reading that a guided run needs, or keeps one that makes a drive split; an answer that depends on which span is named first.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **No pair is cleared that crosses** at a member. Draw your own population, with an oracle of your own: an ellipse arc and a line, a circle's arc, another ellipse arc, of one ellipse's near twin; smooth, nearly smooth, sharp and folded-back joints; one shared end and both; ends stored up to a zero off the vertex in any direction; tiny and large arcs, slender ellipses; boxes from none to a tenth, in the place, the sizes, the ratio and the turn, over **wide** boxes for the slivers too (the author drew those over narrow ones alone); at `Interval` and `Sym<Interval>`; at ε 1e-6, 1e-9 and 1.37e-12.
2. **The same answer in both orders**, wherever both answer: compare the whole `Meetings` (points, their kinds and hits, `shared`, `beside`, `took_in`, `undecided`) with the order on and off. The body says that `took_in` is not told. Who reads it, and can a caller's answer turn on it?
3. **`shown_two_curves` is enough.** Two arcs of one ellipse, of an ellipse and its near twin within the band, of a circle stored as an ellipse, over a box whose members are one curve at some and two at others. Is the answer one that every member may have?
4. **Nobody else's answer moves.** At `f64`, `Probe` and `Dual` nothing moves. Which callers outside `profile` reach the new order, and with what?
5. **The record**: what the spans' failed try leaves, what a clear pair leaves, and the same for the members' `f64` runs, so that a run over a box certified against its `f64` run is sound. The author did not run a guided replay by itself: do.
6. **Cost**: a pair for which the new order does more than the old. The spike took 22 s for 18 over a tenth; why, and is there a worse one?
7. **The tests can go red.** Mutants of your own choosing, each condition of `spans_first` among them.

## How to work

- Build and test locally. Split slow commands. Local tests: `cargo nextest run --cargo-quiet --profile ci -p <crate>`; slow rows take `--ignore-default-filter`.
- Put your probes and mutants on your own report branch and never on the PR's. Do not comment on the PR.
- Until your report is delivered, do not fetch, check out or read any other `ovoid/review-*` or `analysis/*` branch.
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
