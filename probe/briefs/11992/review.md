You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11992, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** At rest, the kernel certifies that a body's faces do not meet away from their shared edges. For two faces that share an edge it reads the other face's surface along the edge as zero, by a distance that it measures, and asks that the rate across the edge has one sign. Over a box that distance is as wide as the edge's own place, so the pairs split until the budget and the memory are gone. This PR has tier 3 prove, as an identity in the edge's parameter and the box's variables, that the edge's image on one face lies on the other's surface, keep that as a fact, and lets the certificate take the zero from it. **A proof that speaks for more than the edge's own image lets a body that meets itself pass for embedded: a false certificate, and it is the fault to look for.**

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11992`, `.../issues/11992/comments`).
- `docs/ERROR-DESIGN.md` E6 and E12 (its value side above all).
- `crates/geom-brep/src/edge_nurbs.rs`: `image_is_on`, `free_residual` and its doc, `implicit_residual`; `geom_core`'s `Margin::between_with_identity`, `k_stats::{decide_keeping_proof, unlogged, search_step}`.
- `crates/topo/src/injective.rs`: `proved_on_its_surface`, `first_order`, `sign_on`, `leaves_by`, the forms of `Zero` and `Along`, `wall_row`.
- `crates/topo/src/validate.rs`: `images_on_surfaces` and where it is called; `crates/topo/src/rest_facts.rs` whole.
- The tracker rows of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The zero holds at every member, inside the rectangle that the rate is read over.** `proved_on_its_surface` tells the side `p.zero` zero, and `leaves_by` reads the rate over `p`'s rectangle. Over a box the side stands for a line whose place is as wide as the box. Is each member's own image inside the rectangle, and does each member's part of the cell lie on one side of it, joined to it inside the rectangle? Look for a cell cut so that some member's image lies outside it, or runs through its middle, and at a `Zero::Curve` whose hull leaves the rectangle. Drive bodies in which the rim moves by 1e-7 to 1e-2 and in which the other face, for SOME members, passes through the wall near the rim. An `Embedded` over a box that holds such a member is a MAJOR.
2. **The proof speaks for its own edges alone**: past an edge's end, along the next edge on the same line, at a corner, at a slit and a seam where one face holds both sides, for a rim in two halves, for an edge that two bodies' faces share after a gathering. `Along.edges` and `on_edges`: can a side list the proved edge and still lie elsewhere?
3. **A turned body carries the fact** (`Tier3Facts::moved`). The identity was proved on the source's numbers, and the image's are rounded or enclosed. The author's row says "slid, turned a quarter and mirrored", and turns nothing: it slides and mirrors. Turn bodies by a quarter, by generic angles, by an angle that is itself a box, about a far axis, twice over, at `Sym<Interval>` and at each of the two operands of a later Boolean. Compare the carried fact with the fresh one, and say what stands behind the carried one where the fresh one does not prove.
4. **The identity is read of real data.** `free_residual`'s doc says that an identity rides only a margin whose number certifies the data it is built from, since a root of no real value at some member still cancels as a form. `image_is_on`'s number is nothing to the session box's size, and measures nothing. What certifies the image's row, the chart and the surface before check 4 calls it? Find an input whose form cancels and whose data is not real, or divides by a zero, at some member. The other nappe of a cone and the inner sheet of a torus satisfy the implicit form too.
5. **Nothing moves at `f64` or `Interval`**: whole records and answers of the shell, clearance and at-rest rows, main against head.
6. **What it costs those that gain nothing.** The question is asked of every crease of every finish at every scalar. Measure the finish of ordinary bodies (a plate with 100 holes, a lofted prism, a filleted block, `kitchen_sink`) at `f64` and in one leaf over a box, main against head, and the symbolic session's terms. The body gives no such number.
7. **The rows can fail**: the author's faults on this head, and three of your own. One has to be a proof taken for a neighbouring edge, and one the carried fact kept under a wrong key after a gathering.
8. **What is left**: a cone's wall and a scaled torus's still run to the budget. The row says that no cause is traced. Is one of them the same fault in another dress? Merge main into your own worktree for one wall of an ELLIPTIC cylinder (cut since PR 10976).

**Weigh in the style lane:** Q1 (`image_is_on` beside `free_residual` and `analytic_edge_limbs`; `on_surface` beside `on_plane`), Q4 (who else measures a rim that is now proved), Q5 (`first_order`'s doc), Q6 (what the PR leaves).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts. Prefer the foreground. Never end a turn with a run pending. Other agents share the machine.
- What is enough: a small crate of your own outside the workspace that uses topo's and sweep's public API and `test_support` (a probe crate to start from: `boxfinish/probe-11920-chains` at 23bddc50d96cddaf16deaafebd855ae6a090fe9b, `probe/rv-lab2/`), and topo's unit tests for the readers, by name. topo's test binary takes 8 to 13 GB in rustc: one job, `CARGO_PROFILE_TEST_DEBUG=0`. Don't build sweep's `all` test binary, and don't run whole suites: they are hosted.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push nothing. Keep rows and probes worth keeping as commits in your worktree, and name them in the report. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub. A MAJOR goes to your dispatcher at once, before the report.

## Report

Your final message, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.
