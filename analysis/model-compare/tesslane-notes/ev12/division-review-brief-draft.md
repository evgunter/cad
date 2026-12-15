# Review brief — PR 9351, a face's rims and its lattice divide the turn about its axis once

You are a REVIEWER lane on a Rust B-rep CAD kernel (repository evgunter/cad), running in your own cloud session and container. You are NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the TESSLANE orchestrator, session `session_01BJC3B1cF4p5C8uaoTcK91p`.

Read `CLAUDE.md`, then `docs/prompts/reviewer-style-lane.md` IN FULL (the standing second half of every review; it binds you), then `memories/review-and-dependency-policy.md`, `memories/output-stability-as-justification.md` and `memories/refusal-text-is-not-cause.md`.

This is a FULL review: explicit claims to falsify, alongside the style lane. A second reviewer is reading the same frozen head from the same brief, in a container of its own. Until your own report is delivered, do not fetch, check out or read any branch under `tesslane/review-division-`, any other reviewer's scratch files, CI artifacts or pull-request comments; if you glimpse any of it by accident, say so in your report. Your commits carry no `Co-Authored-By` trailer and no session link, and your report does not name the model you run on.

The claims below are the dispatcher's hypotheses. The dispatcher has read the approved text and the implementer's report; it has read none of the code and has run nothing. Check every claim against the tree before you build on it. Correcting the dispatcher is this lane working, not a malfunction.

Do not fetch or read any branch under `analysis/`. Of pull request 9351 read the check runs only (do not judge its description), and read no other pull request's thread.

## What to review

Pull request evgunter/cad#9351, branch `tesslane/one-division`, at the FROZEN HEAD `HEAD_SHA`:
`git fetch origin tesslane/one-division tesslane/ev-one-division main && git checkout --detach HEAD_SHA`.

The PR's base is not main: it is `tesslane/ev-one-division` at `BASE_SHA` (pull request 9335, whose text in `crates/mesh/README.md` the repository owner has approved and which lands with this unit; that branch in turn carries pull request 8761's chord lens cut, reviewed separately and not this review's). Read the unit as
`git diff BASE_SHA HEAD_SHA -- crates .config`
(DIFF_STAT by the dispatcher's count; `crates/mesh/src/division.rs` is new), and check with `git log --first-parent --no-merges BASE_SHA..HEAD_SHA` that nothing of the base's or main's rides in what you read. If the branch has moved when you start, review the frozen head all the same and say so.

**The spec** is the approved text in `crates/mesh/README.md` at `BASE_SHA`, which the unit builds: `git diff $(git merge-base origin/main BASE_SHA) BASE_SHA -- crates/mesh/README.md` shows it among the lens cut's. Its parts:
- in `[mesh.sizing]`, the bullet *rim chords use the face's grid step*: the paragraph from "A rim of a face is an edge of its boundary" to "A face with no such rim keeps its lattice's own columns" (the principle, then "Today's means");
- in the lattice-clearance clause: from "Where the node not laid stands on a line that a rim's chord point also stands on" to "which the same condition holds within the sizing's bound";
- the constants bullet **structural:** `LINE_MERGE` (2⁻²⁰) and `LINE_RESOLUTION` (2¹⁰);
- the three one-sentence additions beside `MAX_ANGULAR_TURNS`, the per-edge schedule, and the step functions.

By this repository's rule the principle is the approved part and each "Today's means" is how it is met now. README_MOVES

The row the unit closes: `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md` (a valid body, a thin torus less a box, refuses `FoldedTriangle` on main).

**What the unit builds**, by its author's report (`briefs/PR-9351-implementer-report.md` on this brief's branch `tesslane/review-brief-lens`; fetch it and read it in full as the author's claims, with its mutation table and its own list of what it did not run):
BUILDS

**Known and out of scope.** KNOWN_CI Whether the rule is the right rule is decided; what the code does under it is yours. The two constants' values are picked inside measured bounds and the page says so; whether the bounds are as stated is claim 9.

## Claims to falsify

1. **The division is the one the text states.** For every run (the lattice faces joined through shared rims), the rims are divided once, at the finest step anything in the run asks, rims and lattices alike; every face of the run reads that one division in its own chart; each rim takes the division's points inside its arc together with its own ends. After it: no line of a lattice falls inside a rim chord's span, and no chord point of a rim stands strictly between two neighbouring lines or inside another rim's chord span. Build runs the author did not: three or more faces in a chain; a run that closes on itself; rims at different radii on a cone; a rim that is a partial arc beside a full circle; a face whose two rims belong to different neighbours; charts whose angle origins or senses differ between the faces of one run.
2. **What a rim is, and who is in a run.** A rim is a boundary edge of nonzero length whose curve on the chart holds the other coordinate fixed while the angle runs; a pole or apex is not one; an edge that holds the angle fixed keeps its own chords. Run membership is "lays a lattice", read from the lane and never from a list of surface kinds. A planar cap across a rim asks nothing of its own and reads the rim's chords. Look for a face the code puts in a run that lays no lattice, a lattice face it leaves out, and an edge read as a rim that is not one (a seam, a degenerate edge, an oblique section that is nearly a rim).
3. **Nothing depends on order.** The same body with its faces or edges met in another order, with another `HashMap` seed, on 1 and on 4 threads, gives the same bytes. The author's row for this: can it fail?
4. **Lines that are one line.** Lines within `LINE_MERGE` times the division's step of one of them, or within `LINE_RESOLUTION` times `cert::rounding_allowance` of it in space, are one: where one is a rim's end the line stands at that end and the division point is not laid; where both are ends it stands at the lesser in the division's angle on every face of the run; a rim that owns one keeps that end as its chord point and takes none at the line; a rim that owns neither takes the line's. Neither constant reads ε. "A merge moves no point of the body." Look at chains of near lines (a within reach of b, b of c, a not of c), at a merge across the angle's wrap, and at whether "the lesser" is the same on two faces whose charts run opposite ways.
5. **Floors.** A loop is chorded to at least three points and two edges between the same two vertices to two chords each; where a floor holds a rim to more chords than the division gives, it takes them on its own arc and they are lines as its ends are, on every face of the run. No body of the author's set exercised the floor clause except one it constructed: is that construction the real case?
6. **A division point that is not laid.** Where the first attempt, every division point laid, holds a triangle wound against the face of the kind the clearance clause names, and the rim's end can take the division point's place (the serving point's edge meets that rim without crossing the line, and the piece left stays within the sizing's bound on a rim piece), the point is laid on no rim and no face of the run. Then: the second meshing happens only for faces a decline moves, and every other face's first mesh is kept; the δ certificate still holds on the longer piece; the result is watertight across every rim of the run; declining ends (it cannot oscillate or cascade without bound); and "elsewhere the line stands, and a fold there is corrected or refused as any other". Find a body where a decline makes a piece longer than the sizing allows, or where a fold the first attempt shows is not of the named kind and a point is declined anyway.
7. **Both sides of every rim agree, and the memo cannot go stale.** The face across a rim, in the run or not, meshes against the rim's chords as divided, merged, declined and lens-cut. The patch memo's key holds what the face read (the laid columns, the neighbour rim's chords), so a memo hit cannot return a patch meshed against another division. The author re-stated one memo row: what did it say before and is the new statement the true one?
8. **Sizing still holds.** The division is no coarser than what each rim's own schedule (`Pcurve::speed_bound`) and each lattice ask, and is capped by the `MAX_ANGULAR_TURNS` width once for the run. No rim chord and no lattice cell exceeds what δ allows after the division; the clearance box's step on a divided axis is the division's. The author measures triangles +0.44% over the `mesh` ci set with no outcome changed: find a body that meshed on the base and refuses, or meshes wrong, at the frozen head (the base is `BASE_SHA`; build both).
9. **The lens cut after the division, and the constants' bounds.** A point the lens cut adds to a rim becomes a line on every face of its run. `LINE_MERGE` and `LINE_RESOLUTION`: the page says the fold read fails to resolve two chord points 1.5 allowances apart and resolves them at 2 "at every tube radius and scale tried", and that the upper bound on `LINE_MERGE` is "computed for a torus, not measured". Re-take the 1.5-against-2 measurement on at least one radius and scale of your own, and say whether any row or register would go red if it stopped being true.
10. **What moved, and why.** The author re-baselined one K-stream golden (`route_rows`, the cone) because "the chord pass now reads a walk-shaped face's apex", and 120 meshings of the ci set move. Is the apex read something the approved text states, something it implies, or a change of behaviour the page does not name? Is every moved golden moved by the division and by nothing else?
11. **The rows can go red, and for the right reason.** Re-take the author's mutation table where you doubt it, and add your own: the division read in one face's chart only; the finest step taken over the rims alone; a merge that keeps the division point instead of the end; "the lesser of them" made "the greater" on one face; a decline applied to one face of the run only; the first attempt's mesh kept where a decline moved it; `LINE_MERGE` or `LINE_RESOLUTION` set to zero. Do the folding-cell rows assert the mesh is RIGHT (closed, oriented, the volume the closed form) or only that it returns?
12. **The ε rows and the gate.** The unit's rows at ε 1e-6 and 1e-12; any row that stands down there and whether it says so. Any fast-set row at or past 0.25 s.
13. **Cost.** `tessellate` before and after on bodies with many rims in one run and on bodies with none, at the test profile and in release; what the first attempt plus a second meshing costs where a decline fires.
14. **The page says what the code does.** The module docs of `division.rs` and of every file the unit touches, against the code; the README at the frozen head against the approved text at `BASE_SHA` (any sentence the unit re-worded, and whether the re-wording is a means or a change of the principle).
15. **Anything not named above.** The claims are the dispatcher's guess at where the risk is.

Style-lane emphasis. Q1: `division.rs` against what `chords.rs`, `schedule.rs`, `lens.rs` and the lane (`trimmed.rs`) already compute (a step, a chart angle, an arc's span, a line's position), and two spellings of "is this edge a rim". Q3 (claim 11). Q4: every sentence and comment that assumed a rim is chorded edge by edge, or a lattice's columns are its own. Q5 and Q8: `division.rs` end to end, and the largest file the unit touches. Q6: each item the author discloses as not built, not run or measured-not-derived, as an improvement or a debt; a disclosed blind spot is a work order, not a discharge. And the shape worth naming: a unit that makes one division out of several can leave one reader on the old per-edge or per-face count.

## How to work

- This container is yours alone; build freely (`-p mesh`; `sweep` and `pncad-py` as you need them). Execute wherever a claim can be run: probes, mutants, bodies of your own through the public door. Reviews here include end-to-end exercise: build at least one body the unit did not measure and say what happened. Say in the report what you executed. Keep your target directory and scratch files outside the checkout. Watch the disk: it is a fixed allowance.
- Foreground rule, both halves: never arm waiters or background chains and never end your turn with a job running; a job that could outlive a 600 s foreground call is launched detached (`setsid`) with output to a file and its PID recorded, then polled in the foreground.
- **Send a MAJOR the moment it is demonstrated**, with the source that shows it, in a message of its own. Aim to report within about 120 minutes, and send a one-line progress note at 60.
- Open no pull request and post no GitHub comment. Push nothing to `tesslane/one-division`. If you write rows worth keeping, push them to the branch your dispatch message names, cut from the frozen head, and name the commit in the report; they go into the suite as ordinary tests. `gh` porcelain is refused here; use `gh api` REST for the check runs.
- No email addresses or personal identifiers in anything you write or commit.

## Report

Send your report to the orchestrator with the `send_message` tool of the claude-code-remote server (load it with ToolSearch if it is deferred), `session_id` `session_01BJC3B1cF4p5C8uaoTcK91p`, then end your turn. The report, at most 130 lines (two messages if it does not fit one):

- **Verdict**, one of: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- **Each claim**: held / falsified / corrected, with what you ran.
- **Findings** as MAJOR / MINOR / NOTE, each with file and name (a line may ride along), each marked DEMONSTRATED (a red probe, a mutant gone red, a compile-fail pin, a red CI row, a measured wrong value) or BY-INSPECTION, and each with its defect class (code / test gap / contract or API / doc or claim only).
- **Spec deviations**: each, and whether the author reported it.
- **Rubric**, each rated 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- **`## Style`**: per `reviewer-style-lane.md` §3, every finding with `sure` / `likely` / `unsure`, no proposed fixes, and the list of questions you actually exercised.
- What you executed, and what you read only.
