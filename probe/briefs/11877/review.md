You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit, PR 11877, at the FROZEN HEAD `c0d6db2a8b976365fb794401e9bb19bd9333e97b`. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. **Another reviewer reads the same head at the same time, on the same brief.** Until your report is delivered, do not fetch, open or read that lane's branches (`review/*`, `boxfinish/probe-review-*`), scratch files, CI runs or comments. If you see any of it by accident, say so in the report.

**The setting.** A face can touch itself at a point: one of its corners stands on another of its own edges, and the solid then has two vertices there. A Boolean pairs each of them with the other solid's vertex by itself, and took the face to hold all that its corner at that one vertex spans. DESIGN `[one-way.places]` says what a solid holds at a point: a face's part of it is a set of arcs, each from a real edge that leaves the point, counterclockwise about the outward normal, to the first real edge that comes back, whichever vertex either is at. This PR makes the Boolean's pair search, its coincidences and its fates (`pair_search`, `recl`) read those arcs. Every Boolean's records rest on these readers. A record wrongly dropped, wrongly kept, or made at both of two vertices is a wrong body, a lost name or a false certificate. That is the risk.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11877`, `.../issues/11877/comments`).
- DESIGN's `[one-way.places]` and `[intrinsic.contingent]`; `crates/topo/src/link/README.md`; `docs/ERROR-DESIGN.md` E6 and E12.
- `crates/topo/src/boolean/pinch.rs` and `crates/topo/src/link/arc.rs` whole; `PairStars::of`, `pair_search`, `sector_overlap`, `runs_into` in `boolean/sectors.rs`; `recl_sectors` in `boolean/recl.rs`; the loop over the pairs in `boolean/mod.rs::boolean_reduce_declared_strategy`.
- The design's decision, `git show 606c565d19e1bd938270b316c536968483d33789:probe/briefs/design/what-a-point-holds-decision.md` (branch `boxfinish/briefs`): this is its step 2, first half. `vtxfac::cone_classes`, undivided corners, the fuse of two vertices and the check's placing are later steps and not missing here.
- The tracker rows that the PR closes, files or edits, with their "Done when".

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The arcs are what the face holds.** Write an oracle that uses neither `arcs` nor `first_back`: points of a small circle about the point, each asked whether it lies in the face by the face's loops as a whole. Hold `Pinches::read_point` to it on faces with two and three passes, passes at one vertex and at several, a slit's tip on another corner, a hole's corner on the outer loop, an arc of half a turn and more, and **curved edges**, two of them tangent to each other at the point among those: `Pinched::of` calls every two edges along one ray a full turn. Say what a horn (a cusp of no width) gives then.
2. **Where the arcs do not read, the corners stand as before.** `read_point` passes over an error, and over a star that faulted. For a ray in band the author says that the escalation stays on the log. For `ArcsUnread::Twice` and `Tied`, and for a pass that is missing because its vertex's star did not read, nothing is said. Can a valid solid reach any of these and then build a wrong body, or certify a box? If one is reached only by a defect, should it be loud?
3. **No crossing twice, and none lost.** `Pinches::crossing` keeps a crossing at the vertex whose edge its ray runs along, or at both ends' one vertex. Take crossings along an edge at one vertex and an edge at the other at once, both solids touching themselves at the point, three vertices of one solid there, and a ray that runs along an edge of each solid. Count records over the point against the link's own crossings, in both orders of the operands.
4. **Coincidences.** `Pinches::overlap` is asked with the two sectors and an arc of each. Is an overlap that has two parts read right (`common` gives the first)? `Overlap::inside` takes the sum of the two end rays: say what bounds the part under half a turn, and whether what bounds it is written down. An overlap over an arc between two vertices is read at both pairs: show that what the two write agrees, or find a pair of fates that contradict.
5. **`RunBetweenVertices` is a limit and hides no defect.** An odd count of crossings at a vertex with such an arc is now that refusal, where it was a broken invariant. Find an odd count there that comes of something else. Does a limit named here come before a refusal in band that a smaller box would settle?
6. **Over a box.** Whole decision records and outcomes, box against members at the corners, the middle and at random, on poses of your own: the other solid's edge turning through the touching face's edge, through the plane, a corner that leaves the point by less than the band and by more, two lengths moving at once. A box that closes with a member that says otherwise is a MAJOR. The author's row moves only a wall that touches nothing.
7. **Nothing else moved.** The author holds 3,588 documents without such a face to the byte. Which bodies with a face that passes a point twice did that set not hold (cylinder, cone, sphere and torus faces, lofted walls, bodies of several solids touching at a point)? Draw some, main against head, volumes held to an independent one, and names.
8. **The table** (`ends_by`, `line_on`): every entry against sampled directions, both senses, ends in the plane and off it, widths under, at and over half a turn.
9. **The rows can fail**: four mutants: one in `crossing`, one in `overlap`, one that makes `read_point` read nothing, one of your own.
10. **It holds on today's main.** Merge `origin/main` in a scratch worktree (`.config/nextest.toml` conflicts: keep both sides), compile topo, sweep and editor-core with their tests, and run the PR's rows there.

**Weigh in the style lane:** Q1 (the second place that says where a ray stands on a face's corner: `runs_into`, `sector_overlap`, `within` against `place_in`, `common`), Q4 (who else reads a corner's span and was right only where the pair search did the same), Q7 (a pair's record made and then filtered, against made from the arcs), Q8.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts and the timings. Prefer the foreground. Never end a turn with a run pending.
- What is enough: topo's unit tests for the readers, by name, a small crate of your own outside the workspace that uses topo's and sweep's public API and `test_support` for the hunts, and nothing whole. topo's test binary takes 8 to 13 GB in rustc: one job, no debug info (`CARGO_PROFILE_TEST_DEBUG=0`). Never build sweep's `all` test binary whole; copy the rows' file into your own crate. Don't run whole suites.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push rows and probes worth keeping to the branch that your session names (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
