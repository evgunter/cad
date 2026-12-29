# Confirming read: PR 11327 after its fix pass

You review one pull request of the repo evgunter/cad, on a machine of your own. This brief and the two reports beside it (`A.md`, `B.md`) are all you need.

UNDER REVIEW: https://github.com/evgunter/cad/pull/11327 at the FROZEN HEAD that your dispatch message names. Two reviews read an earlier head, c9febfc92a; their reports are A.md and B.md. You confirm the fixes, and review what the fix pass made new as if nobody had read it. The BASE for comparisons is the main commit merged into the head. The unit's own change is `git diff <that main commit>...HEAD`. The fix pass is large and its merges hold real resolutions, so read the unit's files whole at the head and not commit by commit: `crates/sweep/src/blend/{strips,surgery,naming,build}.rs` and `blend/reach`, and in `crates/topo/src` the carry (`boolean/contact_records.rs`, formerly `records.rs`), `made.rs`, `census/made_touches.rs`, and the gate's step that calls it.

WHERE YOU WORK: your session's checkout. It is shallow: fetch branches and commits BY NAME, never a bare `git fetch origin`; that may take minutes, so run it in the background. One target directory outside the checkout. The machine has about 4 cores and 15 GB: build only the packages that you need, look at `df -h /` before each large build. Run long commands detached with their output in a file that you poll; do not end your turn while a run of yours is out.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding, the second half of this review); `memories/review-and-dependency-policy.md`; `docs/prompts/ci-and-merging.md`; DESIGN.md `[operations.operators]`, `[topology.tiers]`, `[topology.records]`, `[assertions]`, `[simple]`; `crates/topo/README.md` on what an operation carries of its operand's records; `crates/sweep/README.md`, "The band's reach"; the PR's body and comments (`gh api`, REST only); the two reports.

THE RATIFIED RULE: an operation on an assembly acts piece by piece, `fillet(p ⊔ q) = fillet(p) ⊔ q`. A touch between two pieces is on record exactly once, and the record says where it is. Material that an operation added and that overlaps another piece is an interference finding, never a refusal. What cannot be decided is said undecided, never left silent.

CLAIMS TO FALSIFY. They are what the author and the dispatcher believe.
1. Every MAJOR and MINOR of A and B is cured. Run their scenes again.
2. No overlap is said for certain that is not there. Above all: "what still touches a covered strip, once every band of the request has cut, is in the material that covers it". Attack it with a request that also blends the other piece (each edge of it, both orders of the pieces, two carves of a chain), a piece on the far side of a wall, in a notch, round a post's foot, and one that touches the strip along a line or at a point only.
3. No touch is lost in silence: caps, supports and side edges that one band cuts and another fills; in one request and in two; in every order of the edges.
4. The gate's new step (`census/made_touches.rs`) drops a carried record only where its reading finds no touch, where the materials meet and that overlap IS said, or where a face's record holds it. Look for a record dropped with nothing said in its place, and for the cost: a blend of one piece beside 50 others, with and without touches, against the base.
5. A touch that ends on the trimline, from either side, builds, both verbs, f64 and Interval. A piece that leans from the trimline into a chamfer's material overlaps; flush with the chamfer's face it rests.
6. The other operations that carry records (Boolean, split, shell, draft, `⊔`) answer as at the base, `carried_through_removing`'s new signature included.
7. The new row `a_blend_over_an_assembly_is_each_pieces_blend` would catch each of these: its oracle is independent of the code under test, its two allowed differences are no wider than the tracker rows say, and what it holds a round to is the most that can be held.
8. The two tracker rows left open (P3) are only surplus words, and never hide an overlap or a touch.
9. The answers agree at several ε (1e-6, 1e-9 and the least).
10. The README text and the PR's body are true of the head.

RUN THINGS: scenes through the document API, compared with `blend(p) ⊔ q` by coordinates, random ones that land on trimlines and corners often. Plant faults of your own in the new code. A finding shown by a run is worth much more than one argued. Put probes on a branch `bypiece/review-11327-c<random suffix>` and push it: this is your permission to push there, whatever branch the harness pins you to. Never push to the author's branch, post nothing on GitHub, name or guess no agent's model, and put no Co-Authored-By trailer or session link in your commits.

Aim at about two hours of wall clock.

REPORT: the verdict (APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS, REJECT); a table of each MAJOR and MINOR of A and B as cured, half-fixed or not cured; new findings as MAJOR, MINOR, NOTE, each with file and symbol, DEMONSTRATED or BY-INSPECTION, and a confidence; each claim held, falsified or not tested, with the number of scenes; `## Style`; your branch and commit; and what you did not get to.

DELIVER the whole report in one message to the session `session_01FZy7wn2dHsQuLqFt6mS6Bj` with the `send_message` tool of the claude-code-remote server (load it with ToolSearch if it is deferred). It is the BYPIECE orchestrator, which dispatched you.
