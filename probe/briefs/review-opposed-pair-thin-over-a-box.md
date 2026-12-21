You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 9731 (`boxfinish/opposed-pair-thin-over-a-box`), at the FROZEN HEAD named in your dispatch message: check that commit out and review it, whatever the branch does later.

This is a FULL review: claims to falsify, and the style lane. It is a soundness fix in the census, so spend most of your time on whether it is sound.

**The setting.** `in_band_reading` (`crates/topo/src/census.rs`) read every Door 1 `Undecided { coincidence: Undecided(..), relation: SameOpposite }` as in band, and recorded the pair `ThinInBand`. Over a `Sym<Interval>` box wider than the band, that is false. On main, a unit cube with a brick `[1 - d, 2 - d] × [¼, ¾]²` at `d ∈ [-1e-2, 1e-2]` gives one `ThinInBand` pair. That pair switches arm 2's material probe off at the brick's vertices, while the members sink the brick 1e-2 into the cube.

**The change.**
- A new verdict `geom_core::ladder::within_band(&Indeterminate)`, next to `in_band`. It passes when no value the reading holds reaches the band's escalation edge, through a `pub(crate)` `MarginDiag::short_of_escalation`.
- `in_band_reading` reads it first:
  - opposed and wider than the band → `MayOverlap`;
  - opposed and within the band → `ThinInBand` still;
  - aligned and wider than the band → `aligned_unread` alone, with no region door.
- The PR body traces who reads `ThinInBand` and says each now sees `MayOverlap` for the box case:
  - arm 2's `answered_in_band` → `probe_vertices`;
  - arm 2's `Named::of` → `Said::Unexamined`;
  - `at_rest`'s `undecided_pair`;
  - `validate` → `Aborts`;
  - not the flush door.
- New rows, mutants, and a census re-take over the slices PR 9693 used.

## Read first, in full
- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding. Your report names which of its questions you exercised, and carries `sure` / `likely` / `unsure` on every finding.
- `memories/review-and-dependency-policy.md`, `memories/output-stability-as-justification.md`, `memories/refusal-text-is-not-cause.md`.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/DESIGN.md` `[loud-failure]` and `[failure.taxonomy]`. What the census owes: find its clauses with `git grep -n "census" docs/DESIGN.md crates/topo/README.md`. ERROR-DESIGN E12 on a value over a box. geom-core's README on the band and the ladder (`in_band`, the escalation edge).
- The unit's brief, `probe/briefs/unit-opposed-pair-thin-over-a-box.md` on branch `boxfinish/briefs`.
- The row, `work/boxfinish/an-opposed-pair-door-one-reads-undecided-over-a-box-is-called-thin-in-band.md`, on the head.
- The PR: its body (the trace, the census re-take, the sweep's hit lists) and its diff against the merge base with `origin/main`. The body is the author's account, and everything above is the dispatcher's. Both are hypotheses to check against the tree, and correcting either is a finding in its own right.

## Claims to falsify
1. **`within_band` is the right test.**
   - Read it against the band's definition and `in_band`: is "no value reaches the escalation edge" what "this pair's members are within the band of each other" means?
   - Try to build a box narrower than the band on which the members still overlap by more than the band allows (it would still read `ThinInBand`). Try a box that reaches the edge on one side only, a straddle from `data_beneath_sum`, a poisoned reading, and a point margin exactly at the edge.
   - A wide overlap still read `ThinInBand` is a MAJOR, DEMONSTRATED if you build it.
2. **Arm 2 now probes the box case.**
   - On the review's 1e-2 brick and on bodies of your own (a tilted wall pair, unequal faces, a wall pair inside a through-hole), check that the census refuses or names the overlap, and that `probe_vertices` is not switched off.
   - Find any body over a box whose members overlap by more than the band yet passes the census with no refusal: MAJOR.
3. **The aligned branch.** A wide aligned reading now takes `aligned_unread` alone, with no region door. Did any honest aligned pair lose a decided answer it had, through the region door, at a box narrower than the band? Did an `Ok(false)` that was correct become a refusal?
4. **Nothing honest moved.** The author's re-take says only `Sym` boxes wider than the band moved, in `census::same_side_*` rows. Re-take a slice yourself on the merge base and the head:
   - topo's census, validate, containment and `boolean::` rows;
   - an editor-core at-rest/gather slice.
   Diff the findings, and explain each move or call it a finding. Check that no `f64` reading moved.
5. **The readers of `ThinInBand`.** Re-run the sweep:
   - every site that mints `ThinInBand`;
   - every reader keyed on it, including the flush door the body says is unaffected.
   The body calls `Kept::of` labelling every non-poisoned undecided reading `InBand`, whatever its width, a ranking label rather than a certificate. Check that nothing reads that label as one.
6. **The rows can fail.** The author's two mutants:
   - every undecided opposed pair read in band;
   - every one read `MayOverlap`.
   Check which rows each reds, and try your own:
   - `short_of_escalation` off by the edge (`<` for `<=`);
   - one side only;
   - the aligned branch reverted alone.
   Are the two `Sym` rows' slow-filter entries right?
7. **Cost.** `within_band` runs on every undecided pair. Measure the census on one heavy fixture at the merge base and the head.
8. **The text.** Do these say what is true:
   - the docs on `within_band`, `in_band_reading` and `planar_face_pairs`;
   - the sentence in topo's README (a README design page: is it a re-wording that follows the code, or a new decision?);
   - the row?

## How to work
- Your checkout may be shallow: run `git fetch --unshallow origin` before any `git merge-base`.
- Use your own target directories outside the checkout: `CARGO_TARGET_DIR=/home/user/review-opp-target`, and a second for the merge-base tree. Set `CARGO_INCREMENTAL=0`. CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1` with `line-tables-only` debug.
- Use your own scratch directory (`/home/user/review-opp-scratch`), never the shared session scratchpad.
- Launch any job that outlives a 600 s call `setsid`-detached, and poll it in the foreground. Never end a turn with a job or a wait pending.
- Some rows need `RUST_MIN_STACK=8388608` (CI sets it). The editor-core gather rows overflowed their stacks in the author's dev-profile threads.
- Mind memory and disk. Build ONE job at a time (`-j1` for the large crates), and run tests with `--test-threads 4` or nextest `-j 4`. Delete a target directory you no longer need: lanes in these containers have run out of disk.
- GitHub: `gh api` REST only (`gh pr …` porcelain is refused here), for reading.
- Main's slow set is red today on `certified_endpoint_census`. The author lists further local reds held on main. A red you meet is the PR's only if it is green on the merge base.
- Execute: probes, mutants, a differential of your own. A claim you only read is reported as read.
- NO Co-Authored-By trailer in anything you commit. Do not name yourself, your model, any model or any lane, anywhere. No email addresses or personal identifiers.
- A reviewer's useful rows go into the suite as ordinary tests. Push yours to the branch `boxfinish/review-opposed-pair-thin`, and name each with what it is red under.

## The report
- First, within ten minutes of reading this: one line to the orchestrator with your estimate of the time to the report.
- Then ONE message with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed; `session_id: session_013QoYWYDafoXFXBkoDoWM5w`), ≤150 lines:
  - the verdict first (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
  - MAJOR / MINOR / NOTE findings, each marked DEMONSTRATED or BY-INSPECTION, with its `file` and name;
  - spec deviations, reported vs silent;
  - the rubric: idiom/structure, test quality, doc/comment honesty, each 1–5 with one line of evidence;
  - a `## Style` section, per the style lane;
  - what you executed;
  - the rows you pushed.
- Then hold for a delta read.
