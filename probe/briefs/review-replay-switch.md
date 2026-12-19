You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 9610 (`boxfinish/replay-switch`), at the FROZEN HEAD named in your dispatch message. Check that commit out and review it, whatever the branch does later.

This is a FULL review: claims to falsify, and the style lane.

**What the change does.** No body at a dual scalar is finished any more. A dual's finished body and its leaf are a pair, `topo::OverBase<S, B>`: the base scalar's own finished body or leaf, with the dual body beside it. A finish at a dual copies the body's base values out (`topo::copy_out`) and runs the base scalar's own finish on the copy. `Replay` stops being a dual's finished type. A move at a dual keeps the base's verdict and asks nothing more.

## Read first, in full
- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`. It is binding: your report names which of its questions you exercised and carries `sure` / `likely` / `unsure` on every finding.
- `memories/review-and-dependency-policy.md`, `memories/output-stability-as-justification.md`, `memories/refusal-text-is-not-cause.md`.
- What the author was bound by: `docs/prompts/implementer-discipline.md`; `docs/DESIGN.md` `[unrepresentable]`, `[one-way]`, `[verdicts]` and `[failure.taxonomy]` (no plain `assert!` in non-test code); `docs/DUAL-DESIGN.md` DL1 to DL3; `docs/ERROR-DESIGN.md` E4; geom-core's DL5.2 and DL5.3; `docs/prompts/designer.md` §3 ("a signature is a claim").
- The unit: `work/boxfinish/a-replay-finish-admits-a-body-the-builds-own-finish-refuses.md`, whole, as it stands on the PR's head. Its sections "Decided (Ev, PR 8350, 2026-12-06)" and "The cut", item 5, are the specification, and the sections after them are what earlier units found. The design is not open; what you test is whether the code is it.
- The author's brief, `probe/briefs/replay-switch.md` on `boxfinish/briefs`. Also the orchestrator's rulings on the author's opening note, which `work/boxfinish/log.md` on the orchestrator's branch records and the PR body restates. The rulings:
  1. Since `Deref` is a supertrait of `FinishedBody` and `LeafBody` at every scalar, the pair keeps it in this unit. The PR body lists the readers through it with the guards by type, and a P2 row carries taking it off the traits.
  2. The move crosses by main's door of today.
  3. The blind-spot pass runs over whole test binaries.
  4. The piece sort's per-read copy is kept, with a row.
  5. The node-for-node comparison is a row.
- `topo/src/over_base.rs` and `topo/src/copy_out.rs` whole, once (the style lane's Q8).
- The PR: its body, and its diff against the merge base with `origin/main`. The body is the author's account, and everything below is the dispatcher's: both are hypotheses to check against the tree. Correcting either is a finding in its own right.

## Claims to falsify
1. **No body at a dual is finished.** `AtRestPolicy for Dual`'s `Finished` and `Leaf` are the pair. `finish`, `finish_assembled`, `leaf`, `leaf_assembled` and `take` copy out and run the base's own. At an `Interval` base, `Interval`'s take finishes the copy's leaf. Find a path that hands out a dual body as finished: a constructor, a `From`, a test door reachable from production, or a `kept_verdict` that is not `None`.
2. **No reader of a finished body reads a verdict, fact, certificate or record off the dual body.** This is the claim the unit lives on. The pair derefs to the dual body (ruling 1), so this is held by the guards the body names, not by the absence of a route:
   - `kept_verdict` is `None` at the pair;
   - census, flush, records and recite read `base()`;
   - no certifying bound admits a dual;
   - contacts come from `base().records()`.

   Find a generic door that, at a dual, reads through `Deref` something the base holds and the dual body only seems to: an edge's certificate or locus, a face's slot, a contact, a census, a role. Say for each guard whether it is by type or by convention. Does the body's list of readers cover the 121 lines and 30 files the author counts? What could your search not match?
3. **The node-for-node comparison** (`a_dual_builds_gate_refuses_where_its_record_does`, slow set). It compares 35 corpus documents and 4 refusing documents at `f64` and `Dual64` and finds 0 nodes parting.
   - It runs the dual unbound, through a new test door `test_support::evaluate_unbound`. Is an unbound run the build the record governs, or does it reach nodes a bound run would not, or the other way round?
   - Is the door reachable outside tests (`test-features-dev-only.sh`)?
   - With the corpus refusing nowhere at `f64`, can the row fail? Run mutants: a dual gate that skips a check; a copy-out that drops a record; a base finish not run. Name what each is red under.
4. **Finish counts** are equal per document at `f64` against `Dual64` and at `Interval` against `Dual<Interval>`, with one pinned exception: `cut_cylinder` runs 4 at `Dual64` against 3. The given cause is that a dual arrival's `kept_verdict` is `None`, so the base derives a ⊔'s verdicts again. Check that cause.
5. **The falsifiers** (`topo over_base::rows`):
   - The split rim and the inside-out brick refuse at `Dual64` and `Dual<Interval>` finding for finding with their bases.
   - The far brick no longer builds at a dual: the dual edge door refuses it outside the session box. So the row moves a finished brick instead. Is that still the reproduction the row was opened on, or a different question? Is "refuses outside the session box" at the dual edge door a regression against `f64`, which builds it?
   - Checks 3 to 6: a rim split with its vertex 1e-3 off the carrier refuses at the dual's finish as `EdgeCertification`. Does `a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six` have nothing left?
6. **The move at a dual** is the base's `moved_by`; the dual body is mapped with no ask. Is the riding row `a-move-at-a-dual-asks-the-session-box-…` rightly closed? Does any move at a dual still ask the session box?
7. **The refusal's words** (deviation 1). `CopyOutError::finding` maps each copy-out arm to the base validator's own finding for that record, and `MassPropsError::BaseUncopied` keeps its words. Is each arm's finding the one the base's validator gives for the same defect? Find an arm whose mapped finding names a cause the copy did not meet (`memories/refusal-text-is-not-cause.md`).
8. **What is deleted:** `Replay` as a dual's finished type, its tier-3-premise section (restated on `OverBase`: is the restated premise true of a pair?), `FinishedBody for Replay`, and the dual's tier-2 finish. Is `Replay` now a box leaf only? Are there dangling docs?
9. **The cost**: 1.17 plain builds at one slot over 35 documents (0.93 to 1.46). Re-take it on a slice you choose, at CI's profile, and say whether the copy-out and base-gate shares are what the table says.
10. **The fixtures that now refuse**: `topo hollow_island` (two outer shells under one solid, now `SolidOuterShells` at the finish, as at `f64`), `split_operand_gate`'s inside-out wedge at `Dual64`, and `editor-core r2_m10_di_probes` (the dual product's census is the base's). Is each cause the one stated? Does anything else refuse that did not, on a binary the author did not run? The author ran whole binaries for topo, sweep and verbs only.
11. **The three claims the probe left untraced:**
    - the end-parameter sampling, found half true and filed on pcert;
    - a refused section verdict's consumer past the section-pair certifier;
    - every traced profile step admitted in the profile's `f64` first pass.

    Trace either of the last two if you can.
12. **The tracker.** Check the rows the PR closes (the switch row, the riding move row, the checks-3-to-6 row), the ones it re-opens (`a-sensitivity-request-is-one-gated-build-and-the-record-goes`, `check-7-at-a-dual-hands-on-its-own-round-zero-…`) and the ones it files: are they right? Every residue the unit's closing section names should be a file.
13. **The hosted run** on the frozen head, at the STEP level (`gh api repos/evgunter/cad/actions/runs/<id>/jobs`): what ran, what was skipped, and whose reds they are. Main is known red on some rows (`work/green/`); a red you meet is the PR's only if it is green on the merge base.

## How to work
- Your checkout may be shallow: `git fetch --unshallow origin` before any `git merge-base`.
- Directories:
  - Own target directories outside the checkout: `CARGO_TARGET_DIR=/home/user/review-switch-target`, plus a second for the merge-base tree; `CARGO_INCREMENTAL=0`.
  - CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1` with `line-tables-only` debug. Dual rows need `RUST_MIN_STACK=8388608` (CI sets it). topo's test crate is large: build it with fewer jobs if memory runs short.
  - Own scratch directory: `/home/user/review-switch-scratch`, never the shared session scratchpad.
- Long jobs: launch any job that outlives a 600 s call `setsid`-detached, and poll it in the foreground. Never end a turn with a job or a wait pending.
- GitHub: `gh api` REST only, for reading (`gh pr …` porcelain is refused here). Do not read other reviewers' branches or reports for this PR.
- Execute: probes, mutants, a differential of your own on a slice you choose. A claim you only read is reported as read.
- NO Co-Authored-By trailer in anything you commit. Do not name yourself, your model, any model or any lane, anywhere. No email addresses or personal identifiers.
- A reviewer's useful rows go into the suite as ordinary tests. Push yours to the branch `boxfinish/review-replay-switch` with the suffix your dispatch message gives, and name each with what it is red under.

## The report
- **First**, within ten minutes of reading this: one line to the orchestrator with your estimate of the time to the report.
- **Then ONE message**, sent with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed; `session_id: session_013QoYWYDafoXFXBkoDoWM5w`), ≤150 lines, in this order:
  - the verdict first (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
  - MAJOR / MINOR / NOTE findings, each marked DEMONSTRATED (a red probe, a mutant gone red or staying green, a compile-fail pin, a measured wrong value) or BY-INSPECTION, with `file` and name;
  - spec deviations, reported vs silent;
  - the rubric: idiom/structure, test quality, doc/comment honesty, each 1–5 with one line of evidence;
  - a `## Style` section per the style lane;
  - what you executed;
  - the rows you pushed.
- **Then hold** for a delta read.
