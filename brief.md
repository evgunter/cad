You are reviewing one pull request in `evgunter/cad`, a B-rep CAD kernel in Rust. You review and do not fix.

- PR: https://github.com/evgunter/cad/pull/11943 (draft), branch `ovoid/seg-differential`, base main.
- **Frozen head: `5016b6549aba13dfe7a4fd2401c158bc0ffccbf6`.** Check it out by hash. The change is `git diff 9a2ec50549ee..5016b6549aba`: some 400 lines of source in `geom-brep` and `profile`, and 800 of tests.
- Read first, in full: `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md` (it is half of this review), the PR body, the rows `work/ovoid/profile-validation-reads-its-pairs-through-the-plane-instance.md` (the spec: the reader must lose no outline that validates today) and `work/ovoid/a-crossing-past-a-boxed-corner-validates-for-a-circles-arc.md`, `crates/geom-brep/README.md`'s part on `curve_pair`, `crates/profile/README.md`, the module docs of `curve_pair/{plane,pose,beside,apart,span}.rs` and of `profile`'s `seg.rs` and `round_leg.rs`, and DESIGN's `[topology.census]`, `[simple.conditioned]`, `[scalars]`, `[intrinsic.contingent]`, `[loud-failure]` and `[intrinsic.scale]`.
- **Not findings:** what the body lists under "Not in it"; the filed slow row; `two_arc_held_ellipses_through_one_point_meet` at 1e-9 and `a_graze_of_a_far_centred_conic_is_read_wrong_nowhere` (red on main).

## What the change is

`profile` validates a sketch loop by reading each pair of segments, at a point or **over a box** (a dimension known to an interval; the answer must hold at every member). The older reader, `seg`, will be retired for `InOnePlane`, which reads two spans in one plane; sketches with an ellipse arc go through it today. A corner is a pair that shares a vertex. It is clear when the legs meet there alone and leave each other's band (10 ε, "the escalation") for good; `[topology.census]` lets a second crossing beside the shared corner pass where its lobe is within tolerance (ε, "the zero"). An arc's stored end stands a little off its vertex, so over a box the arc's own root and the vertex are two boxes. The PR makes the caller state how many zeros each end may stand off (`SketchSpan::landing_within`), reads a smooth joint's two roots as the joint where both stand within the escalation, and takes an exact axis where one is proved. The dangers: **a corner or pair answered clear over a box that crosses or touches past the escalation at some member**; a stated figure that is too small for what the caller's checks admit; the census's own answers moved; an answer that depends on order, frame or direction.

## Claims to falsify

These are the author's and the dispatcher's beliefs, and not facts. Try to break each by running something, and say which you only read.

1. **No false "clear" over a box.** Judge by an oracle of your own at the corners and at random members, over a population that you draw yourself, with weight where it is hard: shallow angles, legs that leave and come back, short arcs of some tens of zeros, lobes just past the escalation, slender ellipses, wide boxes, several sizes at once, 1 km out, at ε 1e-6, 1e-9 and 1.37e-12. **Sharp corners of an ellipse arc and another arc over a wide box** are the author's least tested.
2. **The stated figures** (line 0 and 0; arc 1 and 2; a body's edge 1 and 1) are what the checks admit, for every way that an arc can be built (`check_carrier`, `check_ellipse_ends`, `circle_for`, an exact witness, a tangent or continued arc, a mirrored or reversed one), over a box too. Can any path state a figure for an arc that no check held? Look for the worst arc that the checks admit.
3. **The smooth joint**: a line that touches its conic at the joint and meets it again just past the escalation is not cleared, at any member; nor is a joint that is smooth at some members and a crossing at others.
4. **The exact axis** (`axis_of`) changes nothing but the width of the answer: the direction is the same span's at every member, near a sign change of a component too.
5. **The census** (`topo`) reads as before with its bound moved to `OwnEnd`: compare answers with the base, and say how many you compared.
6. **No outline that `seg` validates is refused by this reader**, for outlines of your own drawing at widths of your own. The switch rests on this. Name each kind of outline that is lost.
7. **Order, frame, reversal**: the same answer for (a, b) and (b, a), turned, moved, mirrored, and with a leg run backwards.
8. **Nothing charges or pads float rounding**, and no distance is compared in anything but metres. Is the count of zeros a tolerance of the model, as `[simple.conditioned]` allows, or a pad?
9. **At `f64`, at a `Dual`, and at `Sym<Interval>` replayed from another record**: nothing moved at a point; the same answers whichever lane reads.
10. **The tests can go red.** Mutants of your own choosing, the stated figures among them.
11. The body's tables, for one seed of yours, and the new gate line in `scripts/gates/from-computed-sites.sh`.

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
