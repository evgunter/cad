You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 9693 (`boxfinish/same-side-overlap-undecided`), at the FROZEN HEAD named in your dispatch message: check that commit out and review it, whatever the branch does later.

This is a FULL review: claims to falsify, and the style lane.

**The setting.** In the census's aligned face-pair arm (`crates/topo/src/census.rs`, `planar_face_pairs`, `CarrierRelation::SameOriented`), `if let Ok(true) = same_side_overlap(..)` recorded a finding on a definite overlap and nothing on `Err`. An overlap the reading could not decide left no row. The arm's doc said other arms read what it leaves; nobody had traced that.

**The change.** The author traced it on two unit cubes side by side, the second pushed in by `d`: at `f64` with `d` mid-band, and at `Sym<Interval>` with `d` a box of both signs. On main the four aligned pairs were named by no arm. The sweeps' 60 anonymous escalations and arm 2's one solid-pair refusal kept the census loud, but only while the touches escalate. Now:
- `Err` on a decided carrier pushes `found.unread` with reason `aligned_unread`, the same reading the in-band arm and the flush door give.
- `UnreadPair` gains `read: UnreadOf::{Carrier, Area}`, with two new texts.
- In `editor-core/src/product.rs` (BORDERS territory), the gather keeps the flush door's finding for a face pair it names and drops the census's duplicate.
- The lane filed `work/boxfinish/an-opposed-pair-door-one-reads-undecided-over-a-box-is-called-thin-in-band.md` (P2, M).

## Read first, in full
- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding. Your report names which of its questions you exercised, and carries `sure` / `likely` / `unsure` on every finding.
- `memories/review-and-dependency-policy.md`, `memories/output-stability-as-justification.md`, `memories/refusal-text-is-not-cause.md`.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/DESIGN.md` `[loud-failure]`, `[failure.taxonomy]`, and what the census owes (find its clauses with `git grep -n "census" docs/DESIGN.md crates/topo/README.md`). ERROR-DESIGN E12 on a value over a box.
- The unit's brief, `probe/briefs/unit-same-side-overlap-undecided.md` on branch `boxfinish/briefs`.
- The row, `work/boxfinish/an-undecided-same-side-overlap-records-nothing-in-the-aligned-face-pair-arm.md`, on the head.
- The PR: its body (the trace, the sweep's hit list) and its diff against the merge base with `origin/main`. The body is the author's account, and everything below is the dispatcher's: both are hypotheses to check against the tree. Correcting either is a finding in its own right.

## Claims to falsify
1. **Every undecided aligned pair is now named, at every scalar.**
   - Build fixtures of your own beyond the author's two cubes:
     - a pair in band at `f64` whose overlap's area is undecided but whose carrier is decided;
     - a pair over a box at `Sym<Interval>`;
     - a pair on a tilted plane;
     - a pair with holes;
     - a pair where one face is far larger than the other.
   - Find an undecided overlap that still records nothing. A DEMONSTRATED silent pair is a MAJOR.
2. **Nothing honest is newly refused, and no definite verdict moved.** A pair whose overlap is definitely false must still record nothing, and a definite true must record as before. Re-take a slice of the census corpus on the merge base and the head (topo's census and boolean rows; an editor-core product slice) and diff the findings. Explain every moved finding, or call it a finding.
3. **The gather's de-duplication** (`editor-core/src/product.rs`). It keeps the flush door's finding and drops the census's for the same face pair. Can it drop a census finding the flush door does not carry? Look at:
   - a pair named in the other order `(b, a)`;
   - faces of different solids;
   - a pair the flush door names for a different cause;
   - a body with no flush (not at rest);
   - two findings on one pair for two causes.
   Mutate the key (order-sensitive, solid-blind) and say which row reds. Is BORDERS' territory change announced as `work/README.md` asks?
4. **The texts.** Is `UnreadOf::{Carrier, Area}` right at each site that builds it? Read every constructor of `UnreadPair`. Do the samples catalogue and any golden text agree?
5. **The rows can fail.**
   - The author says turning `Err` back into a no-op reds both rows. Check, and try your own mutants: `Err` read as `Ok(false)`, `Err` read as `Ok(true)`, the wrong `UnreadOf`, de-dup that drops both.
   - Is the `Sym` row's slow-filter entry right, and does the fast row really run in the fast set?
6. **The sweep and its blind spot.** Re-run it on `census.rs`.
   - The untraced hit: `planar_face_pairs`' `_ => continue` swallows Door 1's input refusal (`PairUnread`). Trace it. If a pair goes silent through it at some scalar, that is this unit's class, and a finding.
   - Check the dispositions the body gives for `thin_overlap`, `decide`'s matches and the structural `.ok()`s.
7. **The filed row.** On the `Sym` fixture, the opposed x-walls, which Door 1 reads undecided over a 1e-3 box, come out `ThinInBand` (`in_band_reading` treats every `Undecided` as in band), though the members overlap by up to 1e-3. `ThinInBand` exempts vertices from arm 2's probe (`answered_in_band`). The same box-versus-band reading appears in `drop_shadows`' near and in `thin_overlap`.
   - Is there a body in which this lets an overlap of two solids pass the census with no refusal? Try to build one.
   - If you can, it is a soundness hole on main, and the row's P2 under-ranks it: say what priority it is.
   - Do not fix it here.
8. **Cost.** The census runs on every finished body. Measure the census's time on one heavy fixture at the merge base and the head.
9. **The tracker and the text.** The arm's doc (the removed clause), the row and the filed row: does each say what is true?

## How to work
- Your checkout may be shallow: run `git fetch --unshallow origin` before any `git merge-base`.
- Use your own target directories outside the checkout: `CARGO_TARGET_DIR=/home/user/review-ssov-target`, and a second for the merge-base tree. Set `CARGO_INCREMENTAL=0`. CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1` with `line-tables-only` debug.
- Use your own scratch directory (`/home/user/review-ssov-scratch`), never the shared session scratchpad.
- Launch any job that outlives a 600 s call `setsid`-detached, and poll it in the foreground. Never end a turn with a job or a wait pending.
- Some rows need `RUST_MIN_STACK=8388608` (CI sets it).
- Mind memory: build ONE job at a time if a parallel compile is killed, and run tests with `--test-threads 4` or nextest `-j 4`. Reviewers in these containers have been OOM-killed.
- GitHub: `gh api` REST only (`gh pr …` porcelain is refused here), for reading.
- Main's slow set is red today on `certified_endpoint_census` and on `a_revolves_latitude_identity_is_symbolic_without_a_registration` (another lane has it). A red you meet is the PR's only if it is green on the merge base.
- Execute: probes, mutants, a differential of your own. A claim you only read is reported as read.
- NO Co-Authored-By trailer in anything you commit. Do not name yourself, your model, any model or any lane, anywhere. No email addresses or personal identifiers.
- A reviewer's useful rows go into the suite as ordinary tests. Push yours to the branch `boxfinish/review-ssov-weights-seal`, and name each with what it is red under.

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
