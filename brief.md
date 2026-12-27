You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/11796 (draft), branch `ovoid/reader-answers-corners`, base main.
- **Frozen head: `166c74468de47725d18449fc799e162f29ae4a1c`.** Check it out by hash. The change is `git diff 76b80b8289..166c74468de4`: some 300 lines of source and 600 of tests.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the row `work/ovoid/the-plane-reader-refuses-corners-and-pairs-that-seg-answers.md` (the spec), `crates/geom-brep/README.md`'s part on `curve_pair`, the module docs of `curve_pair/{plane,pose,beside,apart}.rs`, and DESIGN's `[topology.census]`, `[simple.conditioned]`, `[scalars]`, `[intrinsic.contingent]`, `[loud-failure]` and `[intrinsic.scale]`.
- **Not findings:** the PR's three "Not won" items; `two_arc_held_ellipses_through_one_point_meet` at 1e-9 and `a_graze_of_a_far_centred_conic_is_read_wrong_nowhere` (red on main). Work in PR 11769 (`ovoid/plane-instance`) is another unit's: over a box, a window whose turns are undecided is read as holding no meeting (`pose/window.rs`, `holds_only`); don't report it again, but do say where this PR's new readings lean on it.

## What the change is

`profile` validates a sketch loop by reading each pair of segments. The older reader, `seg`, will be retired for `InOnePlane`, which reads two spans in one plane. A corner is a pair that shares a vertex: it is clear when the legs meet there alone and leave each other's band (10 ε) for good; `[topology.census]` lets a second crossing beside the shared corner pass where its lobe is within tolerance. The new reader refused corners and clear pairs that `seg` answers. The PR adds: after a refusal that found no other meeting, a reading of the two spans themselves (do they stand apart past what they share); a stricter condition in the shared reading that parts two legs by a line; the crossing beside a corner of a line and a conic read from the corner, over a box; and `Profile::validate` accepts an ellipse arc that runs smoothly into a curve of its own bend. The dangers: **a corner or a pair answered clear that crosses, touches or stays in the band**, at a member of a box too; the census's own answers moved for other callers; an answer that depends on the order, a rigid motion or a turn of an angle; a loop that validates and should not.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **No false "clear".** Judge every newly answered corner and pair by an oracle of your own (dense points of both spans with bounds, or 50 digits), over a population that you draw yourself, with weight where it is hard: shallow angles down to the band, legs that leave and come back, folds, short legs, slender ellipses, long arcs nearly alike, arcs of nearly a whole turn, 1 km out, at ε 1e-6, 1e-9 and 1.37e-12.
2. **What is still refused is refused for the reason that the PR gives** (a leg's far end in the band of the other leg, "which no closed profile can hold"). Is that so of a closed profile, short segments included?
3. **The cap** of 4,096 readings falls back to the first refusal, never to an answer. Find the slowest pair that you can.
4. **`leave_apart`**, which the census in `topo` shares: is the new condition right, and enough? Two legs parted by a line at the corner that meet further on. Which census answers moved, in both directions?
5. **The corner's root** (`roots_from`): over a box, the answer holds at every member, whichever turn an angle is named at, and at boxes wide and thin. At `f64` nothing moved.
6. **Smooth joints**: which loops validate now that did not, and is each a valid boundary? Build loops of an ellipse arc run smoothly into an arc, a line and another ellipse arc, of equal and nearly equal bend, curving the same way and the other; extrude or revolve some. Is the refusal's new wording true of all that still reaches it?
7. **Order, frame, reversal**: the same answer for (a, b) and (b, a), turned, moved, mirrored, and with a leg run backwards.
8. **Nothing charges or pads float rounding**, and no distance is compared in anything but metres.
9. **`Dual` and `Sym<Interval>`** (the scalar that the drive replays at): answers and derivatives over the new readings.
10. **The tests can go red.** Mutants of your own choosing.
11. The body's tables, for one seed of yours.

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
