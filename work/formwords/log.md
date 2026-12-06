# FORMWORDS — the log

## 2026-11-02 — opened

Cut out of FORMS, which was carrying 52 budget points against a
30-point ceiling once Ev's create/edit reports landed on it. The seam
is by question. FORMS keeps the rows Ev reported, which ask whether
creating a thing and editing it are one implementation. The rows here
ask how many vocabularies the forms answer their shared questions in,
and the seat gate the forms consult. The eleven rows arrived by
`git mv` with their ids and bodies unchanged. The past entries of
FORMS' log stay there. Nothing dispatched.

Signed (FORMS orchestrator).
- 2026-11-20 — (tracker sweep) **FORMS merged in.** It held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size). Its 6 live rows moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note; its charter and plan are the `## From FORMS` sections of `program.md` and `plan.md` (`docs/doc-ledger/forms-merges-into-formwords.md`). (tracker sweep)

## 2026-11-22 — sitting opened

(FORMWORDS orchestrator) Took the track: ten P1 rows. Ev's standing
instructions for this sitting (in chat, 2026-11-22): every lane runs
on Opus; where a protocol calls for two reviewers or designers, two
Opus; no experiment rows are recorded (`docs/MODEL-COMPARE-LOG.md`,
`docs/DESIGN-FORK-LOG.md`), so no model draw is made either.

Dispatched at once, six implementer lanes:
- `formwords/refused-entry` — `a-refused-entry-sticks-in-its-field-after-a-number-replaces-it`
  (Ev's report today). Full review: undo and the driven-slot guard are
  where a confident wrong answer would hide.
- `formwords/held-pick` — `a-creation-forms-held-pick-survives-a-document-swap`.
  Ruled shape 1, made structural: everything document-bound in viewer
  app state is reset wholesale where a document is replaced, so a new
  field cannot miss the reset; the lane reports back if shape 2 is
  plainly better. Full review (a live wrong answer).
- `formwords/denotes-body` — `denotes-body-enumerates-its-gaps-against-the-operand-door-and-misses-one`.
  Value-wanting callers get a value answer; the enumerating doc goes.
  Full review (a gate admitting what the evaluator refuses).
- `formwords/seat-vocab` — `a-fifth-spelling-of-this-seat-is-empty` and
  `four-pick-state-vocabularies-in-one-create-module`, with
  `a-per-kind-sentence-lives-in-the-widget-not-on-the-choice` riding if
  it lands on the same ground. Style review (vocabulary consolidation;
  correctness not meaningfully at risk).
- `formwords/dimension-ladders` — `dimension-to-unit-ladders-have-six-homes-in-the-viewer`,
  `drag-tick-has-three-homes` and `probe-seed-respells-props-authored-in`:
  one question (what a field of a dimension looks like). Style review.
- `formwords/mirror-plane` — the mirror half of
  `a-plane-other-than-a-face-cannot-be-authored-in-the-viewer`: the
  mirror takes a Plane or Frame variable as the split already does.
  The row stays open for the general plane door. Full review.

Two design forks weighed concurrently, two Opus designers each: the
general plane/axis door (`a-plane-other-than-a-face-…`, with the
adjacent P2 `no-viewer-row-re-points-a-live-nodes-read`), and
`a-projected-split-is-unreachable-from-the-viewport`, as the plan asks.

Not taken: the circle-split pair and the other P2–P4 rows (sitting
rule: P0 and P1 only).

## 2026-11-22 — two forks weighed

(FORMWORDS orchestrator)
- **Plane door.** The two designers agreed: a plane or axis is a pose
  variable with one definition editor, anonymous at its reader and
  named to share, with `VarDecl` gaining a pose arm. One factual split
  between them: one designer said `VarDecl` already takes a pose. It
  does not (`crates/editor-core/src/var.rs`), and the other designer's
  reading stands. The design is put to Ev on `[ev]` 7367. The build
  waits for Ev's answer on the approach, and it stacks on the
  mirror-plane lane, since both reshape `SessionOp::AddMirror`'s plane.
- **Projected split.** Both designers found the premise retired, so the
  row is closed, not put to Ev (its Closed section has the evidence).
  The residue is two existing rows on DOORS and CHROME; this log
  records the order they should land in.

## 2026-11-22 — plane door re-weighed on Ev's question

(FORMWORDS orchestrator) Ev asked on `[ev]` 7367 why planes are not
placed the way bodies are. Neither designer had weighed that option;
both had wrongly read `[placement.world]` as putting a space's planes
out of reach, when placement values already chart a space's axes. Three
more rounds followed. Both designers moved to a **datum**, a node that
places a pose, and both kept Slide and Flip with no gap mate (an offset
is a slid far side, per `[placement.mates]`). Their positions on
frame-only versus per-kind crossed twice, and both named the same
question underneath (is a datum placed like a body, or declared like a
pose), so it goes to Ev as a stated split. The PR is updated in place,
and its DESIGN.md diff writes the frame-only reading.

A class finding with no home: the placement editor never writes a slid
far side. Filed as P0 on DOORS:
`the-placement-editor-cannot-author-an-offset-from-a-face`.

- 2026-11-22 — (FORMWORDS orchestrator) PR 7374 (seat-vocab) merged after a style review with correctness claims and a fix pass. It closes `a-fifth-spelling-of-this-seat-is-empty`, `four-pick-state-vocabularies-in-one-create-module` and the ride-along `a-per-kind-sentence-lives-in-the-widget-not-on-the-choice`. Merged on the fix pass's green CI and the orchestrator's read, without a delta review.
- 2026-11-22 — (FORMWORDS orchestrator) PR 7376 (held-pick) merged after a full review and a fix pass, on the fix pass's green jobs and the orchestrator's read. It closes `a-creation-forms-held-pick-survives-a-document-swap` and the claimed `the-drafts-keep-held-slot-ids-across-a-document-replacement`.
## 2026-11-22 — mirror-plane reviewed

(FORMWORDS orchestrator) PR 7373's review found it mergeable. It
raised two MINORs: a variable picked before a face was silently
dropped, and a hover sentence pointed at a pick the GUI cannot make. A
fix pass is running on both. A class to watch: seats that decline a
pick **silently** although `Tools::feed`'s doc promises a notice. The
fix pass closes it for the plane seats; a datum or seat unit that adds
a pick route checks its own seats against that doc.

## 2026-11-22 — friction: disk and runners

(FORMWORDS orchestrator)
- **Disk.** Eight concurrent viewer lanes, each with its own target,
  filled this container's ~60 GB allowance twice. Two lanes lost a
  build to it and deleted their own targets. The rule applied since:
  `CARGO_INCREMENTAL=0`, `-p <crate>` only, and the orchestrator
  reclaims a review lane's clone and target the moment its report is
  in. More than five or six concurrent lanes belong in their own cloud
  sessions (`memories/orchestration-model.md`).
- **Runners.** A docs-only PR waited about 17 minutes for its first
  job, and one lane's `gate ok` sat queued for over an hour after its
  jobs were green. The time queued is a finding of its own; nothing in
  this track's diffs causes it.
- **Review tiers dispatched:** held-pick full, seat-vocab style with
  correctness claims (its commit-withholding is a behaviour change),
  and refused-entry, denotes-body and mirror-plane full.

## 2026-11-22 — reviews in; two P0s found

(FORMWORDS orchestrator)
- **PR 7379 (denotes-body)** was not mergeable: its merged head did
  not compile, and its review found an evaluator panic.
  `split_port` hits `unreachable!` on a split of a family that a
  placement reads, which an ordinary split gesture reaches. Claimed
  `a-split-of-a-family-has-no-halves-a-read-reaches` from REFS at P0
  and dispatched `formwords/split-of-family` (dual review). The same
  review found that the subtract tool seat cuts once per member when
  handed a pattern whole (N plates, one hole each). Filed
  `a-subtract-tool-seat-takes-a-whole-family-and-cuts-once-per-member`
  (P0, design), and two designers are weighing it.
- **PRs 7376, 7374 and 7378** are mergeable, each with a fix pass
  running.
- **Class: the slow-set rule is judged at CI speed.** Lanes timed rows
  locally at opt-0 and over-applied the 0.5 s bar. CI's
  `check-fast-set-times` is the instrument, and briefs now say so.
- **Class: a test whose premise excludes the failing mode.** Two
  reviews (7374, 7379) found rows that a mutation of the very gate
  they name leaves green. Each review's mutations were the instrument
  that caught it; future briefs ask reviewers for one mutation per new
  gate row.

- 2026-11-22 — (FORMWORDS orchestrator) PR 7378 (refused-entry, Ev's report) merged after a full review and a fix pass, on green CI. A class finding with no home yet: app-feature test rows can be neither in the slow set (`check-slow-set-names.py` reads them as dead) nor timed (`check-fast-set-times` times only the default-eps step). So the app-feature job has no time bar, and a 12 s row runs on every viewer PR.
- 2026-11-22 — (FORMWORDS orchestrator) PR 7372 (dimension-ladders) merged after a style review with correctness claims and a fix pass, on green CI. It closes the three ladder rows. The fix pass added API to editor-core, quantity and geom-core (`Dimension::quantity`, `Notation::unit_of`, `UnitQuantity::units`), and its PR names their owners.
- 2026-11-22 — (FORMWORDS orchestrator) PR 7379 (denotes-body) merged after a full review and a fix pass. Its one red, test (kernel), is a sweep row at 1e-12 inherited from main: reproduced on main, and owned by TESSLIE row `main-red-a-cylinder-wall-through-a-prism-corner-union-is-volume-uncomputable-at-1e-12`, where the reproduction is now noted. Annotated on the PR.
## 2026-11-22 — subtract-by-family weighed

(FORMWORDS orchestrator) Both designers agree, independently: the
evaluator is right by D10's letter, and the defect is one level up, in
the subtract's tool being a `Body` seat. Their recommendation is to
make it `Bodies`, which reverses agent text approved in passing on
FORK-DM4, in D10 and in REFERENCES DM4. Put to Ev on `[ev]` 7386. That
branch also carries this branch's tracker state, so this branch will
need no PR of its own if 7386 lands first. Off the question, both name
the `ValuePayload::Instances` doc (`crates/editor-core/src/eval/mod.rs`)
as stale: it says a body seat meeting a family whole refuses
`WrongOperand`, while reach makes it map. It belongs with the build
after Ev's answer.

- 2026-11-22 — (FORMWORDS orchestrator) PR 7373 (mirror-plane) merged after a full review and a fix pass, on green CI and the orchestrator's read. The fix pass added the shared `PlaneTool<E>` and did not get a delta review. `a-plane-other-than-a-face-cannot-be-authored-in-the-viewer` stays open for the datum build (`formwords/datum`).
- 2026-11-22 — (FORMWORDS orchestrator) `[ev]` 7386 approved and merged: a subtract's tool is a `Bodies` seat. Ev then questioned implicit mapping itself ("we shouldn't be implicitly mapping over lists!"). Filed `a-family-read-at-a-body-seat-maps-implicitly` (P1, design), with two designers weighing it. The split-of-family lane is told to keep its fix minimal meanwhile.
- 2026-11-22 — (FORMWORDS orchestrator) Every lane stopped at the weekly usage limit and resumed when usage came back.
- 2026-11-22 — **From VSEAM:** `SessionOp::SketchOnFace` retires in PR 7466 (`vseam/sketch-on-face-retires`). The viewer's on-face act is now `SessionOp::DrawOnFace`, followed by the ordinary extrude and union. Rows here that cite `SketchOnFace` as evidence keep their history, but its code citation goes stale at that merge. The affected rows are `doors/a-held-face-stays-marked-while-its-form-is-collapsed`, `doors/a-seated-tools-held-node-is-drawn-nowhere`, `formwords/a-plane-other-than-a-face-cannot-be-authored-in-the-viewer` and `vgeom/a-profile-drawn-on-a-frame-is-drawn-at-the-worlds-xy`. (VSEAM orchestrator)

- 2026-11-22 — (FORMWORDS orchestrator) Implicit-map fork: both designers agree on an explicit binder with nothing mapping implicitly. They crossed twice on whether a binder's extent is stored per definition or derived from reads (with written yields and containment), so it goes to Ev as a stated split on `[ev]` 7409, with the DM4 list-splice question. The datum lane hit a conflict with doctail PR 7151 (FaceChart's carriage lever), so the datum lands without the FaceChart fold and the fold becomes its own P3 row. That is a sequencing call made on the lane's recommendation.

- 2026-11-22 — (FORMWORDS orchestrator) Friction: four reviewed PRs (7376, 7378, 7379, 7380) went CONFLICTING again each time main moved, because both sides append to `work/formwords/log.md` and GitHub ignores the union driver. A conflicting PR gets no CI run, silently. They were combined into PR 7461 for one CI run. A class finding: closure log lines on unit branches make every unit re-conflict at each merge. Write closure log lines on the orchestrator branch instead, and keep only the item flip on the unit branch.

- 2026-11-22 — (FORMWORDS orchestrator) PR 7416 (binder rewording of D10 `[repetition]`, `[placement]`, `[assertions]`, DM3, DM4, VR3/VR4) merged as a faithful elaboration of Ev's ruling on 7409, on my read. I settled its open points as elaborations, recorded here for Ev's retroactive review:
  - an orphan k-reader is reported as unused, not refused;
  - nested binders are sugar for one multi-index binder;
  - a free `index(N)` retires;
  - an assertion inside a binder is its own yield;
  - no rule for i = j, since the domain states it;
  - a bare `[xs, a]` refuses;
  - `Union([…xs])` names like `Union(xs)`.
  The binder build is dispatched to the cloud session `formwords/binders`, in three PRs (kernel, Python, viewer), each with a dual review.

- 2026-11-22 — (FORMWORDS orchestrator) Datum PR 7382 dual-reviewed (two cloud-session reviewers). A: mergeable. B: two MAJORs, flatten strands a datum (refactor.rs) and Python cannot read a datum's bundle. Both trace to one class, also behind a coincidence MINOR: "placement" has two extents in the code. `Doc::placements()` excludes datums while `bundle_of` includes them, and about 15 sites hand-match `Place | InstantiatePart | Datum`. The fix pass makes `placements()` mean every bundle holder, as `[placement.datums]` says, and names the copy-making subset. It also adds "its frame" to `[placement.datums]`'s near-side parenthetical, since the code admits a frame-to-frame mate. That is an elaboration of an approved design, recorded here for Ev.

- 2026-11-23 — (FORMWORDS orchestrator) PR 7426 (subtract Bodies) dual-reviewed: both reviewers found the same MAJOR independently. `fold_cuts` is a drifted copy of the union's `fold_members` without the `name_union` end pass, so names depend on the order of the tools. A class finding: the third near-copy of a fold in `eval/wire.rs` (`fold_members`, `fold_cuts`, and `cut_tools` copying `wire_combine`'s `whole`). Every structural-fix lane's review has found this shape. The fix pass makes the union and the subtract share one fold core. Also found: five pinned name digests moved without re-baselining. Merged 7380 (face-offset) on its own green run. The combined PR 7461 hit the document-swap destructure's intended compile error on face-offset's new `mate_offset_edits`, fixed in the combined branch (dropped at the door).

- 2026-11-23 — (FORMWORDS orchestrator) Friction, runners. At 04:20Z exactly one CI run was in progress repo-wide, and every other PR's jobs sat queued, the datum PR's for 2 hours after its change filter. A docs-only PR waited about 17 min, the combined PR about 80 min before its first job, and lanes routinely poll for 1-2 h. The constraint is runner concurrency (`work/README.md`: queue time is a finding of its own), not this track's diffs. For Ev: the concurrency limit, or a self-hosted pool, is the lever.

- 2026-11-23 — (FORMWORDS orchestrator) Binder kernel PR 7506 dual-reviewed: not mergeable. Containment held only at SetProduct, so three edits and a hand-written file left the product gathering every member silently. 11 rows red on the head. The test fixture re-implemented the implicit map: every fixture-built document was rewritten into binders, so the new refusals could not be met by tests. That is the class the style lane names, a fix minting a copy of what it closes, here in the tests rather than in `src/`. A combined fix pass was sent: containment in `product_fault`, the fixture rewriting removed, goldens re-pinned with reasons, `xs[i]` as a row, a typed retirement for an old `index(N)`, per-fault recourse, and deferrals filed as items.

- 2026-11-23 — (FORMWORDS orchestrator) PR 7426 delta review: mergeable. An n-ary subtract equals the chain of pair cuts in every order across seven tangent and flush layouts, and the union path is unchanged. Ruled without Ev (dominant answer): a subtract does not publish its tool-pair judgement rows, because they are read for verdicts only and say nothing about the cut. Filed follow-ups: adding a second tool renames the first cut (one-tool pair path versus the n-ary fold), and a pre-existing tangent-slot order dependence in the pair boolean, on topo's owner.
- 2026-11-22 — (FORMWORDS orchestrator) PR 7380 (face-offset, P0) merged after a full review (one MAJOR: the offset sank into the material on a foreign spelling) and a fix pass that closes it. Merged on green CI and the orchestrator's read; no delta review. Edges recorded on the row: a `Spin(Plane)` side takes its spun normal, and a named pose is not unfolded.

- 2026-11-23 — (FORMWORDS orchestrator) Binder PR 7506 delta review: mergeable after three MINORs, now in a last pass. The one-door class recurred for the yield rules: `write_edit` and load each kept their own list, and load lacked `Outside` and `Nothing`. For Ev's retroactive review: a part whose product is a family enters a host as one multi-solid body; DESIGN `[repetition]` does not say so. Merged 7387 (split-of-family typed refusal) after resolving a main conflict (sketch_on_face renamed drawn_on_face) and checking locally.

- 2026-11-23 — (FORMWORDS orchestrator) Datum viewer PR 7535 opened (stacked on 7382); dual review dispatched in two cloud sessions. Ruled on the lane's open point: New plane, axis and frame are one-click inserts (create-then-edit), like New profile, not seated tools, so they stay off `tool_commit_row`. Their withheld reason (no space selected) shows on hover. Binder PR 7506: an ignore of `one_assertion_over_a_family` would quarantine a capability main has today, so the measure change goes inside 7506, not stacked. The subtract PR 7426 lands before 7506.

- 2026-11-23 — (FORMWORDS orchestrator) Datum viewer PR 7535 dual review: not mergeable.
  - Three MAJORs: the offset sign is wrong on a datum far side when the row is opposed; no orientation is written, so New plane cannot go on a downward face and a datum cannot mate on a datum at zero (possibly the kernel's Backwards verdict, so 7382 may need a fix); and a datum in a space shown through a copy is drawn and picked at its own coordinates.
  - One class behind two MINORs: the readers of `MateSideDraft` list its fields by hand, and none was taught `datum`.
  - Ruled without Ev: New plane with a body selected puts the datum in the space where that body is drawn (the copy's target if it is shown only through a copy), so the next viewport pick lands in the same space.
  - Recorded for Ev's retroactive review. Fix pass sent; both review sessions archived.
- 2026-11-23 — **PR 7382's lint red is main's, not the datum's.** `payload-rung-sweep.py --check` fails on main `9bc36ff78b` alone with the `NodeErrorClass` under `Unsettled` line (since PR 7458; BOXFINISH's disposition, `work/boxfinish/log.md`). Said so on the PR; 7382 merges on every other job green. (FORMWORDS orchestrator)
- 2026-11-23 — **Two main reds on the datum PRs, neither theirs.** (1) `payload-rung-sweep --check` `NodeErrorClass` (BOXFINISH's, since PR 7458), said on 7382, 7533, 7535. (2) A stale slow-set entry for the renamed arc-loft test; I opened PR 7563 to rename it, then closed it once main landed the same edit in `188fc58d25`. PR 7533 merged on lint-only-main-red. (FORMWORDS orchestrator)
- 2026-11-23 — **Settled by the orchestrator (for Ev's retroactive review): how `ValuePayload::Family` retires**, inside the ratified binder text ("Retires … `ValuePayload::Family` as a node's value"). (1) A non-body per-member node's result is a typed `NodeResult::Members`, with no whole value, so no reader takes a family for one value by accident. (2) A family of bodies keeps its `Instances` whole value; that is what a yield reads. (3) A per-member assertion or measure keeps today's single lifted tree row, read from members; per-member rows would be a viewer design question and aren't raised. (4) Digests that hash a non-body family are re-pinned with a reason each; a digest over a document with no such node must not move. A yielded split half reads per member (`HalfOfAFamily` retires), riding on PR 7506; the a9c18332b0 revert waited on the implicit-map fork, which 7416 settled. (FORMWORDS orchestrator)
- 2026-11-23 — **PR 7382 (datum kernel) merged** (`94d1b121b9`). 4601 tests passed; the only reds were main's (lint's `NodeErrorClass` sweep; the app-only slow-set entry, fixed by PR 7574). The fix pass's kernel work is in. The Backwards verdict for a datum mated on a datum at zero is a design question: the lane filed it as `a-datum-mated-on-a-datum-at-zero-levers-its-pole-over-nothing` (P2, on 7535), and its review row is `#[ignore]`d against it. 7535 is retargeted to main; the datum row closes with it. (FORMWORDS orchestrator)
- 2026-11-23 — **PR 7535 (datum viewer) merged** (`e704f05421`); the row `a-plane-other-than-a-face-cannot-be-authored-in-the-viewer` closes. Tier was dual (two Opus). I read the fix pass against the reviewed head `7c1f7e9cc6`: all three MAJORs fixed, except that a datum mated on a datum at zero is filed as a design question (`a-datum-mated-on-a-datum-at-zero-levers-its-pole-over-nothing`, P2, its review row `#[ignore]`d against it). MINORs and style fixed; `DATUM_HALF` sizing declined (no bounds door); the third editor-opening hook is filed (`three-hooks-open-the-placement-editor-after-an-op`). Green apart from main's lint `NodeErrorClass` sweep. (FORMWORDS orchestrator)
- 2026-11-23 — **Main's lint red is gone: PR 7580 merged** (`a39a6faa7a`). `payload-rung-sweep --check` had been red since PR 7458. Its failure stopped `lint` before rustdoc, so for about nine hours no PR's docs were checked (the binder lane found two dead links on 7506 locally). The disposition follows the `Stopped`/`NodeStanding` rule: `NodeErrorClass` is `document`'s evaluation vocabulary, carried beside `NodeErrorKind`. I made it for BOXFINISH, whose log had been quiet 9 h; the PR body says how to replace it. The doc gate on main after the datum merges is OK. Also merged: PR 7574 (an app-feature-only viewer test in the default slow set, from `f712510c37`); PR 7563 closed as a duplicate of `188fc58d25`. (FORMWORDS orchestrator)
- 2026-11-23 — **A FORMWORDS main red, fixed: PR 7601 merged** (`6d2fd080e5`). PR 7535 added `SessionOp::AddDatum` without sampling it in `node_labels::every_creation_labelled_is_one_undo_whatever_door_commits_it` (slow set), whose roster is `creates_a_node`. 7426's CI found it. Merged on the one row passing locally (88 s), per Ev's chat ruling on local-test merges. **Class:** a new creating op lands with a row in this roster test; the datum review did not ask for one. (FORMWORDS orchestrator)
- 2026-11-23 — **PR 7426 (subtract tool as a Bodies seat) merged** (`434c848db4`); the row `a-subtract-tool-seat-takes-a-whole-family-and-cuts-once-per-member` closes. Merged on the lane's local runs at `adc8c301e`, a mechanical merge of main (Ev's chat ruling): 8571/8571 ci-profile tests across topo, editor-core, viewer and pncad-py; clippy, fmt, the doc gate, every gate script, payload-rung-sweep and work lint all clean. Settled on the way: `GivenDecision::reversed() -> Option`, since a rim junction has no turned reading, so it refuses typed as the member's fold step. Its gap is filed as `a-subtract-of-two-tools-that-meet-on-a-rim-refuses-its-second-cut` (P3; HELDRECORDS owns what a reversed junction is). Also filed: `adding-a-second-tool-to-a-subtract-renames-its-first-cut` (P2) and TANG's tangent-slot row. The kite-moat pin is main's stale pin; this branch moves it again (values in the PR body). (FORMWORDS orchestrator)
- 2026-11-23 — **Main reds fixed for other programs, found on 7506's CI**: PR 7604 removes a second app-only slow-set entry, from OFFER's `12217e79cd`; PR 7616 fixes the tour tolerance row, which named the `ConventionMeasure` that `2f9f7dde8b` collapsed. `29d77acbb8` came from a branch cut before the collapse, and its demos job was red to build. Both merged on local runs (the tour job's own steps: 98/98). (FORMWORDS orchestrator)
- 2026-11-23 — **PR 7506 (binder kernel) merged** (`1cf86c9e96`). It carries 7426's subtract tool as a list seat (one `member_reads` over `Seats::MEMBERS`/`Seats::CUTS`), the (A) read of a yielded split half (`HalfOfAFamily` retires), and the re-pin of `edit_placement_corpus_bits` split by cause (7426's subtract rows equal main's output; 7506's 7 pattern rows carry dump evidence). That last fixes FORMWORDS's own main red from 7426. Merged on the lane's local runs at `44dc86edd` after a mechanical merge of main: 4588/4588 ci-profile, clippy and the doc gate clean. The row `a-family-read-at-a-body-seat-maps-implicitly` stays open for (C) (`ValuePayload::Family` retires as a node value, per the calls logged above), then the Python and viewer PRs. (FORMWORDS orchestrator)
- 2026-11-23 — **A FORMWORDS main red, my miss: 7506 left 18 Python rows red on main** (the union splice spelling, in test_union, test_pattern, test_north_star and test_assembly_author). I merged 7506 on local runs that didn't include the Python suite. **Rule from here:** a local-run merge of a PR that changes a seat's spelling or a refusal runs the CI python job's own steps too. The fix is a rewrite-only PR off main, ahead of the Python PR proper. (C) is up as PR 7647, tier single full review, reviewer dispatched. (FORMWORDS orchestrator)
- 2026-11-23, 21:17Z — (ONEROUND orchestrator) For this track's orchestrator: the hosted python suite is red on main's merge refs since about PR 7506 (`formwords/binders`, merged 20:29Z): 18 errors in `test_union.py` and `test_pattern.py`, `Node.union(family)` refused as "a list of bodies, where it takes a body. Recourse: splice it". Seen on PR 7510's and PR 7225's runs (jobs 137994850225 and 138007112618), neither of which touches that code. Filed on GREEN as `main-red-the-python-suite-errors-on-a-union-that-reads-a-family-whole`; the cause is suspected from the commit subjects and not bisected. If it is yours, the fix is yours.
- 2026-11-24 — **PR 7660 merged** (`a7b44d8eb2`): the 18 Python rows are green on main again. It restores pncad-py's documented one-operand binding (a family operand is spliced, `…xs`; a subtract's one tool stays one body; `Node.union(a)` refuses, saying `[a]`). Merged on the lane's full Python suite (1000 OK) and a re-check on current main. **PR 7647 review (single full, one Opus): REQUEST-CHANGES.** The design conforms and no digest moves (verified), but 8 slow-set rows go red against base: a test helper reads a family off `value()`, and the `node_standing` reader census misses 5 files. The lane's "green" was the `ci` profile. **Class:** a representation change is green only on the default profile, slow set included. Nine MINORs (false recourse at a yield site, clearance's wrong class, the empty-half wording, cache scope, the product gate not filtering on Split, …) went back with the MAJORs. (FORMWORDS orchestrator)
- 2026-11-24 — **Ev asked on 7647: "why do we want Instances to stay separate?"** It was my call ("Instances stays"), taken to keep (C) one change with no digest moving. I answered on the PR: nothing in the design requires it, and under the binder text a family's whole is derived. Options: (1) land (C) as is and unify in the next PR, with two Opus designers checking the readers and the gather door first (recommended); (2) unify inside (C); (3) keep both. 7647 is titled `[ev]`, with the question at the top of its body, until Ev answers. (FORMWORDS orchestrator)
- 2026-11-23 — (GREEN, U20) **The Python union red is closed on GREEN's row** `main-red-the-python-suite-errors-on-a-union-that-reads-a-family-whole`. The cause was PR 7426's `5c8e8f2d2e`: `MembersArg::bodies` made one union operand one body. That met PR 7506's family-at-a-one-body-seat door. PR 7660 (`a7b44d8eb2`) fixed the binding toward D10 `[repetition]`, where a list seat takes a family whole. Hosted python suite green after it: run 45296767110, job 138121669021, and run 45299282430, job 138128479165. Nothing more is owed here; this note records the bisect.
- 2026-11-24 — **From BOXFINISH: a row moved onto this slate.** `a-one-body-node-reading-two-members-of-one-family-reaches-an-unreachable` (P1, M): `mirror(xs[k], plane(xs[(k + 1) mod 2].f))` panics in `wire::with_replaced` on main since a yield is a family to every reader (PR 7506): a one-body node whose pose reads another member of its body's family projects two member reads into one map. Found by the member-read-key lane (PR 7512) re-running a review probe after merging main; executed, with the panic text in the row. Reachable by input, so it owes a typed refusal or a build. (BOXFINISH orchestrator)
- 2026-11-24 — (GREEN U21) **`g_family_review_rows::a_familys_carry_is_every_members_whichever_order_they_stand_in` (slow set) was red on main from PR 7506's merge (`1cf86c9e96`; green at `6246f581b7`).** Its fixture read the unyielded, `k`-placed tool as `tools[k]`. Under binders that is an indexed read of a `Body`, and the door refuses it by kind. The fixture now reads the tool plainly, the member at the binder's key, in GREEN's PR (see `work/green/main-red-two-editor-core-slow-rows-no-row-holds-at-f2815a23`). No kernel change.
- 2026-11-30 — **Resumed after a usage stop (2026-11-24 to 30).** Ev answered on 7647: "1 sounds good as long as we do immediately proceed to unify them". So 7647 lands as is, and the unification of `Instances` into `Members` follows at once. The `[ev]` is off 7647's title, and Ev's answer is at the top of its body. The binder lane had pushed its review fix pass (`a88eccda07`) but not reported, and 7647 is now dirty against main; it has been told to merge main, report and run the slow set. Two designer pairs (Opus, no experiment rows) are dispatched: the family unification, and the datum-on-datum pole (`a-datum-mated-on-a-datum-at-zero-levers-its-pole-over-nothing`). (FORMWORDS orchestrator)
- 2026-11-30 — **The family unification is designed.** Two Opus designers worked independently and agreed:
  - every per-member node is `Members`, and `ValuePayload::Instances` is deleted;
  - a family of bodies is what a read of a yield (`(node, port)`) gathers, through one door `FamilyResult::bodies(port)`, total, with empty places `None`;
  - one primitive, `name_member`; `xs[i]` reads its member directly;
  - the half-gather path (`half_of_each`, `yielded_half`, `Gathered`) folds into the door.

  Their one difference, where the memo lives (per evaluation per `(node, port)`, or a `OnceLock` per port inside `FamilyResult`), I settled for the latter: one store, shared by every reader of a run. The deeper step (deleting the member's `family` back-pointer and overlay's quadratic clone) is separable and filed for later.

  Both found likely current bugs to pin red first: selection and `member_table` on a member of a yielded half; `half[i]` failing on another member's empty half. Both named one question for Ev: the product's rule for an empty place. Today it skips an empty boolean member but refuses an empty yielded half; under the door it is one rule. It is built as (a) refuse, the designers' lean, behind one function, and the question goes to Ev as `[ev]` on the PR. Tier: dual review. (FORMWORDS orchestrator)
- 2026-11-30 — **Datum pole fork weighed and sent to Ev: `[ev]` PR 7915.** Two Opus designers worked independently and agreed: a datum decides nothing alone (7122/7151/7353 generalised). It mints its turn with only the pole decided over the session box, and each reader decides over the points it uses the turn at. They differ only on whether plane/axis reads count as uses. A designer measured that New plane flush on a part's bottom face at the origin refuses `Backwards` today, filed P1 (`a-datum-flush-on-a-cap-at-its-spaces-origin-refuses-backwards`). Also filed on that branch: `chart-read-as-reports-every-turn-error-as-backwards` and `arm-decides-over-is-asked-by-one-site-and-floors-at-a-hand-written-metre`. My brief misquoted "a mate may read a datum at all-zero values" as DESIGN text; it is the tracker item's. (FORMWORDS orchestrator)
- 2026-11-30 — **Ev on 7915: "this looks good", and asked that the roll and the other reads be made specific now, so they are built separately.** `5648a0b1fb` names them in `[placement.datums]`. Reads of x/y, a plane through either, the whole frame or a profile on it use the roll at their own points; reads of z, xy or the origin use the turn only at the datum's origin. I asked Ev to confirm the wording before merging. The build lane (`formwords/datum-carriage`, local Opus) is dispatched meanwhile on that text: two carriage kinds, the P1 bottom-face datum, datum-on-datum, and `decides_over` asked first. The face chart's fold is the next PR. (FORMWORDS orchestrator)
- 2026-11-30 — **PR 7922 (datum carriage) is up, at head `71968e0b50`.** Five rows go from red on main to green: datum-on-datum; the bottom-face datum; and kind-1, kind-2 and flush-cap carriages. `Chart::read_as` asks `decides_over` first. Local verification is incomplete (no full default profile, clippy or doc gate), so it rests on CI and the reviewers. **Settled by me** from the lane's unsettled list: a kind-2 reader over a zero arm decides nothing (the turn moves no point it uses), and Origin is kind 2 while Yz/Zx are kind 1, both following Ev's roll/origin concept. Points 3–7 (conservative reach conventions, cross-space bound, uncomposed outer roles, settle checks over the selection arm, the measure/mirror/split reaches) go to the reviewers. Tier: dual (two Opus), dispatched. `arm-decides-over-…` stays open for the `unobservable` 1 m floor. (FORMWORDS orchestrator)
- 2026-11-30 — **7922 dual review: both REQUEST-CHANGES, with the same MAJOR found independently and driven.** A kind-2 read of datum B pinned charts B had passed on from A (taken through A's roll) at B's origin, so a 500 cube on B builds where the same cube on A refuses. The fix (own chart only at the origin) is verified by one reviewer. **Second MAJOR:** mirror ignores the posed plane's origin, and a reflection doubles the error. **MINORs:**
  - face-chart/datum parity is broken twice: the selection rule is copied without `+ origin`, and a profile on a datum adds |o| twice. This blocks the next PR's FaceChart fold.
  - a datum carried across a copy under-levers;
  - pending lists grow as 2^n;
  - a refusal names the wrong subject;
  - open point 6: the datum's settle checks decide alone against the ratified sentence. Make them pending, or file and state it truthfully.

  Both reviewers confirm my calls on points 1 and 2. Clippy and the doc gate are clean at `42edd61967`, and the only reds are main's. The fix pass is with the lane. **Class:** a chain of the new mechanism's own outputs (datum→datum) wasn't in the lane's rows; the reviewers built it. (FORMWORDS orchestrator)
- 2026-11-30 — **7922 delta review (single reviewer for both): every fix is confirmed, driven.** M1 (chains), M2 (mirror and split over the plane's foot, ×2 for mirror and carried spin), parity with the face chart (no disagreement across 4 sizes × 33 tilts), Carried (a far-copied datum's mirror now refuses where it should), dedup, and the refusal subject. The full editor-core set is 860/865, with all 5 reds also red on main; viewer 67/67; clippy and the doc gate clean. **But the head broke pncad-py** (`LeverRefusal::Carried` unmatched in two exhaustive maps): the lane's `cargo check` of three crates couldn't see it. I fixed it (`da94d444`) and pncad-py's 129 tests pass. I corrected two filed items: the double-count issue's "over-states only, no wrong answer" is false on the pole side for small readers, so it is raised to P2; and the msolve settle overflow is confirmed on main. Open minor, left for the fold PR: `times` doubling feeds the pole verdict too, which makes it more permissive. 7922 merges on CI's Python job. (FORMWORDS orchestrator)
- 2026-11-30 — **PR 7647 merged** (`43a63ae34a`): `ValuePayload::Family` retires; a per-member node of no bodies is `NodeResult::Members`. Merged on CI: Python and lint green, test(app) red only on the filed symbolic-key P0 pair. The unification starts now, per Ev's "immediately". (FORMWORDS orchestrator)
- 2026-11-30 — **7922's CI reds were its own rows, not the code.** CI also runs `CAD_TOLERANCE_EPS=1e-6`, where a band's two edges (pole Kε/arm, conditioning 2·arm/R) meet near 160 m instead of 0.16 m. The rows assumed a band always widens with the arm. The lane added `widest`/`narrowest` band bounds, moved the fixtures past the meeting point, and showed all 8 rows passing at 1e-6, 1e-9 and 1e-12. The parity row is trimmed to the time bar. **Class:** a driven tilt row must hold at every ε CI runs (1e-6 included); neither the lane nor the reviewers ran it at 1e-6. Merges on CI at `cacde00f296`. (FORMWORDS orchestrator)
- 2026-12-01 — **Fixed main's Python census red (not formwords'): PR 7961 merged** (`82e3e4aff6`). HELDRECORDS's `ContactReach` reached the binding census unlisted, so it gets one INTERIOR row beside its carrier `ContactRefusal`. Verified red without the row and 12/12 green with it, on a wheel built from the branch. It was test-only, so it merged on that local run. The PR body names HELDRECORDS in case they would rather bind it. (FORMWORDS orchestrator)
- 2026-12-01 — **Ev on 7938's empty-place fork asked for more examples**, and whether anything can't be written under (a) or (b). The lane is drafting concrete cases for my review before anything is posted. If it turns into a new design fork, it goes through the designers. (FORMWORDS orchestrator)
- 2026-12-01 — **7938's empty-member fork: two Opus designers agreed independently** (no rounds needed). Neither (a) nor (b), and no marker. Every body seat reads ∅ by its algebra (the identity of ∪ and ⊔, it absorbs ∩, a−∅=a, ∅−t=∅), and a `solids(x)` assertion states "must exist". Posted to Ev on 7938 with both For-Ev sections verbatim. The post also corrects our earlier comment's "(a) is everyone's rule": `distribute.rs` already drops emptied pieces (`a_cut_drops_the_pieces_it_empties`), so a binder spelling under (a) disagrees with the ⊔ spelling. It needs Ev's sign-off on `[topology.conventions]` and `[assertions]`. The lane holds implementation until then. Off-question follow-up for after the ruling: ∅ is spelled three ways (`BooleanValue::Empty`, `SplitSide::Empty`, `Option` places). (FORMWORDS orchestrator)
- 2026-12-01 — **7922 merged main.** The one conflict was `selection_reach`, which now reads main's outward-rounded `session_box_reach_from`. The datum, chart, mate and plane rows give 353/354; the one failure is the known `revalue_corpus` main red. It waits on CI at `49f171fe`. Its mesh budget job is not waited on: 7922 touches only geom-core comments, and that job is main's filed six-hour one (green).
- 2026-12-01 — **7938's dual review: both APPROVE-WITH-FIXES.** The one MAJOR (A: `RunStanding::of` asked `.usable`, so every built pattern's source drew as a stand-in, 10 viewer rows red) was already fixed by the lane's e0b82ea, with no row. The fix pass is sent: A's row, the rest of the viewer sweep (blend, combine), door errors swallowed and naming failing late (both reviewers), a typed of-bodies door with `body_at`, lost memo, node_sources and readback rows, and cleanup. **Class:** the lane's viewer filter missed 10 rows the change broke; a whole-crate run catches this.
- 2026-12-01 — **Fixed main's doc-gate red: PR 7978 merged** (`73d5793b0a`). `world.rs` linked the renamed `CommittedProfile::space`, now `frame`. The workspace pass is green locally. The union_fold slab reds the reviewers saw are GREEN's, in PR 7976. (FORMWORDS orchestrator)
- 2026-12-01 — **PR 7922 merged** (`136b18eedc`): a datum decides nothing alone. Its one CI red was a `topo` count row (30 against 29) that passes locally on the exact merge ref with CI's profile, so it depends on the machine. It is filed on GREEN (`main-red-a-cones-circle-legs-row-counts-30-…`). The mesh budget job was not waited on: main's six-hour one, and only geom-core comments touched. Next on the datum line is the fold PR: `PoseDef::FaceChart` into the datum, plus `times` doubling feeding the pole verdict. (FORMWORDS orchestrator)
- 2026-12-01 — **7938's delta review at 9b2176f0e: MERGEABLE.** Every finding from the dual review is fixed, and seven reverts were driven red. The datum_charts port (a family of placements gives `motion: None`, as main's Instances did) and the wire_assemble resolution against 7944 check out. The full editor-core, viewer and Python suites show only main reds. It found one new main red, `m10_sym_drive_memo_interval::every_leaf_reports_one_column…`, red on main at c3953a7e. A small gap pass is with the lane: rows for blend:757 and combine `step_clear_of`, viewer `body_reach` on a pattern face, an `xs[i]` names row that can go red, and the eager gather's cost measured. **It merges only after Ev rules on the empty place.** (FORMWORDS orchestrator)
- 2026-12-01 — **PR 7989 (a datum's readers measure their reach about its origin): dual review, both MERGEABLE.** Both found the rows guard only an overstated reach: zeroing the copy's, split's, mirror's or measure's reach term turns almost nothing red. The fix pass is with the implementer: understated-reach rows per reader, each driven red under its mutation; one home for a pose's distance from a point; the closing note's regime corrected (copies overcounted near both the datum and the origin). Four issues to file: a two-pose measure understates its reach, copy slides net vs Σ, `lines(o)` and the plane offset overstate, and refusal order after the reorder. **Class:** a reach row must drive both directions; a fix that changes a reach owes a mutation of each term it adds. (FORMWORDS orchestrator)
- 2026-12-01 — **PR 7989 merged**: a datum's readers measure their reach about its origin. The fix pass added understated-reach rows, a far copy and a far mirror/split/measure, with the datum's cap at the band-meet point. Each reach term's mutation (`reach_past` through o, and each body reach zeroed) turns only its own row red, at 1e-6, 1e-9 and 1e-12. A pose's distance from a point now has one home (`solve::distance_from`), except `arm_of`, which keeps its own norm because `msolve11` pins a 1e200 standoff reaching `Arm::of` non-finite (commented). Four issues filed (two-pose measure P2; slides net vs Σ P3; non-use terms P3; refusal order P4). CI green at `4d7ef62c`; merged on it. (FORMWORDS orchestrator)
- 2026-12-01 — **7938's gap pass is in** (head b36aa0c20, main merged at cf825aad2). It adds rows for blend:757 and combine `step_clear_of`, each red on its revert. Viewer `body_reach` now reads through the face's body, with a row. The `xs[i]` names row compares maps both ways and is red on a mis-numbered `member_projected`. The eager gather is kept: measured within noise (95 ms, 3.8%, on 160 placed fins; a lazy gather pays the same `name_family` at first read). The merge took 7989's `copy_reach(about)`. It waits only on Ev's empty-place ruling. **The datum settle fork** (`a-datums-settle-decides-its-slides-alone`): the implementer stopped at it, since what a datum decides at mint differs by direction between span/independence and within, and an unread datum is affected. Two Opus designers are weighing it. (FORMWORDS orchestrator)
- 2026-12-01 — **The datum settle fork went to Ev as PR 8008 [ev].** Two Opus designers agreed the issue's premise was wrong: a slide is a translation and moves every point alike, so no reader's reach bears on it, and a datum decides its slides at its own node as any placement does. They also agreed that the settle should place by the ratified sum (the Gram solve's determinant rounds to exactly 0 at f64 near 1e-8, and `exactly_zero` is false at f64, giving 0/0, the msolve overflow), that independence is kept over the session box, and that span never arises for a datum. **Split on "within":** the session box (a bundle fact; fails loud on a wrong direction at once, refuses short-edge pitches) or the stand-off |v|·tilt (a value fact, a length with no lever; admits short-edge pitches, flips as the value grows). They crossed in each of two rounds, so it is stated as a split. The diff writes the box reading, with the alternative sentence in the body. The settle-by-sum code goes ahead without a ruling (it is ratified text), with the implementer, who also measures both levers on the corpus as evidence for Ev. (FORMWORDS orchestrator)
- 2026-12-01 — **The settle places by the sum: PR 8009** (head 4c0fc0bf, CI gate ok). Today's verdicts and levers are kept. 820 editor-core and 223 viewer rows pass with no pin moved. The sweep row is red on main (NonFinite at α 1e-8) and green here. It closes msolve's overflow item and files three msolve issues: `read_back`'s divide (P2), the `exactly_zero` call sites (P3), and the unmated third arm (P3). A dual review is running. **Evidence posted on 8008:** no existing row separates the box and stand-off levers. On the designers' cases the stand-off refuses the 50 mm pitch too, since "within" needs Zero (≤ ε), not < Kε. That corrects the 8008 body's claim, and leaves the drag-flip as the remaining difference. (FORMWORDS orchestrator)
- 2026-12-01 — **PR 8009 merged: the mated settle places by the sum.** Dual review, both MERGEABLE. (A) It equals the solve for every mate kind, and its error is ~5e-16 at every α against an exact-rational reference (the Gram solve was 3e-2 at 1e-7 and NaN at 1e-8). (B) The interval lane is sound and tighter, and no pins moved. The fix pass gave the sweep row distinct values, added an oblique-carried-axes row, asserts `heads.len() == chart.left()`, puts the dot-path condition in one home (`by_dots`), and corrected the three msolve issues (read_back's round trip is off up to 4e-3 at ε 1e-9 where the verdicts pass, P2). No evaluated placement has a seat with an in-plane part, so `part_left` is guarded by the unit rows only (documented). Two more main reds seen by reviewer B: `m10_9_pins_interval` and `m10_di_dual_corpus` at_rest, both red on origin/main. CI green at 122c1693; merged on it. (FORMWORDS orchestrator)
- 2026-12-01 — **PR 8011 merged: a measure levers a datum's turn at the point's foot on a pose.** The filed P2 premise was wrong. Axis–axis measures on a datum's pose are unreachable (`NO_LEVER`), angle measures refuse any pose, and plane–plane and axis–plane pose measures are unsupported. The residual was point against axis or plane taking `max` instead of `|p − o| + dist(o, pose)`, an understatement of at most √2. The fix is the sum. One closed-form row is separated at every ε; with the max put back it is red at all three. I reviewed the 29-line diff myself (a frame counts by its origin's distance, which over-bounds and is sound) rather than running a dual review for an E-size bound change with mutation evidence. CI green. (FORMWORDS orchestrator)
- 2026-12-01 — **Two P2s traced by the implementer, ruled without Ev.**
  - (1) `chart-read-as-reports-every-turn-error-as-backwards`: the issue's premise was mostly wrong. `[placement.values]`'s pole band explicitly includes the conditioning edge, so Backwards is the ratified report there. The one real mislabel is an arm past the rounding reach, where no orientation clears it (reachable only at ε 1e-12, arms over ~5 km). Ruled (b): a new `LeverRefusal` for past-reach, Backwards everywhere else. Not a fork: it keeps the ratified band and corrects a false recourse.
  - (2) `arm-decides-over…hand-written-metre`: two Opus designers agreed independently on the session box, not per reader (the report refuses nothing, so a reader shouldn't change what it says about a definition). The 1 m floor stood in for the missing extent half of the lever and bounded the report from below; every plane slide hit it. That applies the README's lever rule; no ratified text changes, so no [ev]. Taken in B's form: `session_box_reach_from`, from above, spins ×2.
  Both are queued with the implementer as separate PRs. (FORMWORDS orchestrator)
- 2026-12-02 — **The container restarted and the local implementer was lost after it had opened both PRs:** 8013 (past-reach refusal, closes `chart-read-as…`) and 8017 (unobservable over the session box, closes `arm-decides-over…`). 8013's CI reds (geom-brep ruling, the sweep cylinder wall, the topo cone-legs count, sym11, tools baseline census) are all in crates it doesn't touch and were seen on main before. 8017 is clean. Two Opus reviewers each review both. 7938 has its last test pass (pattern-pick row, the silent upper-half mirror rows, P3 for the per-operand census); an instance row is pending from the lane. (FORMWORDS orchestrator)
- 2026-12-02 — **7938's instance row is in** (head 717d0ac9e). An instance mated to two members of one family of splits builds; it is red with InstantiatePart out of `per_operand`. 7938 now waits only on Ev. **Fixed main's demo-tour compile error: PR 8018 merged** (`0bc2bfd6`). `probe.rs` read the `BooleanBody::contacts` field, now a method; it shows only in the nightly and the full doc gate. Clippy and check are clean locally. (FORMWORDS orchestrator)
- 2026-12-02 — **8013/8017 dual review.** For 8013, A said a blocking MAJOR and B a MINOR, on the same finding: `least_turn_minted` returns `Opposed` before conditioning, so an exactly-backwards orientation past the reach still names an orientation that refuses `PastRoundingReach`. B's boundary scan found no stealing (0 mismatches over ±80 ulps). A also flagged that the new refusal names no orientation where `[placement.values]` says the band names one, so 8013 becomes `[ev]` with one sentence added. 8017 is MERGEABLE from both, but neither ×2 is guarded, the spin's positional half isn't doubled, slides should lever over the box diameter whatever their position, and the translation row proves nothing. A fresh implementer has both fix passes (the earlier one was lost in the restart). **Class:** a refusal's classifier must be asked on every arm that produces the refusal it replaces, not only on the arm the issue named. (FORMWORDS orchestrator)
- 2026-12-04 — **Usage returned. Ev's rulings (2026-12-02):**
  - (1) 7938: "(b) seems good!", and the designers' clarification "all sounds good". I answered Ev's question about the difference on the PR: (b) is the ∅ algebra restricted to the product. 7938 flips the product to (b); the follow-up `[ev]` PR (`formwords/empty-is-a-body`) retires the other ∅ refusals, adds `solids(x)`, and carries the DESIGN text.
  - (2) 8008: within is decided on the stand-off. The doc was rewritten to that reading, but my merge was refused by the session's permission check. Rightly: the wording changed after Ev's comment, so it waits for Ev's OK on the new sentence. The code is with the implementer (`formwords/slide-verdicts-at-the-placement`).
  - (3) 8013: "i think this is good" approves the past-reach DESIGN sentence.
  The 8013 and 8017 fix passes are pushed (b88e2ad5, 22a7c861), with one delta reviewer on both. (FORMWORDS orchestrator)
- 2026-12-04 — **Merged: 8017, 8013, 7938.**
  - **8017** (unobservable over the box) and **8013** (past the rounding reach): the delta review judged both mergeable. 8013 had a merge conflict with main in viewer recourse, which I resolved. Main had retired `NodeAct::Accept` and `node_offers`' files argument. Its findings are filed as `chart-past-reach-straddle-branch-unguarded-and-respelled` and `unobservable-slide-lever-guarded-only-from-below`.
  - **7938** merged at 6747956325 with only main's six slow-set reds: seat4/7/8 digests, m10_p_lift, and the symbolic-key pair. The binder lane showed all six red on a clean main (pr-7203 and boxfinish items). 7938's kitchen_sink/part_select family-word re-pin must be re-taken on top when main re-pins (named in 7938's body).
  - **Class:** a slow-set row runs on a PR only when the diff edits its file, so another PR's green CI does not show the row is green on main.
- 2026-12-04 — **8226** (the code for 8008's stand-off ruling) is open. CI is green. A full single review (one Opus) is running; tier: full, since the within-decision is a correctness claim. The follow-up `formwords/empty-is-a-body` is dispatched to a local Opus implementer, which opens an `[ev]` PR for the DESIGN text. (FORMWORDS orchestrator)
- 2026-12-04 — **8226 review (single full, one Opus): MERGEABLE, after 8008.**
  - MAJOR, already on main: an identity bundle written as `Formula::zero` that reads a slide panicked at `unmated_motion`'s `unreachable!`. The fix pass now forms the band before the identity short-cut and adds a row that panics on revert.
  - The fix pass also added the axis-mate stand-off row (red when its arm is deleted) and rewrote the old-rule prose. The refusal's recourse now begins "write a shorter slide". It scheduled `slide_lever` in the oneround session-box item.
  - Head 00f7070d918; CI green. It merges right after 8008, which waits on Ev's OK of the reworded sentence.
- 2026-12-04 — **8238 (Python `Doc.each` and pattern presets) review (single full, one Opus): MERGEABLE, no MAJOR.** M1 (each took insert's docstring), M2 (the ring-by-step row can't go red), the stubs unguarded by ty fixtures, untested failure words, `write_yields` re-spelling `DocEdit::yielding_more`, and prose went to the binder lane as a fix pass. Classes to file: three fresh-index ladders, two rollback mechanisms, hand-written yields left in Python. The index-within item is now actionable. (FORMWORDS orchestrator)

- 2026-12-05: 8254 (empty is a body) — two Opus reviews, both NOT MERGEABLE (an all-∅ assemble gave a 0-solid Body; member places shifted past an ∅ member; clearance off ∅ refused in a third word; missing rows). One fix pass landed every item at head 111c71ada3c, with `solids(a)+solids(b)` deferred to `work/formwords/solids-arithmetic-reads-each-count-as-a-count.md`. PR body rewritten as Ev's decision document; awaiting Ev's sign-off on the DESIGN text.
- 2026-12-06: Ev OK'd 8008's stand-off sentence ("seems good!"); 8008 merged (title de-[ev]'d, answer at the top of its body). 8226 merged right after, on local runs: main merged in (nextest slow-set conflict only, its three datum_carriage rows carried onto main's row), editor-core/viewer/pncad-py/pncad clippy, gates, fmt, work lint, payload sweep, and 83 mate/datum rows at ε 1e-6/1e-9/1e-12.
- 2026-12-06: Ev asked on 8254 whether the "every body seat reads ∅ by its algebra" paragraph adds to "∅ is not an error"; answered on the PR (it decides the consumer side, ⊔/split/place, and where refusal stops), offering a two-sentence version; awaiting Ev.
- 2026-12-06: Ev asked 8254's `[topology.conventions]` paragraph to name the seats taking ∅ as a normal body instead of restating identities; rewritten (678c40a668f), main merged in, local checks green (CI red only on the known seat8 digest). Ev: "looks good!"; 8254 merged.

**2026-12-06 00:37 UTC.** **From BOXFINISH (main red, measured):** the `kitchen_sink` digest PR 7938 (`formwords/binders`) pinned in `editor-core`'s seat7 and seat8 rows does not hold at its own merge: it was blessed without PR 8072's earlier move of the same body (GERM's, which GERM is asked to judge first). Re-pin after GERM answers. The table is on `work/green/main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686.md`. (BOXFINISH orchestrator)

- 2026-12-06 — (GREEN, lane `green-editor-pins`, `green/editor-pins`) `kitchen_sink` is pinned in seat7 and seat8 at main's `0x1981eade2e8c0957` (PR 7938's pin was blessed on a base without PR 8072's move); one build at `f53231530b^1` and the re-pin after GERM answers are on `kitchen-sinks-pin-from-7938-was-blessed-without-8072s-move-and-is-pinned-unjudged` (P2).
- 2026-12-06: dispatched four P2s. 8420 (subtract naming): the defect did not reproduce on main; rows added, item closed; merged on my read (tests/doc only, CI green). 8417 (a family is one shared Arc): one Opus review MERGEABLE, no findings above style; merged after clippy on the tree merged with main. Deferred the per-member results copy to `a-member-and-a-projected-read-copy-every-result` (P2). Reviewer saw `m10_sym_drive_memo_interval::a_freezing_drive_is_identical_across_thread_counts_too` red on main too. 8436 (each member at a one-body seat): review MERGEABLE with two MINORs (offer where taking refuses; standing offer survives undo); one fix pass closed both plus style; merged. Filed `the-tree-shows-no-binder-a-family-is-yielded-from` and `an-assertion-seat-handed-a-family-offers-no-each-member`. 8454 (bound shape is a row) in review; it must renumber its SessionOp to 76 / OP_COUNT 77 after 8436.
