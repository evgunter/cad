**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/refusal-text-is-not-cause.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone, and message no session but the orchestrator. Your probe branch is `embed/thin-slab-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 9814, `embed/thin-slab-trace`**, at the frozen head `89502f537a155654b10f8a9a5121e180754128d1`; read `git diff origin/main...89502f537a`. It repairs one test file, `crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`, and changes no kernel code.

Read the PR body (`gh api repos/evgunter/cad/pulls/9814 --jq .body`; `gh pr` does not work here), the closed row `work/embed/main-red-a-thin-slabs-end-faces-refuse-…` whole, `docs/DESIGN.md` `[topology.tiers]` and `[tolerance.measure]`, and the test as it was on main. For the asks it reads: `crates/topo/src/clearance/part_distance.rs` (`ask`, `distance_to_face`).

**Terms.** ε is the tolerance (1e-9 m by default); *the band* is K·ε, K = 10. The slab is `h·K·ε` thick. The *part ask* reads each boundary part of one face against the other face and wants it past the band.

## Claims to falsify

The dispatcher's statement of what the PR asserts: hypotheses, not findings.

**What is at stake.** The change moves expected verdicts to what the kernel says today. If one of them hides a kernel defect, main goes green over it. That is a MAJOR.

1. **At `h = 1` the distance is exactly K·ε.** Check the closed form for each cap-and-wall pair yourself, at the new lean of 0.9·ε, and which pairs stand exactly at the band and which past it. Compute the distances on the stored coordinates by exact arithmetic of your own, not the lane's script, for at least the poses that moved.
2. **`[topology.tiers]` asks for more than the band here**, so a refusal at exactly the band is what the design asks for and `Embedded` just past it is allowed. Is the boundary read that way in the text, and in the kernel's comparison?
3. **The admission is no wider than that.** `stands_at_the_band` is two ulps wide, on two named pairs. Can a slab off the edge, or a refusal of another kind or on another pair, pass? Does the admission let a verdict other than a refusal through (`Crosses`, a budget stop)? Why two pairs, when six stand at the band?
4. **Every re-pinned verdict is right.** For each verdict in the expected list that differs from main's: is the refusal's reason the true one, and would a kernel with a real defect there be caught?
5. **The two loose pairs are loose**, and nothing else is. Is 1.00404·K·ε right? Is the cause the one the named row states?
6. **Turning a finished slab in place of extruding it turned keeps the test's subject.** What did the turned poses test before, and what do they test now? Is a moved body read by the same path?
7. **The filed finding is real and is no soundness defect:** a turned extrusion at `h = 1.01` refused `OrientationUndecided` at `Interval`.
8. **The pins cannot pass empty.** Re-run the author's three mutants, and add your own: the loose pin asked of a pair that is not loose; the band's comparison made non-strict in the kernel; a pose dropped. Report which rows go red by name.
9. **The cost.** The rows go from about 4 s to 24 s and 34 s. Where does the time go, and does what it buys need all of it?

## Runs

Reviewer runs are unique signal only: your probes and mutants, and the author's mutants re-run. One `CARGO_TARGET_DIR` outside the checkout; `CARGO_BUILD_JOBS=3` for sweep; one build at a time. Do not run the slow sets whole. Launch a run longer than ten minutes detached and poll it. Hosted CI is read by the orchestrator. Push probes to your own branch only.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 150 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `THIN SLAB REVIEW` and nothing else identifying.
