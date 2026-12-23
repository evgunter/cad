**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/rest-ask-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 10220**, `embed/rest-ask-wired`, at the frozen head `ea09d8b2a5c7599c43215622801d89147d7fe292`. It is stacked on PR 10124 at `43eceb981b`, which has its own review. Its own commits are `git log -p --first-parent --no-merges f75e50ab01..ea09d8b2a5`; read the two merges of PR 10124's branch too, for how `short_head` meets its `HeadStop`.

The change wires an ask that was built and never made: in `part_distance::ask` (`crates/topo/src/clearance/part_distance.rs`), beside the parts of two faces that share something, each unshared edge that meets what they share is now read past where it leaves the other face. It also takes a guard out of `cell_region::cuts_in_one_piece`. The readings under the ask were reviewed in PRs 9718, 9999, 10051, 10102, 10105, 10124 and 10176; read them where a claim needs it, and do not review them again.

Read the PR body; every tracker row it carries; `part_distance.rs`' module doc, `ask`, `split`, `short_head`, `head_level` and `RestAsk`; `Keyed::rests_beside` in `injective/near_run.rs`; the new refusals in `clearance.rs` (`StrangerPart::WholeEdge`, `CellBudget::HeadCuts` and `HeadFloor`) with every match on them, `editor-core` and `pncad` included; `cuts_in_one_piece` in `cell_region.rs`; `[topology.tiers]` in `docs/DESIGN.md` ("Faces that meet, and a face read against itself"), PR 9619 where Ev ruled on the two levels, and the Tier 3 list in `crates/topo/README.md`.

**Terms.**
- eps is the tolerance (1e-9 m by default); the **band** is eps to `T` = 10 eps, and the **level** `L` = 11 eps.
- The **ask** refuses a body that has an unshared edge, meeting what two faces share, whose **rest** is not more than the band from the other face. The rest is what follows the **head**, the stretch from the shared point that is shown to stay within the level, by a reading from above.
- An edge that is all head has no rest, and refuses.

## What is at stake

This question is to be the certificate that the gate at rest gives every body built. Today it is asked at `f64` by tests and the tour alone (check that), so judge a refusal as if the gate asked it. **A valid body of ordinary size that main accepts and this refuses** breaks a normal operation: a MAJOR; demonstrate it with main's own verdict beside it, since what main refuses or gives no answer on counts for nothing here. **An edge that comes back into the band and is still accepted**, on a pair that is asked, is a MAJOR too.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **Every unshared edge that meets what the two faces share is asked**, from each of its ends that does, and none twice at a cost: an edge with both ends on shared vertices, a closed edge, a seam, a strut, an edge used by both faces, a lone vertex, a window read through a motion.
2. **The ask only adds refusals.** But a rest that cleared now stands for the wholeness ask ("neither face lies wholly within the band of the other"): find a face wholly in the band that had an edge clear, or show there is none.
3. **An edge that returns into the band is refused**, near its head's end above all, and between two shared ends; and the refusal names the edge and what was found.
4. **A short head is told from a finished one**: a rest that reads inside the band after a head that never reached its leave refuses as a stop of the reading, and never as a distance found; and the other way about. Try heads at 9.99, 10.01, 10.87 and 10.99 eps.
5. **No body that main accepts is refused**, but those named in the PR body with the reason. Look at small bodies beside ordinary ones: walls, bores, fillets and chamfers a few bands wide, thin wedges, edges that leave tangentially, a face whose edge runs along its neighbour.
6. **At the box scalars nothing is asked**, and the page says so beside the rule. Does any caller read `f64`'s verdict as a box's?
7. **A ball of any radius about a point cuts a plane, a cylinder, a sphere or a ring torus in one piece.** Check the proof, the torus above all: a point on its axis, one at the tube's centre, a ball round the whole tube. Then each reader of `cuts_in_one_piece`: is "a set clear of the trim lies on one side of it" still what it needs, where the set may now go round the carrier?
8. **The new refusals say what is true**, in every caller that prints or maps them, with lengths in metres and the predicate named.
9. **The cost**: the tour is within twice today's, and no rest costs over a second where it is more than ten bands clear. Find the dearest ordinary body. The author's figures on this head: 297.2 s against 230.6 for all 84 bodies, and 80.7 against 30.0 without the three dearest; PRs 10102, 10105 and 10176 land before this one and should close most of that. So the claim is of the sum alone: say which readings make a typical body dear, and whether those three PRs reach them.
10. **The tracker**: each *Not yet* in the README has its row and its reason, and each row that this closes is done.
11. **The rows can go red.** Re-run the author's mutants by their definitions. Your own: the ask not made; made from one end only; `NoRest` taken as clear; the short head's test at the level in place of the band's top; the stand-down at every scalar; the reach's guard on a spindle dropped.
12. **The docs and the PR body** say what is true on this head.

## Runs

Reviewer runs are unique signal only: your probes and mutants, and the author's mutants re-run. One `CARGO_TARGET_DIR` outside the checkout; `CARGO_BUILD_JOBS=3` for sweep; one build at a time. Do not run the slow sets whole, and dispatch no hosted run. Launch a run longer than ten minutes detached and poll it. Push probes to your own branch only.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `REST ASK REVIEW` and nothing else identifying.
