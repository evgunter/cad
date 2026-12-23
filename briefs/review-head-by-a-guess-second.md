**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/head-by-a-guess-second-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 10124**, `embed/head-by-a-guess`, at the frozen head `43eceb981b320ce5822f871f7163dc523025efd7`. It is stacked: read `git diff 3c28e3085612c345f2454f7156fe52f530e4c461...43eceb981b320ce5822f871f7163dc523025efd7`, where `3c28e3085612c345f2454f7156fe52f530e4c461` is the head of PR 9999 that it builds on. The kernel change is in `crates/topo/src/clearance/part_distance.rs`: how `within_band_from` finds the place where a head ends.

Read the PR body; every tracker row it carries; `part_distance.rs` whole: `within_band_from`, `piece_within`, the chart path beside an edge, and every reader of a head's end (`HeadStop`, `RunStop`, `Window`, the rest that starts there, what a refusal says of a head); `crates/topo/src/surface_stratum_rows.rs` and `clearance/path_rows.rs`; `[topology.tiers]` in `docs/DESIGN.md`.

**Terms.**
- eps is the tolerance (1e-9 m by default); the **band** is eps to `T` = 10 eps, and the **level** `L` = 11 eps.
- An edge that meets what two faces share is read in two parts. Its **head** is the stretch from the shared point that is shown to stay within the level of the other face, by `piece_within`, from above. Its **rest** is what follows, asked to be more than the band from that face, from below.
- The head's **leave** is where it ends. A head that ends inside the band leaves a rest that starts within the band, and a valid body is refused.
- The **guess** is a place found by plain, uncertified values, where the edge looks about to stand clear of the band. The unit certifies up to there in one piece, where before it halved its way from the whole edge.

## What is at stake

The rest ask is not wired on main, so say what of this is live there and what only will be. **A stretch called head that is not within the level**, or a return into the band that nothing reads, is a silent wrong verdict once the ask is wired: a MAJOR; demonstrate it. **A head that ends shorter than before**, so that a valid body is refused, is a MAJOR where an ordinary body meets it. The gain claimed is time, so a body it makes dearer is a finding.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **Soundness rests on nothing new.** Every stretch called head is certified by `piece_within`, and no uncertified value reaches a verdict, the choice of a face's side and a refusal's stated distance included.
2. **An edge that leaves, returns and leaves again** is never read past the return as head, and the rest refuses the return. Build one that returns between two of the guess's steps, and one that returns by less than an eps.
3. **The head's end is past the band and within the level**, for every carrier, both ends of an edge, any pose, `f64` and `Interval`. Compare where a head ends with the parent commit over the corners you can build, a shallow leave above all.
4. **The rest has room**: from where the head now ends, the rest decides wherever it did from where the head ended before.
5. **A wrong guess costs time and nothing else.** Force it past the leave, inside the band, at the start, past the edge's end, to a value that is no number: is each still right, and what does each cost? Is there a body whose guess is wrong at every step?
6. **The fallback decides what the old search decided**: does any head that the parent reaches now stop short?
7. **The distance the guess reads is to the face as trimmed**: a foot off the face, a foot on a seam, a face with a hole beside the edge, a second sheet of a spline.
8. **The stop rule** (a share of the slack, "distance to a face moves no faster than the point"): is it right in the parameter it is applied to, on an edge whose speed varies?
9. **An edge that is all head, a closed edge, an edge shorter than the band.**
10. **The cost claimed** is there: certified pieces a head and time, before and after, on bodies you choose. Find the head that is dearer than before.
11. **The rows can go red.** Re-run the author's mutants by their definitions. Your own: the guess taken as head uncertified; the fallback dropped; the share taken whole; the guess stepping from the wrong end; the leave read against the untrimmed carrier.
12. **The docs, the tracker rows and the PR body** say what is true on this head.

## Fixes to confirm

This is the unit's second review, after its fix pass. You review the whole unit, and not only what the fix pass changed. The first review's findings that were taken are below. For each, say whether the fix holds, whether it covers the class and not only the instance, and whether it made a new defect of the same kind.

1. **MAJOR: a head could end inside the band.** Where an edge ran off the face, the kernel stepped back by a distance over the speed at one place, and nothing checked the place that it reached. On an edge whose speed varies the head then ended under the band, and a rest that was clear was refused. Every end that is no certified reading of the edge's own end is now to stand past the band, by one window, whoever proposed it.
2. No row varied the edge's speed. The lower bars of the rows moved with the constant that they test.
3. The author's mutants had no definitions. They are to be in the PR body.
4. One stop (`HeadStop::Floor`) covered a head given up past the band and one given up inside it.
5. Which end of the edge is near was spelled in four functions, and the window's numbers in three places.
6. The feet that a guess visits are kept, and the certifier reads them. The site is to say why that is sound, or they are not shared.
7. The gain is small on an edge of uneven speed. The body is to say it.
8. Several comments claimed what the code did not check.

Do not look for the first review's report: it is not yours to read until you have reported.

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

Begin the first line with `HEAD BY A GUESS SECOND REVIEW` and nothing else identifying.
