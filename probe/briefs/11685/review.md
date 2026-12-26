You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11685, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A half ball on a rod's cap: two walls that are glued along a rim (a *junction*) and part from each other beyond it, touching nowhere else. Beside the rim they part to second order, so a point 1e-4 from the rim on the one wall is 5e-9 from the other: inside the tolerance's gap, where nothing decides. An edge of the one body that ends a little off the rim was read by that distance, and all six operations refused. This PR asks the end whether it is ON THE RIM, which the edge's reading against the rim's circle already says, and takes an end off the rim to be off the other wall. It is one function, `off_the_rim` in `crates/topo/src/boolean/reduce.rs`.

A certificate over a box of parameters stands only where the box's run (enclosures) and a member's run (numbers) leave the same record of decisions, and nothing undecided.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/ERROR-DESIGN.md`, E6 and E12.
- `crates/topo/src/boolean/reduce.rs`: `off_the_rim`, `covered_ends`, `covering_parents`, `junction_end_window`, and `curved_face_arm`, which calls them; `crates/topo/src/boolean/mod.rs`: `CoverSide`, `GluedPairs`, `JunctionCert`, `JunctionRim::alone`.
- `crates/geom-core/src/ladder.rs`: `climb_agreeing`.
- What reads the finished body near a rim: the at-rest census in `crates/topo/src/census`, and tiers 3 and 3′.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11685 --jq .body`, `gh api repos/evgunter/cad/issues/11685/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **"One off the rim is off the other wall, since the two meet at the rim alone."** Exactly, yes. Under the tolerance: an end `0.1 ε` to `ε` off the other wall and far past the band from the rim is a point that every other reader calls ON that wall. Here it is no event and no contact is recorded. Drive it: cuts whose corner stands 0.1, 0.5, 0.9, 1.5, 3, 9 and 20 ε off the other wall, on the parting side, over all six operations. Does the result build at its closed form, does the census of the finished body agree, and does feeding the result to a second operation work? The body's 468 such operations all lie on the INSIDE, where no rim is glued.
2. **`alone()` is what the claim stands on.** Does it hold for every pair of carriers that reaches this function (cylinder and sphere, cone and sphere, torus and either, two of a kind), over the EDGE'S whole reach and not near the rim only? Where two walls meet again far from the rim, is `alone()` false?
3. **The two faces.** Both are asked, and an end on either's rim is on the rim. Is there an end that is on one face's rim, off the other's by `√ε`, and that should NOT be an incidence with this face's trim? What do the two faces' readings leave on the record when both answer and say different ends?
4. **A face without a side.** `CoverSide::Unread` admits only a zero, and `side` is the last parent's that has one. An end on the rim whose distance from the wall decides one side: which refusal comes out, and is it right? Two parents, one `Unread` and one `Off`: does their order matter anywhere (`on_the_rim`, `side`, the climb's kept record)?
5. **Boxes.** One face that answers beside one left open answers nothing, and the open reading stays. Find a box, drawn or built, whose record comes out the same as its witness's while a member differs: an end that crosses the rim's band inside the box above all. The body says that no draw held an end in the band: put one there through a whole union and not only through the unit row.
6. **No answer that main has is lost, and none is wrong.** The body counts two corpora. Draw another: other radii than 1 (the parting depends on both curvatures), rims away from the origin and tilted, cones and tori on a rod, cuts that end on the rim at a small angle to it, spline edges; both orders; ε 1e-9 and 1e-6. Count right, wrong, refused, against main, in both directions.
7. **The `Not yet` in the function's comment** (neither face answers, one open beside one decided). Is the row that it links right about it, and is what the comment says of the crossing reading true?
8. **The rows can fail**: two or three mutants that the body does not list (`contains` against the wrong end, `side` taken from the first parent, the `InBand` arm made a pass).

**Weigh in the style lane:** Q1 (`leaves_a_rim` in `sectors.rs` answers the same question for a sector: one fact with two readers?), Q2 (the function's comment is longer than the function), Q5, Q7 (`covered_ends` now takes ends that may be `None`; the side is gathered by a closure's side effect inside a climb), and the tests' harness `either_face_answers`.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one harness that drives claims 1, 3, 5 and 6 through whole operations (built once, at main and at the head); the mutants on the `topo` rows. Don't run whole suites: the hosted fast set is in the body, and a hosted slow run is the author's to send.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to the branch that your session names (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
