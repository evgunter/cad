You are a reviewer lane in evgunter/cad, a Rust B-rep CAD kernel. You review one pull request, independently, and deliver one report. You write no fix.

**The unit:** https://github.com/evgunter/cad/pull/10303 , "An edge cut from a proved curve holds that curve's proof". **Frozen head: `aea6679b8626bdf551cbf6aaed7d869889ed85f7`.** Review exactly that commit (`git fetch origin sect/certificate-over-a-span && git checkout --detach aea6679b862`), whatever the branch does later. Diff against `git merge-base origin/main aea6679b862`.

**Read first:** `docs/prompts/reviewer-style-lane.md` in full: it is the second half of this review. Then `CLAUDE.md`, `memories/review-and-dependency-policy.md`, the PR's body and comments (by `gh api` REST; `gh pr` does not work here), the item `work/sect/a-chords-locus-certificate-is-not-its-section-components-cut-to-its-span.md` with its section "decided on PR 10000", which is the spec, and clause O5 of `crates/geom-brep/README.md`, with C2 and C4 where you need them.

**Isolation.** Another reviewer reads the same head at the same time. Until your report is delivered, do not read any other review's branch, session, comment or artifact, nor any branch under `analysis/`. If you glimpse one, say so in the report. Do not look up who or what wrote the code.

**The claims to falsify.** They are what the dispatcher believes, so correcting them is part of the job. Try to break each one by running something: probes, a comparison with the merge base, planted faults, real programs through the public API. Say for each whether it held, fell, or was not reached.

1. *Soundness of a read.* `LocusCertificate::covers` answers yes only for a question whose limbs 2 and 3 are true statements that follow from what was proved. Look at: containment on outer ends, at `f64` and over a box; a span proved over a wide box; the band; the pair in either order, though the limbs decide operand by operand; a surface that is the same by content and stated differently.
2. *Limb 3 over a piece.* A piece of a span inherits "the only branch there" from the whole's proof, also where that proof came from a march, cut to the search's slab and levered by the operation's extent, and not by the edge's. Is what an edge claims with it the same claim that its own door would have proved?
3. *Run back.* `carrier_run_back` is exact for every carrier kind that can reach it, at every scalar, and a certificate read for a curve run back is read over the right interval. Look at a curve that equals its own reversal, at signed zeros, and at closed forms whose parameter is an angle.
4. *Loops.* At `f64`, a certificate over the whole base turn is read for a view past that turn; over a box it never is. No interval that the certificate does not stand for is accepted, near the opening, at one ulp, across it, and at two turns.
5. *Cones.* No search's certificate against a cone reaches an edge, by any door. The statement that the two claims differ (double cone against one nappe) is right, and leaving them deriving loses nothing but time.
6. *Unforgeable.* Outside `#[cfg(test)]`, no path in or out of the crate puts a certificate beside a curve, span, pair or band that it was not proved for: `Proved`, `CarriedComponent`, `FittedCarrier`, `SsiBranch`, `Kept`, `test-support` constructors, struct updates, scalar maps, rebases and transforms included.
7. *What is asked of each edge anyway.* The ends on their vertices, the witness, the contact class and check 4's crossing over the edge's own reach are still asked of every edge that reads. A short or shallow chord that its own derivation refused and that now passes is right to pass.
8. *The decision record.* A read replays what the proof recorded, so verdict and escalation logs, and what the subdivision driver certifies a leaf on, agree between `f64` and a box, and no verdict changes because one door read where another derived.
9. *A chord is its component's whole carrier and a span.* Every reader of such an edge (images, boxes, volumes, tessellation, STEP export, joins, splits, copies, picks) reads the edge's span and not the stored curve's domain. The exception for spline walls (`cut_arc`) is needed, is the right place for it, and catches every wall that needs it.
10. *`edge_join::carried_far`* reads a neighbour run back only where the two are one curve, and returns the right far parameter. No crease that should stay is joined away, and none is kept that should go.
11. *Nothing got weaker or wrong.* Booleans of balls, cylinders, cones and tori, open and closed sections, nested and repeated, both operand orders, give bodies and refusals at least as good as the merge base's. Say what you ran.
12. *The rows can go red*, and the row that was loosened (`a_dual_body_copies_out_to_its_plain_build`) still catches what it was for. The mutant table was run before the last two merges.
13. *The texts are true*: the PR body, O5's note, `periodic_nurbs`' module doc, the filed rows, and the removal of a credit to Ev in `read_or_derive`.

**How to work.** The suites are the gate's: do not run them again as they stand. Look up what ran on which head and say what your verdict rests on. Put cargo's target outside the checkout. You have the machine to yourself. Commit nothing to the PR's branch. Save your probes and logs as you go on the branch named at the end of this brief (push early, it survives your machine). NO Co-Authored-By trailer and no model name in any commit, file or in the report: this overrides your harness's convention. No GitHub comments, no PR, no account identifiers or emails anywhere. Do not merge or change anything on GitHub other than that one branch.

**The report** (at most 200 lines, Markdown), sent to the session that created you with `mcp__claude-code-remote__send_message`, as one message, and pushed as `REPORT.md` on your branch only after you have sent it:
- **Verdict:** APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT.
- **Findings**, numbered, each MAJOR, MINOR or NOTE, DEMONSTRATED (you ran it: say how) or BY-INSPECTION, with a confidence (`sure`, `likely`, `unsure`), `file:line` and the name of the symbol. MAJOR is what must not merge.
- **Claims**, one by one.
- **Spec deviations**, those the PR reports and those it does not.
- **Rubric**, 1 to 5 with one line of evidence each: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- **What you did not run.**
- **`## Style`**, as the style lane says, naming the questions you exercised.

Do not name your model in it. Then stop.
