# Fix pass: PR 10765, a spent bound picks nothing unless its docs say so

One review, of the frozen head `14e43420c9f`: APPROVE-WITH-FIXES, 2 MAJOR, 3 MINOR, 4 NOTE. Nothing was found that moved. The probes are on `scalar/review-a-spent-bound-picks-nothing-r` @ `39c0fb42538`, one scratch commit, not to be merged. Read each and run what you need of it. All findings are taken but where it says otherwise.

**1 (MAJOR). `SSI_MAX_STEPS` is no cap: it picks which carrier is stored** (`ssi.rs`; `ssi/handle.rs`, `Banked::closed_loops`). A seed whose march spends the budget goes to `refused`, and a later seed on the same loop is banked in its place. A biquadratic dome (centre control 1, two side controls −0.05) cut by a plane at 0.3 of its top, ε 1e-3: budgets up to 36 refuse, and 37, 38, 39, 40, 41 and 46 each give one branch, with six different knot vectors. 29 of 72 such shapes gave more than one carrier as the budget grew. (`PK=1 SK=0.05 EPS=1e-3 SH=0.3 cargo test -p geom-brep --lib probe_the_step_budget -- --nocapture`.)
It is part of the construction: its docs say so, with what spending it picks, and so does the row. Read the node arcs' path (`:395`, `:398`, `:402`) for the same shape, and say what a march that now closes can turn into (`ends.finish(..)?` aborts). What else in `ssi/` is spent *per seed*, and so gives way to another seed? That is the class: go through it.

**2 (MAJOR). `RIM` is no cap: a larger one can turn an answer into a refusal** (`topo/src/lean.rs`). The stations at one count are not among those at another, so more of them can lower the bound from below, and the doc's "only bring the bound nearer" is untrue. 43 of about 950 faces a few band widths across flipped at some `RIM` from 17 to 128. Construction, with the reason in its docs. (To nest the stations would make it a cap. Do that only if it is a line or two and moves no bit at 16.) The class: which other *counts of samples* are called caps on the ground that more of them only narrows? Each has to nest, or keep a running best, as `BALLS` does.

**3. The reason for P2 on `a-body-stands-whose-edge-check-4-ran-out-of-work-on` is false.** The row's own loft family has inputs that part so past `DEPTH` 10: at angle 0.7 and height 0.64421715 it builds at 10 and refuses `MixedDihedral` at 11. The shipped depth passes truly mixed bodies in a window some 7e-7 m high (700ε at ε 1e-9); the review has the table by angle. Put the witness, the table and how to run it on the row. It stays P2 by `work/README.md`'s other ground, "its effect was measured and is small": say that, with the number.

**4. DESIGN's *Not yet* reads as a full list and is not one.** Word it so that it cannot be read as complete (the row holds the list), and mend "each with a refusal of its own": `RUN_BUDGET`, `BALL_VISITS` and `STRETCHES` leave a question undecided and refuse nothing themselves.

**5. `CLOSE_DEPTH`** (`curve_face/line_patch.rs`) **and `NODE_SETTLES`** (`ssi/ends.rs`, `ssi/march.rs`) are on neither side of the row, and the scratch list marks both as picking a stored value. Follow each to the end, and say which it is. Then hold the scratch list against the row once more: every bound that the list marks as picking what is stored or built is on one side or the other.

**6 and 7. The clearance walk's depth, and `BALL_VISITS`**: "not settled" on the row, each with the review's reason, unless reading settles it. For the first: `clearance.rs`, "The exhibit arm", says that a probe place can end an upper bound's walk that would have split on, and the depth sets those places. For the second: a window kept that would have been dropped can hide an odd meeting, which is `Fatal`.

**8. The sweep of added bounds misses** `RAY_STEPS` (`clearance/part_distance.rs`, the shape of `NEAREST_STEPS`), `MOST_CUTS` (`cover/stretches.rs`) and the caps of `text-outlines/src/run.rs`. Search again, for bounds that end in a value that was reached, by shape and not by name.

**9.** `ROOT_HALVINGS`: the loop breaks at adjacent floats, so not all of it runs. Mend the row. `SWEPT_DEPTH`'s doc leaves out that an unbounded piece at that depth answers `None`.

## Style

- **S1. Two halves with one literal, and nothing that tells them apart.** A reader handed the wrong half gives today's bits, and the mistake shows only once a factor scales the caps. Where it takes no new signature, make the cap halves `geom_core::work::Cap`, so that the type tells them: the later units need the name and the unit there anyway. Where it would thread a type through more than its own file, leave it, and write that class on the row for the units that hand the factor down.
- **S2.** `ruling.rs` breaks the phrase inside its DESIGN reference, so a search for it misses the line. Mend it, and look for others. That a bound with neither the phrase nor "A cap" looks like one that nobody has read is what the gate at the end of unit 6 is for: say so on the row, under the gate, with the reviewer's three examples.
- **S3. Pairs in one parameter** (`(root, most)`, `(budget, deepest)`, `(deepest, give_up)`, …). Name the thing, where a pair crosses more than one function or is written at a call as bare literals (`(ROW_DEPTH, false)`). Else answer why it stands.
- **S4.** `run_on` and `run_on_plane` (`carrier_distance.rs`) have no caller left outside tests: delete them, and let the rows ask what production asks.
- **S5.** `run_on_curve`'s doc names `run_within`, which it does not call.

## Then

Merge main once: about 400 commits, and PRs 10672, 10664 and 10693 are in. Two lanes work beside you on "a stop says which it was" (`briefs/a-stop-says-which-it-was.md`): `geom-brep`'s touches `line_patch.rs`, `gap.rs`, `chart_singularity.rs` and `edge_wedge.rs`; `sweep`'s touches `blend/reach.rs`. A conflict with them is textual.

Run what can tell you something: clippy of the workspace, the gates, the doc gate (owed since the freeze), and the fast sets of the crates in which code moved (types and signatures, not docs). Report the head, how each point ended, what is red and what has not run. I read the delta and merge on that.
