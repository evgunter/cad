# UX — log

- 2026-12-10 — Opened. Ev asked in chat for the viewer to be driven as
  a user would and the findings filed. Drove `examples/drive.rs` (a
  debug build, on a target copied from a local lane) through a plate
  with a hole, a fillet, an oversized fillet, a path profile, a
  revolve, a two-body subtract and a variable-bound width, and filed
  what went wrong as the rows here, with Ev's own notes from the same
  chat. Nothing dispatched.
- 2026-12-10 — Ev answered in chat: defaults stay where the single
  make-and-edit path needs them, but minimal and sensible (a no-op
  path row floated); "unused" stays a finding, as a quiet warning, and
  checks in general are available and visible at a glance but not
  loud. Both rows rewritten with the rulings; the checks row's design
  flag dropped. Ev added the datum row (drawn at a fixed world size).
  The hidden-body row moved to P2 to hold the P1 slate at 30.
- 2026-12-10 — Ev: the no-op path row is a viewer-only convenience,
  not a kernel step (defaults row's design flag dropped); the default
  units stay metres and `pi rad`, so the units row is closed.
- 2026-12-10 — Ev: the revolve's axis is a reference (a datum whose
  plane is the profile's), no numbers fallback; the row is P1 (Ev hit
  it), which puts the slate over its 30 — an orchestrator's to cut or
  re-price.
- 2026-12-10 — Picked up by the UX orchestrator (`ux/orchestrator`).
  Batch 1, two implementer lanes on Opus 5.5, each a single Fable 5.2
  review (FULL: both change behaviour a person sees and carry real
  regression risk in the viewer's state machine, but neither is tricky
  enough for a dual):
  - `ux/quiet-chrome` — `the-viewer-opens-on-a-sample-part`,
    `node-names-carry-their-digest`, `the-viewport-moves-under-the-pointer`,
    `the-work-in-progress-reads-as-an-error`: all the chrome around the
    viewport, one PR to spare runners.
  - `ux/minimal-defaults` — `creation-defaults-the-author-would-not-keep`
    and `adding-a-path-step-breaks-the-profile` (the no-op row serves
    both). The revolve's default axis is left to the revolve fork,
    which settles it.
  Designers dispatched on three forks (draws on
  `analysis/design-fork/<id>`): the right pane
  (`the-properties-pane-buries-the-selection` together with
  `the-profile-editor-reads-as-code`, one layout question), the failure
  explanation (`a-failure-reads-in-kernel-vocabulary`), the revolve axis
  (`the-revolve-axis-is-not-drawn`). Batch 2 is the viewport rows
  (`a-datum-is-drawn-at-a-fixed-world-size`,
  `clicking-a-profile-segment-does-not-open-its-step`,
  `a-profile-on-a-face-is-hard-to-start`), held back so two builds
  share this laptop rather than four; an exploratory drive runs after
  batch 1 lands, per Ev's request, and its findings come here as rows.
  Load 38/30 stands: the four design rows are the ones over budget,
  and splitting them off would leave Ev's layout report off the track
  that has its evidence; re-cut if the forks come back large.
- 2026-12-10 — Ev, in chat: rows the exploratory drives find are filed
  at P1 when they are of similar severity to the P1 slate already here
  (not P2 by default); only findings clearly milder than those go lower.
- 2026-12-10 — Ev, in chat: this sitting may run long — iterate on the
  GUI's design until it works well, with exploratory drives feeding new
  rows; hand back whenever it seems right, and split off a program if
  that turns out logical (Ev does not expect it to).
- 2026-12-10 — All three forks converged; `[ev]` PRs being written by
  lanes (the revolve axis, the surfaces layout, the failure value).
  Reconciliation: revolve two rounds (the designers crossed in round 1;
  the fact that "the axis on the profile's own edge" was the filing
  agent's line, not Ev's, settled the default at none), surfaces one
  round, failure one round. Plain defects the designers found are filed
  as P1 rows: `a-node-failure-is-told-in-metres-whatever-the-notation`,
  `the-properties-pane-offers-what-does-nothing`,
  `a-failures-site-is-said-twice`; the product offer on a failed node
  went to the `ux/quiet-chrome` lane, which is moving that offer.
  Still to file once Ev rules on the revolve: path sweep's `heading`
  (an `Angle` slot in the profile's plane) as the same class.
- 2026-12-10 — Ev, in chat: VNEWS is stale and will not get an
  orchestrator soon; UX may adopt any of its rows or otherwise handle
  VNEWS as it sees fit. Adopt as each UX unit touches their ground
  (the verb-word rows `a-path-verb-says-nothing-about-itself-on-hover`
  and `viewer-preview-names-a-verb-by-its-variant-identifier` go with
  the surfaces unit; the "said once" paragraph and its tests with the
  failure unit), moving each by `git mv` in the PR that claims it.
- 2026-12-10 — `[ev]` PRs open: 8950 (surfaces: creation bar,
  selection-first inspector, variables pane, one-row values, G7),
  8951 (a failure is one value drawn at its site, in the lever's
  unit; G6 revised), 8952 (a revolve's axis is one `Axis2` read in the
  profile's coordinates; open point: no default axis vs the left-most
  straight piece). The failure fork took three rounds: round 1 crossed
  (A and C moved to B's first positions while B moved to theirs),
  round 2 brought B back, round 3 settled naming (headline/account, on
  DESIGN `[tolerance.recourse]` (i)'s "story") and the offer form (a
  sized lever is a Lead that opens the field with the bound stated).
  Ev's comments on 8950–8952 are watched by a polling shell job. Noted
  by 8952's writer: no "Draw on…" re-pick exists today (the profile's
  `Frame` seat takes a face pick only), so the datum lead needs that
  seat to grow a datum pick.

## 2026-12-11 — quiet-chrome reviewed; digest row to Ev; Ev on 8951

- PR 8956 (ux/quiet-chrome) closes three of its four rows. The review found no must-fix on correctness. Fix pass sent:
  - Toolbar overflow must meet Ev's PR-3607 ruling on the open CHROME phone-width row: badges move to the reserved second row, nothing scrolls at or above the floor, and a wheel scrolls the row.
  - The failed-node refusal moves into the AddToProduct door.
  - Missing rows added.
  - `at_rest_badge` made Advisory (orchestrator ruling: "red only for a failed node" reaches it).
- `node-names-carry-their-digest` contradicts DESIGN Band 1 "Node labels". Ev said "the hex can stay" on #7339; commit 714681a02a extended that to every surface. It is re-asked as [ev] PR 8961 (tag only where two nodes share a label), without designers: it is a narrow sub-choice Ev has already seen. The row is parked on 8961.
- Ev on 8951 (2026-12-11T08:15Z):
  - D1 "sounds good!"
  - D2: asks for a quick mockup.
  - D3: asks what evidence there is for the earlier working-notation rule (PR 7154).
  - A mockup and the archaeology are in preparation.

## 2026-12-11 — after the WSL crash

- 8951: posted a mockup of the failure drawn at its site, from a real failed-fillet screenshot on `analysis/mockup/failure-at-the-picture`. Posted the D3 archaeology: Ev never gave a reason for the working-notation rule; on #7154 it was agent text, accepted under "the rules are fine". Recommended D3 as written.
- 8950, Ev's answers:
  - D1 "sounds great".
  - D2: not prescriptive; asked for a process note instead. G7 is rewritten as two questions to ask of a layout by using it.
  - D3: asked whether anything outside the GUI reads the verb words. Answered: nothing does in practice; the phrase stays in the kernel's table so there is one declaration.
  - Asked Ev to confirm the G7 wording before merging. My watcher had missed this comment, so the watcher now keeps a seen-file.
- 8952: it was opened with 8950's body (the two writers shared a scratch file). The body is rewritten from the revolve reports. The diff is aligned with the reports: migrating old documents is optional, and the Draw on… seat takes faces only today.
- 8961, Ev: never show the id; a node's name gets its own look and a hover that gives the id. DESIGN.md is rewritten to say that, and Ev is asked to confirm the wording.
- 8959 (minimal-defaults): CI green; its lane died in the crash before reporting. A Fable review has been dispatched.
- 8956: the fix pass was resumed after the crash. It had uncommitted work and a red CI.

## 2026-12-11 — 8950 merged; Ev on 8952

- 8950 merged (gate ok). Ev's answers:
  - layout "sounds great!";
  - G7 replaced by a process check: "looks good!";
  - verb phrases: nothing GUI-only in the kernel unless the kernel would want it. The kernel never would, so the phrases are an exhaustive match in the viewer.
  - Fork log recorded with Ev's decision and the mapping (A = Opus 5.5, B = Fable 5.2).
  - The two layout rows drop `design: true`. They are built after quiet-chrome lands, since they share the toolbar and Properties ground.
- Ev on 8952:
  - D2 and D4 "sounds good!".
  - D1: three ways of being an axis overlap. Being collapsed to one kind, "a line of the profile".
  - D3: asks about a retroactive datum. The answer is yes, via the Draw on… re-seat, which must learn to take a datum. A revision is dispatched.
- Two outages so far (WSL crash, then the battery). Both lanes resumed each time from their clones' uncommitted state. After the second outage the ssh agent had to be reloaded by Ev.

## 2026-12-11 — quiet-chrome merged; batch 2 lane A

- 8956 merged on gate ok (head 1e635ca5fc). The fix pass met every review finding:
  - the toolbar has two fixed rows with a `…` fold, which meets CHROME's PR-3607 width ruling at or above the floor; below the floor it scrolls as one unit;
  - the AddToProduct door refuses a failed node;
  - at-rest is Advisory; a refused registry reads `checks: refused`.
  - Residue named in the PR body: the New… form needs about 220 pt, so between the floor (175) and 220 its row scrolls.
  - Its three rows are closed here. The PR left them at `review`, and the close rides this branch to main.
- Batch 2 lane A (`ux/viewport`):
  - a-datum-is-drawn-at-a-fixed-world-size;
  - a-profile-on-a-face-is-hard-to-start;
  - the display half of the-revolve-axis-is-not-drawn (draw today's `axis` output; the axis kind waits on 8952);
  - the-viewport-has-no-scale-or-orientation (P2, the same ground).
  - It reuses quiet-chrome's target dir.
- Held:
  - clicking-a-profile-segment-does-not-open-its-step and the layout rows (8950) wait for minimal-defaults, which shares the profile editor;
  - the failure rows wait on Ev's 8951.

## 2026-12-11 — Ev approves 8952; 8961 moved to GUI-DESIGN

- 8952: "sounds good!" (19:00Z) on the revision. Fork-log row completed (A = Fable 5.2, B = Opus 5.5). The revolve row drops `design: true`. Merging on gate ok.
  - Follow-ups:
    - the kernel half is SELFREF U7, as amended in the PR;
    - the viewer pick and the Draw on… re-seat (datum seat; a free→datum editor-core door);
    - file PATHS' path-sweep `heading` row (the same class).
- 8961: "idea is good, but gui details don't belong in DESIGN.md". The viewer rule moved to a GUI-DESIGN G4 bullet; DESIGN keeps the plain-text spelling. Merging on gate ok. Then `node-names-carry-their-digest` is unparked and goes with the layout lane.

## 2026-12-11 — batch 1 done; 8952 merged; exploratory drive 1

- 8959 (minimal-defaults) merged on gate ok after its fix pass:
  - undo with a leftover blank row;
  - `placed_step` previewed where it is put, across `Verb::ALL` × sites, with the unplaceable cases documented;
  - the sibling pickers re-placed.
- `adding-a-path-step-breaks-the-profile` is closed. `creation-defaults-…` is closed: its residue, no default axis, is built with the revolve pick.
- 8952 merged (after a main merge; GitHub had no merge ref, so it had no CI).
  - Filed `work/selfref/a-path-sweeps-heading-is-a-bare-angle.md` (P2), the same class as the revolve axis.
  - The revolve row is ready for its kernel half (SELFREF U7, amended) and the viewer pick plus Draw on… re-seat. It waits for a lane.
- Batch 1 is done, so exploratory drive 1 is dispatched on main 17cbe570a6, reusing the minimal-defaults clone and target.
- 8981 (viewport) review:
  - must-fix: an empty profile on a face through the origin probably still refuses. That is doctail's open row, now carried by 8981.
  - should-fix: the axis on a framed profile; the face latch only works once; the scale bar in inches; the turn sense from the literal.
  - The fix pass was sent to the lane.
- Ops: SSH pushes hang intermittently. Lanes and the orchestrator fall back to HTTPS via the gh credential helper (per command, with no config change).

## 2026-12-11 — exploratory drive 1 reported

Built a mounting plate (holes on a variable, fillet), a revolved knob, a
boss on a face, and deliberate mistakes; datum part and path sweep not
completed. Filed 14 rows (4 P1: half-typed value hides the part and
reflows the pane; new circle loops stack; path rows mixed units; a path
ending on its start does not close), appended failure-wording cases to
a-failure-reads-in-kernel-vocabulary and overflow to the properties row.

## 2026-12-11 — 8951 decided and merged

Ev's 16:54 reply (D2 "i like it", D3 understood) was swallowed by the
watcher's `--mark`, which marked every comment present rather than the
ones handled; fixed (`--mark-id`). Recorded Ev's decision in the fork log
(bytes 44, 36; A = Fable 5.2, B = C = Opus 5.5), dropped the item's
design flag, merged 8951. The failure lane (failure value, callout, unit
rule) is next after viewport lands, alongside the layout lane, to keep
the laptop at two build lanes.

## 2026-12-11: 9033 in review; a design fork on the vanishing part

`ux/editing` (PR 9033, seven rows) is green. Review tier: FULL, one
Fable 5.2, because the loop placement and the scroll hold carry claims
that reading alone does not settle. Its open half, what the viewport
shows while a part's inputs are invalid, went to two designers; the draw
is on `analysis/design-fork/a-failed-node-with-no-input-body-draws-nothing`.

## 2026-12-12: 9035 asks Ev about invalid profile edits

Both designers rejected the framing of "keep the last good picture": an
invalid profile change should wait as a draft (Ev on PR 6388), and a
profile that fails in the document draws its loops. One choice is left to
Ev, whether a waiting draft lands by itself once it fits; the designers
crossed twice on it, so I stopped the rounds there. On approval: two
units (hold plus draft lifetime; failed profile's loops), and a drive of
dragging a variable through an invalid range.

## 2026-12-13: picked up in a cloud session; batch 3

Picked up from the branch state (the laptop lanes' reports did not
survive: 9033's Fable review and 8981's second round are not on
record). Merged main into `ux/editing`, `ux/viewport` and this branch;
all three were ~4,700 commits behind and merged clean apart from one
tracker conflict here. The user asked for as much parallel work as
possible (usage expires soon) and for reviews on Opus 5.5 unless a
unit is tricky enough for a cross-model read; reviewer experiments
are not recorded this sitting, designer rows are.

- **9033 (`ux/editing`)**: re-reviewed, FULL, one Opus 5.5 (the loop
  placement and the scroll hold carry claims reading does not settle;
  not tricky enough to need a second model).
- **8981 (`ux/viewport`)**: re-reviewed, FULL, one Opus 5.5, at its
  head after the fix pass. The FaceChart verdict change is the one
  kernel-adjacent claim and the first review's must-fix; it is named
  as a claim.
- **9035**: Ev's D3 comment asks whether a failed profile, being
  representable, should simply land (undoably) instead of waiting as a
  draft. A further round: one Opus 5.5 and one Fable 5.2 designer,
  fresh (the first round's designers are gone), labelled C and D.
- **Split**: `the-revolve-axis-is-not-drawn` is parked on SELFREF U7;
  its re-seat half is `a-profile-cannot-be-re-seated-on-a-datum`.
- **Lanes, each its own cloud session** (this container's one cargo
  mutex would serialize four builds), all started from one merge of
  `ux/editing`, `ux/viewport` and this branch, since each touches
  ground those PRs change:
  - `ux/inspector`: the 8950 surfaces (create bar, inspector order,
    `EditSurface`, Variables pane, one-row values with `⋯` doors),
    with `the-properties-pane-offers-what-does-nothing` and
    `node-names-carry-their-digest`. It owns the one doors menu for a
    slot, pushed early.
  - `ux/profile-rows`: `the-profile-editor-reads-as-code` and
    `clicking-a-profile-segment-does-not-open-its-step`, calling the
    inspector lane's doors menu rather than writing a second.
  - `ux/failure-at-site`: 8951's first unit, with
    `a-node-failure-is-told-in-metres-whatever-the-notation` and
    `a-failures-site-is-said-twice`.
  - `ux/draw-on-datum`: `a-profile-cannot-be-re-seated-on-a-datum`
    and `new-plane-ignores-the-picked-face` (P2, same ground).
  - `ux/chrome-tail` (P2/P3, all E): the new document's name, the
    Checks window's place and Escape, focus after a commit.
  - Exploratory drive 2, on the same merge, for what drive 1 did not
    reach (a datum-based part, a path sweep, loft, shell, patterns,
    assembly).
  Review tiers are set as each lane reports.
- Lane sessions (2026-12-13): `ux/inspector` session_013mPGJ6LFaW4sHvzdXXuDFi;
  `ux/profile-rows` session_013mPGJ3n8yusyHGR9SchW6K; `ux/failure-at-site`
  session_013mPGJ5TNvebAtktttjTiMJ; `ux/draw-on-datum`
  session_013mPGJ6GZL218kXueB2Ar6c; `ux/chrome-tail`
  session_013mPGJ1dUXmh1mV97WEmM8X; drive 2 session_013mPGJ2GMKNs5KaG2vewBZX.
  Each reports by `send_message` to the orchestrator's session.
- 2026-12-13 — Paused at the user's request, then restarted. The six
  lane sessions above had their opening briefs cancelled by the pause
  before they ran, so they were archived (nothing pushed) and restarted
  with the same briefs: `ux/inspector` session_013mPGJ52yUiUy17cJ2o6J8B;
  `ux/profile-rows` session_013mPGJ3SFegu9Z7Uo6zZR75; `ux/failure-at-site`
  session_013mPGJ3ANuvL9Yy1chUW2xM; `ux/draw-on-datum`
  session_013mPGJ6FpvKxnEh7KUVD8Db; `ux/chrome-tail`
  session_013mPGJ5LJ2HU3SBSnte9GPR; drive 2 session_013mPGJ3umMjxsG5eQpb5CUB.
  The two reviews and two designers resumed where they stopped.

## 2026-12-13: 9035 after Ev's D3 comment

Designers C and D (see the analysis branch for models) reported independently and agreed:
take Ev's suggestion, withdraw D1 and D2, keep D3. Both found that
the first round missed PR 7075 (`[recipe.doors]`), where Ev approved
that a crossed profile's edit lands and "the outline goes red"; I
checked the 7075 comments before acting on it. No further round was
needed. The PR was revised in place: the README's live-edit rule went
back to main's text plus one sentence citing `[recipe.doors]`, and the
item narrowed to the stand-in. The fork-log row records the round, and
the body carries C's and D's `For Ev` sections. Ev has been asked to
confirm D3 alone.

Since Ev had approved D3 itself, its build is dispatched now:
`ux/failed-profile-loops` (session_013mPGJ3VxQ6QEebdmbjT7Qk), based on
the lane base plus `ux/ev-draft-holds`. It attaches to
`ux/failure-at-site`'s callout rather than writing a second one, and
both lanes were told.

Filed from the designers' side findings:
`placement-hold-predates-the-door-rule` (P3, design) and
`a-door-refused-draft-has-three-stale-behaviours` (P3).

## 2026-12-13: exploratory drive 2 adopted; three design forks

Drive 2's findings (cherry-picked as 6482c8a03b) filed ten rows. Four
are P1:
- `a-loft-between-a-rectangle-and-a-circle-refuses`
- `a-mate-reads-as-unpicked-once-it-lands`
- `a-part-with-no-product-is-offered-then-fails`
- `a-row-of-holes-lights-the-checks`

It also added evidence to three existing rows. Re-banded
`a-profile-cannot-be-re-seated-on-a-datum` to P0 and widened it to
creation: no part can be started on a datum, which the drive hit on its
first revolve. The draw-on-datum lane was told to do creation first.
`doors/the-viewer-cannot-author-a-sweep` reads P0 from the window too,
but its band is DOORS' call; noted there, not changed.

`a-mate-reads-as-unpicked-once-it-lands` is dispatched to `ux/mate-picks`
(session_013mPGJ3AGxXXp9hNnvHUmyC). Review tier at report.

Three P1 rows are design forks, and their designers were dispatched
together (draws on `analysis/design-fork/<id>`, protocol 97a6ab3606):
- `a-row-of-holes-lights-the-checks`: two designers.
- `a-part-with-no-product-is-offered-then-fails`: three.
- `a-loft-between-a-rectangle-and-a-circle-refuses`: three.

Each was handed the problem and where to look, not options.

## 2026-12-13: 9033 reviewed; the part fork goes to Ev

**PR 9033 (`ux/editing`).** The review was FULL tier, on Opus: the unit is mostly chrome, so it can be read and believed, but it fixes reflow, where a driven picture was needed. The reviewer reported 4 MAJOR, 7 should-fix and 6 nits, and every one is accepted. The MAJORs:
- the hold does not cover a status line leaving with the pane at the top;
- a new circle lands at the origin whenever the preview is an Err;
- inline notes reflow the rows mid-pane;
- the zero exclusion narrows GUI-DESIGN G4.

For the last one the fix pass conforms to G4 as written (defaults are never offered) rather than asking Ev. The reviewer's tests are on `ux/editing-reviewer-tests`; seven fail at 106e40b355 by design. The fix pass runs on `ux/editing` in its own session, session_013mPGJ5C2CdCGKMSgPWbtaN. Its brief weighs reserved space against scroll compensation: one criterion, no row under the pointer moves on any frame, covers M1, M3, S1 and S2. The inspector and profile-rows lanes were told about the shared functions. The "hides the part" half of `a-half-typed-value-hides-the-part-and-moves-the-pane` is carried by 9035's D3, not by 9033.

**PR 8981 (`ux/viewport`).** CI on 7c586260d8 is red on `review_gui2_r2::cursors_across_the_pane_never_disagree_with_the_id_map`. The test expects no refusal from random cursors, but a cursor on a box edge gets the documented `Ambiguous` refusal. Seed: CAD_FUZZ_SEED=0x2f0e96e2580253ad. It is likely the test's own fault, but not yet reproduced on main. The reviewer was given it and the driven face-pick miss (`a-visible-face-reads-nothing-under-the-cursor`) as claims to falsify.

**Drive 2 follow-up** (f17d908b3d, cherry-picked). It unelided the findings and drove three variants. It filed `subtracting-a-pattern-takes-only-the-member-clicked` (P1) and `a-visible-face-reads-nothing-under-the-cursor` (P2).

**Part fork → `[ev]` PR 9149** (`ux/ev-part-product`, protocol 97a6ab3606). The three designers converged after two rounds. Fork-log row 9149 holds the recommendation half; labels and tokens are kept privately for the second commit. The row's file exists on both this branch and the PR branch, so expect a trivial add/add conflict when the second of them merges: take 9149's version.

**Loft and holes forks.** Both are in round 2. Each crossed in round 1, so round 2 asks the question beneath each split.

## 2026-12-13: the holes and loft forks go to Ev

**The holes fork → `[ev]` PR 9153** (`ux/ev-holes-checks`). Two designers converged after four rounds:
- connectedness reads each `⊔`'s arrivals and the product, with a derived count, as a caution; this edits CHECKS.md DS6;
- "takes nothing" is reported at the operation, as a caution; a fused family whose copies all stand apart is exempt;
- the combine re-targets the placement instead of stacking an identity copy;
- a pick on a member in a list seat reads the whole family;
- the bottom-plane cautions are a COINCIDE defect.

The two designers swapped places on where to ask about the datum. That is a question of how to ask Ev, so I decided it: question 2 on the same PR, not blocking the merge. Fork-log row 9153 is in the two-designer table.

**The loft fork → `[ev]` PR 9154** (`ux/ev-loft-circle`). Three designers converged after four rounds. The sweep README gains the circle clause: a whole circle is cut at the points facing its neighbour's vertices, and this waits on PR 7454. Unequal vertex counts refuse as a limitation that names match points. A circle between two sections with corners refuses, with a `circle_split` lead. Two notes:
- **LATHE's by-run row.** It removes the station workaround for 5-to-4; the recommendation is to accept that. The skin cannot tell a written station from a fillet's run-in; all three designers checked this in code.
- **Left to the build.** Two G6 wording details.

Fork-log row 9154 is in the three-designer table, beside 9149. Expect an adjacent-insert conflict in DESIGN-FORK-LOG.md when the second of them merges; keep both rows.

The relay row (a circle between two cornered sections, with its coincidence decision) is still to be filed. A side-rows lane (`ux/side-rows`) is filing the designers' off-question findings.

**Review tiers (2026-12-13).**
- PR 9151 (`ux/inspector`): FULL, on Opus. It is a large Properties restructure that adds a create bar and a Variables pane and removes three tests. Believing it takes more than reading it, and the user asked for Opus reviews.
- PR 9146 (`ux/chrome-tail`): STYLE, on Opus. These are four small chrome rows. The Escape latch and the typed name's lifetime are checked as claims.

Both reviews started while CI ran, on the heads at dispatch; a delta review follows if a head moves materially.

**Side rows** (`ux/side-rows` d9a3e77c93, merged here). The designers' off-question findings are filed:
- `borders/the-empty-product-is-still-described-as-an-empty-world` (P3);
- `ux/a-drives-dump-does-not-show-a-disabled-control` (P3);
- `carverest/a-loft-slab-blames-the-user-for-a-pole-count-compatible-strips-rule-out` (P3);
- `coincide/two-caps-flush-on-one-constant-plane-are-not-shown-identically-zero` (P1, because it blocks 9153's recommendation; COINCIDE's budget was already 39/30);
- `refs/a-negative-extrude-names-its-sketch-plane-cap-the-end-cap` (P2);
- `ux/a-combine-drops-a-free-moved-operand-back-where-the-model-has-it` (P2, design).

Two findings were appended to existing rows: `a-failure-reads-in-kernel-vocabulary` (EmptyProduct's recourse) and `coincide/the-coincidence-doors-construction-facts-have-no-one-source` (the rung-1 walk on a face).

**PR 8981 review (FULL, Opus).** Nothing MAJOR in the PR's own code. CI is red on a fuzz sweep that treats an edge's documented `Ambiguous` tie as a failure. It reproduces on main at merge-base 3220734c95 and runs here only because 8981 edits that test file. All findings are accepted:
- should-fix: the curved-face message sticks after the latch; the trace preview is drawn off the face; two tests have no teeth; the view_toggles harness cannot see a datum; the doctail row is fixed;
- the nits;
- style Q1 and Q7: the screen view becomes `DisplayView` state, so a `None` no longer hides every datum.

The reviewer's probes are on `ux/viewport-reviewer-tests`. The fix pass first went to cloud session session_013mPGJ27s5UetSyu1D7TYag, which the session limit never started; it was archived unstarted, and the fix pass runs as a local lane in the `merge-viewport` worktree.

The driven face miss was a coordinate slip in the drive (`vclick` takes fractions of the viewport rect, not the window), so `a-visible-face-reads-nothing-under-the-cursor` is closed. The doctail row `an-empty-outline-on-a-face-refuses-with-a-recourse-about-mating-a-part` closes in 8981's state-sync commit.

**PR 9146 (`ux/chrome-tail`) reported gate ok** at d1cb46db6d. It settles VSEAM's `design: true` row `a-new-documents-typed-name-is-kept-nowhere` the "keep" way. That is an easy-to-reverse GUI choice, which Ev's PR 8205 rule says to pick and build, so it is not a fork. The lane filed `escape-does-not-close-the-add-part-chooser` (P3); it was left alone because ux/inspector owns `pane/create.rs` right now. The STYLE review on Opus is running.

## 2026-12-13: 9151 reviewed; fix pass sent

PR 9151 (inspector) FULL review on Opus at 9bf2a3be45 found 2 MAJOR:
M1, a node's tag is spelled in plain view while the Place tool is
open (`placement.rs` `said_target`, with sibling sites in create.rs);
M2, selecting a variable by its row moves the Variables pane under
the pointer, which is the row's own defect come back. It also found
S1–S6 (an untested hidden-form guard, the wrong reason for an open
path, Discard above Cancel, a doubled "Read by", the header scrolled
away on a failed run, weakened tests), five layout differences from
the README, style points and N1–N8. All are accepted. The fix pass
went to the inspector lane with reviewer tests A–C. The class behind
M1 (a plain-text path that can reach `Speaker::TAG`) is asked to
become typed or one checked door; if that is too big for the pass, it
is filed. The mate-picks lane (PR 9155) was told to ship the
`reconcile` fix and to file item 5 (a body inside another) as a
design row rather than pick a fix.

## 2026-12-13: 9155 (mate-picks) review tier

PR 9155: FULL, Opus. The own change is about 209 lines, but its
claim is that one per-frame path was the only one rewriting a side,
which takes more than a read to believe. The lane reports one root
(`reconcile` via `seat_mut`) for drive items 1–4, and files item 5 as
a design row, `a-copy-moved-into-a-bodys-space-lands-inside-it`.

## 2026-12-13: 9146 reviewed; fix pass sent

PR 9146 (chrome-tail) STYLE review on Opus at d1cb46db6d found no
MAJOR. Should-fix 1 is a class: one Escape does two things whenever
something other than a focused text field takes it. The cases are an
open menu, a field putting back its held value, an abandoned value
drag, and an orbit; each also closed Checks. The latch knew only
about text focus. The fix asked for is the class, not the four
instances: the windows close only on an Escape nothing else took.
Should-fix 2: the VSEAM typed-name row still read `design: true`
while carrying its answer. The decision (keep) was the orchestrator's
and is logged above; the row is closed in the fix pass. Nits 3–10
are all accepted. The layout shift that puts `Pattern tool…` under a
still pointer goes as evidence onto the moving-control row.

## 2026-12-13: 9155 reviewed; fix pass sent

PR 9155 (mate-picks) FULL review on Opus at 4ca5036487. The root
cause holds: `reconcile` was the only per-frame path rewriting a
side. The review found one MAJOR: the new text for a landed mate is
derived by a heuristic (`written_entity`'s `.last()`), so a frame
mate names the vertex at all four seats, which is false where main
said a vague but true `as written`. Should-fix: two copies of one
part read alike, because the held body was dropped; a new site of
the plain-text tag class at `placement.rs:872`; a landed datum side
still says `as written`; and re-seating one seat of a loaded frame
side drops the other seat. The class behind the root cause, a
converting accessor named like a plain one, is to be closed by type
or name, not by the instance. Everything is accepted. 9155 now
stacks on ux/inspector (9151) so its written arm goes through the
same plain-text door. The reviewer's tests are on
`ux/mate-picks-reviewer-tests`.

## 2026-12-13: four reviews started while CI queues

The lanes' gates sit queued behind the account's runs (profile-rows
reported about 50 minutes queued). That wait is a runner-queue
finding, not a CI-duration one. So the reviews start on each lane's
PR head now rather than at `gate ok`:
- 9163 (failed-profile-loops): FULL, Opus.
- 9164 (draw-on-datum): FULL, Opus.
- 9161 (profile-rows): FULL, Opus; it stacks on inspector, which is
  mid fix pass.
- 9168 (failure-at-site): FULL, Fable, as the user's cross-model
  exception. It reshapes how a node's failure is carried from
  editor-core to every viewer surface, an architectural change whose
  impact is broad, so a second model's read is worth its cost.

Each lane holds its head unless CI goes red on its own change.

## 2026-12-13: the disk filled; the 9161 review is deferred

At about 09:10 the session's disk allowance ran out (about 70 GB,
with `df` reading 0 free). The cause was four local reviews building
at once beside the 8981 fix pass's workspace target (27 GB). Two
review targets also ran past the brief's 6 GB budget (14 GB and
9.8 GB). The Fable reviewer of 9168 lost a probe build to it.

The 9161 (profile-rows) review was stopped and its target deleted.
Its head had already moved, and it will move again when the inspector
fix pass lands, so its review restarts on that head instead. The
other reviewers were told the budget again, and the fix pass was
asked to trim.

This is a friction finding: on this box, four concurrent local
builds of the viewer's test targets do not fit in one session's
allowance. Local reviews run at most three at a time, and a
workspace-wide fix pass counts as two.

## 2026-12-13: 9164 reviewed; fix pass sent

PR 9164 (draw-on-datum) FULL review on Opus at 727451b750. The
review's viewer probes never compiled because the disk filled, so its
viewer-side findings are read from code. Findings:
- Draw free on a profile that reads a traced face commits, then fails
  at evaluation, while four docs, the Python stub among them, promise
  a refusal at the door. Treated as MAJOR.
- Draw on seats a datum picked in the graph with no dry run, so a
  frame the door will refuse is offered (G6).
- Three new plain-text sites spell node tags (G4); 9164 now stacks on
  ux/inspector to go through its one door.
- The README was not updated.
- An issue the PR body claims to have filed is not in the tree.
- A datum in the boss's own space is admitted, though cascade delete
  and the graph read it as a read.

Everything is accepted. A class shows twice (9155 and 9164): new
plain-text lines keep spelling tags while the inspector fix is in
flight. Both lanes now stack on it; the class door itself is in the
9151 fix pass. The reviewer's tests are on
`ux/draw-on-datum-reviewer-tests`.

## 2026-12-13: 9163 reviewed; fix pass sent

PR 9163 (failed-profile-loops) FULL review on Opus at 358ee1403d
found two MAJOR. One is CI red on the lane's own code (a failure read
outside the one drawer). The other: a failed profile on a body now
refuses free-moving that body's space, because the box check reads
`committed`, which now holds stand-ins with no value.

The second is the class: a stand-in is a third kind of committed
profile, encoded as a bool plus an Option, so a reader can forget it.
The fix is an enum that makes every reader say.

Six should-fix:
- a resolve fault keeps no loops, so `DeleteVar` makes the part vanish
  again;
- a one-step refusal lights nothing;
- the callout sits on a corner;
- a stale window shows before a run lands;
- the promised callout is unbuilt;
- the stale-premise sweep is half done.

`NodeError::written` on every literal is also a silent break hazard
with open PR 9101 (`boxfinish/turn-engine`). A typed payload on the
profile kinds removes it. Everything is accepted. The reviewer's
tests are on `ux/failed-profile-loops-reviewer-tests`.

## 2026-12-13: 9168 reviewed; fix pass sent

PR 9168 (failure-at-site) FULL review on Fable at 76cf6b9f72, the
cross-model exception. The viewer findings come from reading only:
the disk had filled, and the review build had grown past budget.

One MAJOR: the stated "fits under" bound is the first failing pair's,
not the decision's, so on a parallelogram a size under the stated
bound still fails. The fix is to bound by the minimum over every
failing pair, after the whole screen. The review also found seven
should-fix:
- paths still say a failure outside the one value, in metres;
- a dead second value is still carried;
- a kernel address stands on the *where:* line;
- the cusp failure loses its site;
- edge and vertex sites anchor no callout;
- callouts overlap and block picking;
- the headline's setback/width quantities are false for three of its
  four callers.

The class behind the first should-fix: any `Run::Told` that misses
the failure value falls back to canonical metres through a default
arm. The fix makes that impossible rather than rarer. Everything is
accepted. The reviewer's tests are on
`ux/failure-at-site-reviewer-tests`.

## 2026-12-13: 9161 reviewed; fix pass sent; 8981 delta reviewed

PR 9161 (profile-rows) FULL review on Opus at ba26b88fee. It ran
under a 6 GB target cap and without the `app` feature, so the
app-level findings come from reading. No MAJOR. Should-fix:
- a stale segment pick can fire on a later frame;
- "start at" is shown for rows where nothing starts;
- the prose class about `Verb`'s `Display` was not swept;
- a no-doors sentence is false for most rows;
- the handle menu offers moves the lattice refuses;
- the click is resolved by a parallel nearest-segment search, beside
  an unused `step_of_segment` and two other distance copies.

The lane's "three CI failures are inspector's" did not hold up: no
9161 run ever completed a test job, and the one completed red was its
own lint. Everything is accepted.

PR 8981's delta review found nothing MAJOR; every mutated test goes
red. One should-fix remains: the datum-frame seam test cannot fail at
an origin datum. A small second round went to the local lane, with
nits and the double computation of the frame's view. The orchestrator
owes doctail a note: 8981 removes the refusal its row describes. The
note goes in at 8981's state-sync.

## 2026-12-13: 9033 delta reviewed; second round sent

The 9033 delta review on Opus at cb8e63049d found the hold sound for
one change at a time, and every fix it switched off turned its test
red. It found three new MAJORs:
- two blocks changing in one frame cancel in the hold's arithmetic,
  so the row moves 63 px;
- typing `0` in the GUI stores a literal, so the offer row's main
  complaint returns;
- the status region shares a block with the forms under it.

The second is answered at the door: a lone `0` writes the constant
zero, as G4 and DESIGN say. A value filter on offers was not used.
Default zeros stay tracked in `a-template-zero-is-written-as-a-typed-literal`.
Should-fix: `placed_among` keeps a stale outline; an S6 test is
missing; egui's two-pass cap. The tool-form row goes in as
`design: true`. The reviewer's tests are on
`ux/editing-delta-reviewer-tests`.

## 2026-12-13: PR 8981 merged

PR 8981 (`ux/viewport`) merged to main as 62d7bc347e, after the state-sync
commit c962edcc5c on the green head 5468770b60. Lanes stacked on
ux/viewport (editing, inspector, mate-picks, profile-rows,
failed-profile-loops, draw-on-datum, failure-at-site) bring main in at
their next merge, and the branch stays until none stacks on it.
## 2026-12-13: 8981 state-sync

PR 8981 (`ux/viewport`) merges at 5468770b60 with `gate ok` green.
Its reviews:
- FULL on Opus, all findings accepted;
- a delta review on Opus, nothing MAJOR, one should-fix;
- a second round, read by the orchestrator.

Rows closed: `a-datum-is-drawn-at-a-fixed-world-size`,
`a-profile-on-a-face-is-hard-to-start`, and DOCTAIL's
`an-empty-outline-on-a-face-refuses-with-a-recourse-about-mating-a-part`,
whose refusal this PR removes (note left on DOCTAIL's log).
`the-revolve-axis-is-not-drawn` (display half done) and
`the-viewport-has-no-scale-or-orientation` (partly done) stay open.
The latent fuzz red on main is fixed here, and the skip is bounded to
the documented tie.

## 2026-12-14 — 9033 merged

PR 9033 (`ux/editing`) merged at its round-5 head 69456210fc. It went
through FULL review (Opus) and deltas 2–3 (Opus), then delta 4 (Fable,
the cross-model exception for the reflow hold), and round 5 got the
orchestrator's read.

Round 5 changed four things:
- status pieces and placement offers are keyed by what they are, with
  a count of the like before them;
- each offer is a block on its own line (`widgets::offer_control`);
- a give-back the pane cannot make is clamped to the pane's offset and
  reserved;
- `block` debug-asserts that it is drawn after this pass's reserve.

One reviewer test was re-premised: `rev5_a_shrink_after_…` left the
pointer inside the block that then shrank, which the rule leaves
unheld. It is now `a_shrink_after_the_person_scrolled_back_over_a_held_scroll_is_reserved`,
red without the clamp.

Closes seven rows:
- `a-half-typed-value-hides-the-part-and-moves-the-pane` (the reflow
  half; the vanishing half is carried by
  `a-profile-edit-that-fails-lands-anyway`);
- `a-new-circle-loop-lands-on-the-last-one`
- `a-path-ending-on-its-start-does-not-close`
- `bad-input-is-reported-far-from-the-field`
- `path-rows-show-bare-numbers-in-mixed-units`
- `same-value-as-offers-every-coincidence`
- `the-variable-name-field-opens-without-focus`

Filed the residue the PR disclosed: `a-landed-path-row-holds-two-units`
(P2), a defaulted field beside a typed one under review 6302's rule.

The ux/orchestrator branch is NOT merged here. It carries main from
after this branch's base, so it would re-earn the gate. Its tracker
content goes to main in a tracker PR of its own.
## 2026-12-13: cloud lanes do not read their queue while they poll CI

Four lanes (9151, 9161, 9163, 9164) each sent a gate report on their
original work after a fix pass had been sent to them, sometimes more
than an hour earlier. Each had polled CI in a loop that never yielded
a turn, so `send_message` deliveries sat unread. The cost is the CI
queue time, up to an hour, before the fix pass even starts. This is a
friction finding. A lane brief should say to end the turn while
waiting on CI (or check the inbox between polls) rather than loop in
one turn. That wording belongs in the lane brief template, which is
`docs/prompts/` ground and waits for Ev, so it is noted here, not
changed.

## 2026-12-13: Ev approved 9035 (D3 alone); merged; the account's limit

The account's weekly usage limit stopped every lane at about 11:15
UTC. They resumed when usage came back, at about 20:15 UTC.

Ev approved PR 9035's revision at 15:08Z ("sounds great!"): D3 alone.
A failed profile draws its loops; D1 and D2 are withdrawn, so an edit
the door takes lands. The fork row's second half went in (Ev's
decision, match, and the four designers' models from the analysis
branch), and 9035 merged as 2d21a274ed (docs and work only). D3's
build is PR 9163 (failed-profile-loops), in its fix pass. PRs 9149,
9153 and 9154 still wait on Ev.

## 2026-12-13: 9151 delta review

Inspector's fix pass landed at 0f06c0b470: M1, M2, S1–S6, the style
items, N1–N8 and reviewer tests A–C, plus the `cfg(feature = "app")`
line and a merge of ux/editing (status, sweep, product and placement
become separate hold blocks under the pinned name/Delete row). Delta
review on Opus, the same tier as the first round: it re-runs reviewer
tests A–C, hunts the rest of M1's class (a tag in plain view), and
reads the ux/editing merge's resolution. It is the fourth local
review. The build mutex serializes them, and 40 GB of disk was free.

## 2026-12-13: 9155 delta review, in its own session

Mate-picks' fix pass is at 17f95c202d. Its previous head, 543b9da06a,
was green; the new head adds only a clean merge of ux/inspector. The
fix pass itself sits in the resolution of the merge commit b35f9d36bb,
which also merges the reviewer tests and ux/inspector (placement.rs
+489/-156). The lane was asked to keep fixes in ordinary commits.

The delta review runs on Opus, the same tier as the first round.
Four reviews already share this box's build mutex, so this one is a
cloud session of its own (session_013mPGJ2yM8ifQWJafFfPAPg). It
reports by message and pushes its tests to
`ux/mate-picks-reviewer-tests-2`.

## 2026-12-13: 9163 delta review and its second fix round

The delta review ran at 73e65b9a6f, and still applies to 552a16ccd,
which only merges main. No new MAJOR. M1 and M2 are fixed. Its tests
are on `ux/failed-profile-loops-reviewer-tests-2` (4110d79cd7: six
tests, four red at head).

The second round sent to the lane:
- S1: a loop whose geometry is unresolved, after DeleteVar, lights
  nothing.
- S6: half-swept; two missed premises, `drawn_plane` and `NoSpace`.
- The site lane now covers hovered and selected edges. This reverses
  9168's rule; 9163 owns the fix, and the 9168 lane was told.
- The S1 re-resolve runs outside `k_stats::detached`.
- The style point: one rule and one drawer for where a cut loop stops.
- Two nits.

Q7 was reversed: the written loops move off `NodeError` into a side
table on the evaluation (or, failing that, `WrittenLoops` is sealed).
The lane's decline ruled out a wrapper kind only. The field's churn is
live: open PR 9198 (`boxfinish/parted-at`) builds a `NodeError`
literal without it, so whichever lands second breaks. A side table
needs no word to boxfinish.

Two class findings:
- **A sweep by regex sees only the call shapes it spells.** S6's
  `evaluation\.value\(node\)\?` missed `.and_then(|e| e.value(node))`,
  and two premises with it. A lane's sweep names its pattern in the
  PR body, so a reviewer can check its reach.
- **A field added to a struct that other crates build by literal
  breaks every open PR that builds one.** With no `Default` or
  builder, the break shows only when the second PR lands, and a CI run
  on a stale merge ref can miss it. Prefer data the struct's readers
  can reach without a new field, or a constructor.

## 2026-12-13: 9155 delta review and its second fix round

The delta review ran at 17f95c202d. It found no MAJOR. F1 (a landed
frame mate named the vertex at every seat) and F4 (a landed datum mate
read `to: as written`) are fixed, verified by behaviour; claims 1–7
held. Its one test is on `ux/mate-picks-reviewer-tests-2` (ec5485ffb)
and passes at head. It guards the flip and offset a kept-written seat
goes back under, which none of the lane's tests could catch, as the
reviewer's mutant showed. The second round sent to the lane:
- adopt the test;
- two docs that overstate (`ProposedMate` sites, the README's "a
  pick's words");
- three style items: two homes for "say an entity of a selection",
  including `tree.rs:728`'s `names.first()`, which is F1's heuristic
  outside placement.rs; a bool parameter; and `format!`-built English;
- file a row for the pre-existing gap that a written seat is never
  checked for loss.

## 2026-12-13: 9146 delta review and its second fix round

The delta review ran at 86a1ef0848. It found one MAJOR, which the fix
pass introduced: `properties.rs` consumes Escape through
`take_escape`, so every Escape reader drawn later in the frame misses
it. egui's `DragValue` and `drag_gesture_ops` then commit an edit or a
drag the user meant to abandon. The reviewer showed it with two
probes, and a third showed that label selection is no longer cleared.
Its tests are on `ux/chrome-tail-reviewer-tests-2` (f1eaeeb0a3: three
red at head).

Round 2 sent to the lane:
- **Escape design:** no reader consumes Escape; a reader that acts
  records a claim; the window-closer runs last in the frame and acts
  only on an unclaimed press; presses are counted one way. A held
  button claims only during a real drag.
- **Tests:** a test per reader that bites, and the source scan made
  structural (one home for Escape reads).
- **Invariants as types:** the document's name becomes one enum
  field, and the floating windows become one list.
- **Names and docs:** `.`, `..` and Windows-reserved names and
  characters are refused; four stale docs are fixed.

Class finding: **a consumed input event is gone for every later
reader in the frame**, not only for the one the consumer meant to
starve. In an immediate-mode UI, the order readers draw in is the
order they read in, and a widget drawn later (egui's own included)
cannot know a reader before it ate the key. Arbitrate by a per-frame
claim read at frame end, never by consuming.

Tier for round 2's delta review: the same, FULL on Opus. The Escape
rule is now on its second design and is cross-cutting, but the
reviewer's probes and mutation hooks give a second Opus round a
concrete instrument.

## 2026-12-13: 9161 delta review

Profile-rows' fix pass is at 9ae2f4f2cc. It covers should-fix 1–6,
the nits, and merges of ux/inspector (which carries ux/editing); each
step row gets its own hold block. The delta review runs here on Opus,
the same tier as the first round. The first review ran no app-level
tests (its target hit the budget), so this round is told to test app
behaviour by running it. It also checks whether the lane's
`raw_door_census` red is on main's own tree.

## 2026-12-13: 9033 delta review 2 and its third fix round

The delta review ran at d910c6f546. Round 2's B, C and E are fixed,
and each fails when reverted. Round 1's MAJOR A turned out to be a
measuring artifact. The review found one MAJOR, which round 2
introduced. Its six tests are on `ux/editing-reviewer-tests-2`
(38a46a0a25), all red at head.

Round 3 sent to the lane:
- **The MAJOR: the profile row block swallows the row's doors.** It
  wraps the refused sentence and the doors under it, so a refusal
  arriving above a pointed-at door is "inside what changed" and is not
  held. That re-opens round 1's M3 for profile rows.
- A pass-2 change is judged against the discarded pass.
- `row_outline` re-derives geometry from rows and misreads arcs.
- The hold doc.
- One home for "a lone `0` is the constant". The profile field still
  writes a literal, deferred to the template-zero row, which I
  corrected here: it had said profile fields were fixed.

Class finding: **a hold block holds nothing a person points at below
a part of the same block that changes height.** A block is all-or-
nothing to the hold. The 9151 and 9161 delta reviewers, whose units
carry these blocks, were sent the shape to check.

Tier for round 3's delta review: **FULL on Fable 5.2**, as a
cross-model read. Each Opus round on this unit's hold found a MAJOR
in code the round before had written, and `pane::hold` is the shared
mechanism every UX lane now stacks on. That makes it the especially
tricky unit the user named as a candidate for a cross-model review.

## 2026-12-13: 9151 delta review and its second fix round

The delta review ran at 0f06c0b470. M2, S1, S3, S4, S6 and N1–N8 are
fixed. Tests A–C bite (mutants turn each red), the ux/editing merge
dropped nothing, and the non-app build is clean. Its tests are on
`ux/inspector-reviewer-tests-2` (7ca75f6391, four red at head).

Two MAJORs:
- **M1's class is not closed.** The kernel writes an absent node as
  `node <tag>` and a nameless space as `the space <id>` in plain
  words, which `tree::said` passes through. Variable ids show as
  `#22:…`, held-pick lines spell read and node tags, the Delete hover
  spells one, and two tests pin a tag as the expected text. The scan
  misses `impl Display` helpers, and its `production()` stops at the
  first test module, so the end of `widgets.rs` is never scanned.
- ux/editing's profile-row hold shape (33 px here). It reaches 9151
  by merge and is fixed in 9033's round 3. The status and placement
  blocks, both ux/editing's, likely share the shape; that went to
  the 9033 lane as an addendum.

**Unilateral call: 9151 restores Ev's ratified inspector order.** To
fix S5 (the hold scrolls the name and Delete away when a failure
arrives above the pointer), the fix pass pinned name and Delete above
the open tool, split the status off, and put the range under the row.
That changes the layout Ev ratified on 8950. The pin also cut Delete
off in a narrow pane. Restoring the order needs nothing from Ev. S5's
cost stands, filed as a design row
(`the-selections-name-scrolls-away-when-a-failure-arrives-above-the-pointer`,
P3, design) that goes to designers and then to Ev when it is taken
up. The alternative, an `[ev]` question on 9151 now, would hold the
merge train (9155, 9161 and 9164 stack on it) on an answer, while
three forks already wait.

Class finding: **a respelling door that knows one run kind lets every
other spelling of the same thing through.** `said` respelled mentions,
while the kernel had two more plain-word spellings of a node and a
space. A G4 sweep has to start from every place the kernel spells an
identifier, not from the viewer's call sites.

## 2026-12-13: 9161 delta review and its second fix round

The delta review ran at 9ae2f4f2cc. It ran the app tests and 11 drive
scripts, which the first review could not, and found:
- **MAJOR, the lane's own:** a click on a lone circle, a rectangle or
  a `far end` row opens nothing. Focus goes to a selectable label,
  because `first_field_after` guesses the first field by what senses
  drag.
- **should-fix:**
  - an empty 12 px strip under every committed row, so the list jumps
    on every edit;
  - the move check fails open on mixed lists and fails closed on
    lists that are already refused.
- Seven nits.
- **Inherited:** ux/editing's hold shape (389 → 422 px), which is
  fixed in 9033's round 3.

Its tests are on `ux/profile-rows-reviewer-tests-2` (94105e1a4f, four
red at head). The second round went to the lane.

The lane's `raw_door_census` red is inherited from main and already
GREEN's row. The reviewer traced a likely cause: a rustfmt-wrapped
attribute stops `attributes_above` before the module's cfg. That
went onto `work/green/log.md` as a note.

Class finding: **guessing a widget's id from what it senses lands
on the wrong widget as soon as a row holds a selectable label.** The
code that draws a row knows its first field's id, so it should return
it.

## 2026-12-13: 9155 round 2, orchestrator's read

Round 2 is at 6f0b585d72: the reviewer's flip-and-offset test, docs
and README bounded, `world::read_body` as the one home for a written
selection's body, and one home for saying a selection's entities. The
clearance seat now names every entity, not the first.
`WrittenReads::of` is split into `whole` and `seats`, nested built
poses read in parentheses, and the loss-check gap is filed
(`a-seat-kept-as-written-is-never-checked-for-loss`, P3).

Tier: **orchestrator's read**, no third review. The round is docs, one
test, and a refactor that can be read and believed, with one wording
change at the clearance seat. One rename was asked for: the new
`tree::selection_said` shares a name with `DocSession::selection_said`,
which means something else.

## 2026-12-13: 9163 round 2, delta review

Round 2 is at 22b42b9428:
- the written loops move into a side table, `Evaluation::written`,
  so `NodeError` is main's again;
- an unresolved loop is lit at its anchor;
- the re-resolve is detached;
- the site is a 3 pt band under the picks;
- `drawn_plane` and `NoSpace` read the stand-in;
- there is one stop rule and one cross drawer;
- the free-move limit is filed (`a-failed-free-profile-cannot-be-free-moved`).

The delta review runs here on Opus at the same tier. It tests the
lane's four claims, then mutates each previous fix back.

## 2026-12-13: 9146 round 2, delta review

Round 2 is at 525b0fc8db, with `gate ok` green on the first run. Every
Escape read now lives in `widgets::escape`. Readers claim and nothing
consumes; egui's takers are latched at frame end, and the window-closer
runs last. The name is one `session::Backing` enum, the floating
windows are one `app::Floating` list, and a `FileNameFault` refusal
covers names that are not one portable file name. The delta review
runs here on Opus, at the tier set in the last entry.

Noted, not filed: `cargo clippy -p viewer --all-targets` without the
`app` feature fails on dead code in `parts.rs` (`StoreRead::scanned`)
and `tree.rs` (`test_constraint_row`), on main as well. CI's clippy
runs with all features, so it never sees this. Two lanes (9146 and
9151's delta reviewer) reported it independently.

## 2026-12-13: 9033 round 3, delta review 3 on Fable 5.2

Round 3 is at 7df55fec5b:
- A profile row's block is its fields alone; the refused sentence is
  its own block, and the doors are in none. The display block is
  split the same way.
- Every pass is judged against the frame's start.
- `row_outline` is gone: each loop is placed against `sketch::preview`
  of that loop alone, and memory is keyed by its first committed step.
- `props::is_lone_zero` is the one home for a lone `0`.
- A new defect is filed: `a-closing-arc-is-drawn-as-its-chord` (P2).
- The lane's account says nothing of the status and placement blocks
  from the addendum, so the lane was asked.

Delta review 3 runs on Fable 5.2, as the round-2 entry set out: a
cross-model read of `pane::hold`. It is told to enumerate every
`hold::block` site against the rule.

## 2026-12-13: 9155 round 2 done; its ux/inspector merge waits

9155 is at d78b682001, with `gate ok` green on every job. The rename
asked for is in: `tree::entities_said`. 9151's round 2 is in progress
at c1cd0c6bc and reworks `PlacementEditor::line` and the plain-text
door, which is where 9155 conflicts. 9155 holds until 9151's round 2
is final, then merges that head once and routes `entities_said`
through the typed plain-text door. Merging twice would resolve the
same conflict twice.

## 2026-12-13: 9161 round 2, delta review in its own session

9161's round 2 is at 65ecdeeb52. It fixes the MAJOR:
`ArgDoors::field` answers its field's id, and the guess-by-sense
helpers are gone. It also:
- removes the empty offers strip;
- reworks the move check: it skips blank rows, fails open only past
  a Written row, and greys only a refusal the list does not already
  have, keyed by (verb, tip state);
- maps a pending-fillet chain by its longest open-replaying prefix,
  behind a leg-count guard.

The lane declined "one unmappable loop unmaps every loop": with a pen
step the editor draws no preview at all, so there is nothing per loop
to map. The README says so, and the decline is accepted.

The delta review runs on Opus at the same tier, in its own cloud
session (session_013mPGJ4mSauqNBT6awHzYho), because three reviews
already share this box. Its tests go to
`ux/profile-rows-reviewer-tests-3`.

## 2026-12-13: 9033 delta review 3 (Fable) and round 4

Delta review 3 ran at 7df55fec5b, on Fable 5.2. The round's own fixes
hold: the row split, the per-frame `base`, `drawn_alone` and the keyed
memory. It read all 14 `hold::block` sites. It found:
- **MAJOR: the addendum was not done.** The status block holds links
  and recourse buttons under lines that change height (81 → 165 px),
  with no act of the person needed. Placement and product share the
  shape.
- **should-fix:**
  - the new "one home" for a lone zero has a dead arm, regresses
    placement on `0.0`, and duplicates the kernel's `Formula::is_zero`;
  - the filed chord defect is not real (the slot's close is refused
    for an undeclared tangent seam), and the lane's D test cannot go
    red for arcs;
  - a last-pass change can displace the row for good.
- Nits.

Its tests are on `ux/editing-reviewer-tests-3` (4aff0515e5, five red).
Round 4 went to the lane. The template-zero row now names the ignored
test.

The cross-model read earned its place: Fable found the addendum gap
and the zero rule's kernel home, which the lane's account did not
mention. (This is not a reviewer-experiment row. The user asked that
reviewer experiments not be recorded this sitting; this is the tier
choice logged at dispatch.)

Two class findings:
- **"One home" minted beside an existing kernel home is a second
  spelling.** Before adding a home for a rule, grep the kernel for it.
- **A lane's account that silently omits an item from its brief**
  (the addendum) is a gap the orchestrator has to check against the
  brief, item by item, before dispatching the next review.

## 2026-12-13: 9168 fix pass, delta review on Fable 5.2

Failure-at-site's fix pass is at cb979d5e51, `gate ok` green. MAJOR 1
is fixed. `battery::ClearanceScreen` meters the pairwise screen and the
strip meter whole and returns the least bound. A failing pair that
states no bound returns the first failure unbounded. Each caller claims
only what it measured: `ClearanceFit`, `Room`.

Every frame holds the working notation, and told runs are said in it.
Message is gone, and there is one failure value per row. Anchors and
callouts are reworked, so callouts stack and can be put away.

Items 4 (the site said as its kernel address) and 5 (a profile failure
cites no site) are filed, not fixed, and so are a Python door and a
verb row. I checked the lane's account against the brief item by item,
the check the 9033 entry above calls for. Nothing from the brief is
missing.

The delta review runs on Fable 5.2, the same tier as the FULL review,
a cross-model read chosen because the bound is kernel correctness that
the user sees as a number. It is told to judge each filed row as a
deferral.

## 2026-12-13: 9163 round-2 delta review and round 3

The round-2 delta review ran at 22b42b9428. It found no MAJOR. Claims
(b), (c), (e), (f), (g) and (i) hold, and each previous fix turned red
when mutated back. The side table and the one stop rule are endorsed.
Its tests are on `ux/failed-profile-loops-reviewer-tests-3`
(1a16abf1a5, two red at head).

Round 3 sent to the lane:
- A stand-in that is only a lit point cannot be picked, fitted or
  boxed. Three readers of the drawing read only `loops`, and the S6
  sweeps missed that shape.
- Two crosses are drawn at one tip.
- Stale docs and a stale PR body.
- A family refused in a member drops its written loops.
- Two style items and three nits.

Tier for round 3: **orchestrator's read**. The items are small and
named, and two rounds of review have settled the design.

Class finding: **when a value gains a part (here lit points beside
loops), every reader of the value is a site to sweep.** That means the
readers of the drawing, not only the producers or the readers of the
evaluation the sweep began from.

## 2026-12-13: 9161 round-2 delta review and round 3

The round-2 delta review ran in its own session at 65ecdeeb52. The
MAJOR is fixed: the reviewer drove every leg kind and arc form in the
app, and its pinning test is kept. Round 2's move check is still wrong
both ways. It compares first refusals by (verb, tip state), but the
replay stops at the first refusal. A second refusal of the same kind
gets through, and a repair that unmasks a later refusal is greyed.
Round 2 also hid the doors on a row that shows only a marker. Its
tests are on `ux/profile-rows-reviewer-tests-3` (66466748c, three red).

**Unilateral call: the move-check rule.** The lane has now built
two rules for this, and both were broken. Round 3 is given one: a move
is greyed exactly when it shortens the list's replayable prefix. The
first refusal comes from the preview's replay, so geometric refusals
count as well. This rule is monotone and can be judged from what the
replay knows. A move past the first refusal is offered, and the README
says so. The lane is to report a counterexample before building
anything else.

Round 3 also covers the marker-row doors, the README's Written bound,
perf (refusals computed only while a menu or a drag is live), the leg
map's guard moved to where the map is read as an identity, the Written
phrase derived structurally, and `step_rows_ui` split.

Class finding: **a check judged from a replay that stops at the first
error can see only that error.** "Does this change add a refusal?" is
answerable only as "does it move the first refusal earlier?"

## 2026-12-13: 9146 round-2 delta review and round 3

The round-2 delta review (Opus 5.5, local) ran at 525b0fc8db. The
consumption class from delta 1 is closed: nothing in viewer consumes
input any more. Every taker the lane lists turns a test red when it
is removed. Claims 2–4 held. The MAJOR's class is still open in its
drag case. An abandoned drag below standing refused text is neither
cancelled nor committed: the revert above acts on that Escape, its
note stops being drawn, and the field below changes id. egui never
reports `drag_stopped`, so the preview stays and New… and Open are
refused. The same missing check lets one Escape do two things
(should-fix 1). The profile editor's focus rule regressed so that
Escape takes two presses (should-fix 2). The nits are the end-of-pass
latch, two unguarded doors, the scan's stated bound and a test-only
cfg bug, and the names. The review's tests are on
`ux/chrome-tail-reviewer-tests-3` (5ab5742fdf, seven red).

Round 3 was sent. `escape::take` yields whenever egui held a
drag, popup or selection on the frame before. Draggable fields get ids
salted from their slot. A backstop ends any preview that has outlived
its gesture. The two focus rules become one helper. The device list is
written once, as data. `Backing::Named` holds a checked `FileName`.
`Floating` becomes one keyed set behind one opener.

**Unilateral call:** a name with a leading dot is refused. The file
would be hidden on macOS and Linux, and macOS's save panel refuses it.

**Tier:** the next round is a delta review on Opus 5.5, of the MAJOR,
both should-fixes, the latch and the doors.

Class findings:
- **"Theirs come first" is not a claim rule when theirs don't consume
  the event.** egui sees the Escape and leaves it in the queue, so
  every later taker has to ask whether an earlier one could have taken
  it. Ordering alone lets one key do two things.
- **A widget with an auto id, below content that comes and goes,
  changes id when that content toggles.** A gesture in flight on it is
  orphaned. Anything pointable gets an id salted from what it edits.
- **A test that checks only the committed result cannot see a preview
  left standing.** After an abandoned gesture, assert the whole
  session: `doc == committed_doc`.

## 2026-12-13: 9151 round 2 back; delta review 2 dispatched

Round 2 is at c1cd0c6bce. The kernel's tag-only sayings (`node <tag>`,
`the space <id>`, the read a name came through) became a `ByTag` run
that the viewer respells. Held-pick lines are sentences. `tree::Plain`
types plain text. The ratified inspector order is restored, S2 asks
the draft first, and slot readings got hold blocks. The hosted python
census is red on the new `ByTag` name, and the lane is fixing it. The
lane was told not to merge ux/editing's round 3, and to wait for the
final head.

**Tier:** delta review 2 runs on Opus 5.5, locally, at c1cd0c6bce. It
covers the class claim, whether `tree::Plain` holds, whether the
kernel's text is byte-identical, the words, VR2 against G4, the 27
expectation changes, the order under the hold, and the full app suite.

## 2026-12-13: 9164 fix pass back; delta review dispatched

The fix pass is at 3f2fd13fe7, and its gate is green. Every finding
of the first review is answered:
- Trace steps are refused at every edit door and at the load door.
- Draw on dry-runs the frame it holds.
- A datum in the profile's own space is refused as `WouldCycle`.
- The README is updated.

The pass also builds the P0 creation path: New profile on a face…
latches a datum and commits `SessionOp::DrawOnDatum`.

**Tier:** a delta review on Opus 5.5, in its own cloud session
(session_013mPGJ67HxeoY2KRTGVGyrj), because two local reviews already
fill this box. It covers the new creation path, whether the load
door's refusal breaks any shipped document, `frame_reads_its_reader`
in both directions, and the gate admissions. Its tests go to
`ux/draw-on-datum-reviewer-tests-2`.

## 2026-12-13: pattern member pick dispatched

`subtracting-a-pattern-takes-only-the-member-clicked` (P1) is
dispatched to `ux/pattern-member-pick`, in its own cloud session
(session_013mPGJ1q5HZ3pXfEVtouECN), off main. It builds item 4 of PR
9153, which that PR gives Ev as a fix for information: in a list seat,
a viewport pick on a drawn pattern member reads the family whole, as a
graph pick already does, until the panel's member row chooses one.
Ev's answers on 9153 do not touch this item, so it does not wait.

**Tier:** a FULL review on Opus 5.5. It is a correctness change in the
Boolean tool's operand reading, but it can be checked by driving it.

`a-profile-edit-that-fails-lands-anyway` is marked dispatched to
`ux/failed-profile-loops`, which is building it as PR 9163. The board
still showed it as open.

## 2026-12-13: 9168 delta review (Fable 5.2) adjudicated; round 2

The delta review ran at cb979d5e51. Within one screen the fix held:
no size under a bound failed the clearance screen again on any probe.
Three MAJORs:
1. The pairwise screen's bound does not clear the strip meter. The two
   screens run one after the other, so a pairwise failure hides the
   strip's pairs.
2. The bound ignores rings the pairwise screen stands down on and
   leaves to the surgery. On a holed plate the message says "under
   50 mm", but 20 mm is the largest size that builds.
3. Callouts overlap at the default window, because the layout uses
   guessed heights and a single unsorted pass.

There is also a second rounding home beside `told.rs`, which reads
noise in inches. The review's tests are on
`ux/failure-at-site-reviewer-tests-2` (ba0eb20efd, four red).

Round 2 was sent, with this rule: a stated bound is a size the whole
clearance decision takes (both screens and the surgery's
face-clearance checks), or no number is stated. It also asks for a
measured callout layout with an overflow line, one rounding home in
`told.rs`, and the bound passed as data rather than through egui
memory.

**Filed instead of fixed here:** in 167 of 602 probes, another
decision refused a size under the stated bound. Per the ratified
design the bound is the decision's own, so how to word it is a design
question. Row
`a-blends-stated-bound-is-one-checks-and-another-refuses-under-it`
(P2, design).

**Tier:** the next delta review runs on Fable 5.2, as before.

Class findings:
- **A least taken per screen is not a least over the decision.** When
  the first screen to fail short-circuits the rest, it hides their
  pairs. Collect the whole decision before stating a bound.
- **A screen that stands down on a case cannot bound that case.**
  State no number, or meter it.
- **A second rounding helper, minted to dodge the first one's grid,
  reads noise in every other unit.** Extend the home instead.

## 2026-12-13: 9163 round 3 — orchestrator's read

Round 3 is at 1d1de88357. The round-2 delta reviewer's tests
(1a16abf1a5) are merged and green. I read the lane's commit whole and
accept it:
- `StandIn::points` is now read by all three of the drawing's readers:
  the pick (as a segment of no length), the fit and the free-move box.
- The lit cross takes the chain's heading. The preview's cross gives
  way at the same world point, compared at 1e-12 m, where both come
  from one 2-D point.
- `MemberRefused` carries the member's `written` loops.
- One `sketch::framed` composition replaces the two.
- The docs and the PR body are true now.

I accept the lane's reasoning that the startup fit predates the PR
(the owed fit is spent on the sample box, and adding geometry never
refits). It is not filed.

What remains: the hosted gate on 1d1de88357, and 9168's final head.
9168 is in round 2, and 9163 merges it once it is final, then
re-gates. The lane was asked whether it closes 9168's deferral row
`a-profile-failure-cites-no-site`.

9163's lane answered: it closes only part of
`a-profile-failure-cites-no-site`, a row 9168 files.
- Covered by 9163: a junction-cusp refusal's place is lit at the
  stand-in's cut tip, and the callout anchors there instead of
  docking. No test pins a cusp specifically.
- Not covered: `NodeErrorKind::site` still answers `&[]` for
  `ProfileReplay`, so Properties has no "where:" line.

**At 9163's state-sync:** narrow the row to "the site entry and its
where-line", and cite 9163 for the callout half.

**Pattern member pick, mid-lane finding.** With the fix in, the
finding's own scenario (a pin drawn on a free profile, so the pattern
stands in the pin's space) no longer cuts one hole silently: the
subtract is refused, "only a placement relates two spaces". The holes
land across spaces only once 9153's decision 3 is built (the combine
re-targets the pattern's placement). The same-space case cuts every
member. I agreed with the lane's choice not to stack an identity copy
itself, since that is the alternative 9153 rejects. The refusal goes
through the tool's existing dry-run path, if there is one. The row
closes with this PR, and the cross-space remainder belongs to the
holes row.

## 2026-12-13: 9161 round 3 back; delta review 3 dispatched

Round 3 is at 62e6c529bd. The lane built the move rule as given:
greyed iff `replayable_prefix(moved) < replayable_prefix(now)`, in
`pane::profile::move_refused`. It found no counterexample. Marker
rows get their doors. Fail-open is bounded at the first Written row.
The current prefix is replayed lazily, only while a menu or a drag is
live. The leg map is carried by `PreviewLoop::legs` and is an identity
at the readers. The Written phrase is structural. Only the move check
was split out of `step_rows_ui`.

**Tier:** delta review 3 on Opus 5.5, local. The move check has been
wrong in two rounds, so it gets a brute-force check over small step
lists in both directions, plus a judgement on Q8 (the eight shared
mutable bindings).

## 2026-12-13: 9033 round 4 back; delta review 4 on Fable

Round 4 is at 4472f5be2f. Checked against the round-4 brief item by
item (the delta-3 lesson), every item is answered:
- Status pieces are blocks keyed by what each is. Placement's and the
  product's sentences sit blocks apart from their buttons, and the
  outer blocks are gone.
- `Formula::is_zero` is the one zero rule, and `reads_lone_zero` is
  deleted. A count's typed 0 is the integer constant, with a test.
- The closing-arc row is deleted, and the D test is replaced by the
  reviewer's slot test.
- `last_moves` carries the last pass's correction into the next
  frame's base.
- The nits are fixed.

**Tier:** delta review 4 runs on Fable 5.2, in its own cloud session
(session_013mPGJ2YGWx5eZCycCQrBxs), for the same cross-model reason as
delta 3. The hold logic is the tricky part, and every other UX PR
stacks on this one. Two claims are checked beyond the lane's own list:
every `hold::block` call site against the rule, and positional status
keys under an arrival at the front.

## 2026-12-13: PR 9212 (pattern member pick) to FULL review

PR 9212 is at 7cbef59b73, and its gate is green.
`seats::Port::at_seat` is the one decision: a list seat reads
`Members::Every` whatever the pick, and a one-body seat reads the
member clicked. Fused patterns are unchanged. The finding's own
scenario now refuses across spaces until 9153's decision 3 is built.
The lane merged ux/orchestrator, because the row existed only there.

**Tier:** a FULL review on Opus 5.5, in its own cloud session
(session_013mPGJ4waYQRYnyKMmzN7TH). It covers whether `at_seat` is the
only path, re-seating across operation pairs, the member row, nested
families, and the same-space holes.

**Filed:** `the-boolean-tool-offers-a-commit-the-door-refuses` (P2).
The tool has no commit dry run, so a refused combine is offered (G6).
The refusal's tag-named subtract is already
`node-names-carry-their-digest`'s.

## 2026-12-13: 9146 round 3 back; delta review 3 dispatched

Round 3 is at 3f1dcdf1c1.
- `escape::take_for_refused_text` yields to egui's drag, popup and
  selection, and to any other field.
- Value fields are drawn in `UiBuilder::id(key)` scopes.
- One helper serves both panes.
- The latch is in `raw_input_hook`.
- `pressed` is private, and `unclaimed` is a pure query.
- The scan reads cfgs by "true in no non-test build".
- The device list is written once, as data. `TooLong`, dots-only and
  `LeadingDot` are refused, and `Backing::Named(FileName)` is checked.
- `Floating::window` is the one door.

Two declines, accepted for now:
- The preview backstop, because the README makes "Cancel drag" the
  designed exit for a stranded drag. The reviewer checks that text.
- The keyed open-set, because Add part's open state is its own
  content.

The lane attributes three reds to main: topo
`no_source_file_folds_the_bit_by_hand`, and test-utils
`hand_written_impl_census` and `reader_census`. The reviewer runs
them on main.

**Tier:** delta review 3 on Opus 5.5, in its own cloud session
(session_013mPGJ4TR8DQywLm5q3vkJQ).

## 2026-12-13: 9212 reviewed (FULL, Opus 5.5); fix round 1

No MAJOR. The tool seat cuts every hole on a real ray pick. Narrowed
reads hold through all nine operation pairs. The body kept is
unchanged, and the drive row is real. "`at_seat` is the only decision"
breaks once: a member clicked at the body kept is re-seated into a
list seat as `pattern[k]`, with no member row involved. The review's
tests are on `ux/pattern-member-pick-reviewer-tests` (d1df2237be, two
red).

Round 1 was sent:
- A held read remembers whether it was picked or narrowed, and a
  picked read is decided again by `at_seat` on a re-seat.
- An intersect member is carried in the seat's data.
- Doc rot fixed.
- The member row gets an "every member" choice.
- The first-operand homing is pinned by a test, not changed.

**Unilateral call:** an intersect member seat does not take the family
whole on a viewport click. Read whole, a click on one pin gives
plate ∩ every pin, which is empty for any disjoint row and lands
silently. 9153's item 4 is therefore built for a union's members and a
subtract's tool. Ev was told on PR 9153, and no answer is needed
unless he wants intersect to follow the union.

**Tier:** the orchestrator's read for round 1, unless the round grows.

Class finding: **a read that carries no record of how it was chosen
cannot be decided again when its seat changes.** Re-seating then
preserves a choice nobody made at the new seat.

## 2026-12-13: 9151 delta review 2 adjudicated; round 3

Delta review 2 (Opus 5.5, local) ran at c1cd0c6bce. Held:
- the inspector order, S2, S5 and the cannot-hold message;
- the kernel change, whose own text is byte-identical (950/950
  editor-core sentence tests);
- the full app suite, 2014/2014.

Three MAJORs:
1. The tag class is open a third time. The reviewer instrumented every
   painted run and found tags in placement value fields, check-offer
   buttons, the maintenance notice, the kernel's taken-name refusal
   and `EvalError`, and likely in `Speaker::space`/`output`.
2. The open tool is drawn outside the hold.
3. A range state arriving on its row flips the doors' layout and grows
   the row.

`tree::Plain` blocks only direct passing: `to_string`, `format!`,
`format_args!` and `From` all compile. The review's tests are on
`ux/inspector-reviewer-tests-3` (48640c62e2, four red).

**Unilateral call: the class door is a runtime check, not a site
list.** The app harness asserts that no painted run outside a hover
matches a tag, variable id or space id. The whole suite then probes
every site it reaches, and an exception must be listed with its row.
Three rounds of site lists missed sites each time, and the type bound
cannot see a `format!`.

VR2 against G4: the lane's reading ("as a node does") is a faithful
elaboration. It goes into one sentence of the viewer README, with no
`[ev]` question.

**Tier:** delta review 3 on Opus 5.5.

Class findings:
- **A type bound cannot close a class that `format!` can reach.** Make
  the observable the guard: check what is painted, not how it was
  built.
- **A decision that reads content which arrives** (`at_the_right_edge`
  flipping the doors on the state's width) **moves what the person is
  using.** Lay out from the pane's width alone.

## 2026-12-13: 9033 delta review 4 (Fable 5.2) adjudicated; round 5

Delta review 4 ran at 4472f5be2f and found no MAJOR. Held:
- the lane's status test, mutation-checked;
- every pass sequence;
- the departed-block rule;
- the zero rule at every spelling;
- Count(0);
- both suites (2019 with app, apart from three GPU-adapter tests;
  1423 without).

Three should-fixes, all measured with the real hold:
1. The status keys are positional. A site entry or carried level
   arriving ahead takes the pointer's key. Placement's keys are
   positional too.
2. The "offers" exception is not harmless. The failure's offers and the
   standing's share one wrapped line, so Accept slides sideways under
   the pointer, and the hold corrects height only.
3. A give-back the pane cannot make displaces the row, and `last_moves`
   records a move that did not happen.

The review's tests are on `ux/editing-reviewer-tests-4` (b33114e62,
four red).

Round 5 was sent:
- key by identity;
- the two offer sources in separate blocks;
- reserve what the offset cannot give back;
- a `debug_assert` for the reserve-first invariant;
- doc and test tidy-ups.

**Tier:** the orchestrator's read, then merge. This is the fifth
round, the findings are scoped, and the reviewer's tests pin each one.

Class finding: **a hold that corrects height cannot hold a sideways
move.** Anything that can arrive goes on its own line, never inline
ahead of a pointable.

## 2026-12-13 — 9164 delta adjudicated; round 2

The delta review of PR 9164 (Opus) at 3f2fd13fe7 found no MAJOR. The
first-round fixes held:
- the MAJOR: free drawing on a traced profile is refused at the door;
- the frame doors;
- the form's own words;
- New plane on every plate face, now run, not assumed.

No shipped document is refused: 329 editor-core corpus and golden
tests pass. DrawOnDatum's undo and redo round-trip.

The review's tests are on `ux/draw-on-datum-reviewer-tests-2`
(4a3f3e15a1, two red).

Should-fixes:
1. A latched datum that is deleted stays latched, and the commit is
   then refused with a raw tag (G4). The datum latch sits outside
   `latches()`.
2. `frame_reads_its_reader` runs at two named doors. SetParam at a
   datum's Space slot builds the same state, and a no-op SetDrawnOn is
   then refused.
3. The README does not describe the datum path.

Nits:
- the NodeGone sentence hard-codes its tool;
- Draw on holds a face of the profile's own extrude;
- a later datum selection silently replaces a latched face.

Round 2 was sent: all of these, with S1–S3 and S5.

The placement editor's "Place: node <tag> is gone" was routed to PR
9151, the G4 class door. Its round 3 now drives a delete under every
holder.

**Tier next:** decided on the diff. The orchestrator's read, or a
narrow delta on items 1 and 2 if the apply-funnel change is large.

Class findings:
- **An invariant checked at named doors holds only at those doors.**
  A document invariant is checked where the document changes: the
  apply funnel and the load door.
- **A holder that outlives its node speaks a tag.** Every holder (an
  editor, an open tool, a form latch) keeps the label it last saw,
  and drops on delete with a notice.

## 2026-12-13 — 9161 delta 3 adjudicated; round 4

Delta review 3 of PR 9161 (Opus, local) at 62e6c529bd: the move check
is the rule, exactly. A property test over 7144 one-move permutations
found no disagreement with a brute-force `replayable_prefix`, nor with
an oracle read off the preview's `LoopEnd`. Doors are asked on every
Step kind that holds a value, and leg maps are correct.

The review's tests are on `ux/profile-rows-reviewer-tests-4`
(1b3f95a593, three red).

Should-fixes:
1. Moves before a row shown as written are judged on the truncated
   list, so a move from 9 built to 2 is offered.
2. A written row has no doors.

Nits:
- the edited profile is replayed twice per frame, a cost new since
  `cached_legs` went;
- stale docs;
- a move test that cannot go red.

Round 4 was sent.

Unilateral call: the move rule stands where it greys a reorder that
passes through a worse state. Restarting a rounded square at side 2 by
moves alone is not possible. The README says so, with remove and
insert as the way. The red test documenting it is deleted.

**Tier next:** the orchestrator's read, then merge after 9033.

Class finding: **a rule restated beside the thing it mirrors drifts
from it.** `replayable_prefix` restates the preview's ladder "as the
preview draws it", and `legs_of` replays a parallel ladder. Derive the
rule from the record of the one replay, or tie them with an oracle
test.

The reviewer's worktree and its 5.7 GB target were reclaimed.

## 2026-12-13 — 9146 delta 3 adjudicated; round 4

Delta review 3 of PR 9146 (Opus, cloud) at 3f1dcdf1c1 found no MAJOR.
The delta-2 MAJOR is closed by behaviour, and all eight claims held.
The declines are accepted: the README's toolbar "Cancel drag" door is
the stranded drag's exit, and one set is keyed by Floating.

The review's tests are on `ux/chrome-tail-reviewer-tests-4`
(a4079fced1, one red).

The gate's red is inherited: `face_normal::no_source_file_folds_the_bit_by_hand`
fails on main. It is held by SCALAR's
`main-red-two-hand-folds-of-the-sense-bit-in-battery-and-injective`,
and the PR is annotated. The reviewer found two more main reds that
the lane had not listed. The lane lists all five, each with its
holding row.

Round 4 was sent:
- Escape during a profile-field drag keeps the value. This is
  pre-existing, but it sits in the lane's Escape work and the test is
  written, so the lane fixes it here, or files it if it proves large.
- the free-move probe is unkeyed;
- the title is spelled twice;
- the `DrawnField` side channel;
- stale prose;
- the third test-only reader, recorded as evidence on ONECOPY's
  `the-cfg-test-rule-is-spelled-by-eight-text-readers`, not unified;
- the stranded-preview wording;
- the `title()` match.

**Tier next:** the orchestrator's read, then merge after 9033, whose
branch 9146 carries.

Class finding: **a gesture's Escape is the vocabulary's to map, and
one held state mapped to Rest keeps a moved draft.** Every held
gesture's Escape abandons. A gesture that holds nothing must
genuinely hold nothing.

## 2026-12-13 — 9212 round 1 read; one more small round

PR 9212's fix round 1 (ce3baae4, gate green) was given the
orchestrator's read:
- `Members::picked` is the one decision, and `Chosen` keeps provenance
  across a re-seat;
- the intersect seat is split out as `Seat::IntersectMember`;
- the member row offers "every member" back.

The renamed reviewer test is accepted. With the intersect split, a
click there reads the member, so the family case is pinned by a graph
pick instead.

One defect stops the merge. The "every member" button appears inline
AHEAD of the member buttons the frame after one is clicked, so the
clicked button slides sideways under the pointer. This is the same
class as 9033's: a height hold cannot hold a sideways move. A round was
sent to put the button last, with a test, and to give the member row's
two answers one route.

**Tier:** the orchestrator's read, then merge with the state-sync.
## 2026-12-14 — 9212 merged

PR 9212 (`ux/pattern-member-pick`) merged at 38d4d93da4 on a green
gate, after the orchestrator's read of round 2:
- "every member" now arrives last in the row, with a test that the
  clicked button keeps its rect;
- the row's answer goes through one door, `Tools::choose_members`;
- `MemberRow` is a struct.

Closes `subtracting-a-pattern-takes-only-the-member-clicked`.

Review record:
- FULL review on Opus. Its tests are on
  `ux/pattern-member-pick-reviewer-tests`, merged into the branch.
- Fix round 1 re-decides a clicked read at each re-seat (`Chosen`),
  splits `Seat::IntersectMember` out (a click there reads the member
  clicked, a unilateral call put to Ev as an FYI on 9153), and gives
  back "every member".
- Round 2 is the sideways-arrival fix.

## 2026-12-14 — 9146 merged

PR 9146 (`ux/chrome-tail`) merged at f705212ce5. Its review record:
- a STYLE review;
- deltas 1–3 on Opus (delta 3 in the cloud);
- round 4 given the orchestrator's read.

`gate ok` was red only on the inherited
`face_normal::no_source_file_folds_the_bit_by_hand` (SCALAR's
`main-red-two-hand-folds-of-the-sense-bit-in-battery-and-injective`,
annotated on the PR). The PR merged on that red, under the
inherited-red rule.

It closes four rows:
- `a-new-documents-name-is-not-shown`
- `the-checks-window-covers-the-toolbar`
- `escape-does-not-close-the-checks-window`
- `small-chrome-after-commit` (its focus-ring half was the hover
  highlight, which needs no change)

VSEAM's `a-new-documents-typed-name-is-kept-nowhere` was settled the
"keep" way by this PR. The lane closed it with pr 9146.

Over four rounds, the Escape work established one rule: each Escape
does one thing. The floating windows take only an Escape nothing else
claimed (`app::unclaimed_escape`, `take_escape`). A held gesture's
Escape abandons it, and a scan forbids any other Escape reader in
`src/`.
## 2026-12-14 — 9146 round 4 read; three unheld main reds filed

PR 9146's round 4 (fc906cf7dc) got the orchestrator's read and passes:
- Escape during a profile-field drag puts back the value held at the
  press: `GestureVocabulary::held` takes an `abandon`;
- the free-move probe is keyed;
- one `CONTROLS`;
- `DrawnField` is gone: the field id is a return value, and a variable
  row's key is `None` under `row_scope`;
- the stale prose is fixed;
- ONECOPY's row has the ninth reader as evidence;
- `refuse::CANCEL_DRAG` is one spelling;
- `title()` is a match.

`gate ok` is red, inherited only: `face_normal::no_source_file_folds_the_bit_by_hand`.
It merges after 9033.

Three of the five main reds the lane listed have no holding row: the
test-utils censuses `hand_written_impl_census::every_hand_written_walk_is_held_to_its_declaration`,
and `reader_census`'s source and scope ledgers. They are filed on
GREEN's slate as
`main-red-three-test-utils-censuses-unheld-at-e9e7d098f`. Their sites
are editor-core, topo and geom-core, none of them ux's.

## 2026-12-14 — 9164 round 2 back; narrow delta dispatched

PR 9164's round 2 is at 861b68a4b5. The lane fixed:
- the datum latch on delete (`Drafts::survive`);
- the reader-cycle invariant in the apply funnel and at the load door
  (`Doc::reader_cycle`, `EditError::ReadsItsReader`), with the two
  named-door checks removed;
- `Doc::readers` as one walk, which `moved_with` shares;
- the README;
- the tool-named NodeGone;
- the face decline at the pick;
- the replace notice;
- S2, S3 and S5.

One python red at de9ec6d779 was the funnel check shadowing
`construction_reads_observed`. 861b68a puts the specific refusals
first. The head conflicts with main again since 9033, so the lane is
merging main.

**Tier:** a NARROW delta on Opus (cloud, session_013mPGJ2EhM87i5EMcMLP8uU),
scoped to items 1, 2 and 5. The apply-funnel change touches every edit,
so believing it takes more than reading it. Its tests go to
`ux/draw-on-datum-reviewer-tests-3`. The rest of the round got the
orchestrator's read.

## 2026-12-14 — 9151 round 3 back; delta 3 dispatched

PR 9151's round 3 plus its merge of main is at b95bf57720, gate green.
The round brought:
- the painted-run check, with `KNOWN_TAG_SITES` empty and two
  mutations checked;
- every delta-2 MAJOR-1 site fixed;
- the open tool in the hold;
- the range state held;
- holder-outlives-node: `PlaceDraft::said`, and a delete driven
  under four holders.

The main merge kept the ratified inspector order on 9033's hold and
dropped main's "display heading" block, since the fold heads it. Main's
pattern drive was adapted test-only to the inspector's labels.

**Tier:** delta review 3 on Opus (cloud, session_013mPGJ4u5DRp1yjBM6A4Uyq).
Its tests go to `ux/inspector-reviewer-tests-4`. This is the class door
for G4, so it is reviewed, not read.

## 2026-12-14 — 9168 round 2 back; delta 2 dispatched on Fable

PR 9168's round 2 plus its merges of main is at c13f112f45.
- **The stated bound.** It is checked, not derived. The door re-runs
  the request at 0.99999 × the bound. Any refusal there steps the bound
  down (0.999, 0.996, 0.984, 0.936); if none holds, the refusal states
  no number.
- **Supporting changes:**
  - rounding has one home in `told.rs`;
  - the callouts are measured, with an overflow line;
  - the gather carries the failure it read.
- **Changed reviewer tests:** the lane counted `Escalated{FaceClearance}`
  as clearance, and changed two literals ("49.9 mm"; a spike bound in
  [4.5, 5) mm). Delta 2 is asked to judge both.

`gate ok` is red only on inherited rows:
- the three sweep rows at 1e-12, held by GREEN's
  `main-red-three-sweep-sliver-and-section-end-rows-red-at-1e-12-on-b1dd121d96`;
- demos/tour wall 1 "NO LONGER REFUSES", held by TALLY's
  `a-hole-wholly-inside-its-target-ties-the-subtract-volume-bound`.

**Tier:** delta review 2 on Fable (cloud, session_013mPGJ5YU1Wzro1CRM1C4Gy).
This keeps the cross-model exception for 9168's bound logic. Its tests
go to `ux/failure-at-site-reviewer-tests-3`.

Stacking, computed with rev-list at 02:14:
- 9161, 9164 and 9155 carry unmerged ux/inspector commits, so they
  merge after 9151;
- 9163 carries ux/failure-at-site's, so it merges after 9168;
- 9168 is independent of 9151.

9146 merged at 02:00 (91c1f0c200).

## 2026-12-14 — 9161 round 4 green; narrow delta 4 dispatched

PR 9161's round 4 plus its merge of 9033's final head is at
ed2199be44, gate green. What the round did:
- **Written rows:** a move before one is judged as an open path
  (`sketch::open_prefix`), and the README states the unjudged zone. A
  written row now offers its slot's doors.
- **One replay:** a single replay per loop for the drawing
  (`replay_drawn_recording`), and one ladder, `sketch::Rung`.
- **The row editor:** `step_rows_ui` holds one `Option<RowEdit>`.
- **A pre-existing finding filed:**
  `an-unclosed-chain-of-filleted-sides-draws-nothing`.

**Tier:** I planned the orchestrator's read, but changed it to a narrow
delta 4 on Opus (cloud, session_013mPGJ5nC1WkX5tSMW2CAND). The round
adds a kernel replay entry and reshapes the row editor, so believing it
takes more than reading it. The delta costs no latency: 9161 carries
ux/inspector commits and waits for 9151 anyway. Its tests go to
`ux/profile-rows-reviewer-tests-5`.

## 2026-12-14 — 9151 delta 3 adjudicated; round 4

Delta review 3 of PR 9151 (Opus, cloud) at b95bf57720 found two MAJORs:
- **A: a tag in plain view through a NESTED `EvalError`.**
  `DefinitionRefused` and its siblings write `{source}` through Display.
  `SlotFault` is spoken by `Speaker::TAG` with no document, so a named
  variable reads "an unnamed variable".
- **B: the profile-on-a-face form is outside the hold.** Its latch line
  and trace line are in no block, and other tool forms likely have the
  same gap.

Should-fix C, the painted-run check's blind spots:
- it reads only visible runs;
- it runs only in app frames;
- it excludes hovers by rect;
- its pattern misses the FullId and Debug forms.

Held:
- holder-outlives-node under every holder, with undo and redo;
- the range state;
- the main merge;
- the check as a real net (a revert turned it red).

The review's tests are on `ux/inspector-reviewer-tests-4` (e283bf6249,
four red).

Round 4 was sent. It also asks the lane to merge main again, which now
has 9146's rewrite of the pattern drive.

Class findings:
- **A sentence that nests another value's Display flattens it.** A
  nested source is composed as a sentence, never formatted. The fix
  for one error kind (EvalError as a Say value) left its nested
  sources as Display, a half-fix.
- **Every form's changing line is a block.** The hold binds every open
  tool form, not only the inspector's own rows.
- **A class door reads only what its harness paints.** Run it wherever
  text is painted (headless pane tests too), and over clipped runs.

## 2026-12-14 — 9161 delta 4 adjudicated; round 5

Narrow delta review 4 of PR 9161 (Opus, cloud) at ed2199be44 found a
MAJOR. Claims 3–7 held: one replay per loop for the drawing, one
ladder, `RowEdit`, the row block's key, and the merge.

**MAJOR: a written row's `range…` and `name…` doors open nothing.**
`pane/profile.rs` `under()` draws an opened door only for rows in
`self.drawn`, and a written row draws no field, so it never enters
that list. The lane's test checked only that the door's label is
painted.

Should-fixes:
- **Before a written row, moves are greyed that keep the whole path's
  prefix.** `open_prefix` cannot see a refusal the whole path already
  has before the written row. Over 1907 lists, 19 such moves are
  greyed, one of them a repair (3 built to 4), against the README's
  "a move that repairs an order is offered". The let-through direction
  holds: four cases, all in disclosed classes.
- **The offers line under a held row is in no hold block.** Not
  driven: no profile field drew an offer.

Nit: the `hold.rs` doc names the wrong key for the refused sentence.

Style notes:
- the zone test only counts let-throughs;
- the replay counter misses `open_prefix`;
- `written_doors` defaults to false;
- `open_prefix` spells `rung`'s unfinished test a second time;
- `row_drop_ui` replays twice on a release.

The review's tests are on `ux/profile-rows-reviewer-tests-5`
(bfec825e94, three red). Round 5 was sent, with every item accepted
and both directions of the move rule required of the README.

**Tier next:** decided on round 5's diff, between my own read and a
narrow delta. 9161 still merges after 9151.

Class findings:
- **A door served by a different path from the one that offers it can
  be dead.** The menu offers doors from the slot. `under()` serves only
  rows that drew a field. A test that checks the label is painted
  cannot see this; a door test opens the door and asserts what
  appears.
- **A check made on a cut of the list cannot see a state the whole
  list already had before the cut**, so it over-greys. Judge on the
  whole list wherever it can tell.
- **A property asserted over the lane's own sample holds only there.**
  The reviewer's wider corpus found what the lane's 407 lists did not.
  Run a property test over the widest corpus at hand.

## 2026-12-14 — 9168 delta 2 adjudicated; round 3

Delta review 2 of PR 9168 (Fable, cloud) at c13f112f45 broke claim 1
with one counterexample. Claims 2, 3, 4, 6, 7 and 8 held; claim 5
held except for the round-number snap.

**MAJOR: a size under a stated bound is refused.** On a holed plate, a
chamfer next to the hole says "under 49.9 mm". 49.9 mm builds, because
the chamfer swallows the hole whole, but 24.95 mm crosses the hole and
is refused. The door verifies one point, just under the bound, and
infers the range from a margin that falls as the size grows. That
holds for each pair a screen meters. It does not hold for a ring a
larger size swallows and a smaller one crosses.

Should-fixes:
1. The retry's whole-blend decisions land in the refused node's N5
   record: 3191 verdicts, about 2300 of them from a blend that built.
2. `told.rs`'s `NOISE` snap is 1e-12 relative, against its doc's "a
   few ulps". It rounds a 12 m room's bound up to the room at eps
   1e-12.
3. "No number" is the common case on holed plates, against a PR body
   that says otherwise.
4. A refusal that states no number costs about 25 × a build (debug).

Rulings sent as round 3:
- Every number a refusal states is one the door has shown true: a
  range only where the decision is monotone by construction, otherwise
  the verified point.
- A node's record is what its own size took.
- A told bound never crosses its side by more than the float's
  spacing.
- The lane weighs a clearance-only dry run in place of whole-blend
  retries. It would fix the record by construction and make a deeper
  search affordable. Without it, the lane measures a no-number refusal
  in release and cuts the cost above about 5 × a build.
- Each callout offer gets its own line, under 9033's rule.

The review's tests are on `ux/failure-at-site-reviewer-tests-3`
(4d63d94ea, four red).

**Tier next:** a narrow delta, kept on Fable as the review series has
been: the round reshapes the retry.

Class findings:
- **A range inferred from one sample needs monotonicity the code can
  name.** A doc that says "clears here, so clears under" must cite what
  makes the margin fall with size, and say where that fails (a
  swallowed ring).
- **A probe run inside a recorded frame writes into the record.** A
  dry run or retry belongs outside the frame whose record the node
  keeps.
- **A noise constant must be the size its doc says.** A relative
  1e-12 is thousands of ulps, and it is a real length at eps 1e-12.

## 2026-12-14 — 9161 round 5: the move check reads the whole path

The lane showed that delta 4's two move tests cannot both pass under
any rule. Both read only the rows before the written row and the move,
yet one `before` and one move need opposite answers depending on the
written row. With "head at 90°" the whole path goes from 8 built to 2;
with "head at 0°" it builds 2 either way.

Unilateral call, approved: the check's `now` becomes min(the open
prefix, the evaluation's refused step). The tests pass
`replayable_prefix(whole)` as the evaluation's stand-in. That makes
direction (a), no move that keeps the prefix greyed, provable for
every input:
- The open replay counts a step pending on later rows as built, so
  open(moved) ≥ whole(moved).
- Hence greyed ⇒ whole(moved) ≤ open(moved) < now ≤ whole(now).

Direction (b) stays the disclosed let-through zone.

Conditions sent to the lane:
- the evaluation is the frame's draft, or `now` stays conservative;
- the counterexample pair is pinned as a test;
- the bound argument goes in the README;
- no new replay.

Class finding: **a test whose inputs underdetermine the answer cannot
be satisfied by any rule.** When two tests trade reds under every
candidate rule, check what the check can see before searching for a
better rule.

## 2026-12-14 — 9164 narrow delta adjudicated; round 3

The narrow delta review of PR 9164 (Opus, cloud) at 861b68a4b5 found
no MAJOR. Claims 1, 3, 4, 5 and 6 held. Claim 2 held because the
state is unreachable, though its compare is global. Claim 7 is partly
broken.

Should-fixes:
1. `ReadsItsReader`'s `at` is whatever `cycle_over` meets first, so a
   re-drawn profile is told it "would be placed into the space".
2. The face decline at the pick re-spells the commit's refusal as
   `WouldCycle` where the commit says `ReadsItsReader`.
3. Two docs in the PR contradict each other on whether the graph draws
   a space read's arrow.

Nits:
- the before-compare is global and guards a state no public path
  reaches;
- the funnel's cycle gate defers to the arms, so the backstop is a
  comment;
- `Drafts::survive` checks only that the node is present.

Style notes:
- the edge set is spelled twice;
- `latches()` claims to be the one list, and is one of three;
- `Doc::readers` runs every frame at about 3 ms (debug);
- `cycle_over` rebuilds its map for every DFS.

The review's tests are on `ux/draw-on-datum-reviewer-tests-3`
(2de32ab909, two red). Round 3 was sent with every item accepted:
- `at` is taken from the edit;
- the pick asks the commit's own classification;
- the before-compare is deleted;
- the funnel refuses any cycle;
- readers are computed once per document revision.

The review also saw two `revalue_corpus` slow-set pins fail at the
head, unattributed. I probed both on the branch and on main on hosted
runners: runs 49203632774 and 49203635278.

**Tier next:** my own read. There is no MAJOR, and the two reds plus
reading settle it. 9164 merges after 9151.

Class findings:
- **A refusal that names "the one placed" must take it from the edit,
  not from walk order.** A DFS's first meet is an artefact of id
  order.
- **A preview that re-spells a door's refusal drifts from it.** Ask
  the door's own classification.

## 2026-12-14 — the revalue pins red on main, filed on GREEN

The two `revalue_corpus` apart-to-parting pins seen red in 9164's
narrow delta are main's, not 9164's. Hosted probes found both red with
the same values on main at 240d446397 (run 49203635278) and on
`ux/draw-on-datum` (run 49203632774). No open row held them.

They are filed on GREEN's slate as
`main-red-two-revalue-apart-to-parting-pins-moved-on-240d446397`
(P1, E), via tracker PR 9232. Both rows are in the slow set, so no
per-PR gate draws them. That is how they went red without a holding
row.

The lane then found that open(moved) ≥ whole(moved) fails at the open
replay's last step. A geometric refusal raised there, such as a cusp
doubling over its leg, can be settled by the written row next. The
pinned repair: 4 built to 6, which the plain open count greyed.

Ruling, approved: `open_prefix` counts a geometric refusal raised at
its last step as taken. Lattice refusals stay decided. The bound holds
again. Its price is one more disclosed let-through class in (b): 2 of
the reviewer's 55,309 moves, both a `line to` doubling back as the
last row before the written row. The reviewer's classifier gains
exactly that class, with a static witness pinned for it.

## 2026-12-14 — 9151 round 4 green; narrow delta 4 dispatched

PR 9151's round 4 is at d1b7b7ae65, with the gate green. What the
round did:
- **A:** a nested refusal composes through `Said`, and every fault is
  spoken by its document. Nine kernel and viewer types were converted.
  Nine id-carrying Display types are left, filed as
  `a-nested-refusal-without-a-sentence-spells-its-ids`.
- **B:** every changing line in the tool forms is a hold block.
- **C:** the painted-run check reads every laid-out run, excludes
  hovers by tooltip layer, runs in headless pane frames and matches
  whole and Debug ids. It caught real tags in the held profile step
  line and in status fixtures.
- **D:** exact known sites, and the list is empty.
- The merge of main brought in 9146.

**Tier:** a narrow delta 4 on Opus (cloud,
session_013mPGJ2xCw8pHqFo9uFfy4e), on A, B, C and the merge only. A
reaches kernel error types and C is the class door, so believing them
takes more than reading. Every review of 9151 so far found a MAJOR.
The delta costs little latency: 9161 and 9164 are mid-round anyway,
and only 9155 waits. Its tests go to `ux/inspector-reviewer-tests-5`.

## 2026-12-14 — 9151 delta 4 adjudicated; round 5

Narrow delta review 4 of PR 9151 (Opus, cloud) at d1b7b7ae65 found two
MAJORs:
1. **A tag in plain view through non-nested NodeErrorKind arms:**
   `UnresolvedRead`, `NoSuchPiece` and `PieceShape`. It is reachable by
   opening a saved file with a stranded reader. Round 4 swept the shape
   "nested refusal", which could not see these arms.
2. **The Place form's "copy of:" line is outside the hold.**

Should-fixes:
- the Place form's strike button arrives outside a block and speaks by
  `Speaker::TAG`;
- two "converted" viewer types still speak by `Speaker::TAG`;
- `SketchTraceError`, which round 4 filed as residue, paints on the
  on-face form that this PR cleans.

Nits: a Blend fallback spoken by TAG; a timing note that disagrees with
itself.

Claim 3 held. The painted-run check went red when the reviewer reverted
a fix, and it caught MAJOR 1 as soon as a test opened a stranded file.
The gap is test reach, not the check's patterns.

The review's tests are on `ux/inspector-reviewer-tests-5` (7ff12c90ea,
two red). Round 5 was sent with every item accepted:
- the sweep's shape becomes any refusal arm whose Display formats an id,
  nested or not;
- a source census of `Speaker::TAG` in the viewer, with an allow-set of
  entries and reasons, as the class's second door;
- a hold test of a block arriving on a landing;
- the hover exclusion by paint layer, not galley identity;
- the Python text change disclosed honestly.

**Tier next:** decided on the diff. With both class doors in place, it
is likely my own read.

Class findings:
- **A sweep shaped "nested X" misses the un-nested X.** Shape the sweep
  at the defect (an id formatted by Display), not at the instance that
  found it.
- **A test-painted check sees only what tests paint.** Pair it with a
  source census for the spelling that causes the defect.
- **Excusing by object identity rests on a cache's semantics.** Excuse
  by where a thing is painted instead.

## 2026-12-14 — 9161 round 5 green; narrow delta 5 dispatched

PR 9161's round 5 is at b6cc8740d7, gate green. What the round did:
- **Written rows:** a written row serves its doors, reading one list
  (`HeldArgs::slot_rows`).
- **The move check:** `now` = min(the open count, the landed run's
  refused step), read free from `ProfileReplay`. The cap is 0 while the
  draft is ahead of its evaluation. On the reviewer's 1907 lists,
  0 moves that keep the prefix are greyed, against 19 before, and 0
  let-throughs fall outside the disclosed classes.
- **The offers line:** it is a hold block. It is not driven, because
  no profile field produces an offer.
- **Style:** every item done.
- **Merges:** ux/inspector at d1b7b7ae65 is merged in, by ruling.

**Tier:** narrow delta 5 on Opus (cloud,
session_013mPGJ5RS5tJvuj19fKif2w). The round rests the move check on
two claims that reading cannot settle: the evaluation read is of the
list being judged, and kernel steps lower 1:1 to rows. If either
fails, moves that keep the prefix are greyed again. The delta costs no
latency: 9161 waits for 9151's round 5. Its tests go to
`ux/profile-rows-reviewer-tests-6`.

## 2026-12-14 — 9164 round 3: my own read

PR 9164's round 3 is at 0954770c32, gate green (run 49212565386). It
was read against delta 2's findings:
- `Doc::read_loop` names the loop's node from the edit or the placed
  node, never the walk order;
- `loop_refusal` is the one mint, shared by `check_acyclic`, the
  door's backstop and the load door;
- the backstop refuses any loop the arms did not;
- `inputs_of` is the one edge set;
- `DocSession::moved_with` is memoized per generation;
- `Drafts::survive` lets go of a node that is no longer a datum.

Both reviewer reds are green. The lane re-checked the other edge-set
consumers: continuation, refactor and graph each read a different set,
so they are left as they are.

One question went to the lane. The pick used to test both `face.node`
and `face.name.node`, and now asks `reading_refusal` of `face.node`
only. It must ask of whichever node the committed frame operand reads.
The approval waits on the answer. Then 9164 merges after 9151.

The lane answered: the commit's frame always reads `face.node`, by
`world::seat_read` (a pick on a copy seats the copy). `name.node` is
that body's node or one it reads, so it closes no loop that `face.node`
does not. The pick now asks `reading_refusal` of the same `seat_read`,
at e3749f494. The existing pin has name.node ≠ node on both of its
faces. **Approved**; 9164 merges after 9151.

## 2026-12-14 — 9161 delta 5 adjudicated; round 6

Narrow delta review 5 of PR 9161 (Opus, cloud) at b6cc8740d7 found no
MAJOR, and all 6 claims held:
- The evaluation read is never of another list while the cap is
  nonzero: undo, redo, other edits, variable changes, cancelled runs,
  the scratch doc and two profiles were all traced.
- Kernel steps lower 1:1 to rows.
- The written-row doors read one list.
- The merge keeps round 5.

One should-fix: the lane's premise that no profile field produces an
offer is false. A `SetSlot` through the session opens one under a held
row. The block was right; the PR body's claim was not.

Nits and style:
- the README states a corpus count as design text;
- `landed_builds` carries sentinel integers;
- the lane's door test passes without the stop showing.

The review's tests are on `ux/profile-rows-reviewer-tests-6`
(9413f679e5, both green). Round 6 was sent: every item accepted, all
small.

**Tier next:** my own read, then merge after 9151.

Class finding: **"no driven test is possible" is a claim to falsify.**
The lane looked for an offer through the editor's fields. The offer
comes from the session, a door the lane did not try.

## 2026-12-14 — 9168 round 3; narrow delta 3 on Fable

PR 9168's round 3 is at 4abc526cdd. Its gate is red only on the
inherited rows: the three sweep 1e-12 rows and the tour's walls.rs:90.
What the round did:
- **"Under X":** stated only on a ring-free body (`build::rings_free`),
  and only once the door has built X. A ringed body states the size
  built as a point ("49.9 mm builds"). The search goes down to 0.25 of
  the candidate, then halves three times.
- **The record:** each try runs in `k_stats::detached`, and its record
  is dropped.
- **`NOISE`:** now `f64::EPSILON` relative.
- **Cost (release):** a range-stating refusal costs 4.5 × a build, a
  point-stating one 5–10 ×, and a no-number one at most a build. A
  clearance-only dry run is infeasible, because the meters run inside
  the surgery.
- **Filed:** the no-candidate rate, as
  `a-clearance-refusal-with-an-unscaled-pair-states-no-size`.
- **Tests:** the reviewer's rows were adapted to the ruling, with
  reasons in the PR body.
- **Callouts:** each offer is on its own line.

**Tier:** narrow delta 3 on Fable (cloud,
session_013mPGJ2EHXxmQKGMdwombQA), as planned. The ring-free rule is a
monotonicity claim that a hunt must try to break, and the adapted tests
must keep their teeth. Its tests go to
`ux/failure-at-site-reviewer-tests-4`.

## 2026-12-14 — 9151 merged

PR 9151 (`ux/inspector`) merged at dcd0506a95. Its review record:
- a FULL review on Opus;
- deltas 1–4 on Opus, in the cloud;
- round 5 given my own read.

Round 5 put in the class's two doors:
- the painted-run check;
- `every_sentence_the_viewer_speaks_is_said_by_its_document`, a source
  census of every no-document speaker in the viewer, admitted per file
  with a reason.

The id-in-Display sweep removed the id types' Display impls in a
scratch build and read all 96 compile errors.

It closes three rows:
- `the-properties-pane-buries-the-selection`
- `the-properties-pane-offers-what-does-nothing`
- `node-names-carry-their-digest`

`clicking-a-variable-drops-the-node-being-edited` (P3) is partly done
and stays open: the inspector names the variable, but the profile
editor still closes. What is left of the id class is on
`a-nested-refusal-without-a-sentence-spells-its-ids`. 9155, 9161 and
9164 stack on this PR and now merge main.

## 2026-12-14 — 9161 merged

PR 9161 (`ux/profile-rows`) merged at e79d50b17b, with 9151 merged
in. Its review record:
- a FULL review on Opus;
- deltas 1–5 on Opus (delta 3 local, the rest in the cloud);
- round 6 given my own read.

The move check it lands:
- `now` = min(the open replay's count before a written row, the
  landed run's refused step);
- `open_prefix` counts a pending step, and a geometric refusal raised
  at its own last step, as built;
- so no move that keeps or repairs the whole path's prefix is greyed.

The let-throughs fall in classes the README names, with a dated corpus
count.

It closes two rows:
- `the-profile-editor-reads-as-code`
- `clicking-a-profile-segment-does-not-open-its-step`

Filed along the way:
- `a-path-refusal-in-the-editor-names-its-verb-by-method`
- `a-unit-pick-on-a-point-is-two-undo-steps`
- `an-unclosed-chain-of-filleted-sides-draws-nothing`

The two VNEWS verb-word rows it adopted were already closed; each
carries an "Adopted by UX" note.

## 2026-12-14 — 9155 merged

PR 9155 (`ux/mate-picks`) merged at 6db1978b06, with 9151 merged in.
Its review record:
- a FULL review on Opus;
- one delta on Opus, in the cloud;
- round 2 given my own read.

The merge of 9151 had to resolve three conflicts. To compile,
`PlacementEditor::line`, `SeatReads::said` and `tree::entities_said`
now return a `Sentence`. Pick arms say their pick by its speaker.
`gate ok` is green on every job.

It closes `a-mate-reads-as-unpicked-once-it-lands`. Filed along the
way:
- `a-copy-moved-into-a-bodys-space-lands-inside-it` (design);
- `a-seat-kept-as-written-is-never-checked-for-loss` (P3).

## 2026-12-14 — 9164 merges main after 9161; a racy row from 9161

ux/draw-on-datum merged main twice: 9151, then 9161 (head 258c4a7e1;
merge ref green). The 9151 conflicts were resolved onto main's
inspector.

**Class finding.** A viewer row that clicks a control which exists
only while a background seam is mid-run races that seam. The row is
`a_row_shown_as_written_offers_the_doors_of_its_slot`, in its last
block: the range… stop. On main the proving lasts about 6 frames,
and on this branch 4–5, varying from run to run. 9164's lazier
`read_loop` makes each replay cheaper, so the stop is sometimes gone
by the time `click_at`'s press lands.

The rule: such a row must hold "still running" by construction, with
a seam that does not finish on its own, never by counting frames. It
is the only such row today; the grep was for `"stop"` in the viewer
tests. The fix rides 9164 as a test-only commit after its gate.

## 2026-12-14 — 9168 delta 3 → round 4

Narrow delta 3 ran on Fable at 4abc526cdd. Its tests are on
`ux/failure-at-site-reviewer-tests-4` at c6ae5acb91. Verdict:
- broken: claims 1, 3 and 5;
- held: claims 2, 4 and 6;
- claim 7: leaders held; offers held by reading only.

Rulings for round 4:
- **Every refusal states the point the door built, on every body.**
  "Under X" goes, along with `rings_free` and `every_size_under`.
- A try's symbolic record is framed out of `NodeError.sym`, along
  with its verdicts, escalations and marks.
- No search where the refusal cannot state a number (`cross_chain`).
- The cost guard counts tries; no wall-clock assertion anywhere.
- The screen's candidate and the door's shown size become separate
  types.
- The callout's offers are held by a test or a `hold::block`.

Class findings:
- **No size bound is "every size under" by construction.** A ring-free
  body still refuses mid sizes under a bound that built. On the saw
  (two teeth cut in a wall), a far vertex is met only at mid sizes.
  A refusal states only sizes the door built.
- **A frame that detaches a try must detach every per-node record.**
  `k_stats::detached` framed verdicts, escalations and marks, but not
  the symbolic session, so the tries' decisions reached the node's E12
  receipt. A record added later must not be missable by a try.
- **A search ahead of a refusal multiplies its cost unevenly.** It costs
  up to 53× a build on holed plates (243 ms against 4.6 ms), and a
  refusal that states nothing still paid for a search. The lane files
  `a-blend-refusals-search-can-cost-fifty-builds` if the tail stays
  over about 10 builds once the no-number searches are cut.
- A row that matches only one arm of a told size goes green when
  the arm stops being produced (`a_bound_holds_on_a_holed_plate`).
  Removing `Under` dissolves this instance.

Next: my read of round 4. The reviewer's red rows are the falsifiers
for both MAJORs, so no fresh delta unless round 4 reaches beyond them.

## 2026-12-14 — Ev answers on 9149 and 9154

- **9149** (`a-part-with-no-product-is-offered-then-fails`). Ev
  approved decisions 1 and 3–6, and asked what "the line" in decision 2
  is. I answered on the PR: one standing entry of text in the part's
  toolbar, beside `checks:`, which the red fault badge replaces only
  when the product is broken. I reworded the README paragraph, the
  row and the PR body in place (f2d552eef5). It waits for his read of
  that answer. The `[ev]` stays on.
- **9154** (`a-loft-between-a-rectangle-and-a-circle-refuses`). Ev
  doesn't love the circle clause as a special case beside decision 2.
  His idea is several explicit ways to state correspondence ("match
  vertices" and "cut at the points facing that loop's vertices",
  probably more), and dropping the implicit pairing because it works
  only for equal vertex counts. The fork's arm and labels were
  re-dispatched to weigh it, on one brief carrying his comment
  verbatim (`analysis/design-fork/a-loft-between-a-rectangle-and-a-circle-refuses`
  has the record). The PR will be updated in place with what they
  converge on.

## 2026-12-14 — 9154 revised after Ev's first answer

The three follow-up designers converged in three rounds, and PR 9154
was rewritten in place (c388ca0558; body and title).

The design:
- the loft carries a required match, one per loft, with no default;
- the skin takes struts;
- `in_order` (PR 3102, by run) and `struts` ship;
- a strut lands by rule only on a whole circle, from its written
  centre;
- on a loop with corners every strut end is written: a corner, a
  station, or a side plus a fraction;
- `facing` (every corner landing on the others) comes later, carrying
  the relay row's coincidence decision;
- the viewer fills `in_order` where it builds.

Asked of Ev:
- the match itself;
- whether `in_order` lands on a circle (the lean) or refuses it, with
  `facing(section)` as a third way;
- whether the Loft tool pre-fills (the lean).

Class finding from round 3: **a derived point that reads another
section slides under a continuous edit of that section.** Nearest-point
landing on a polygon moves along a side and then refuses at a corner,
so an ordinary dimension edit elsewhere breaks a loft that built. In a
parametric document a derived point should read only what is written
on its own loop: a circle's centre, not a neighbour's position.

The naming of landed cuts (`LoftWall`, and a role for a landed cut) is
the largest build cost, and is for EMIT to rule on before the build.
The rounds' material is on `ux/fork-9154-rounds`, a scratch branch
never merged.
## 2026-12-14 — 9164 merged

PR 9164 (ux/draw-on-datum) merges at 95759eef43. Review record:
- FULL on Opus;
- deltas 1 and 2;
- my read of round 3, approved;
- then two merges of main (9151, 9161), whose conflicts were resolved
  onto main's inspector.

It closes:
- `a-profile-cannot-be-re-seated-on-a-datum` (P0);
- `new-plane-ignores-the-picked-face` (P2).

The racy range-stop row from 9161 had two causes, both fixed here as
test-only changes:
- **The search ran on a thread.** `Driven` assembles through the real
  startup, so its ranger is `ThreadRanger`. Class: a `Driven` row that
  asserts a seam's mid-run state races a worker thread unless it
  installs an inline or held seam. Rows that read only the settled
  state through `quiet()` are unaffected. The row now holds the
  search with a test-only `HeldRanger` (InlineRanger, answering
  nothing until stop).
- **The hold moves rows on a scrolling pane.** With the search held,
  every inspector row moved down 36 (the proving block's two lines)
  as the pointer arrived on `stop`. This happens only when the pane is
  taller than its window. It is filed as
  `the-hold-moves-the-rows-when-the-pointer-arrives-on-a-scrolling-pane`.
  I set it to P1: it breaks the track's own invariant on the common
  case, a real inspector taller than its window. It is dispatched to
  `ux/hold-on-scroll`.

The gate's remaining reds are inherited:
- the three sweep 1e-12 rows
  (`work/green/main-red-three-sweep-sliver-and-section-end-rows-red-at-1e-12-on-b1dd121d96.md`);
- demos `eps_regression::certified_cells_run_green_at_default_eps`
  (`work/green/main-red-demo-tour-wall-1-no-longer-refuses-at-default-eps.md`).

Tier for `ux/hold-on-scroll` (lane session_013mPGJ3HJPPpYrqmodjduZ2):
a single FULL review on Opus. The hold's arithmetic is subtle but
local, and the row it adds is the falsifier.

## 2026-12-14 — friction: 9164's re-gate

After the state-sync merged main (#9225), the head re-gated in about
25 min. The viewer app-feature job alone took 08:12–08:37, of which
12 min was its step "slow-set tests (the ones this diff adds or
edits)". That is over the 15-min bar, and not queue time. The likely
cause is that a merge of main widens "this diff". Not chased: the
step's selection lives in CI, outside this track. If it recurs it
needs a row.

## 2026-12-14 — 9262 (hold-on-scroll) opened; FULL review dispatched

PR 9262 fixes `the-hold-moves-the-rows-when-the-pointer-arrives-on-a-scrolling-pane`.
The filed premise was wrong. The cause is that the hold's give-back
(pointer leaving) requested no discard, so it was painted a frame late,
on any pane.

The class check found two siblings:
- the "pointer on the rows" test read the pass's own shrunk rect;
- a menu a row opened past the rows read as leaving the pane.

All three are fixed, with a leave-and-arrive matrix added to the hold's
tests. The FULL review is on Opus (session_013mPGJ6CUFqa24gNcpF1EES) at
fba460081d. It was dispatched alongside the hosted gate, since the
review and the gate are independent.

## 2026-12-14 — 9262 FULL review → round 2

The review ran on Opus at fba460081d. Its tests are on
`ux/hold-on-scroll-reviewer-tests` at 287d7e2880. Its rig puts the pane
in a 200×300 tile of a 400×400 window, so the pointer can leave the
clip. Claims 1, 2, 4, 5 and 6 held, and claim 3 broke. It confirmed the
filed premise was wrong.

Rulings:
- **MAJOR.** Fix 3 stopped at the pane's clip. A menu a row opened that
  reaches past the tile, over Variables, still read as "left", and its
  item jumped 40 pt. A menu now counts because the pane's own rows
  opened it, identified structurally, not because it overlaps the clip.
- **should-fix.** A change on pass 2 or 3 was judged against an unpainted
  give-back, so the painted layout depended on the pass.
- **Accepted as pinned:** the closed-menu give-back lagging ≤2 frames.
- **Style:** `shifted` and `shifted_rects` become one.
- The row is retitled, keeping its id.
- To file at P3: the graph refits its camera when its canvas resizes,
  so it moves under a resting pointer (`graph.rs:511-517`).

Class finding: **a fix scoped by geometry ("over the clip") instead of
by ownership ("opened by this pane") re-creates the defect at the
geometry's edge.** The fix for sibling B made a new instance of it
wherever a menu reaches past the tile. Its tests could not see this,
since their pane was the whole window. A hold's tests must let the
pointer leave the clip.

The reviewer also noted that egui 0.36 tooltips are `Order::Tooltip`,
not Foreground. A future `Modal` backdrop would have held the pane
forever under the clip rule.

## 2026-12-14 — 9262 round 2 approved on my read; row closed

Round 2 at d420adf2fe (`gate ok` green, all seven reviewer rows green,
the hold module 24/24). The mechanism changed: whether the pointer is on
the pane's rows is judged once a frame, on pass 0, against what the last
frame painted (`settle`), and later passes reuse that judgement. The
pane's popups are now picked by ownership, not geometry: `hold::opened`
takes as the pane's any popup first shown between `reserved` and
`settle`, and keeps it while it stays shown. That answers the MAJOR the
way its class finding asked. `shifted_rects` is gone. The closed-menu
lag is down to one frame, and its reviewer row is tightened to
`after[1..]`.

Approved on my read, with no delta. The change can be read and believed,
the reviewer's own rows pin both findings, and a missed defect costs a
one-frame shift.

The lane edited two reviewer rows, and both edits are accepted:
- `reviewer_another_tiles_menu_holds_and_a_tooltip_does_not` is renamed
  `..._and_a_tooltip_do_not_hold`. It now asserts no hold, to match the
  round-1 ruling.
- The pass-independence row now compares only the passes the leaving
  frame takes, with a floor of 2. A change due on pass 3 lands on the
  next frame, which is judged against the given-back layout the leaving
  frame painted. Holding there is the hold's principle.

Argued, not tested: a foreign menu drawn before the pane on the same
pass. It is already in `SHOWN_BEFORE`, whereas the rig draws the
foreign menu after the pane, which is the harder case.

Filed by the lane: `the-graph-refits-its-camera-when-its-canvas-resizes`
(P3).

`the-hold-moves-the-rows-when-the-pointer-arrives-on-a-scrolling-pane`
is closed with PR 9262. Main is merged in, bringing nothing under
`crates/viewer`, so this merges over its running CI.

## 2026-12-14 — part-product lane dispatched, stacked on 9149

`a-part-with-no-product-is-offered-then-fails` (P1) is dispatched to a
cloud lane on branch `ux/part-product`. The lane stacks on PR 9149's
branch and its PR is based on it. Ev approved decisions 1, 3, 4, 5 and
6 on 12-14. Decision 2 (the toolbar's `product:` entry) waits on his
reply to a clarification, so the lane builds it last, in its own
commits, and on his reply if one has come by then. I chose to stack
rather than wait because the approved decisions don't depend on
decision 2, and the lane's PR doesn't merge before 9149 does.

Review tier: a single FULL review on Opus. The change reaches the
part loader's refusals (`eval/parts.rs`) and the chooser's store
reads, so its correctness claims are worth testing, but it can be
read and a missed defect is cheap.

## 2026-12-14 — 9168 round 4 approved on my read; three P1 rows closed

Round 4 is at 2230d9feb6. Every ruling is met, so I approved it on my
read, with no fresh delta. Each change sits inside a ruling, and the
reviewer's own rows pin it.

- **1, MAJOR.** `SizeShown::Under`, `every_size_under` and `rings_free`
  are gone. Every refusal now states the size it built: three figures of
  a metre down, tried at exactly that value (`build.rs`
  `bound_that_holds`, `three_figures_down`). The saw row is renamed
  `the_point_told_on_a_saws_tooth_builds` and is green at all four eps.
  The ring-free sweep, run once unignored in release, gave 3934 points
  and 0 broken.
- **2, MAJOR.** A new door, `geom_core::sym::trial`, runs a try in a
  node state of its own over the open node's registry, under a child
  mint scope. It drops that state rather than absorbing it.
  `k_stats::trial` frames it with the verdict, escalation, mark and
  sample channels, which makes it one door, used by the blend door.
  The reviewer's `a_refused_blends_symbolic_record_is_the_one_its_own_size_took`
  is green at four eps. Left behind, and read by no record: forms and
  atoms in the content-keyed tables, and the trial scope's mint count.
  The splice partner is clean: workers carry no sym records, and
  `decisions_are_thread_portable` is asserted.
- **3, cost.**
  - `candidate` answers none on `cross_chain`.
  - Measured over 610 refusals: those that state a size take a median
    of 1.2 builds, worst 51 (129.9 ms against 2.55 ms). Those that
    state none take a median under 1 µs.
  - The timed row is replaced by a counted one, `tries ≤ MOST_TRIES (8)`.
  - `STEPS_DOWN` is trimmed to [1, .85, .7, .5, .25] plus 3 halvings.
    The steps .999, .99 and .95 never landed.
  - Filed `a-blend-refusals-search-can-cost-fifty-builds` (P2).
- **4.** The holed-plate row reads the stated point, and goes red under
  1.3× inflation.
- **6.** `ClearanceFit` splits into `candidate` and a private `Search`
  made only in `build.rs`. The inch reading is filed at P3
  (`a-blend-refusals-stated-size-reads-at-float-length-in-inches`),
  since the door takes no unit.
- **7.** One failure's offers are made in a single call per frame from
  `failed_rows` (`recourse.rs`, `app.rs`), so they arrive together. The
  reviewer's leader row passes in the app-feature binary.

Gate: everything is green except `test (kernel)`, whose reds are all
inherited:
- the three sweep 1e-12 rows
  (`work/green/main-red-three-sweep-sliver-and-section-end-rows-red-at-1e-12-on-b1dd121d96.md`);
- a new one, `the_football_revolves::a_thin_lemons_lune_and_half_take_no_row`
  at 1e-12. The lane bisected it on main's first-parent line to #9167
  (conic/poly-torus) and filed
  `work/green/main-red-a-thin-lemons-lune-refuses-at-1e-12-after-poly-torus.md`.
  It appeared after the nightly at df8b29aa7b, which did not have it.

Demos `walls.rs:90` is green on this head.

Closed with PR 9168: `a-failure-reads-in-kernel-vocabulary`,
`a-failures-site-is-said-twice` and
`a-node-failure-is-told-in-metres-whatever-the-notation`. The other
refusals are on the per-crate census rows the PR filed.

Class finding (adjudicated in round 3, recorded here for the class):
**a stated bound is only as true as a size the door built.** A bound
read off a model ("falls as the size grows, by construction") was false
on the first body that met a far vertex only at mid sizes. A door that
tells a person a number tells one it tried.

## 2026-12-14 — 9272 opened; FULL review on Opus dispatched

The part-product lane opened PR 9272 (head a2cbb55e9f, based on 9149's
branch) with its gate green.
- Decision 2 was built as written, in its own commit (b6648b6927),
  since Ev had not replied.
- Decision 1 needed no code: the lane swept every product writer.
- One departure: `ProductInvalid` is not wrapped in "open the part",
  because each gate finding already ends in its own recourse and a
  second one breaks `every_node_refusal_renders_within_the_budget`.
- Filed: `work/doctail/a-part-product-read-refusal-carries-the-parts-recourse-unframed.md`.

The FULL review runs on Opus, as the dispatch entry gave. Its claims
cover:
- the sweep's blind spots;
- the chooser over a folder with corrupt, broken-product and same-id
  files;
- label collisions;
- the ProductInvalid departure;
- the toolbar entry's width moving things under a resting pointer;
- whether the rows can go red.

## 2026-12-14 — 9272 review adjudicated → round 2

The FULL review ran on Opus at a2cbb55e9f. It found no MAJOR. Its tests
are on `ux/part-product-reviewer-tests` at eeb64ad677, and four are red
at head. Claims 1, 3 (counting) and 5 held. Claims 4 (the ProductInvalid
departure) and 7 (the carried-fault sweep) broke.

Rulings:
- **should-fix, ProductInvalid.** The departure's premise, "every gate
  finding ends in its own recourse", is false. SESSION_BOX tells the
  host's author to move geometry they cannot move. Every host failure
  from a part's product places the fix in the part. The doctail row is
  rewritten without the premise.
- **should-fix, the folder read on every save.** The unreferenced
  documents' heads are read only when the chooser opens and on Rescan.
  Failing that, the cost is measured and filed at P2.
- **should-fix, one unreadable header refuses the whole folder.** This
  predates the PR, and the PR makes it bite. A file that does not load
  gets one treatment: its own greyed row. `DuplicateId` refusing the
  list is filed at P2 on its owner's slate.
- **nit and style, labels.** Labels step past every label in the
  document, from one count-and-step home.
- **should-fix, test gap.** An app-level row covers "the entry is absent
  while the red badge stands".
- **nit.** The entry decides "none" by the chooser's predicate, an empty
  slot.
- **nit.** The entry's width is bounded. The toolbar's reflow goes as
  evidence onto `reflow-in-panes-other-than-properties`.
- **Style.** Bodies are named through `world::original_of`, and the PR
  body's sweep account is corrected.
- **Accepted as is:** the three per-window spellings of the act, and the
  Unread row's Advisory tone.

Class findings:
- **A departure justified by a universal claim over a set must be
  checked member by member.** "Every gate finding ends in its own
  recourse" was believed from the findings the lane looked at.
  SESSION_BOX was the member it didn't look at. The same premise had
  already been copied into the filed doctail row, so a false premise
  propagates into the record that schedules it.
- **One defect, two treatments, split by where the failure happens.**
  A `.pncad` that fails in its header refuses the whole folder, while
  one that fails in its body is its own row. A person cannot see where
  a file failed. Any "file that does not load" path should be judged by
  what the person sees, not by which parser stage refused.

## 2026-12-14 — 9163 merged main after 9168; state-sync; merged

After 9168 landed, 9163's lane merged main (ae60b95838). It fixed its
own reds, and hosted CI on 4c7bf36c8d is fully green, kernel included.
- **The lane's own reds:** python's binding census missed the
  `WrittenLoop*` names; pncad's export census missed `ErrorPlaces`;
  and after the merge, `failure_site::driven_a_selected_failed_profile_shows_its_site_beside_the_pick`
  clicked another profile's painting, since main now spells every
  profile's node "Profile". The row now clicks its own row's place
  among the rows spelled alike.
- **Inherited:** a doc link on main, and the three sweep 1e-12 rows. Both
  are gone or green on this run.

The merge's substance: main's `ux/` PRs had grown a viewer-side copy of
the prefix code in `sketch.rs` (`replay_provisionally_closed`,
`Closed`, `Prefix`, `loop_start`, `prefix_loop`, `closed_on_start`,
`drew_only_its_leg`). The lane kept the one home in
`profile::path::prefix`:
- `Prefix` gains `structure`;
- `replay_provisionally_closed_by` takes the replay it runs through, so
  the viewer's counting wrapper still feeds `PREFIX_REPLAYS`;
- the viewer copies are deleted.

I read the combined diff, and approve on my read: it is a dedupe within
our own track, and main's own tests of the copies pass against the
shared home.

The lane's two local reds are main's, not artefacts: they are on the
nightly's 1e-12 list
(`raw_door_census::no_production_source_writes_a_vertex_table`,
`fix_loop_polygon_expr::the_polygon_close_is_written_once_in_shipped_src`).

State-sync:
- `a-profile-edit-that-fails-lands-anyway` (P1) is closed with PR 9163.
- `a-profile-failure-cites-no-site` (P2) is narrowed to the site entry
  and its where-line, and cites 9163 for the callout half.

## 2026-12-14 — 9272 round 2: ruling 3 narrowed

The lane found that `pncad/src/workspace.rs` `scan` also guards every
write door (save_at, create, resave, through `locked`). The strict scan
keeps document ids unique, since an unreadable header might be the head
of the id being written. So a save beside an empty `.pncad` refuses, and
the reviewer's row is red before it reaches the chooser.

Ruled (b):
- The chooser and resolution get a per-file read: an unreadable header
  is its own greyed row.
- The write doors stay strict. Their guarantee belongs to the program
  that owns them, not to a UX PR.
- The reviewer row writes the bad file after the plate's save.
- "A save refused because another file in the folder has an unreadable
  header" is filed at P2 on that program's slate, beside the
  `DuplicateId` row, with the note that `Driver::save` swallows the
  refusal in tests.

## 2026-12-14 — 9272 round 2 in; narrow delta on Opus dispatched

Round 2 is at 651627ca21. `gate ok` passed, and the four reviewer rows
are green.
- ProductInvalid is said as "the part has no product: in the part, the
  product does not finish: …". Each `Recourse: X` becomes `Recourse:
  open the part and X`. That is a string rewrite of the rendered
  finding, because `ValidationError` keeps no recourse apart from its
  text, and a row over every `validation_error_samples` shape holds it.
- The whole-folder read happens only on `SessionOp::ReadFolder`
  (`parts::Reach`).
- `Workspace::open_reporting` sets aside a per-file Header or Io error,
  and the write doors stay strict.
- Labels come from one `tree::counted_label`.
- The entry is bounded to 3 names, with ×N for copies through
  `original_of`.
- Filed at P2 on versions: `a-save-is-refused-beside-a-file-whose-header-does-not-read`
  and `a-copied-part-file-takes-add-part-away-with-duplicate-id`.

A narrow delta runs on Opus. 9272 can't merge before 9149, which waits
on Ev, so the delta costs no latency. Its claims cover:
- the string rewrite (every finding shape, and the samples' coverage of
  `ValidationError`);
- the chooser going stale under `Reach`;
- resolution next to a set-aside damaged head;
- `counted_label`;
- the slow-set entry.

Owed at 9272's state-sync: the toolbar instance goes as evidence onto
`reflow-in-panes-other-than-properties` (the entry's width changes on
Ctrl+Z of Add to the product). The file isn't on 9272's base yet.

Friction: 9272's viewer app-feature job ran 13:46–14:05, 19.6 min,
over the 15-min bar. It is the second instance today, after 9164's
25 min, and the same job both times.

## 2026-12-22 — resumed; 9149 merged; Ev answers on 9153 and 9154; seven lanes and nine designers out

The track stopped on 12-14 at the account's weekly limit and was then
paused. Main moved about 800 commits meanwhile.

**Ev's answers (2026-12-14).**
- **9149:** all six decisions approved; "hover-only sounds good" settles
  the residual. The README already said so. Fork-log row filled, merged
  as 5b023627c0. 9272 is retargeted to main; its lane merges main, and
  the delta review of round 2, which had died at the limit, is re-run.
- **9153:** 1 and 5 approved. 2 is to go through the existing
  assertion-recording door rather than a path of its own, if it is
  needed at all. 3 is to be an offer, not an automatic move. 4 was
  unclear and is answered on the PR (it landed as 9212). The automatic
  datum is dropped. The same two designers weigh 2 and 3 again.
- **9154:** 3 approved. 1 was not a clear question and is restated on
  the PR. 2: no implicit rule for circles alone; the three designers
  weigh it again from profiles that are part straight, part curved. The
  build leaves this program, as Ev asked.

**My call of 12-13 on intersections is withdrawn.** On 9212 I ruled
that a click at an intersection's member seat reads the member clicked,
because a row intersected whole is empty and lands silently. Ev asked
whether union and intersection need different selection logic. They do
not: the silence of the empty result was the defect, and the exception
made a click and a graph pick disagree at one seat. The exception
(`Seat::IntersectMember`, `Seat::reads_a_click_whole`) goes with
whatever 9153's question 2 decides about saying an empty result, not
before it, so that no build lands the silent empty body again.

**Slate.** Ev's own session on 12-18 filed two P0 and eight P1 rows
here. Dispatched, one cloud lane each: `ux/still-callouts` (P0),
`ux/into-the-world` (P0, within fork row 261), `ux/mate-rows` (three
rows), `ux/mate-marks` (two rows, then the drawing half of
`a-coaxial-mate-has-no-visible-path`), `ux/overconstrained`,
`ux/web-files`, and `ux/connectedness` (9153's approved decision 1,
carrying its CHECKS.md text). The briefs are on `ux/briefs`, which never
merges, because a cloud lane cannot read this machine's files.

**Rulings made alone.**
- A torus face keeps offering the torus's own axis as a mate's axis: a
  seat names something the face has. Showing the axis on hover is the
  fix for picking the wrong one. Offering mate kinds by what was picked
  is not built.
- An offer that answers a fault leaves the document landed when
  pressed; where no one press can, its words say what is still owed.

**Two new forks for Ev, being weighed:**
`the-properties-pane-edits-a-tool-and-a-node-at-once` and
`where-a-copy-stands-and-how-to-reach-the-world-is-unseen`, two
designers each (protocol e4f7f90fbd).

**Triage.** The eight unranked rows are banded. One is P1:
`an-unclosed-chain-of-filleted-sides-draws-nothing`, because the
viewport stays empty while a person writes an ordinary rounded outline.

**`ux/unclosed-chain` dispatched** on
`an-unclosed-chain-of-filleted-sides-draws-nothing` (P1). My ruling on
the row's open choice, which is easy to change later: the preview draws
the sides and fillets that are fully written, runs the last side to its
written anchor untrimmed, and draws neither the pending fillet nor the
missing close.

## 2026-12-22 (evening) — four questions with Ev, two more lanes

**9153, rewritten after rounds 5 to 7.** Settled: a deliberate count is an
assertion; no automatic re-target. Two questions: a one-press assertion on
the piece-count finding, and whether the Boolean tool places or moves an
operand only by a button that names it. My original decision 3 (moving an
operand by itself) was wrong: PR 6600 had already ruled it out, and I had
not read that before asking. My 12-13 ruling that an intersection takes a
click whole is withdrawn too.

**9154, rewritten after rounds 4 and 5.** Ev asked for no special implicit
behaviour for circles. The answer is a third stated match, `wrap`: join
the points where one plane touches both outlines from the same side. The
build is kernel work, so it left for a program of its own,
`work/loftmatch`, opened by that PR.

**9782, new: the Properties pane edits one thing at a time.** The two
designers crossed twice on two linked details (whether a healthy selected
node is named under an open tool, and what the pane shows when Place
closes) and both left them to me. Taken: not named, and the selection
stands. With the two together, the tool's close button already reaches the
last thing clicked in one press, so a second button would repeat it. I
also took "leaving a tool drops unfinished picks and says so" without
asking, though both designers would have asked it: setting a tool aside
can be added later on top, and the loss is seen the first time it happens.

**9783, new: two bodies mated together enter the world as one group.** The
designers agree after two rounds. What settled it is that a slide is
measured from its target's axes, so re-seating a mate onto a world copy
changes what the written number means. How a space is shown was mine to
settle and is `nothing-says-which-space-a-body-stands-in`.

**Filed and dispatched**, since none of it waits on an answer:
`ux/one-reader` (`the-profile-on-a-face-form-and-a-tool-read-one-click-together`,
then `five-creations-leave-the-selection-on-what-they-read`) and
`ux/spaces-said` (`nothing-says-which-space-a-body-stands-in`). Single
review each: the first changes who reads a click, the second is words and
marks.

**A process slip.** A designer's report was once saved to `ux/briefs` as
the raw transcript record, with a model name in it (commit c9bc0642e5).
The tip is clean, and the designers read only the tip. The saver now picks
the decoded copy.

**For whoever keeps the fork log:** two rows in it are numbered 261 (PR
6600's among them).

**9153 approved** ("yes to both!", 20:49Z). Question 2 goes with
`ux/connectedness`. Question 3, the intersection exception and the words
of an empty result are built on the PR's own branch
(`ux/ev-holes-checks`). `ux/loft-refusal` is dispatched too: it changes
the words of today's loft refusal only, and builds none of 9154.

**9272, delta review 2 adjudicated.** Nothing major. The host rewrote a
part's finding by putting "open the part and" in front of its act, which
reads as nonsense for five findings. My ruling: the host says what is
wrong and that the way out is in the part, and never repeats the act.
Three smaller fixes, one row to file (a part served from its kept version
says nothing when its file is gone or damaged), two declined. I read the
last delta myself.

**9154 approved and merged** (20:53Z: "cool, sounds good"; "slick, i like
it!"). The build is LOFTMATCH's, which is on the board as `ready`. Ev
asked whether a square cross-section that rotates wants a tool of its own.
It does: it is a sweep whose section turns about its path, the same need
as CARVEREST's square-wire spring, and the case is added to that row.

**21:08Z.** 9788 (`into-the-world`, P0) and 9789 (`mate-marks`, two P1)
opened, each with a FULL Opus review out. The other lanes are building.
9789 rewords GUI-DESIGN GQ7 for the vertex an open seat asks for: the
clause's principle is proximity in the picture, the sentence it amends was
an agent's (PR 6299), and the behaviour is what the row asks for, so it
lands with the change.

**CI is held by probes.** At 20:58Z 21 dispatched `probe` runs had the
runners and 24 pull-request runs waited, the oldest 83 minutes. CIW's row
has the reading and is P0 by the alarm (PR 9787). CARVEREST's square-wire
spring went to P1 in the same PR, asked for in chat.

**21:22Z. Ev approved 9782 ("yes, this sounds good!") and 9783 ("yes,
sounds great!").** Recorded in both fork rows, `[ev]` off, each built on
its own branch:

- 9782: the `one-reader` lane takes it next, because its PR is the first
  half (one leaving rule, the on-face form as a tool).
- 9783: the `into-the-world` lane takes the group and the product's door,
  and removes what 9788 did for a mated copy. A new lane, `ux/group-pick`,
  takes picking through a placed group and "place that body here", which
  need nothing from the group and so land by themselves with their README
  sentences.

`one-reader` asked whether a count of solids selects what it made. It does:
only the assertion tool's own Commit makes one, so my brief had the wrong
example.

**21:45Z. Five PRs opened and went to a FULL Opus review each:** 9798
(`still-callouts`, P0), 9792 (`mate-rows`, three P1), 9796
(`overconstrained`), 9791 (`unclosed-chain`) and 9804 (`web-files`). FULL
because each makes claims about behaviour that reading does not settle.

**9789's review: no MAJOR, ten things to fix.** The ones that bind later
work:

- A swatch stands only for something drawn. A seat whose entity is gone, or
  hidden, is said in words.
- Both role marks hold 3:1 on the panel and the ground in every palette, and
  a cue carries on along an edge, because a silhouette hides half its width.
- A round rim's vertices are where its arcs join, and nobody sees a corner
  there, so they are no candidates. Otherwise a small rim is lost to them.
- GQ7 stands as judged at 21:08Z, with the principle first and the radii as
  today's means.

**The lanes run the gate themselves today.** At 21:39Z 150 runs were queued,
46 of them dispatched `probe` runs, and all eight open UX PRs waited. By
`orchestration-model.md` ("Merging is your judgement"), a reviewed PR merges
on the gate its lane ran on that head, listed in its body, and the hosted
run is read when it lands. What the lanes run is `local-gate.md` on
`ux/briefs`.

**The brief for `web-files` was wrong** that the desktop asks before Open…
or New… replaces unsaved work. It does not, and the lane filed it.

**21:55Z. 9788 folds into 9783.** Its FULL review found the "Place a copy
of X into the world" button offered where pressing it leaves the product
failed (another product body rests on the stray), and where it is refused
(a copy is in the product already). Both are cases its list of conditions
missed. The approved group replaces that button, so it is deleted and not
fixed, and the P0 row closes with 9783. What this settles for the group:

- An offer that answers a fault is checked by its outcome: the act is
  applied to a scratch copy of the document and the faults are read before
  and after. A list of conditions is a fallback, with its cost shown.
- The product keeps one door, and it reuses a copy that already stands in
  the world.
- The answer does not depend on which body was added first.
- "Into a space of its own" on a mated copy is under the same rule.

The reviewer's eight rows (`ux/into-the-world-reviewer-tests`) go in as
ordinary tests.

**22:03Z. 9796's review: one MAJOR, six to fix, one test gap.** The axis
and plane offer holds over 64 cases. "Keep only mate 1" was offered beside
a frame mate it does not hold, because the viewer keeps its own table of
which mate says what another asks. Ruled: that question is answered in
editor-core from `mate_coset`, and the viewer's copies go (MSOLVE's
ground). Two of its findings are about any offer checked by its outcome,
and went to the group lane as well: the check goes as far as the commit
does, and it solves through the shared memo from one document.

`one-reader`: `Place` keeps the selection until 9782's build, which makes it
select like every other creation. The lane also found that a fresh size
field took the cursor without its text selected, so typing appended, and
fixes it in four places.

**22:08Z. 9792's review: one MAJOR, a double-click that removes two mates,
and more.** Six findings had one cause, and the ruling is a rule for the
placement editor: changing a mate's kind is as if the person had picked the
same things again under the new kind. The row keeps what the person gave it
(picks, roles, sense, offset), and its seats, its waiting state and its
sentence are derived. One function decides how an entity is read at a seat.
A removed row's place is held until the pointer leaves it, by the rule that
nothing moves under a resting pointer.

`node_labels::every_creation_labelled_is_one_undo_whatever_door_commits_it`
takes 986 s in the nightly's viewer job and has held up four sessions
today. I am timing its steps to see whether a person can meet the wait.

**22:10Z. 9810 (`mate-marks-2`) opened, stacked on 9789, and went to a FULL
Opus review** while 9789's fixes are made: hovering draws the plane, axis or
point a pick would give.

**22:15Z. The slow `node_labels` test, explained.** No creation takes
minutes. One clearance assertion makes every later edit evaluate the whole
document again at interval, reusing nothing; the browser build does that on
its only thread. Filed at P2,
`a-clearance-assertion-re-evaluates-the-whole-document-on-every-edit`.

**9791's review: the drawing holds** (about 3,000 random outlines, step by
step), and two findings about words. Ruled: the pane, like the picture,
speaks only about written steps, so the question about an unwritten close
goes (`provisional_close`), and a chain that cannot be continued says why.

**22:20Z. 9804's review: no MAJOR; the doors work byte for byte in a real
browser.** Four ways to lose work in silence. Ruled: work is never lost
without the person being asked first, by one function that says what would be
lost (commits no file holds, a held draft, text a field refused). Reloading
or closing the tab asks too. The desktop's own Open… and New… lose a
never-saved document for good, measured by the reviewer, so that row goes to
P1 and is the lane's next PR (`ux/ask-before-replacing`).

**22:20Z. 9798's review (P0): no MAJOR, and Ev's own document does loop on
main**, with one failure and a narrow window; the reviewer painted Ev's
picture from it. The PR lands with that as its test. What is left has one
cause, sizes learned by drawing, and is the lane's next PR
(`which-failures-get-a-callout-depends-on-the-window-you-came-from`, P2):
every size is known before anything is placed, in the same pass.

**22:22Z. Messages to busy lanes had not arrived.** A message at the default
priority waits until a lane's turn ends, and lanes polling the hosted queue
in the foreground (the implementer discipline's advice) never end it.
`part-product`, `still-callouts` and `mate-rows` had been polling with my
rulings unread, the oldest since 20:54Z. All were reached by an urgent
message. From now on a ruling to a working lane is sent so that it joins the
running turn (`priority: next`), and a fix lane that has pushed nothing 20
minutes after a ruling is checked. Same for no lane waiting on hosted CI
while its queue is long: `briefs/local-gate.md` already says so.

**22:35Z. 9810's review: the lines work on Ev's two parts; 2 MAJOR** (a
wedge over the view when looking down a bore, and the wrong line for a datum
read in another role). Ruled: what is drawn under the pointer is what the
click would do, asked of the same function. My choices, easy to change:
- a new mate row takes the kind the person last chose if it reads what was
  picked, and otherwise the kind the pick itself says, so a round wall shows
  its axis on the first hover;
- the row that just landed keeps its marks until the next pick;
- an axis has an arrowhead, so an upside-down landing can be seen before it
  happens;
- a line inside a solid is not dimmed: an axis nearly always is one.

**22:33Z. Three more PRs out for review:** 9815 (one click feeds one tool; a
creation selects what it made), 9816 (the connectedness check counts what the
document says is separate, 9153's decision 1) and 9818 (a body says which
space it stands in). 9818 rewords GUI-DESIGN G4's naming sentence, which Ev
gave on PR 8961: a node with no label is said by what tells a reader which
one it is, today a placement's source and otherwise its kind. "A placement is
named by what it copies" was in the body Ev approved on PR 9783, so the text
lands with the change. The one-reader lane goes on to 9782's build.

A software graphics device installs in one command
(`apt-get install -y mesa-vulkan-drivers`), so the four graphics rows lanes
had listed as "no adapter" run locally. `briefs/local-gate.md` says so.

**22:39Z. PR 9819 (group-pick) out for review.** From a click on a piece of a
placed group a person reaches that member's own placement, and a mate held
between two spaces can place the picked body here instead. It is one half of
9783's approved design; the group's own button is the other lane's.

Three more lanes were sitting on the hosted queue with messages unread
(mate-marks, ev-holes-checks, spaces-said); they were interrupted at 22:35Z.
Every review I send out now goes with a message to its lane: finish the local
run, add it to the body, end the turn.

**22:41Z. PR 9153 (the Boolean tool's button names what it places or moves)
out for review** at dfbd497ab2, its body rewritten from the lane's report. The
lane found one red of its own (`viewer-rosters.sh`) and fixes it while the
review runs, with two tests it had named as missing.

**22:53Z. 9815's review adjudicated.** One click goes to one tool over all 110
pairs of tools, and nothing held is lost without being said. The other half,
"a creation selects what it made", did harm in three places, and one was a
MAJOR: adding a part dropped an unfinished outline, because the program's own
selection closed its editor. Two rules follow, and they hold for anything the
program selects by itself:

- A selection the program makes never drops work a person has not finished.
- Undo takes back the whole press, its selection included; redo puts it back.

Also ruled: a selection that stands in no space is read as nothing selected
when a datum asks where it goes, so New plane works after an assertion. A
number typed on a focused field's first frame is kept; it was dropped because
"open this field with its text selected" was written twice.

**23:06Z. 9818's review adjudicated** (two MAJORs). The space that is said was
right in all 59 generated documents; the caption and the names were not.
Decided here, because each is easy to change and plain to see:

- A caption has one place, under what it captions, or it is not drawn. The
  placer that took the first free place of eight jumped 400 to 700 points
  while orbiting.
- It is drawn only where the picture shows more than one body and they don't
  all stand in the world. Before, every new document was captioned from its
  first body, which reads as a mistake.
- "In its own space, not in the world"; "in the space of X, not in the world".
  "The space of X" is the one form, 9153's button included.
- A pattern is "the pattern of X", not "the copies of X".
- What a placement copies is data in the document; the words are the viewer's,
  from one index per document. In the document layer they made saying a
  document quadratic, on every frame (134 ms idle at 150 copies against 56,
  debug build).

Class, for any test of a turned view: the right button pans and the middle one
orbits. A test that drags with the right button has turned nothing.

**23:14Z. PR 9798 merged (P0).** A still frame with failures on screen takes
one pass, so egui's red warning no longer covers New, Open, Save and Undo.
Ev's own document did loop on main, with one failure in a narrow window; the
reviewer found the windows and they are tests now. After the review only
tests were added. Merged on the lane's own gate, listed in the PR body,
because the hosted queue is hours long; the hosted run is read when it lands.
What the review found beyond the P0 (which failures get a callout depends on
the window you came from) is the follow-up on `ux/callouts-measured-first`.

**23:26Z. PR 9819 (reaching a piece of a placed group) reviewed at
ec7b98aee: 2 MAJOR, 7 should-fix, all sent to its lane.** The new press
lands wherever it is drawn. MAJOR: opening a member's placement can leave
the viewport empty, because the picture moves to the member's space and the
camera does not; and the offers leave from under a resting pointer while
anything solves. Rulings that outlast the PR:

- *Which approved sentence governs a button beside a held pick.* Both.
  "Raises no other" decides whether there is a button; "saying what it
  strands" is met in words where there is none, by naming the road and its
  cost.
- *What was clicked stays where it was seen* when a tool changes which space
  is drawn: the camera's target follows the body, its angle and distance
  kept.
- *A step said in words was tried*, as a button is; a road that was refused
  says its own refusal.
- One press is one undo, here too: Into sends its target and its mates as
  one change.
- A draft change may cost at most 50 ms more than main on the die; today
  each costs about 1.2 s on the UI thread.

Reviewer tests: `ux/group-pick-reviewer-tests` cf780054a. Its lane also
found that `editor-core` tests abort without `RUST_MIN_STACK=8388608`, which
`ci.yml` sets; the lanes' gate brief says so now. PR 9820 (the loft's
refusal in plain words) went out to an Opus review at 23:08Z.

**23:42Z. PR 9153 (the Boolean tool's button names what it places or moves)
reviewed: 1 MAJOR, 5 should-fix, sent to its lane.** 1592 generated presses
wrote nothing the button had not named. MAJOR: with an operand in the
product there is no button, and the panel shows the edit door's raw words
about a node that does not exist yet. Decided here, without Ev, because the
approved rule (the control names what it writes) is kept and the change is
in its stated means:

- *Which space a combine is written in*: the first operand's, and where that
  leaves something owed, the first of the other operands' spaces where the
  press lands. Alternative: only words saying what is in the way, which
  leaves a person to work out that the plate should be placed in the world.
- "Edit the placement" brings the Boolean tool back with its picks when the
  editor closes (unfinished work is never lost without a word).
- Why an empty result is empty is on screen after the press because a
  creation selects what it made (PR 9815); whichever lands second tests it.

The row `a-combine-drops-a-free-moved-operand-back-where-the-model-has-it`
closes with 9153: that press is refused now.

**PR 9816: the connectedness check's knob becomes an `Advisory`.** The
approved text says it "reports and never refuses", and a `Severity` lets a
caller set Error. A count a person wants enforced is said in the document,
`assert(solids(x) = n)`.

**23:54Z. Why the lanes were slow: my messages were not being read.** A
message to a running cloud lane waits in its queue until the lane's turn
ends, with `priority: next` as much as with none. PR 9818's rulings of
23:05Z were read at 23:50Z, and the lanes of 9819, 9153, 9816, 9783 and 9789
had rulings or requests waiting while they tested heads that were about to
change. Only `priority: now` interrupts. Eight lanes were interrupted at
23:53Z and told to read. The lane briefs now say: call `ReadNotifications`
before and after every long step, and push at least every 45 minutes. My own
rule: a ruling to a lane in the middle of a turn goes with `now`, and the
lane's next step is looked at ten minutes later.

**23:56Z. The last P0's build is in review: PR 9783** (two bodies mated
together go into the world as one group) at 4300cc2b7a, with 9788 folded in
and closed. An Opus reviewer has it. PR 9792 (mate rows) is back with its
reviewer for the delta at 2030ab228f.

**PR 9820 (the loft's refusal) reviewed: 2 MAJOR, both words.** The brief
was wrong on one point: there is a way through for a circle, a split circle
of as many arcs as the other outline has vertices, aimed at the vertex that
should join. And "add N points" can't be followed on a rectangle, which is
one row. Ruling: *the recourse is written from how the loop is written*
(circle, split circle, rectangle, path). Reviewer tests:
`ux/loft-refusal-reviewer-tests` 067ac050f2.

**00:00Z. PR 9836 (`ux/certify-cone`, P2) is open and in review** at
4e5f8ad5fd: the certify job evaluates only what its clearance assertions
read, from the last job that finished. The label test falls from 1051 s to
17 s in the nightly's build; most of that is two mirror samples moved to a
scene of their own, since what remained was the coincidence door's replay,
which the lane filed on `coincide`. The review reports now sit on
`ux/briefs` under `reviews/`, because a lane asked for a finding my ruling
only named by its number.

**2026-12-23, 00:08Z. PR 9789 (`mate-marks`) approved on my read of its
delta** (a365bbf89e to 3b18afd79e): dashes in place of rails, so the first
role is told along a silhouette, held by a test that reads pixels; a seat
whose entity isn't drawn says `gone from` or `hidden`; a rim's joints are no
corners. It merges on its lane's gate. 9272, 9791, 9796 and 9804 were asked
to push what they had committed, since their fixes were only in their
containers and the reviewers can read while the gates run. Lanes may leave
`every_creation_labelled…` out of their local slow set until PR 9836 lands.

**00:01Z. Four deltas are with the reviewers who found the problems:** 9815 at
45e3065d72, 9804 at 11bd40b717, 9796 at 8a52332f4c and 9791 at 56caf94e77,
beside 9792 at 2030ab228f. Owed at the merges:

- 9796: a note on MSOLVE's log. `mate_holds` and `mate_implies` are new in
  editor-core, derived from `mate_coset`, and `mate/pin.rs` no longer lists
  slides a pair leaves none of.
- 9804: `pages.yml` has a new step that opens a document in the built page
  and saves it back. It has never run in Actions, so dispatch it once merged.
- 9815: undo keeps what each press replaced as the selection, except for a
  step read back from disk.

**00:03Z. PR 9837 (`ux/callouts-measured-first`, P2) is open and in review** at
8154cac493, with the reviewer whose finding it answers. Every size is known
before anything is placed, in one pass. It closes
`a-callout-never-drawn-is-placed-at-a-guess` and
`which-failures-get-a-callout-depends-on-the-window-you-came-from` when it
merges.

**00:07Z. 9272 (`part-product`, P1) read, approved and merged.** A document
always says whether it is a part (`product: Extrude 1`, or `product: none`),
the chooser greys one that isn't, with its reason and a button that opens it,
and a host whose part fails says what is wrong and that the way out is in the
part. Its gate ran on its lane's machine; four GPU rows need an adapter that
box lacks, and the hosted run or the nightly is their first reading. Two
things follow it:

- PR 9815 selects what a creation makes: whichever of the two lands second
  checks that adding a part selects the new instance.
- The host cuts the part's act off its sentence at the word "Recourse",
  because three refusals hold no account apart from their ending. The row on
  `doctail` names the means to replace.

**00:10Z. 9792's delta read by its reviewer: two fixes before it merges.** Two
new mate rows could get one key, so a double-click on `remove` took both and
their picks; and a sentence lost its line break. Ruled as well: a row keeps
an offset its kind doesn't use across undo, by the constraint's id, so the
README stands. Accepted: once a mate has landed, its sense is kept through a
change of kind although nobody chose it, because that keeps the copy from
turning. I read the last delta.

**00:11Z. Check-in: nothing has stalled.** Nine reviewers are out or have
reported (9783, 9816, 9836 and 9837 in full; 9791, 9796, 9804 and 9815 on
their deltas), and 9153, 9816, 9818, 9819, 9820 and 9782's build are being
worked on. 9816's lane has made its count an `Advisory` and is testing it.
171 hosted runs are queued, so merges still rest on the lanes' own gates.

**00:13Z. 9815's delta read by its reviewer: small fixes before it merges.**
Ruled:

- A redo selects what its press made, unless the person selected something
  since. It failed from the second press on, when that press read a pick.
- A selected space is a space: a new plane goes into it, and not into the
  world.
- New plane on a face is one press and so one undo; it was two, on main as
  well. Seating the plane in the step that makes it also keeps the line that
  says a half-made mate was let go of.
- A creation that keeps the selection says what it made in the status line.
  Without a word the button looks dead and is pressed again.

Accepted: undoing a step read back from disk can leave a deleted thing
selected, since what a press replaced is kept in memory only.

**00:15Z. 9836's local gate is complete, and its lane goes on to the coincidence
door.** The certify job took 0.8 s after every edit; it now takes under 1 ms,
or 6 to 11 ms where the assertion reads what was edited. The same lane takes
`the-landing-door-replays-nodes-its-asking-rows-do-not-read` (COINCIDE's
slate, P2, easy) on `ux/door-cone`, stacked on `ux/certify-cone`. COINCIDE
has no orchestrator, the lane has just built the function the fix needs, and
in the browser the page stops for as long as the door takes, at every landing
that asks it. The lane first settles whether a proof reads outside its row's
own cone, and compares every verdict with the whole replay's.

**00:16Z. 9272's merge meets two open PRs.** 9804 conflicts in four files,
because both say what happens where a document has no folder. Its lane merges
main now, and checks that 9272's button for opening a listed document asks
before it replaces anything. 9789 conflicts only in import lines and the slow
set's list; I resolve those when it merges. 9791's local gate is complete at
56caf94e77, and it waits only on its reviewer.

**00:19Z. 9791's delta read by its reviewer: merge, after two small fixes.**
Written steps keep their reason through 22,000 random outlines. Two
sentences don't yet hold: when the close is written, a dead end's reason
moves to the close, though an earlier step is still the culprit; and an
outline that ends in a fillet is told to end at "Start (close)", which that
row's menu doesn't offer. Ruled: a finished loop says the stop its written
steps already had, and the sentence names a way to close that the last row's
menu offers. I read the fix and merge.

**00:21Z. 9804's delta read by its reviewer: not yet, the rule has gaps.**
Driven in a browser that refuses downloads, a document could still be lost
unasked. Ruled:

- Nothing settles a download. A Cancel counted as having looked for the
  file. Now Open… and the tab's close both ask while a download is the only
  copy; the price is one more press.
- What the view holds (where things were moved in it, what is hidden, the
  camera, the display δ) is a way of looking and not work, so nobody is asked
  about it, and the README says so.
- Text in a field is asked about wherever it was typed. The list of such
  fields was kept by hand and missed five; it is now taken from the drafts
  exhaustively, so that a new field that is not sorted does not compile.

**00:26Z. 9783 (the group, P0): three MAJORs from its full review, ruled before
the rest of the report.** The session it was written for holds by hand.

- An answer read off a run is kept under that run as well as under the
  document. A repaired body's "Add to the product" stayed grey, with a reason
  that was no longer true, because the answer was asked in the frame before
  the run landed and was then kept.
- A group holds each body once, as the latest body it has become. With a
  fillet that failed at the press and was repaired later, the group listed
  the plate and its own fillet.
- The product's door acts on the body that was clicked, and its label names
  every body it takes. Clicking the tube and taking it out took the elbow as
  well. 9819 gives "edit placement" the same reading, so both go through one
  function.

The class in the first: a memo keyed by the document whose answer also reads
the last run. The lane lists every one.

**00:33Z. 9789 (`mate-marks`, two P1 rows) read, approved and merged.** With a
mate row focused, what `on` and `to` read is lit on both bodies in matching
marks; the row says each seat with a swatch of its mark, and not by its kernel
address; and a corner can be found and picked from 16 px while a seat is
waiting for one. GQ7 is reworded to say so. Its lane ran the whole gate on
its own machine. The merge with main (9272's and 9798's lines beside its own)
was resolved here and compiled, and the 71 tests where the changes meet pass.
One case has no test: a side that reads both a face and a datum. 9810 is
next, and is stacked on this branch.

**00:35Z. 9816 (the piece count) read in full: 1 MAJOR, ruled.** The row of
holes is fixed and 120 random chains gave no silent miss and no false alarm.

- A union states one piece, as Ev approved on 9153 (2026-12-22). The lane had
  a union state the most any one operand does, so an assertion about two posts
  silenced a crossbar that misses one of them.
- One body has one count: where a failing `solids(x) = n` is written, the
  button rewrites its number and never adds a second beside it.
- The DESIGN sentence that lets a count quiet a finding moves from 9153's
  branch to this one, with the code that makes it true.
- A limit, to be stated and filed on COINCIDE's slate: pieces are counted and
  not followed, so a piece lost hides a piece broken off in the same cut.

9792's lane merges main itself, because 9789 reworked the same mate rows.

**00:38Z. 9837 keeps no layout between frames.** In a release build, placing ten
failure callouts takes at most about 4 ms a frame in the largest window tried
and under 1 ms in the small ones, still or orbiting, so a kept layout would
save too little to be worth its state. Its full review is still out.

**00:48Z. Check-in.** 9815's last read says merge, and it is being merged; one
finding goes to 9782 instead (a second Redo in a row, with an outline held,
makes a node and says nothing). 9819's draft change now costs 87 ms on the
largest demo, from 1.17 s: accepted with a filed row, although my limit was
50 ms over main, because the state is rare and the last P0 waits on this PR.
Five lanes had not pushed for an hour or more and were asked to (9153, 9783,
9804, 9818, 9819). 152 hosted runs are queued.

**00:54Z. 9783 (the group, last P0): five more MAJORs from its full review, all
accepted and ruled.** One principle settles most of them: a press changes only
the placement its label names, and takes only the body that was clicked and
what is mated to it; where the click doesn't say which of several is meant,
there is no button and the words name them.

- The other placements of a shared source no longer follow into the group (a
  second bolt appeared). This drops a line of the PR's own table.
- A mate reaches one drawn body, not every body made from its anchor.
- What a listed body becomes is written into the group's own list, so no press
  writes a `⊔` inside a `⊔`.
- Trying an act leaves the UI thread for a service beside the checks' two, and
  nothing is asked during a gesture: on the die it cost 3.4 s per landed
  document, and 0.8 s on every tick of a drag, in a release build.

**9837 (callouts measured first): one MAJOR early, ruled.** The overflow line
jumped as the view moved. It captions no point of the picture, so it keeps its
corner and the callouts give way.

**9804 (files in the browser): fixes in at d43b59af2f, with its reviewer.** A
number an unfinished tool has taken is not asked about, like its picks; what a
create form holds survives Open…, so only closing the tab counts it.

**00:59Z. 9815 (one click goes to one tool; what is made is selected) merged.** Its
reviewer read the last head and said merge. Merged with main here: four rows'
premises looked for "none picked", which 9789 replaced, and now read the new
words; 91 of 91 rows where the changes meet pass, and clippy is clean. The two
rows it answers are closed. **Main was red on clippy from 9789's merge until
this one**: the merge left `DocumentId` imported and unused in
`pane/create.rs`, and I had run that merged tree's tests and not clippy. From
here every merge I resolve runs both.

**01:02Z. 9804 (files in the browser) read again: merge after four small fixes.**
The reviewer drove the browser table in Chromium and found no new way to lose
work. The README will name the doors that don't ask yet (New…, the part
chooser, Reopen), which `ux/ask-before-replacing` closes. Three questions asked
when nothing would be lost go away: a name typed back, a document undone to its
start after a download, and a cancelled tool's label. I read the last delta.

**01:15Z. 9791 (an unfinished rounded outline is drawn as it is written) merged.** I
read its last changes: once the picture can't be drawn further, that first
reason stays on screen whichever later row is refused too, and the "not closed"
sentence names a way to close that the next row really offers. Merged with main
here; clippy is clean and 1005 of 1006 rows pass. The one red,
`no_production_source_writes_a_vertex_table`, is main's own
(`work/green/main-red-the-raw-door-census-names-sixteen-lines-of-sweeps-test-support.md`).

**01:15Z. 9837 (callouts measured first) read in full: 1 MAJOR, all findings
accepted and ruled.** Beyond the overflow line, which now has one place that
depends only on the window:

- What is drawn over what no longer depends on which came first: the caption
  under the callouts, the callouts in list order, the line on top.
- The callouts together take at most a third of the viewport, and the line names
  the rest. At 460x700 they covered nearly all of the model. My call: it is one
  constant, and what it does is plain to see.
- With a hundred failures a narrow window cost 93 to 121 ms a frame. One
  placement pass should answer that, and it is measured again.
- Several seconds a frame with a hundred failures at 1600x1000 is main's as well,
  and gets its own row.

**01:26Z. Three reviews move; 9819 is with its reviewer.** The container
restarted at about 01:23Z; only the watcher for Ev's comments was lost, and
it runs again.

- *9836 (a clearance assertion costs what it reads): no MAJOR, and no stale
  verdict* in 53 random histories with cancellations and the whole corpus.
  One thing to settle first: once a part's file has been replaced, the
  certified answer depends on what the session did before. The run's parts
  should come from the landed run, so that history plays no part; if that is
  more than a small change, the limit is said and filed. Main refuses in the
  same cases, so neither way is worse than main.
- *9819 (reaching a piece of a placed group)*: every ruling is in at
  c85ca55634, with main and 9815 merged. "Into" is now one change and one
  undo. The last P0 waits on this read.
- *9783 (the group, last P0)*: M4, M5, M7 and M8 are done; M6, trying an act
  off the UI thread, is what is left of the eight. Three rulings on what they
  bring: a mated body split before the press gets no button, and each half
  comes in by its own click and ends in one group; names, mates and the
  selection on an entry after a split one still resolve; a group placed twice
  is joined in both places, and the label names both.
- *9153* is with its reviewer again at 0f9f0e4304.
- *9792 and 9804*: I read both last deltas and there is nothing to fix. Each
  merges when its lane's gate on that head is in its body.

**01:28Z. 9783's full review is in, and 9782 is out for review.**

- *9783*: no MAJOR beyond the eight already ruled. New rulings: a datum joins
  nobody (two bodies mated only to one datum are not mated together, as the
  README already says), and one function answers a door and its words, which
  also ends a memo of one entry being evicted for every finding (80 unused
  boxes cost 599 ms on every frame). Its report is on `ux/briefs` as
  `reviews/9783.md`.
- *9782 (the Properties pane edits one thing)* is built at 32482c54d5 and with
  the reviewer who read 9815. Two rulings beside what Ev approved. An entry
  that opens a tool says on hover that an unfinished outline will be let go.
  "Draw on…" and "Draw free" are greyed while their own outline is
  unfinished, since a button about an outline should not throw it away;
  the alternative, letting it go and saying so, is what the other tools do.
  The lane also stopped a double click on Close from deleting the selected
  body.

**01:30Z. 9796 (one frame mate in place of a refused pair) read on its delta:
fix two things, then I merge.** 6000 random pairs found no wrong answer.

- The hover says a turn the copy doesn't have (20° at a spin of 70°): fixed
  before the merge.
- Beside the die, a pair that is refused holds one frame for 0.9 s in a
  release build. Accepted with a filed row (P2), although the bar was 50 ms:
  a refused pair is rare, and the same change takes a pair that lands from
  1.98 s to 0.88 s. The way out is 9836's evaluation of only what is read, or
  9783's service for trying an act.

9820 and 9816 went back to their reviewers while their gates run. Every
reviewer and lane was reached in this check-in; 9818 has pushed nothing since
23:49Z and was asked to. The merges of 9792 and 9804 are prepared, the second
on top of the first. 157 hosted runs are queued.

**01:32Z. 9818 (which space a body stands in) is back with its reviewer** at
b3aa3abae1, all eleven rulings in. Ruled here: with a placed copy itself
selected, the greyed re-point button names no target and says on hover to
select the body it should copy; it had read "Re-point the copy of X onto the
copy of X". 9818 or 9783, whichever lands second, changes the four offers in
`recourse.rs` to the new words.

**01:39Z. 9792 merges (mate rows).** Clicking anywhere in a mate's row focuses
it, a mate is removed by a button and can be put back, and a kind change keeps
what the row was given and says what the new kind can't read. Three P1 rows
close. On the tree that lands: format, clippy with all features, the browser
build's clippy, the gate scripts, the slow-list names, and 279 of 279 tests
where the change meets main. Its lane ran the viewer's 2,156 fast tests and
553 around mates on the head before. Left out, as known: the label test that
takes about 17 minutes until 9836. Filed: the row says what to pick twice, in
different words (P2, easy).

**9819: one MAJOR on its delta, with its lane.** The camera follows a member
back to a copy that is no longer there and leaves the viewport empty. Ruled:
the target moves by where the member is drawn in the new picture less where
it was drawn in the old, and by nothing where the new one doesn't draw it.

**01:40Z. 9819 read on its delta: merge after two small fixes.** The camera
one is above. The other: "Into" was drawn as a button where the press breaks
the product, because the try looked only at nodes that lose their value and
the product is no node. The press is judged by the same faults 9783 compares
(a node's own failure, the product's, a body nothing uses), so the two checks
can become one. I read the last delta and merge; 9783 follows. 9810 is back
with its reviewer at 6ccd8a1683, while its lane merges main with 9792 in it.

**01:41Z. 9818: one MAJOR on its delta, ruled.** A caption could stand under
a body in the world and say it is not, because it is centred under all of its
space's bodies together. A caption is now drawn only where the nearest body
above it, over the caption's own width, is one it captions.

**01:45Z. 9782 (the pane edits one thing) reviewed: no MAJOR, three to fix.**
Ev's reported case is fixed. Ruled:

- *Picks let go of are said for every tool*, on the way out and beforehand on
  hover, as the body Ev approved says. The build did it for Place only.
- *A second press* is taken as part of the first only where it lands within
  egui's click distance of it and within its double-click time. The guard
  that was built read where the pointer is now, so a double tap got through
  and a quick press on a far control could be swallowed.

The reviewer reads those two again. "Draw on…" needing two presses after a
number is typed is main's too, and is filed.

**01:46Z. 9820 (the loft's refusal) read on its delta: merge after two
fixes.** Its advice is right for each pair and goes round for ever over three
sections (a circle first, then a rectangle and a hexagon). Ruled: every
section of a loft is asked to come to one count, the largest among the loops
that can't be split, or the largest of all where every loop can. Following
the advice then always ends. I read the last delta and merge.

**9837 (callouts measured first)** is back with its reviewer at 71e10f489e.
Docked callouts jump up to 577 points in a frame while panning; if main does
it as much, it is filed and doesn't hold the PR up.

**9782**: the rule for a second press gained two conditions from its reviewer
before it was built: an earlier press must have changed what the pane edits,
and the time runs from that press's release.

My first merge of 9804 onto 9792 did not compile: one line of 9792 read the
offset buffer in its old shape. The check before the push caught it.

**01:50Z. 9153 (the Boolean tool's button names what it places or moves) read
on its delta: two small things, then I merge.** 1880 generated presses wrote
only what they named, and every undo was exact.

- A Boolean tool waiting behind the placement editor was lost without a word
  when another placement's editor opened. Ruled: it stays waiting while one
  placement editor replaces another; where anything else opens, the status
  line says its picks went. 9782 builds one function for what an open tool
  holds, and the two become one with whichever lands second.
- "Place 1 is in the product" was said where the product holds a shell of it.

**02:09Z. 9804 merges: in the browser a document can be saved, copied and
opened.** Closed: `the-web-viewer-cannot-hand-out-the-file-it-makes` (P1)
and CHROME's `no-file-part-recourse-names-a-save-the-browser-build-lacks`,
which was deferred until the browser had a save. `loss::losses` is the one
answer to what would be lost if the document went away, and the browser's
Open… and closing the tab ask by it; `ux/ask-before-replacing` brings the
doors that don't ask yet. Run on the merged tree: 2206 of 2206 fast viewer
tests, the 22 slow ones in the files it edits, clippy, wasm32 clippy,
`run-gates.sh`, and the page built and driven in Chromium (a document opened
and saved again, the same bytes). `pages.yml` runs that last check for the
first time in Actions on the next deploy; I dispatch it and read it.
**01:54Z. 9818 (which space a body stands in) read on its delta: merge after
three fixes.** The caption under another body is ruled above. A named space
must still say whose it is ("in `bench`" never mentioned A). The idle-frame
table had no captions in its scene; it gets one, and if they cost more than
2 ms a frame at 100 copies the boxes are kept until the camera or the picture
changes. Filed by its lane as a design question: a body whose caption finds
no place looks as if it stands in the world. The reviewer re-reads
`captions.rs` alone, and I read the rest.

The P1 row `where-a-copy-stands-and-how-to-reach-the-world-is-unseen` is
answered in parts by 9818 (the picture and the words say the space), 9819
(what is clicked stays put, and "Into" is offered only where it works) and
9783 (one press brings mated bodies into the world as a group). I check it
against Ev's own scene when 9783 lands, and close it then or say what is left.

**02:00Z. 9804, landing.** Its lane had not run the app's rows on its last
head, and the whole suite on the merged tree found one red my filter had
missed: `widgets.rs` names its helpers that take no `ui`, and two new ones
were not named. Fixed in the merge. **For the merges after it: a filter by
topic does not stand in for the fast suite** (`--profile ci`, a few minutes),
so each merge runs that. The page is also built from the merged tree and
opens and saves a document in Chromium before it lands, since nothing in the
crate reaches the browser's half.

**9816 (how many pieces a body is in), three breaks of "one body has one
count", ruled:** a family's count is offered only where no member has a count
of its own; the edit refuses where what is written is no longer what it was
made over; a count on a copy is a count of what it copies, and the button
rewrites the failing one wherever it stands.

**02:10Z. 9804 is in main (fbdb9ceb36).** The page's daily deploy at 06:47Z
runs its new round-trip step for the first time; I read that run rather than
publish the page early.

**9837 (callouts measured first) read on its delta: two small fixes, then I
merge.** The line held its place in every scene. Ruled: failures whose place
is on the model are tried before those that point at nothing, since a callout
is there to show where the fault is; the hover that names them all is capped
to the window. Callouts that jump are no worse than main's and have a row.

**9810 (what a pick will give a mate) read on its delta: small fixes, then I
merge.** Ruled:

- *A mark never lies on an edge of the part it is about.* The plane's circle
  stood exactly on the bore rim of Ev's elbow, because 0.8 of its reach is
  its bore. Its radius now comes from the face's own boundary.
- *A joint of a rim's arcs is no corner* wherever the seat can take the rim;
  where a side has its rim, the seat asks only for a point and the rim has no
  corner, its joints are drawn as what the click can take. The button told a
  person to pick a corner no tube has.
- What a pick can't be read for is said at the pointer.
- 2026-12-23 — **CI is in busy mode, and some queued runs were cancelled** (CIW orchestrator, at Ev's request in chat; the same note is on every program with work in the queue). About 02:54Z to 03:05Z I cancelled queued runs that no merge waits for: `closure` runs on every PR, and `merge ref` runs on branches with no open PR. No PR's `CI` run and no recent probe was cancelled by me, and a run already going was meant to be left alone. Nothing needs re-running: busy mode turns `closure` off, and the nightly finds what it would have found.
  - **Please read the new rules now:** "Busy mode" in `memories/orchestration-model.md`, section 2 of `docs/prompts/implementer-discipline.md`, and `memories/local-battery-scope.md`. Pass them to lanes already running, whose briefs are older.
  - **In short:** keep a PR in draft until its review is in and its fixes are pushed; bundle finished changes into one PR; verify each change once, locally or on CI, whichever is faster.
  - **What you can still free:** cancel your own queued `CI` runs on PRs that will be pushed to again, and queued probes you can do without. Merge main into a branch before dispatching a probe from it, because the probe cap (PR 9834) is read from the branch's own `probe.yml`.

**02:21Z. 9816 (how many pieces a body is in) read on its delta: named fixes,
then I merge.** "A holding count states exactly n" held in everything tried.
Ruled: the viewer's button and Python's `assert_quieting` go through one
kernel edit, which gives back an assertion that already says it and refuses
as outdated where a count was written since; a note stands on the body its
assertion counts, not on an earlier cut; `2 = solids(x)` is heard as
`solids(x) = 2`.

**9836 (a clearance costs what the clearance reads)**: last delta read,
nothing to change; checks running on the merged tree.

**02:39Z. Five PRs land as one stack, checked once.** 9836, 9819, 9796, 9820
and 9837 are each read to their last commit with nothing left to change, and
each is merged onto the one before it. The first three (89d60e2db4) are
checked on 9796's lane, all five (603cb997c9) here. They then merge in that
order.

- One seam, 9796 with 9819: both solve a document on scratch. 9796 also
  refuses one the history could not hold. That check now stands in
  `DocSession::stood`, which both go through, so "Into" and "Place here"
  are held to it as well.
- 9796's row `rv_an_offer_on_a_pattern_member_lands_when_pressed` is
  dropped: it returned before asserting anything, and the row beside it
  asserts that no button is drawn there.

**9783 (the group, last P0): its cost is down to main's**, measured frame by
frame on the die and on 80 boxes. Trying an act moved off the UI thread to a
service of its own. With its reviewer at 66b614a431 while the lane merges
main and 9819.

**9153: both fixes read, nothing to change.** It merges main once more, and a
Boolean tool waiting behind the placement editor joins 9804's list of what
would be lost.

**02:54Z. The stack did not compile at first, and why.** 9819 and 9796 each
added a `GenerationMemo::last`, one taking a test on the key and one taking
the key; git merged them without a conflict. I had pushed the merge before
compiling it. 9153's lane and 9796's each caught it. One `last` now, for
both callers (edca6c697c). The rule for me: a merge is compiled before it is
pushed, also where git reports no conflict. The full check of all five was
restarted at 02:43Z.

**CI is in busy mode** (main, 02:36Z), and a change is verified once,
whichever way is faster (main, 02:49Z). This program already ran its own
gates. So the six PRs still changing (9153, 9782, 9783, 9810, 9816, 9818)
are drafts until they merge, and I cancelled the program's 25 queued or
running hosted runs, each one a repeat of a lane's own. `briefs/local-gate.md`
says the same to the lanes.

**Read this stretch.**

- 9153: the merge of the stack (6a617316ad). A Boolean tool waiting behind
  the placement editor has its label in 9804's list of what would be lost.
  Nothing to change; it lands when its gate is in.
- 9810 (0f7ae53bac to c279afb819): the seven items as ruled. Nothing to
  change; it takes the stack, runs once and lands.
- 9816 (28e84934f6): the rulings of 02:21Z as ruled, and one gap. A count
  whose own number can't be worked out has no verdict, so the check offers a
  second count and the document refuses it every time. The finding is to
  point at the count already written.
- 9782 (12afe63772): with its reviewer again, for the one function that says
  what an open tool holds and the rule on a second press.
- 9783: two suspects from its reviewer, still being tested. I ruled one now:
  a trial of a button that can't be made is a refusal, never a panic.

**03:16Z. 9837 comes out of the stack; the other four are checked again.**
The whole fast suite over the six crates ran on all five together
(7de5419890): 11,167 passed and one failed. One more, a sweep of 9836's that
takes ten minutes in a plain debug build, was stopped still running; it
passed on main with 9836 at 02:20Z.

- The failure was `gesture_table::the_table_answers_for_every_op`: 9804 and
  9819 had each taken row 81 of the table. 9819's is 82 now.
- 9836's two long sweeps move to the slow set (its lane's 103d657ffe). They
  held up every fast run of the viewer by two minutes.
- 9837 waits. Its lane measured it against main: at 1600 x 1000 with docked
  failures it draws as many callouts and jumps twice as often (107 times
  against 52 in 1000 frames). Its own purpose is stillness, so it is fixed
  first. The bar: at every size, no more jumps per callout than main.

**Two second reads are in** (`reviews/9782-delta-2.md` and
`reviews/9818-delta-2.md` on `ux/briefs`).

- 9782: nothing major. The second half of a double click on a menu's entry
  picks what was behind the menu; that is refused too, or filed if it is
  more than small. Undo's hover says what it would let go of. No third
  review.
- 9818: one MAJOR. A caption could stand under a world body in the hollow of
  the body it captions, since a face's box reaches lower than the face does.
  It reads the drawn triangles instead. And a caption no longer stacks under
  another: it has one place, or it is not drawn.

**9873, the coincidence door, is with 9836's reviewer.** A landing that asks
the door takes 0.3 to 0.5 s where it took 6 to 7 s, on a mirrored block with
a fillet, a chamfer and a shell beside it.

**03:18Z. Two lanes have stopped and wait for a person: 9796's since 02:44Z,
9818's since 03:09Z.** In each, calls that were queued came back as declined
by the user, with the instruction to stop and wait. No person's message is in
either session. Each time an interrupting message of mine (`priority: "now"`)
had arrived under a minute before (02:43:30Z and 03:08:46Z), and 9818's turn
ended as `aborted_tools`. So the likely cause is my interrupt, which a lane
cannot tell from a person's stop. That is inferred, not shown.

- Neither lane is told to carry on by me: the user is asked.
- 9796 needs nothing more from its lane's code. I finish its body and run the
  two editor-core rows on main's own tree myself.
- 9818 waits: its caption fixes are the lane's. Its last merge (f7e1bb336d)
  also has a red of its own,
  `group_pick::each_offer_names_what_the_document_it_makes_leaves_behind`.
- From here on I send `priority: "next"`, and `"now"` only where a lane is
  doing something that has to stop.

**03:19Z. 9783 (the P0) has its merge in, read; its reviewer reads it next.**
b3397e7f16 merges the stack, 749f6010b4 is the head. One list of faults now
judges every act tried before it is offered. The united bolt was real: a
pattern with one member united with the plate left the plate's group. Its
lane asked whether "Into <space>" and the fault's press should be one press:
left as two, since "Into" is a button only where it lands with nothing owed.

**03:25Z. 9816's last gap is closed and read** (e36cb8bacc, nothing to
change): a count whose number cannot be worked out is pointed at, and no
claim is offered that its own edit would refuse. It merges main once the
stack is in, then its one run.

**03:28Z. 9782's six rulings are built and read** (2836c1afef, nothing to
change). The second press of a double click on a menu's entry no longer
reaches the picture behind it, and Undo's hover says what goes. The question
about "Each member" found a fault: the offer outlived a pick made after it,
which was then lost unsaid; the offer now goes first. It merges main once the
stack is in, then its one run.

**03:46Z. 9836 and 9819 are merged; 9796 and 9820 go in behind them.**
The tip compiled on current main with every gate script green. 9796's
reviewer had seen two slow kernel rows red
(`every_corpus_placement_places_its_body_by_the_pinned_bits` and
`the_migrated_world_is_the_pre_c_product`). They are main's, not 9796's: the
values the tip computes are, all 132 placements and the one product, the
pins that GREEN's PR 9840 put on main at the same hour.

**03:49Z. 9796 and 9820 are merged; main is 5b766bc820.** All four of
the stack are in, on local runs listed in each body; no hosted run was
waited for. The waiting lanes (9153, 9782, 9783, 9810, 9816, 9837, 9873 and
`ux/ask-before-replacing`) have been told to merge main, with the numbers
`gesture_table.rs` has now. They land the same way: each lane gates its own
head once, and I run the whole suite once over the ones that go in together.

- Friction: from the first whole run to the merge took 75 minutes, 10 of them
  one sweep now in the slow set, and about 25 a rebuild of the tests after
  each merge of main. Main moved three times meanwhile. The next batch merges
  main once, last, and only compiles after it.
- Busy mode stays on: PR jobs waited a median of 14 minutes over the last two
  hours, 38 at the 90th percentile.

**03:50Z. 9783's second read is in: merge after named fixes**
(`reviews/9783-delta.md` on `ux/briefs`). Its MAJOR, the united bolt, was
fixed before the report came. About 250 random documents with every live
product offer pressed, and 12 runs of the trial worker against a fresh
session, found no wrong answer. Taken: words from the last answer are dimmed
while a trial is out; two README sentences. Left to run: the neighbours of
`held_together`.

**9837: what moved the docked callouts was the order they dock in**, not the
overflow line's row, as I had guessed. A fillet whose point left the view
docked ahead of the standing ones and pushed them along. Which are tried and
the order they dock in are two rules now. Jumps: 47 against main's 112 at
1280 x 700, 36 against 35 at 1600 x 1000. Per callout of one kind it is no
worse than main anywhere; accepted, both numbers go in the body.

**03:57Z. 9887 is open: a door that would replace unsaved work asks
first** (`ux/ask-before-replacing`, head 5fde8d4927). One window and one set
of words for New…, Open…, the part chooser's open button, Reopen and closing
the desktop window; each loss is named. Its lane found Reopen going past the
gate, since a refusal's offers wait outside the frame's ops, so the reviewer
is asked first to list every path that replaces or drops the document. Full
review, on Opus: a door missed loses a person's work. Still to come here: the
function 9782 holds for what an open tool would lose.

**04:07Z. 9887's review: don't merge yet** (`reviews/9887.md` on
`ux/briefs`). Every operation that replaces the document passes the gate.
Two losses go unasked, both checked by me in the source:

- **A minimised or covered window.** eframe runs `App::logic` and no `ui`
  then, and the question was raised from `ui`. Main has this too, since
  9804. The driver ran `ui` always, so no row could see it; it gets
  eframe's hidden path as well.
- **Another writer.** Whether the folder keeps a change was answered from
  memory, so a file someone else saved, or a fork another window made, went
  unasked until a Save found it. Ruled: the folder is read when a document
  is about to be left, and one function answers from that.

Also ruled in: the sentence names a way that works, Cancel puts the New…
name and the part chooser back, a file that does not open is refused before
anything is asked. The same reviewer reads the change. The class it leaves,
a change past a fork that nothing reaches, is filed on VERSIONS.

**04:13Z. 9873's review: no MAJOR, all five claims hold**
(`reviews/9873.md` on `ux/briefs`). About 5800 rows of the coincidence
door were answered both ways, whole document and only what is read, and
agree but for the budget row. Ruled: the guard against a node left out goes
into `ReadEvaluation`'s own reads, since three of the four lookups would
have answered a miss quietly; the door takes the parts the run read, as the
certify job does; an at-rest row's deciding node is not replayed. I read the
change and land it.

9783's last fixes (4c5dda1107, main merged) are read, nothing to change; its
reviewer runs the neighbours of `held_together` next, then one full gate.

**04:25Z. PR 9893 is merged: the fast-test bar's script reads
nextest's report where nextest writes it.** With `CARGO_TARGET_DIR` set, as
every lane sets it, the script looked in the wrong place, and answered "no
report" or read an old one. 9887's lane found it. So a bar result a lane
reported before this from a build directory of its own is weak evidence; the
nightly's drift check is the one to go by for what has landed. Lanes are told
at their next merge of main.

9887's own gate was green on 7c6e84e862, before the review's six rulings,
which the lane now builds.

**04:40Z. 9153 goes in: a tool places or moves a body only by a
button that says so.** Ev approved it on 2026-12-22. Read whole, its last
merges and two clippy commits included. One slip fixed on landing: a rename
had caught an unrelated test's name in `view_toggles.rs`. On the tip with
current main: fmt, clippy at every feature and target, wasm32 clippy, 216
rows of what it touches (216 passed), the script gates, the slow-set names.
Closes `a-combine-drops-a-free-moved-operand-back-where-the-model-has-it`;
`a-row-of-holes-lights-the-checks` now waits on 9816 alone. The fork-log row
is complete.

9782 is ready too (9f2ddb32d7: 2474 of 2475, the red main's own). One more
row flaked there once at 1e-6 and then passed 6 of 6:
`undo_and_redo_while_a_placement_change_lands_draw_the_document`, the same
panic as GREEN's `a-gated-placement-draft-row-flakes-on-an-unsettled-pick-index`.

- 2026-12-23 — GRAPH closed (`docs/doc-ledger/graph-leaves-the-tracker.md`)
  and its four live rows moved here: `the-graph-pane-starts-as-a-sliver`,
  `graph-node-thumbnails`, `space-reads-drawn-as-their-own-arrow-class`
  (parked) and `a-long-solid-arrow-from-a-chains-base-bends-the-chain`.
  The same PR renames the viewer's `tree` module to `nodes`, `TreeRow`
  to `NodeRow`, `tree_rows` to `node_rows` and `tests/tree_badges.rs` to
  `tests/node_badges.rs`: a branch that merges main past it re-spells
  its own new uses.
**04:44Z. Where the six out stand.** Read, nothing to change:
9873 at f7e4d2b771 (the coincidence door reads its replay only through
checked reads, and both of its callers take the parts the run read), 9837 at
0ddc53053c (gate green on 333289a3e6; its lane still owes the new body), and
9810's two merges at dbb9315d0f (what moves with the copy is offered nothing,
one rule for the click, the hover and the corners asked for). 9782 was green
and met 9153 on landing: one function says what an open tool holds, 9782's,
and it now has to count the boolean tool that waits behind the placement
editor; its lane does that merge. Order: 9816 before 9783, whose lane has
rehearsed it. 9783 waits on its reviewer's neighbour cases of
`group::held_together`. New rows: `a-failure-callout-jumps-as-the-view-moves`
(P2, with 9837) and `a-mate-implication-row-reds-at-the-1e-12-tolerance`
(P2, with 9810; red at the nightly's 1e-12 row).

**04:45Z. 9818's camera sweep is saved**: `ux/spaces-said-reviewer-sweep`
at e4cda7b5a7 (never merges); how to run it and move it to a new head is in
the comment above it in `captions.rs`. It prints counts and passes whatever
they are. 9818 itself is still stopped and waits for the user.

**04:47Z. 9887: the six rulings are built (f7c304411e), read, and
with the reviewer who found them.** A seventh, and a correction of mine: I had
said the close is answered in eframe's `logic` and nowhere else, which leaves
out an edit arriving in the same frame as the close. The rule is that a close
is judged on what stands once the frame's input is taken, so the same answer is
given again after the frame's operations; `logic` alone serves a hidden window.
Main is merged into it once, after 9782.

**04:52Z. 9818 carries on: the user said yes in chat.** Its lane has
the 03:08Z rulings unchanged (a body's bottom read from the drawn triangles; one
place for a caption) and takes main for its last merge, which merges without
textual conflicts. `captions.rs` goes to its reviewer's sweep before the gate.
Messages to lanes go with priority `next`; `now` is only to stop one.

**04:57Z. 9887's change read by its reviewer** (`reviews/9887-delta.md`
on `ux/briefs`): one MAJOR, and it was a ruling of mine. "What opens after yes
is what was read" is wrong for a file on disk: with the document's own file
chosen, Save under the question lands and yes then opens the copy from before
it. The rule is now that what opens is what the file holds when it opens; the
read before asking only makes sure that it does open. I also took back that a
write between the question and yes is accepted: yes looks again, and asks again
only where a loss has appeared that the question did not name. A change counts
as kept only where its state can be read, not its node alone. New row, from
winit's source and not run: `quit-on-a-mac-may-close-the-window-without-asking`
(P1; it needs a Mac). 9818's lane is building again.

**05:03Z. 9818's caption fixes are in (f1ab8f8205), read, and with
their reviewer** for the camera sweep and one judgement: its hollow row looks
across the caption's whole width now, and by the old reading, straight up from
the middle, 3 of 34 captions still count as wrong. The lane goes on to main,
the body and one gate meanwhile.

**05:05Z. 9783 holds main with 9153, read (0c556ca98,
bf19dfccb).** Both had a check that a creation once per member lands; 9153's
`DocSession::landing` stays and asks the saved document's check too. The lane
found that `Doc::bit_eq` does not read the product slot, so every row that
says "one undo puts it back" with it says nothing about the product. Its row
goes to DOCTAIL, whose ground `doc.rs` is; 9783's own rows compare the product
as well and pass. Still waits for 9816 (in its full checks) and the reviewer's
neighbours.

**05:12Z. A red on main that was this track's, fixed (PR 9901,
c044a20810).** PR 9796 exported `boundary_corners` and `BoundaryEdge` from
`pncad::select` without the binding census's entries, and I landed it on a
local run that had not run that census; 9873's lane met it. Both are listed,
the Python door is a PYDOOR row, and my two pre-landing checks run the census
now (20 s, no build). Of the open branches, 9818 has three unlisted names of
its own and is told; 9810 had listed main's two already, and main took its
words.

**05:17Z. PR 9837 lands: every callout's size is read before
anything is placed.** The same failures, window and view draw the same
picture; the callouts take at most a third of it, those with a point on the
model first; the line for the rest has one row in the top right corner. It
closes `a-callout-never-drawn-is-placed-at-a-guess` and
`which-failures-get-a-callout-depends-on-the-window-you-came-from`. A hundred
failures cost 9 to 14 ms a frame where main takes up to 41. A hundred that all
have a point on the model, seconds a frame on main at 1600 by 1000, are being
measured on its head; a row follows if they are still slow.

- 2026-12-23 — (survey session, on request in chat) `extrude-on-a-face-makes-a-separate-body` went P1 and lost its design question: separate bodies are the design, and the row is now about making the join seamless.
**05:33Z. 9837 is in; two reviews adjudicated.** A hundred failures
that all have a point on the model, seconds a frame on main at 1600 by 1000 in
the review's scene, take 16 ms with 9837, so no row is owed.
**9783's neighbours:** no MAJOR, three should-fixes, all taken. A version of a
body clicked takes the place of the version the group lists; the door asks
"which one" only where the answers differ; a mate says nothing only where one
side has nothing left outside the body that took both (my own wording had made
a cut of the originals take two mated fillets apart).
**9818:** a body over a caption's end alone does not make the caption its own;
and a MAJOR, dense bodies over a caption cost 34 to 238 ms a frame at 100
copies against a bar of 2, because every other face is read before the
caption's own. The lane reads its own first, then only what can decide it, and
looks at what one projection costs; the reviewer times it again.
**9782's merge of 9153 read** (195db0706a): one rule says what each way out of
a tool loses (`tools::Way`), the waiting boolean tool among it. Nothing to
change; its rows are running.
**05:17Z. PR 9837 lands: every callout's size is read before
anything is placed.** The same failures, window and view draw the same
picture; the callouts take at most a third of it, those with a point on the
model first; the line for the rest has one row in the top right corner. It
closes `a-callout-never-drawn-is-placed-at-a-guess` and
`which-failures-get-a-callout-depends-on-the-window-you-came-from`. A hundred
failures cost 9 to 14 ms a frame where main takes up to 41. A hundred that all
have a point on the model, seconds a frame on main at 1600 by 1000, are being
measured on its head; a row follows if they are still slow.

**06:00Z. 9810 is in; three more stand on it, landing in order.**
9782 (two rows' words corrected by its lane), 9873 and 9816 are each merged
onto the one before, with no conflict beyond 9782's one, so that the lanes of
9783, 9818 and 9887 merge main once and now rather than wait for it. The fast
suite of viewer, editor-core and pncad runs once over 9782 and 9873 together.
**Read, nothing to change:** 9887's rulings built (831b5fe1ec), 9818's two
fixes (030a594e84), 9783's three (e701d64bdd). 9783 keeps 56 lines where I had
allowed 40 for one version of a body in a group: the alternative was a refusal
that sends a person to take the old version out by hand.

**05:34Z. 9810's landing.** Main with 9153, 9901 and 9837 merged in.
One conflict, the binding census: both it and 9901 listed main's two missing
names, so main's family stays, beside its own for `entity_pose`, and its
duplicate row in `work/pydoor/` goes. Closes
`a-coaxial-mate-has-no-visible-path`; the kind buttons say their joints in
words, with no picture.

**06:21Z. 9782 lands: the Properties pane edits one thing.** The open
tool, or, with none open, what is selected; what a tool holds is dropped only
after its way out has said so. Two merges after its own gate: 9153's waiting
boolean tool, and 9837's measured callouts. Checked with 9873 on top as one
tree: 5925 of 5927 rows of viewer, editor-core and pncad, slow ones of its own
ground included. The two reds are main's, the coaxial walls that do not glue
(`a_bushing_stacked_on_its_own_axis_glues_its_walls`,
`two_copies_on_one_axis_glue_their_walls_on_one_axis`).

**06:22Z. 9782 is merged (44734cfc2a) and 9873 lands behind it.** The
coincidence door replays only the operations its rows read: a landing that
asked it took 6 to 7 s on a mirrored block with a fillet, a chamfer and a
shell beside it, and takes 0.3 to 0.5 s. Its own whole gate was green on
c7117714b6 and the tree of both on the run above.

**07:05Z. 9816 lands: the connectedness check counts what the document
says is separate.** A plate less a fused row of pins lights nothing; a body
that comes out in more pieces than its inputs state is a caution at the
operation that did it, beside a button that asserts the count. It closes
`a-row-of-holes-lights-the-checks` (Ev's P1).

- Its lane's whole gate was green on 3dec8ce9fd but for main's reds and one
  Python row's old words, fixed. On the tree with 9782 and 9873 I ran the fast
  suite of viewer, editor-core and pncad and the slow rows of what it edits.
  One red: its own row pressed "Commit boolean", and since 9153 that button
  names where the pattern goes. The row presses the button by its name now.
- main's rewrites of CHECKS.md and LONGTERM-IDEAS.md were merged by taking
  main's page and writing this PR's rule in its style. No rule changed.
- **Friction:** four slow editor-core rows took 8 to 21 minutes each in that
  run, because my build folder compiles the libraries at opt level 0. The
  hosted settings (1) are two to five times faster on them.

**07:22Z. 9887 lands: unsaved work is not lost without asking.** Every
door that takes the document away asks first where something would be lost.
Closes `an-open-or-a-new-document-replaces-unsaved-work-without-asking` (P1).
Quit from the macOS menu stays open, since nobody here has a Mac. Checked as
one tree with 9818 and 9783 on top.

- Main's viewer README was rewritten by PR 9954 an hour before. All three
  PRs take main's page and carry their rules in its style; no rule changed.

**07:23Z. 9818 lands: a body says which space it stands in.** In the
Properties, in the picture's captions, and in the name of a copy ("the copy
of HollowTube 2", where it was "Place"). Closes
`nothing-says-which-space-a-body-stands-in` (P1). The captions' cost at a
hundred dense bodies in one place is over the bar I set, 25 ms against 2; it
is a contrived scene, so I filed it
(`a-caption-reads-every-triangle-of-dense-bodies-near-it`) and did not hold
the PR for it.

**07:42Z. 9783 lands, the last P0: two bodies mated together go into the
world together.** One press, one undo, and every mate keeps its partner. A
button beside a fault is drawn only where one press clears it. With 9818 it
closes `where-a-copy-stands-and-how-to-reach-the-world-is-unseen`, Ev's
session of 2026-12-18.

- **How the three were checked**, on one tree with 9816 under them: 6055 rows
  of viewer, editor-core and pncad, the slow rows of every viewer test file
  that they edit among them. Three were red, all the same seam: this PR's rows
  looked for "Place" where 9818 now says "the copy of Extrude". Fixed, and the
  428 rows round them pass on the final tree.
- A second PR of the day whose rows read a button by its old words (9816's was
  the first). A row that needs a name should ask `tree::name_of` for it.
- **Next:** `extrude-on-a-face-makes-a-separate-body` came to P1 from a survey
  session: seed the tools from the selection, and select what a commit makes.

**07:56Z. Five lanes out.** The P1, `extrude-on-a-face-makes-a-separate-body`,
with two small rows beside it (`ux/open-on-the-selection`), and four batches
of small rows whose ground this sitting knows: `ux/number-fields`,
`ux/foot-captions`, `ux/said-at-the-button` and `ux/mate-implies-tight`. The
last also takes GREEN's display budget row, which has been red in every
viewer run since 12-17. Briefs are on `ux/briefs`.

- **The nightly on d35fffba5b** (run 51255719130, before today's landings):
  this program's reds in it are the display budget row and rustdoc over the
  viewer's app half, now seven links and one dead method. Both are with the
  lanes above. Its other reds are the kernel's.

**09:10Z. 9987 lands: the display budget table reads what the mesher answers
now.** GREEN's row, taken by `ux/mate-implies-tight`. The nightly and every
viewer PR had been red on it since 12-16. The cause is PR 9335, whose rule Ev
approved, and the new answers are right. What it costs a die (up to 1.27
times the triangles) is filed on TESSLANE. The lane ran the file's 12 tests;
after that only comments changed, so I did not wait for the queued gate.

- **Merged since the last entry**: 9991, which puts 21 of 9816's tests in the
  slow set. One read over 1 s and could have turned any PR's gate red. Its
  lane timed them after the merge, since its first timing read a wrong path.
- **In review**: 9981, 9989, 9994 (the P1) and 9997. 9989's reviewer found a
  fault on main that deletes a body: a second press on the product door that
  lands on the frame which first draws the line above it is heard by
  **Delete**. It is with 9997, which had found the cause: egui names a widget
  by how many came before it.

**09:42Z. 9981 lands: whether a mate is held, or follows from another, is
decided off the poses.** An Opus review found no wrong yes and no wrong no in
over 100,000 cases. What it did find: no test told a turn's held point apart
(two plates with a mate on each of two holes, where a wrong yes would offer to
drop a mate that is needed), so its row is taken; and lint was red, which I
had missed, since the gate stops at its first red step.

- **Found by it**: two viewer rows are red at 1e-12, on main too, since 9796.
  Filed P2. The nightly of 12-23 is the first to run them.
- **A class**: a row that judges a yes, no or can't-tell against a fixed
  length is wrong at one of the three tolerances. Measure it in bands.
- **9994's review (the P1)**: no MAJOR. `Pick X too` offered bodies that are
  not drawn: one whose copy went into a union, one that was cut away. I ruled
  one rule for them all: offer what the picture draws, or nothing. A frame
  that ends on a hold block was 3 px taller, in 9997 as in 9994.
- **9997 found more of the Delete fault**: `Take out of the product` stood
  where `Add to the product` had, and took its name, so a fast second press
  took the body straight out again. A button that loses something now has an id
  of its own.
- **Friction**: the account's limit on open sessions refused a reviewer for
  nine minutes. I archive a reviewer once its report is saved, which made room.

**10:20Z. 9989 lands: a button that puts a body into the world says so, and
what is asked for is shown.** The product button names the bodies that its
press places and no others. The placement panel says each thing once. Whatever
a person asks for comes in front of the **View** tab: a tool, a new node, and
(added at landing) the field that a failure's button opens.

- **How it was checked**: one full review, whose three should-fix items are in;
  I read the delta. Here, on the merge with main, the whole fast viewer suite
  and the slow rows of the files it edits: 2498 pass. Clippy, wasm32, the gates
  and the census are clean.
- **The generated test found what a review and I had not**, twice: a label that
  said "place" of a body the list already held. A sentence about what a press
  writes is worth checking both ways against the write.
- **9997's review**: a new leg was rounded at its end and not in its length, so
  an outline off the grid came out skewed, by up to 3 degrees. And a quarter of
  the shortest edge is a fillet's share and no wall: it is a tenth now. The
  reviewer also found that a press lands its number on the release, so the
  button acted on the document from before it.
- **In flight**: 9997's and 9994's fixes, and 10006 in review.

**11:02Z. 9997 and 10031 land: numbers behave, and a fast second press no
longer deletes a body.** A drag moves a value by a share of itself and lands
on round numbers. Undo is live wherever it would do something. A press on a
button under a field lands the number and does what the button says. New
sizes are read off what is there. 10031 is two tests that asked more of a
tolerance of 1e-12 than it can tell.

- **How it was checked**: one full review and a second look at the P1's fix. I
  read both deltas. On the merge with main, the lane ran the whole fast viewer
  suite (2395) and its slow rows, with clippy and the gates. My own run over
  the merge before main's rename of `tree` to `nodes` had 2549 of 2551 pass;
  the two red looked for the product button's old words, and pass now.
- **Two runs of one merge**: I took over the landing while the lane was
  merging, and our messages crossed twice, so both of us ran the suite. A
  message that takes work back from a lane should wait for its answer.
- **10006's review**: moving the words "showing A in place of B" under the
  body made them vanish in everyday views, where main always said them. Ruled:
  a stand-in is always said in the picture, under its body or else in the
  corner line that holds the failures with no place.
- **9994**: its review's fixes are in and read; it lands next.
- **The nightly begun at 05:23Z**: in the shards that have finished, the
  viewer's reds are the display budget table (fixed by 9987) and one of
  10031's two rows.

**11:23Z. 9994 lands: a tool opens on what is selected, and a commit shows what
it made.** After `Extrude`, joining a boss to its plate is
`Boolean tool…`, `Pick Extrude 1 too`, `Commit boolean`, with nothing
picked again, and the union's box comes into the graph strip. That was the
last P1 that this sitting could dispatch. What is left at P1 needs a Mac
(`quit-on-a-mac-may-close-the-window-without-asking`) or waits on the sketch
program (`the-revolve-axis-is-not-drawn`).

- **How it was checked**: one full review, whose findings are in, and I read
  the delta. On the merge with 9997: the whole fast viewer suite and the
  driven rows of the four files it touches, 2479 run and one red, which
  clicked a box in the strip that is now out of view after the strip follows
  the new node. It presses `Fit` first, as others do, and its file is green.
  Clippy, wasm32 clippy, the gates and the census are clean.
- **Two mechanisms became one.** 9994 let a removing button give up the
  keyboard, and 9997 gave it an id of its own. The second does both, so the
  four buttons that both had touched keep only that.
- **Two rows closed because their question was answered**: 9782 made an open
  tool the only thing in the pane, so a form no longer pushes rows down
  (`a-repick-form-opens-at-the-panes-top`,
  `edit-placement-opens-its-form-out-of-view`).
- **The nightly begun at 05:23Z**, now finished: the viewer's only reds are
  the display budget table (fixed by 9987) and two `one_mate` rows at 1e-12
  (fixed by 10031).
- **Dispatched** to the two lanes that know the code: the toolbar menus by
  keyboard with the driver's disabled controls (`ux/keyboard-menu`), and a
  typed zero read as computed with the path rows' verb menu
  (`ux/typed-zero`). Both are easy rows, and I read them myself.

**11:27Z. The closing drives are out.** The plan's exit check asks for a fresh
drive of the first parts, so three people-like drives run side by side, by the
brief `briefs/explore-3.md` on `ux/briefs`. They make parts from the screen
alone and read the source only afterwards. Their rows are taken in from their
branches.

- `ux/drive-first-parts` (session_013mPGJ5dNgiQK8e7Hj3ycm8): plate, boss,
  variable, knob.
- `ux/drive-assembly` (session_013mPGJ6Kb8nVspDe8YMDRKp): bracket and pin, a
  part used in another document, a row of holes, a mirrored half.
- `ux/drive-mistakes` (session_013mPGJ3JRcWw8nqzCFsD1zZ): shell, loft, path
  profile, tilted plane, a requirement, keyboard alone, a small window.

A finding as bad as what the program was opened for is dispatched in this
sitting. The rest goes to the next one.

**12:13Z. Two of the three closing drives are in, and they do not read clean.**
The old findings did not come back on the parts they drove. What they found
instead is on the slate, 23 new rows and evidence on 10. Two pairs were the
same finding met twice, and are one row each.

- **A P0 for the shell program**: a box rounded along its bottom edges cannot
  be shelled open at the top
  (`work/shell/a-box-with-rounded-bottom-edges-cannot-be-shelled-open.md`).
  Two P1s went to `encl` and `clear`.
- **P1s here, all dispatched**: a variable made from a number field is not
  joined to it (`ux/variable-offer`); nothing shows how to add a path's next
  step (`ux/path-steps`); a broken requirement is seen only on its own row
  (`ux/requirement-broken`); a distance or gap requirement has no field for its
  bound (`ux/requirement-bound`); an unfinished outline is lost to one click
  on empty space (`a-door-refused-draft-has-three-stale-behaviours`, raised
  from P3). The last changes a sentence that Ev approved with PR 9782, so two
  designers weigh it first.
- **Easy P2s and P3s, dispatched in the same bundles** or in
  `ux/undo-keys` and `ux/small-ends`.
- **Left for the next sitting**: `a-plane-at-an-angle-to-a-face-has-no-visible-way`
  (a design question), `two-blends-too-big-for-a-face-are-told-to-be-made-one-after-another`.
- **Decided for `a-broken-requirement-is-seen-only-on-its-own-row`**: it is
  counted in the `checks:` badge, first and by name, and not in a badge of its
  own. The row has the reason.

**12:29Z. The assembly drive is in, and the unfinished outline is with Ev.**

- **All three closing drives have reported.** The assembly drive made its four
  parts and filed nine rows. Two are P1: a new mate opens in the sense that
  contradicts the mate before it (`ux/mate-sense`, with the placement
  editor's small ends), and an assembly opened after its part changed says
  nothing (`ux/part-version`, with how a face of an added part is said). It
  added evidence to rows of `msolve`, `atrest`, `chrome` and `doors`, and
  changed no band there.
- **The outline**: `[ev]` PR 10075 asks whether the document should hold an
  outline that is not finished yet. Two designers came to the same answer and
  the same runner-up on their own, so no round was run. The row is parked on
  the PR.
- **A gap in the drives**: the first-parts drive did not try a hole through
  the rounded plate with its boss joined on, because the background check
  takes 14 to 15 s after each edit there. That is
  `work/coincide/the-wasm-viewer-runs-the-door-inside-the-landing-pump`,
  which now has the measurement.

**12:33Z. The recipe graph opens at a size that can be read** (PR 10059, my own
work and my own read: a layout constant and a camera fit, with the pictures
looked at). The strip has a steady 0.28 of the side panel, and never zooms out
by itself past the size at which a name reads; **Fit** shows all of it. Two
notes for whoever moves it again:

- 0.35 pushed a twelve-row outline's verdict off a 1280×800 window. Six tests
  had measured the old strip's height or a box's place in it, and now look the
  box up by its label (`box_in_strip`, `crates/viewer/tests/common/mod.rs`).
- What the pane fits by itself has to be one kind of fit. For a while the
  "Around the selection" toggle fitted the whole graph and the next selection
  fitted readably, and boxes moved under a resting pointer.

**12:34Z. A zero is a number to the profile editor** (PR 10058; my own read of the
diff, since each change is one predicate asked where a hand-written one stood).
A constant `0` that a document held was taken for an expression, so a dragged
zero snapped back unsaid, and a side with one could not be re-aimed.
`Formula::literal_or_zero` is the one question now, for four callers.

`a-verb-picked-on-a-new-path-row-may-not-take` was the script's doing: it
clicked an entry that was greyed out. A person sees that it is greyed. The
driver says so once `ux/keyboard-menu` lands.

**12:52Z. A stand-in is always said on the picture** (PR 10006). A body drawn
because the operation that reads it failed has its caption under it, clear of
the failure callouts. Where there is no such place, a line in the top right
corner says it. One review found that the first version could leave a failed
union looking like one that worked, so the line is its answer; I read the
round after the review myself. The report is `reviews/10006.md` on
`ux/briefs`.

- Every operation that failed over the body is named, not the first alone.
- A failure callout near that corner stands about 55 points lower while the
  picture has a stand-in, whether the line is drawn or not, so that nothing
  moves when it comes or goes.
- New rows: `a-failure-callout-is-drawn-over-the-axes-and-the-scale-bar`,
  `split-and-mirror-do-not-draw-the-plane-they-take`.

**13:19Z. The menus by keyboard, and a driver that refuses a greyed control**
(PR 10089; my own read of the diff: every menu goes through one door, and a
test over the source holds that). `Tab` reaches a menu's first entry,
`Enter` on it closes the menu, and taking a tool's offer from the keyboard
puts the keyboard on the commit.

- The script driver's `click` now fails on a greyed control, and says why it
  is greyed. Three tests had pressed one unnoticed. One of them undid with
  Ctrl+Z, which the app did not have, so that arm had tested nothing.
- A menu inside a menu still has the empty stop
  (`a-menu-in-a-menu-has-an-empty-tab-stop`).
- The hand to the commit has no test of its own for a pattern's member, nor
  for a split's half outside the Boolean tool. They use the same door.

**13:23Z. Tiers for the bundles from the closing drives.** Each of these has one
full review, since each changes what a press or a typed text does, and a read
of the diff alone would not show a lost text or a stray press: PR 10080 (a
path's next step), 10087 (the keys), 10088 (a requirement's bound, which also
reaches the document model), 10092 (a variable from a field), 10093 (mating
added parts), 10094 (a broken requirement).

- PR 10080's review found no major problem and is answered. A verb changed on
  an arc kept its centre and its end and turned the other way, so the rule for
  what two verbs share now has to hold the side as well.
- **A broken requirement makes the `checks:` badge loud** (PR 10094). Ev asked
  on 2026-12-10 that most checks be visible at a glance and not loudly, and no
  finding is loud still. A requirement is something the author asked for, so a
  part that does not have it is told as a failure is. The other choice was a
  quiet count. Ev is told, and the change back is one tone.
**14:10Z. A path's next step is one press** (PR 10080, one full review, and my own
read of the round after it). Landed on a full local run of the viewer's suite
merged with main. The report is `reviews/10080.md` on `ux/briefs`.

- **The rule for a button that loses something** now covers the pointer that
  was there first. Such a button waits until the pointer has left it and come
  back, whether the button arrived or what covered it closed. The review
  found that a menu closing under a hand that moves a little let the press
  through.
- **What two verbs share has one home** (`Shared`, `crates/viewer/src/sketch.rs`).
  The first version kept the numbers and lost the way an arc turns, since a
  second rule knew about sides.
- **The end that is kept is where the step ended**, since the next row starts
  there. So `arc, fillet corner, arc` made a line keeps its second arc's end.
- An end that is kept can be one the new verb refuses. The row then says so,
  with the typed numbers still in it.

**14:46Z. Mating two added parts** (PR 10093, one full review, and my own read of
the round after it). Landed on a full local run of the viewer's suite merged
with main. The report is `reviews/10093.md` on `ux/briefs`.

- **One answer to "did the editor take this pick"**, and it is the tool's own.
  The first version asked again by what was selected, so closing the editor
  left another part selected whenever the copy had been reached by its face,
  with **Delete** beside it.
- **A sense is named only after it was asked and agrees.** Turning a frame over
  is a turn about its own x, so it says nothing of a direction along x.
- **A space's number is a position**, so it can change when another space goes.
- A layout saved before today marks no frame as an insert's, so its frames count
  as a person's and are still said.
- New row: `a-placement-drag-is-not-drawn-until-it-is-let-go`.
- 2026-12-23, from ONEROUND: the red you reported on PR 9907 (the browser build's clippy, `lever` and `ends` in `crates/topo/src/props.rs`) is fixed by the PR that brings this note: `SignReading::Exact` holds the volume alone and `ends` is gone. Your command runs clean on it. The row is closed, so nothing needs adding to it.

**15:39Z. A test over the limit on main, from PR 10093.** The gate's time check read
`one_mate::rv_the_sense_named_is_one_that_agrees` at 2.36 s against 1.0 s, on
every PR that runs the viewer's tests. It is in the slow set now. **Class:** a
landing on a local run never has its new tests' hosted times read, since that
check is a step of the hosted run alone. From now on I read the local times of a
landing's new tests too, at about a sixth of what they cost here.

**16:08Z. A broken requirement is said without being selected** (PR 10094, one
full review). Landed on a full local run of the viewer, editor-core and pncad
suites, merged with main and with PRs 10087 and 10088. The report is
`reviews/10094.md` on `ux/briefs`.

- **The badge is red for a broken requirement, and for that alone.** Ev asked on
  2026-12-10 for checks that are "not loudly" said, of findings, and those stay
  quiet. A requirement is what a person asked for, so a broken one is loud. To
  turn it back is one tone in `frame::checks_badge`.
- **Class:** an `_ => None` over a family of values hid a broken requirement
  from three surfaces. Each match over a verdict now names its arms.
- New rows: `a-part-with-a-broken-requirement-says-nothing-where-it-is-used`,
  `a-clearance-between-two-bodies-names-the-faces-beside-the-gap`,
  `a-failure-put-away-comes-back-over-a-rename`.

**16:09Z. A requirement's bound is typed on its row** (PR 10088, one full
review). Landed on the same local run as PR 10094. The report is
`reviews/10088.md` on `ux/briefs`.

- **A new requirement opens at zero, with its bound's field selected.** I had
  ruled that it open on the measured value, and took that back: zero holds for
  any real gap, and only a gap read through material is broken by it, which is
  true of it.
- **Class:** refused text was kept at one slot's field and dropped at every other
  one. Text of the wrong kind now stays wherever a value is typed, with the
  reason under it (`Refusal::keeps_text`).
- New rows: `a-tools-other-choices-say-nothing-of-themselves`,
  `a-count-field-cuts-the-fraction-off-what-is-typed`,
  `a-gap-or-distance-is-offered-on-faces-that-are-not-parallel`,
  `a-gap-through-material-does-not-point-at-a-distance`.

**16:15Z. The document will hold an outline that is not finished** (Ev,
PR 10075). Fifty presses of a knob's outline were lost to one click on empty
space, because the outline was held beside the document until it closed. Each
step of it will be an ordinary edit: saved, undone and redone.

- **Ev's one question was whether steps out of order would still type check
  when they are loaded.** They do, since the steps as written and the finished
  outline are two types already, and only evaluation makes the second from the
  first. The profile page now says so.
- **The price that Ev took**: while the outline of a finished part is reworked,
  the part's solid is off the screen until the outline closes again.
- The build is `ux/outline-held`: the doors and evaluation first, and the
  profile editor once the three branches that are in `drafts.rs` have landed.

**17:07Z. Two more lanes, while the outline lane works.** No P0 or P1 row is
left to dispatch, but the sitting has `ux/outline-held` to wait for, so the
easy rows that this sitting knows best go out now: `ux/planes-drawn` (the plane
that split and mirror take, a plane's circle on its own outline, callouts over
the axes) and `ux/narrow-window` (what a narrow window cuts, a file dropped on
the window, the unit picker's `mixed`). One full review each, since both are
judged by what a person sees. Also out, with one full review each:
`ux/measure-faces` and `ux/frame-cost`.

**17:36Z. The keys, and the subtraction's click** (PR 10087, one full review and
a narrow second look). Landed on a full local run of the viewer's suite merged
with main. The reports are `reviews/10087.md` on `ux/briefs`.

- **One queue for everything a person did.** The first version read keys, typing
  and clicks by three paths, so a slow frame could do them out of order and
  lose typed text. A second look was worth its cost here, since the queue is
  what every later reader of input stands on.
- **A click that waited behind a key is dropped, and said**, where what it was
  aimed at has changed, and never lands on something else.
- **Eight of nine mechanisms broken one at a time turned no test red** in the
  first version. Now each is held by a test, or gone.
- The second look found four small faults more, each with a test that was red:
  all fixed (`reviews/10087-second.md`).
- New rows: `a-save-that-worked-says-nothing`,
  `what-is-refused-in-a-drag-is-said-until-the-next-move`,
  `which-keys-were-never-pressed-in-a-real-browser`.

**17:36Z. The keyboard at a value field, and the re-pick tool** (PR 10098, one
full review, and my own read of the rounds after it). Landed on the same local
run as PRs 10087 and 10092. The report is `reviews/10098.md` on `ux/briefs`.

- **One record of the text field with the keyboard**, and one answer to whether
  a person has typed in it (`widgets::typing`). Undo, Escape, a value field
  and Tab each had their own, and they disagreed about an input method's empty
  report and about a modifier pressed alone.
- **Class:** what a tool holds of the document was copied as it opened and
  compared with later, so an Undo under it made it say something false. The
  re-pick tool asks the document each time now.
- **Class:** a lane that ran only its own new tests did not see an existing
  guard go red. A lane runs the whole suite of each crate that it touches.
- New rows: `a-pattern-members-edges-cannot-be-re-picked-since-the-old-index-is-left-unread`,
  `a-sweeps-path-cannot-be-re-picked`,
  `an-edge-a-blend-tool-lets-go-of-stays-lit-as-the-selection`,
  `a-profiles-outline-covers-the-held-edges-it-lies-on`,
  `a-refusal-calls-a-lofts-height-section-2-slide`.

**17:36Z. A variable made from a field's text is joined to it** (PR 10092, one
full review, and my own read of the rounds after it). Landed on the same local
run as PRs 10087 and 10098. The report is `reviews/10092.md` on `ux/briefs`.

- **Which refused text stays is one rule** (`Refusal::keeps_text`), and one door
  holds it (`Drafts::hold`), for a slot's field and a variable's row.
- **Class:** an offer remembered its field by position (an index in the draft, a
  slot with no placement), so it could enter the text on another row, another
  copy, or a node made since. An offer names its field by identity, and asks
  whether the text still stands there.
- **A value that is not known was taken as 0 or 1**, so a name typed over a
  pattern's count left one copy. The form now says what the variable starts at,
  and why.
- New rows: `a-kernel-refusal-writes-glyphs-the-viewer-cannot-draw`,
  `a-placement-values-refused-text-goes-unsaid-with-its-row`.

**18:02Z. Three PRs landed as one tree, and three reviews are out.** PRs 10087,
10098 and 10092 changed the same six files, so they were merged with one another
first, tested once, and landed as three fast-forwards of docs over that tree.

- **Class:** git called the merge of the last two clean, and it did not compile:
  one took away a field that the other had begun to read. A merge is compiled
  before it is pushed, conflict or none.
- **Class:** the local gate had left out rustdoc, and a broken link stood on
  main for some hours because of it (PR 10094's, fixed with this landing). The local
  gate runs it now.
- In review, one full review each: PR 10145 (`ux/measure-faces`), PR 10158
  (`ux/planes-drawn`), and the kernel half of PR 10160 (`ux/outline-held`),
  whose reviewer reads the profile editor too once it is built. Still being
  built: `ux/part-version`'s fixes, `ux/frame-cost`, `ux/narrow-window`.

**20:18Z. A measure of two faces is offered where it would answer** (PR 10145, one
full review, and my own read of its fixes). Landed on the same local run as PR
10158. The report is `reviews/10145.md` on `ux/briefs`.

- **The tool asks the kernel's own measure, before there is a node**
  (`entity_measure`), so what is greyed and what would fail cannot part.
- **Class:** one pair of faces was made twice, by the tool and by the pane that
  shows the number, and the two had drifted: a pattern's copy was noted in one
  and not in the other. Both make it by `combine::face_pair` now.
- **Class:** a sentence claimed more than its test asked ("through material",
  where the test was which way the two faces look). A sentence says what was
  asked, or the test asks more.
- New rows: `a-count-in-a-form-cuts-its-fraction`,
  `the-profile-editors-arc-menus-say-nothing-of-their-choices`.

**20:18Z. Split and mirror draw the plane they take** (PR 10158, one full review,
and my own read of its fixes). Landed on the same local run as PR 10145. The
report is `reviews/10158.md` on `ux/briefs`.

- **Drawn is what the commit takes**: each plane drawn over the review's
  bodies, copies and mirrors was compared with the one that landed.
- **My brief was wrong on one point**: it asked that a plane the picture is
  behind on is not drawn. The body on screen is as far behind, so the plane went
  out and came back at every step of a drag. The two are read off one landed run
  now, and are drawn together.
- **Class:** a mark asked where a body is and not where the picture draws it, so
  a body drawn only as its copy got no plane.
- New rows: `a-failure-callout-is-drawn-over-a-profiles-step-numbers`,
  `a-committed-split-or-mirror-does-not-show-its-plane`,
  `a-re-picked-plane-is-not-drawn`.

**20:51Z. A test ran out of stack on CI and nowhere else** (filed as
`a-coincidence-proof-takes-two-megabytes-of-stack`, P1, lane `ux/stack-room`).

- One hosted job gives a test thread 2 MiB. The others, and every lane, set 8, so
  no local run could show it.
- PR 10158's second hosted run was red for two reasons, and the report named
  the known one (main's slow-set line). **A red with a known reason is still read
  to the end of its log**: the other was the kernel's, and may be able to end the
  browser page.

**21:37Z. A narrow window cuts no button, and a dropped file opens** (PR 10166, one
full review and a narrow second look, both on `ux/briefs`: `reviews/10166.md`,
`reviews/10166-second.md`).

- **One place says what does not fit in a row** (`widgets::place`), where six
  rules had each decided for themselves, and what is asked for is what is drawn.
- **Class:** the first test held a written list of what to look at, and passed
  over four rows that it did not name. The test walks what egui would press now,
  in every tool and every node's form, and what it does not reach is in the
  README. The second look found two more in a state that the walk had not
  opened: a walk says which states it reaches, as a list does.
- **An open number keeps its seat.** A second press on a number wrote the number
  beside it, on main too, because the row wrapped anew between the two.

**21:41Z. Four more lanes, on the small rows.** The P1 rows that can be dispatched
are all in flight, so the rows that this sitting's context makes cheap go out
beside them: `ux/easy-said`
(eight), `ux/easy-picks` (six), `ux/combine-offers` (three) and
`ux/blend-size` (three). A single review each: what they change is words, marks
and offers, except the re-pick of a pattern member's edges, whose claim is
falsified in full.

## 2026-12-23 22:40Z — a person's two reports: false warnings, and a sphere that is hard to make

- **"Why is this getting unproven coincidence warnings?"** They are false. A flat cut across a rounded edge records its own crossing as a coincidence. Filed on heldrecords as `a-flat-cut-across-a-curved-edge-warns-of-a-coincidence-it-made` (P1), and worked here on `ux/crossing-read-back`. A rectangle's straight edges do not get it.
- **"You can't select the axis by just clicking the straight part of the semicircle."** This is `the-revolve-axis-is-not-drawn`, parked behind three large SELFREF units that its kernel half turns out not to need. U7 is worked now, on `ux/axis-line`; the viewer's pick follows on its types.
- Filed `making-a-sphere-takes-a-half-disc-and-an-axis-typed-by-hand` (P2, design) for what is left once the axis can be picked.

**23:20Z. A document keeps what is derived from it** (PR 10171, one full review, and
my own read of its fixes). The report is `reviews/10171.md` on `ux/briefs`.

- **`Doc`'s nodes, variables and names are written only through `nodes_mut`,
  `vars_mut` and `var_names_mut`** (`editor-core/src/kept.rs`), each of which
  drops the kept tables first, so no table can be stale. That binds everyone who
  writes a door in `editor-core`: doctail's log says it too.
- **My brief asked for a count of the steps that a frame makes, and got one built
  into a product type**, against `[simple.checks]`. What is counted now is each
  derivation, by one line where it starts. A brief that asks for a measurement
  says that nothing is added to the code for it.
- **Class:** a guard named what it watched and missed two kinds of the same walk,
  a family's members among them: they were bound anew for each member at each
  read.

**23:47Z. Placing a source whose body was deleted refuses** (PR 10194, one full
review, and my own read of its fixes).

- **Class: a check put on every operand that is written refuses edits that do not
  touch the dead one.** The first head refused in the check that all operand reads
  share, and so refused to add a member to a union that already held such a
  source, or to delete another member of it. A delete can leave a dead read
  standing, so a door asks only about what it is given now, and evaluation refuses
  the rest.
- Filed from the second review of PR 10107: `naming-one-unnamed-space-walks-every-other`
  (P1, worked now on `ux/space-names`), and evidence on refs'
  `a-part-name-in-the-host-is-spelled-in-the-parts-ids`, raised to P1: a delete in
  the host breaks a fillet on a copy. It is worked here, after PR 10107 lands.
- `ux/axis-line` migrates nothing at load. My brief had asked it to, against
  DESIGN's Band 4.

**23:50Z. The P0 from Ev is dispatched**, `an-expensive-operation-makes-unrelated-actions-slow`,
on `ux/unrelated-edits`. It is measured first, and its table is reported before the fix.
**Dual review**: what it will reuse is answers about geometry, and a wrong reuse draws
a wrong picture. It stood on this slate for an hour and a half unseen: I had merged main into
my branch before I ran `work.py incoming`, which then has nothing to show. The rule's order
(`incoming`, then the merge) is there for that.

**2026-12-24 00:46Z. What is lit, and what can be picked again** (PR 10254, one full review,
and my own read of its fixes). Six rows, and a P1 row of doctail's.

- **Class: a count taken from one census and released from another.** The two
  differed in what a selection reads, so an unnamed index outlived its last
  reader and the save refused the document. The review found nothing wrong with
  the fix in thousands of random edits, by a reachability walk of its own.
- **Class: a selection that names a node where one of its bodies was meant.**
  `Selection::Body` is the one body of several that a node draws. No click
  makes one yet.

**2026-12-24 01:14Z. A part that has moved on is said, and a copy's entity in its part's
words** (PR 10107, three reviews, and my own read of the last fixes).

- **Class: an unknown site taken as the host.** A stable name carries only an id,
  and a part can share its ids with the document that holds it. Whoever says,
  lights or offers by such a name has to know where it is read. A speaker now
  carries that (`SiteSpeaker`), and what is read nowhere says so (`unread()`)
  in place of guessing the host.
- The same mistake at a *delete* loses work, on main as well: refs'
  `a-part-name-in-the-host-is-spelled-in-the-parts-ids` (P1), worked next.

**2026-12-24 01:50Z. Eight things said wrongly, or not said, are said** (PR 10235, one
full review, and my own read of its fixes).

- **Class: refused text kept beside its field, and not by what it is typed
  at.** Each editor kept its own copy and its own way of letting go, so a text
  was lost without a word, or stood at another count. One store holds it now
  (`Refused` in `drafts.rs`), keyed by what the text is of, and says it as it
  goes.
- `a_fitted_picture_says_every_stand_in_it_shows` overflows a 2 MiB stack on
  main itself (5c6ea8357fb, run here), and so on every viewer PR's hosted run,
  until `a-coincidence-proof-takes-two-megabytes-of-stack` is closed.

**2026-12-24 02:39Z. A proof fits its stack** (PR 10313, my own read: the diff is one type
behind a box).

- An edge's chart image is 156 scalars, and every call that mints an edge kept
  several by value. No shipped build overflowed; a developer's did, and so
  `viewer app feature` was red on main for a day.
- **Class: a build's own setting read off another job's.** The lane first
  measured the row at `opt-level` 1, where main passes as well, and had to take
  back "it passes here". What a job builds is read in the job.
- What still grows with the document is a chain of poses, held by doctail's
  `a-pose-chain-written-deeper-than-the-load-doors-envelope-does-not-load`.
- 2026-12-24 — **From LATHE (PR 10342):** `lathe/document-slides` adds `slide x` and `slide y` to an extrude's properties, and a line drawn along its direction while a slanted one is selected. The Extrude button does not change. (LATHE orchestrator)

**2026-12-24 03:53Z. An outline is in the document from its first step** (PR 10160, a dual
review of each of its two parts, and my own read of the fixes).

- **Class: "wrong, or only unfinished" judged in four places.** The profile, a
  path, a family's members and the viewer's preview each decided it, and two of
  them differed. `profile::path::prefix::Short` is the one judgement now.
- **Class: an analysis stopped by a node that nobody asked about.** An open
  outline stopped every drive and Monte Carlo run of a document. The outline's
  case is fixed; the rest is certread's
  `a-broken-node-nothing-asks-about-stops-an-analysis`.
- **Class: refused text of one field put in the place of another's.** Values and
  variables held one text between them. All fields are in the one store now
  (`Refused`), a profile's by its step.
- Typing a number into a 40-step outline takes 113 ms to rest in the release
  build, since each of its rows is the document's now.
  `the-profile-editor-slows-with-every-step` comes with PR 10292 and holds it.
- **Class: a slow row whose hosted job was skipped at its landing.**
  `narrow_window::no_nodes_form_cuts_a_control` came with PR 10166, never ran on
  a runner, and could not pass there: it waited for the coincidence proof of
  `die_composed_tour`, for the sake of one fillet's form. It opens a small
  rounded box now. A new slow row is run once at CI's own opt levels before its
  PR lands.

**2026-12-24 04:49Z. Main did not compile for a few minutes after PR 10160** (the
viewer's test binary only): the PR called a test helper that another PR had
taken out while the last check of the merge ran.

- **Class: a merge checked against one main and landed on a later one.** A merge
  without a conflict still broke. Before a landing that skips the hosted run,
  what main gained since the check is searched for the names that it removes.

**2026-12-24 05:06Z. A Combine commit is live only where the press lands** (PR 10272, one
full review, and my own read of the fixes).

- **Class: a tool that offers a commit without asking the door.** The five tools
  of the Combine menu ask now. Blend, shell, loft, assertion and a profile on a
  face do not yet: `a-tool-outside-the-combine-menu-offers-a-commit-the-door-refuses`.
- **Class: a wanted change of words that left an expectation behind.** A slow
  row of `range_reading` was red on main since the day before. A change of a
  sentence searches the slow rows for it too.

**2026-12-24 05:31Z. An edit beside a slow boolean costs what it changes** (PR 10305, a dual
review, and my own read of the fixes and of the one conflict with PR 10160).

- **Class: a memo that keeps a value and not what is read off it.** The boolean
  was served from the memo; its gather and its pieces' count were made again at
  each landing. Both are kept with the value now.
- **Class: an answer kept under a scalar that logs as it decides.** A gather
  handed over writes no receipt, so under a symbolic session each is made where
  it is read. borders'
  `a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first` holds
  the rest of the class.
- Next: `ux/checks-off-the-window` (the checks leave the window's thread). The
  two other P1 rows that this PR opens want a design first.

**2026-12-24 08:21Z. What the window shows while something is still being worked out**
(PR 10449; Ev said yes to both halves).

- Each thing appears as soon as what it reads is worked out, and a body that is
  being worked out again keeps its last finished picture, faded and named. GQ2 and
  GQ6 say it. The kernel's half is on `ux/as-it-settles`, and the window's follows
  it.
- The chain downstream of an older finished result is left out of the first
  version (`a-copy-trails-its-body-by-an-edit-during-a-drag`).
**2026-12-24 06:54Z. A cut no longer warns of its own crossing** (PR 10277, a kernel fix
for a person's report; a dual review, and my own read of the last shape).

- **Class: a value read back as a finding.** A crossing put a vertex on a face,
  a later pass measured that vertex against the same face, read zero, and called
  it a coincidence. What an operation makes is not evidence about the document.
- Five pins held such rows as right, one of them on purpose. **A pin that counts
  warnings says what each of them is**, or it holds the false ones too.
- 2026-12-24, from EMBEDGATE: PR 10305's row `two_halves_of_one_split_land_again_deciding_nothing`
  costs 1.3 s alone and reddens the closure job on other branches; filed as
  `a-split-landed-again-row-is-over-the-fast-sets-bar`.
**2026-12-24 05:48Z. A revolve's axis is a line of its profile** (PR 10323, U7 of selfref's
chain; one full review, and my own read of the fixes and of the merge with
PR 10160).

- **Class: a number of a node that the node does not hold.** The line's slides and
  spin sit in a variable's definition, and every reader that asked the node for
  its numbers missed them: who reads a variable, how it is said, whether a
  delete is structural. The node's own list is called `own_slots` now, so that
  a reader has to choose, and `Doc::slots` is the whole.
- **Files that hold a revolve do not open any more.** Before release nothing is
  migrated (DESIGN, Band 4). `scripts/revolve_axis_lines.py` rewrites one.

**2026-12-24 06:46Z. PR 10323's hosted run named three things that no local
gate had** (UX orchestrator). `demos/tour` was unformatted, since `cargo fmt
--all` stops at the workspace; two `zip`s had no `strict=`, since nobody ran
`ruff`; and a row of PR 10305 costs 1.4 s, since that PR landed on local
evidence and its time was never read on a runner. **Class: a landing without
the hosted run has to run what only the hosted run does**, or name it as not
run. The lanes' local gate (`ux/briefs`) lists the first two now.

**2026-12-24. A path is written in the profile editor** (DOORS,
`doors/author-a-sweep`). `sketch::ReadAs` says whether a node's steps are
a profile's loops or a path, and `sketch::steps_of` says which nodes are
written in steps: ask it where a `Node::Profile(..)` was matched for its
steps. `ArgDoors::read_as` greys what would close a path. A new profile
or path, made with a tool open, now leaves the tool, since the tool hid
what was made. Evidence went on two rows here:
`kernel-refusals-number-stations-loops-and-corners-from-zero` and
`a-path-refusal-in-the-editor-names-its-verb-by-method`.
**2026-12-24 08:38Z. Revolve asks for its axis, and a click on it makes the solid**
(PR 10292; one full review, and my own read of the fixes).

- A half disc and one click on its straight side are a ball. `making-a-sphere-…`
  stays open: a circle still does not do, and nothing offers a sphere.
- **A tool that offers things to pick asks the kernel about each before it offers
  it** (`sweep::revolve_admits`, the first half of `revolve` itself, so there is
  one copy of the rule).
- **Friction:** a test of this branch took 40 s because it waited out a seam that
  it held shut itself; it takes 0.4 s now.

**2026-12-24 09:25Z. A blend too big for its face says a size that builds** (PR 10309; one
full review, and my own read of the fixes).

- **Class: a remedy that nobody tried.** The refusal offered "split the request"
  for every collision of two chains, and over 184 of them it worked in none. A
  remedy with a number, or one that is an act, is built before it is offered.
- **Class: a search inside a door that refuses.** It cost every caller, a drive's
  leaves among them. It is its own question now, asked by a run whose refusals a
  person reads (`EvalOptions::remedies`), and bounded by a count of edges.
- It gives up something: more than 24 edges in one request state no size.
- Two findings that are not this unit's ride along:
  `opening-a-document-slows-faster-than-it-grows` (from PR 10401's review) and
  `green/main-red-the-nightlys-wasm32-check-stops-at-dev-externals` (from nightly
  51517239357).

**2026-12-24 09:29Z. A space is named without walking every other** (PR 10401; one full
review, and my own read of the fixes and of the merge with PR 10323).

- **Class: one thing said by listing all of its kind.** The lane swept every list
  of the document's nodes, copies, placements and variables in the viewer; the
  table is in the PR's body. One more walk is filed
  (`a-landing-lists-every-output-for-each-pick`).
- **Nothing goes red if such a walk comes back**: it shows only as time, and no
  gate reads a time. The reviewer's row counts what a frame derives, which holds
  the kept answer and not a new walk beside it.
- The kept answer is found by the address of the function that says a node. The
  other key weighed was a type, which the `bit-identity-punning` gate refuses.
- `a-space-named-in-text-says-its-body-by-kind-alone` (P1) goes to the same lane,
  `ux/space-said`.
- **From EMBEDGATE, 2026-12-24:** filed
  `main-red-a-try-builds-exactly-where-the-door-does-costs-three-seconds-in-the-fast-set`
  (P1): a test of PR 10309 is over the fast set's cost bar, and reds the kernel
  job of any PR that runs sweep's library tests.

**2026-12-24 10:20Z. A copy's names outlive the host's features** (PR 10367; two full
reviews, and my own read of the fixes).

- **Class: a question asked of the present document that is about the past.** A
  part's name was told from the host's by whether an instance is in reach *now*,
  so the answer changed when the copy went, or the read moved. It is asked of the
  name and of where it is read, and has one home.
- **What the mint log lacks is a part's.** So the load door takes such a file,
  where it refused it, and what reads the name says that it is stranded. No
  ratified text says otherwise (`IDENTITY.md` calls such an id foreign).
- **Two reviews paid here**: each found faults that the other did not, and one
  reviewer's random comparison of two hosts found two more in the fixes.
- A guard that no document can be found to decide comes out, and does not stay
  "to be safe".
**2026-12-24 10:22Z. A test of ours made other programs' kernel jobs red** (PR 10546, my own read; found by EMBEDGATE). A new test in `src` was never timed alone before PR 10309 landed on local evidence. **Before a landing that skips the hosted run, time each new test alone** (`scripts/fast_set_alone.py`): the cost bar is a hosted check that no local step stands in for.

**2026-12-24 10:27Z. And another** (PR 10549, my own read). PR 10309 renamed a slow test and left its old name in `.config/nextest.toml`, so 36 s ran in the fast set and the entry was dead. **A landing on local evidence runs the two hosted checks of the test lists as well**: `scripts/check-fast-set-times.py` on the run's report, and the slow set's names against the source.

**2026-12-24 13:06Z. The checks are off the window's thread, and a drag draws** (PR 10425;
one full review with a second look, and my own read of the last fixes).

- **Class: work that a newer request overtakes is thrown away, and at a steady
  pace that is all of it.** A drag on main drew nothing: each index was dropped
  because the next run had landed. The first fix still had the hole one step
  further on, and one slip of the timer opened it for the rest of the drag. The
  reviewer found it by driving a drag with one frame too many. **A row about a
  stream of requests has a slip in it.**
- **What is drawn is one value.** The picture, the badge and the rows were each
  asked of "the" run, and there are up to three in hand. Findings on this were
  five of the seven.
- **Who counts what is still coming is the one who knows.** The cache counted
  its requests, and one answer answered two of them. The seam says it now.
- `a-drag-draws-nothing-while-a-run-takes-longer-than-a-frame` is P1 and waits
  for `a-cheap-result-waits-for-the-slow-one-beside-it`.
- The slow rows that the change reaches were not in the lane's gate until the
  rule of today (see PR 10594's entry).

**2026-12-24 14:02Z. A blend's size is short in the unit it was typed in** (PR 10547; one
style review, and my own read of the fixes).

- **Class: a rounding written again beside the one that `quantity` has.** The
  first version brought its own unit type and its own cut to three figures. The
  door that writes a number (`UnitDef::decimal`) does both, and the difference
  is now smaller than what it replaces. `crates/topo/src/props.rs` still rounds
  to three figures by hand (a P3 row at boxfinish).
- A slot that reads a variable is written in the unit of that variable's value.
  That now holds for every refusal's words, and not only for a blend's.

**2026-12-24 14:12Z. A run that stopped is a type of its own** (PR 10479; one full review
with a second look, and my own read of the last fixes).

- **Class: a trial that runs the whole document answers for more than was asked
  of it.** With the type in place, every edit that is tried first was refused in
  a document past its member budget. The compiler found each caller and could
  not say what each one needs: a trial now asks for what the edit reads, and
  says so where that is owed.
- **A second look that compares with main, act by act, found what a read did
  not**: 53 kinds of edit were tried on both, and one was refused here for the
  wrong reason.
- **Tests that never ran**: the new Python rows were red as written, since the
  lane had not built the wheel. A lane that adds a Python row runs it.
- Two scripts convert a branch's own callers (the PR's body). They are for the
  few weeks in which branches from before it are open, and are not in the tree.
- The row `a-cheap-result-waits-for-the-slow-one-beside-it` stays open: which
  node runs when is the next PR.

**2026-12-24 14:29Z. Spaces are told apart in text** (PR 10594; one style review, and my own
read of the fixes).

- **Class: a slow row that a change turns red is not seen before main.** The
  `ci` profile leaves the slow set out, and this head had turned two of its rows
  red. So had other merges of ours: the branch `ux/slow-rows-moved` takes them.
  **A lane now runs, by name, the slow rows that its change can reach**, and not
  only those in files that it edited (`lane-common.md` on `ux/briefs`).
- **A label can say anything**, a generated name too, so names are told apart by
  what each reads as in the end. Comparing the labels alone left a hole that the
  README's sentence denied.
- **A landing whose checks were red** (PR 10425, 13:18Z). The gates had failed
  and I merged without reading their result, since the push and the merge were
  one command after it. The three reds are main's own (PR 10580), and the PR's
  body is corrected. **A landing reads each check's result from a file that names
  the head, and refuses one that is red and has no row.**

**2026-12-24 18:05Z. The slow rows that our own merges turned red** (PR 10749; the
orchestrator's read, as only tests change).

- **A pin that holds an id by its number moves at every new id before it.** One
  variable more in a revolve (PR 10323) turned four tables red with no body and
  no name moved. The digests now read an id by its rank among the ids that the
  names mention, so an id that nothing names moves none of them. What proved the
  new spelling: with the old one put back on the same tree, every old pin held.
- **"Pinned, unjudged" was the debt here**: `kitchen_sink`'s digest had moved at
  three merges, and nobody could say whether the body was right. A row now holds
  the body to its recipe's closed form, so the next move of the digest can be
  judged.
- **A row whose distances were written for one ε** (from PR 10277) was red at the
  other two. They are multiples of ε now.

**2026-12-24 20:55Z. Every reader of a door's census logs what its counting decided**
(PR 10762; one full review, since a pin that holds says nothing here: no corpus
document has a node that reads such a door).

- **The bug was old, and the serial walk hid it.** A `⊔`'s counting runs where
  a reader first asks, and only that reader logged it. While nodes ran in one
  order the first reader was always the same node. PR 10701 starts nodes as they
  become ready, and a reviewer's drawn schedules found two records of one
  document. So the cure lands first, and 10701 is green with it at that seed and
  42 more.
- **The rule for whoever keeps a result:** what a value works out late, for
  whoever asks first, says the same and is recorded the same to every reader.
  `Replayable::replay` is the door. Its steps are written out in three places
  today, and the second PR (`ux/census-log-sym`) makes them one, beside the
  symbolic record that is still its first reader's
  (`work/borders/a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first`).

**2026-12-24 22:22Z. A node starts once what it reads has settled** (PR 10701, the first
half of what Ev decided on PR 10449; two full reviews, since what it could break
shows only under some orders).

- **Nobody sees it yet.** The viewer still asks for one node at a time. The next
  PR turns the schedule on there, and keeps results from run to run. The row
  `a-cheap-result-waits-for-the-slow-one-beside-it` closes with that one.
- **Schedules drawn by seed found what threads did not.** The rows draw a
  document and an order, and hold everything that a run says to the serial walk.
  A reviewer's seed showed a `⊔`'s census on another reader's log, which is old
  and was cured first (PR 10762). A plain run on threads had been green by luck.
- **A guard that no row can see removed is not held.** The reviewers took guards
  out one at a time. The wake after a step settles, the role that a step
  inherits, and the counters' join could each go with every row green. Each has a
  row now. Ask for such a list with every scheduler.
- **The cost was in the wrong scene.** The first body measured 200 blocks side by
  side, 10 to 20% slower. With placements in the document it was twice as slow,
  from a search done once for each node before the first one started. Measure a
  scheduler on a document whose nodes read each other.

**2026-12-24 23:37Z. A pane asks for the results that it reads, by naming their nodes** (PR
10755, one full review and a second reading of its fixes).

- **One thing a person sees**: an extrude pressed while its profile is worked out
  is as deep as the profile asks, where it was a centimetre with nothing said
  (closed here).
- **A state on the way can already say how the run ends.** The review's red row
  read the last word off a run that was still settling. The seam says now which
  word is the last, and the run does not.
- **Pay for the looks and not for the steps.** The first head copied the run at
  every step, 1,200 copies for 600 nodes. Now whoever looks takes the copy, one a
  frame at most, and a row counts them.
- **A question asked at every frame is counted, not timed.** The button compared
  the whole profile in each frame. The row counts the comparisons over the app's
  own frames: none at rest, one for a run.

**2026-12-25. LOFTMATCH is in `crates/viewer`**: the Loft tool gets a Match row
(`work/loftmatch/the-loft-tool-has-no-row-for-the-match.md`, branch
`loftmatch/match-row`). It touches `combine.rs` (the loft tool), `tools.rs`,
`pane/create.rs`, `pane/properties.rs` (a loft's row), `pane/viewport.rs` (the
picks and the struts) and `session/product.rs` (a loft tried before it is made).
**2026-12-25 03:38Z. The coincidence check proves again only what an edit changed** (PR
10773, two full reviews, a reading of the fixes and a third review of the last
cure).

- **Four holes were one class: a fact found by searching the document.** A proof
  runs on a cut that holds what its row reads. An index that no yield reads, the
  profile that a line of another profile is drawn along, a binder that yields
  nothing, and a mate elsewhere onto an identity copy were each found by a search
  and named by no read. The PR's table goes through every such question.
- **An omission is wrong the same way every time, so the kept answer against a
  fresh one cannot see it.** What sees it is a door that cuts nothing, held
  against the cut one over random documents.
- **A cut compares what is written, so what main added was covered without
  being thought of.** Extrudes came to lean while this was in review. An
  extrude's two slides are variables that it reads, so an edit to one makes its
  row another question. The compiler named the rest, as every kind and field is
  spelled out (`Node::beside`, `to_edit`).

**2026-12-25 04:55Z. An open costs what the document holds** (PR 10879, one full review,
its fixes read by the orchestrator).

- **Four squares, and one shape: a read of the whole asked once for each
  part.** Each alone looked cheap. Time the stages at three sizes, cure the
  largest and time again, since each one hid the next.
- **The growth is held by counts and not by a clock.** A row counts what an
  evaluation derives of the whole document at two sizes and asks for one number.
  A type that offers no pass over the document needs no count.
- **"In step" is a claim about the shapes that were timed.** The review timed one
  family of thousands, which nobody had, and it was still a square. The title's
  claim was narrowed and the rest has a row.

**2026-12-25 06:04Z. A union's counting is in every reader's symbolic record** (PR 10874,
one full review and a second read by a fresh reviewer, its fixes read by the
orchestrator).

- **A kept result has one door that gives a reader both halves of what it
  left**, the log and the symbolic record, so no caller has the second to
  remember. A door that serves, and one that only reads, are two names.
- **The first reader is a reader like any other.** Whatever a result leaves is
  made in a scope that leaves its asker nothing, and then entered. Comparing the
  readers with one another cannot see a door that enters nothing in any of
  them, so the counts are pinned as well.
- **A table against the branch's own earlier state hid that the counts rose.**
  The review held it against main. A before-and-after is of main.
- **Work kept behind a lock can wait for itself.** A gate's run maps over a
  thread pool, and the pool can hand the waiting thread a reader of the same
  gate. The second reviewer hung it by the schedule, where the comment said that
  it could not happen. Derive outside the lock, and let two first readers each
  run it.

**2026-12-25 07:12Z. An operation belongs to what it reads, and not to the run that asked
for it** (PR 10917, two full reviews, the fixes read by the orchestrator).

- **What to keep was first a weight, and is now a count of states.** Both
  reviews broke the weight: a copy shares its body and weighs nothing, and most
  of a boolean's result is its decision log. A rule that counts what a person
  can go back to (the last three committed states, and one version more of each
  node) needs no scale to be right.
- **A stop has two meanings.** A run given up for a newer one still places the
  body that it was working out, since the window draws it. A run that a person
  cancels works out nothing more. One token said both, and Cancel did not cancel
  in the commonest document.
- **What needs no work goes before what does**, a stop or a budget
  notwithstanding, so an edit never makes an untouched body wait.
- **An equal key is not the whole question.** The build of a part, a refusal's
  allowance, the members of a family and a part that was not found are held
  beside the result. Main had two bugs of that kind: a panic, and an assembly
  built for good without the part that its folder had since gained.
- **What a caller is told under a lock, it answers under that lock.** A cancel
  from inside the telling hung the run. The next lane's test double found it.
- **A private gate chased main for four hours.** Ten merges an hour outrun it.
  From now on a lane pushes what compiles, and the full check runs once, on the
  head that lands.

## 2026-12-25 09:14Z: what three landings left red in the source censuses

The nightly at `977a256b55` read red in three censuses of `test-utils`, which
are slow rows and so in no PR's gate. Three of the six places were this
program's (PR 10701 and PR 10755: a hand-written `Debug` that reads its
struct field by field), and nobody held any of them, so all six are mended
here. The nightly's other reds in editor-core each have a row already.

- **A landing on local evidence runs `test-utils` whole.** It takes half a
  minute, and it reads the source of every crate.
- **It runs `scripts/doc-gate.sh --workspace-pass` too.** PR 10917 landed with a
  doc link that rustdoc cannot resolve; PR 11055 mended it within the hour.

**2026-12-25 11:59Z. An act that was tried is pressed for nothing** (PR 11044, one full
review, the fixes read by the orchestrator).

- **Whose a result is decides how long it stays, and not a number.** The first
  version kept the last four trials. A window with eight offers let go of the
  first, and four typed drafts let go of all of them. Now an offer holds what its
  trial used and lets go with it, and the store counts nothing.
- **A run that a window waits for never queues behind one that nobody waits
  for.** The first version let one trial at a time work at a node, so a press
  stood still for three seconds behind another act's trial.
- **What is offered is not what is tried.** The first body listed acts that the
  window only checks. A row that forces each act through a trial shows that its
  press would be served, and not that the window tries it.
- **A row that fails at some seeds costs each landing an answer**: the corpus row
  of `certify_reads_review` was red in this one and in the one before, and on
  main at both seeds. The lane looks for its cause next (`work/green/a-fillets-refusal-carries-its-search-in-some-runs-and-not-others.md`).
- 2026-12-25 — **From SMOOTH, a crossing on this program's ground:** `smooth/recourses` rewords every path refusal that spelled a builder call, so that each says the act and the step's name ("continue smoothly (`tangent`)") on every door. Closes `a-path-refusal-in-the-editor-names-its-verb-by-method`, its read-back sentence included.

**2026-12-25 13:16Z. The certify corpus row compared two questions** (PR 11111,
tests and comments, read by the orchestrator).

- **A row that fails at some seeds had one cause that never varied.** The door
  asks no refused blend for a size that builds, and the row's run from nothing
  did. The seed decided only whether an edit made a blend too big. Two programs
  had a row on it, and three landings answered for it, before anyone ran a
  recorded seed with one option changed. **A red at a random seed is given to
  whoever knows the code at its second sighting.**

**2026-12-25 17:08Z. Each result is drawn as it is worked out** (PR 10950, two
full reviews and a third on the reworked head, the fixes read by the
orchestrator: every reader of a run meets one that is not whole, so it is the
broadest change of the track). It is the last part of what PR 10449 settled.

- **How far a run got is one value, and each reader matches on it.** The first
  version asked five booleans, and each review found a reader that had asked the
  wrong one: a cancel that took finished bodies away, a check that waited for
  ever, a new node that flashed a failure.
- **A cost is measured on the window's thread, at a size where it shows.** Every
  figure up to the third review was of a few bodies and of the evaluator. With
  200, a frame of a drag cost half as much again. Three of the four causes were
  not in the new code: the freeing of a replaced run, a document copied for each
  request, and what is hidden, asked again in every frame.
- **The bar was ten percent, and the landing passes it by more**: about 40% over
  main on that one drag, of which main draws nothing at all. `ux/graph-kept` has
  the cure, measured, and is reviewed as a PR of its own, since a graph that is
  kept is where a stale picture would come from.
- **A drag whose run takes longer than about 45 ms still draws nothing new**,
  which the design did not foresee, though its two designers had written the rule
  that cures it into a P3 row. That row's rule goes to `ux/a-drags-run-ends`.
  **A parked row is searched before a unit on its ground is specified.**
- **A merge of main is read for new readers, and not for conflicts alone.** The
  loft tool's match row (PR 11021) came in an hour before this landed. It reads
  a run as whole: part-way it lost the match that it had found, and said of a
  section that was only owed that it cannot be drawn.

**2026-12-25 17:08Z. Three reds of main cured on the way**, each a line or two:
two attributes that deny nothing (PR 11136), a function that only tests call,
which the browser clippy refused (PR 11158), and the held value that "differed"
from its derivation (PR 11163). In the last no value differed: the check
compared texts, and a text gave a number that is new at each derivation. **Print
the two values before calling a differing one a wrong answer**: the row, and I,
had it as one for three hours.

**2026-12-25 19:42Z. The recipe graph is built once for each landing** (PR 11133,
one full review, its eight points read by the orchestrator). It is most of what
the landing before it cost a frame.

- **What was timed was not what a person waits for.** The first figures timed the
  frame and left out the edit that comes before it, and nothing in the PR said
  so. The review timed both, and found half the gain in a drag. The body now has
  both, and says what each counts. **A figure in a PR says what is inside it.**
- **What is kept in a document does not go with a copy of it.** The copies' index
  was worked out on the evaluator's thread and then again on the window's, since
  each request took a copy of the document. The session and its request hold one
  document now, and no frame works the index out.
- **A quicker frame can draw a body less often.** With 200 blocks and an edit in
  every frame, the dragged block has 11 pictures a second where it had 14: the
  next edit comes sooner, and gives the run up. `ux/a-drags-run-ends` is asked to
  measure that drag, since its rule should cure it.

**2026-12-25 20:00Z. A mate's row keeps what it knew of a body that is
worked out again** (PR 11216, read by the orchestrator; about thirty lines).

- **Two features that merge within the hour are read together afterwards.**
  PR 11086 (a flag and a pivot) and PR 10950 (a run lands as far as it has got)
  passed every test together, on the merge of the two. Reading the one for reads
  of a run found that corners of other bodies were offered for a pivot; the lane,
  looking through the rest in the same way, found a worse one.
- **PR 10950 had missed a reader, and three reviews with it**: a pick made while
  a body is worked out read the whole row again, and forgot which way that body's
  face looks (`MateRow::read_carriers`). It needs no pivot; any kind of mate had
  it.

**2026-12-25 20:24Z. A profile on a face keeps the trace that it is
sized by** (PR 11218, read by the orchestrator).

- **What is kept in a form and read again whole at each landing is a reader of a
  run, though it does not look like one.** After the row of a mate (PR 11216) the
  lane went through every use of a run in `crates/viewer/src` for that pattern,
  and found this one: the traced points went at the first part that landed, and a
  profile added then was 1 cm long in place of 5, with nothing said. The other
  tools reconcile against a whole run alone.
- **A size that hangs on a body still being worked out closes the button**, and
  the button says what it waits for: what PR 10755 settled for Extrude holds for
  a traced profile now.
- **A seam that may say one thing more breaks what counts its answers.** PR 10950
  let the last word of a run given up come before the newest run's, and its docs
  say so, but nobody looked for who counts last words. A row of `review_gui3_r2`
  did, and was red in this PR's CI and once in 250 runs here. `examples/r1_e2e.rs`
  waited for two answers, and so for 120 s wherever one comes. Both are mended
  here.

**2026-12-25 23:01Z. A slow body is drawn while it is dragged** (PR 11194,
one full review).

- **What was wrong was two things, and the second was found by measuring the
  cure of the first.** A move gave up the run before it, so no run of a drag got
  to its last step; and a run that did end behind a newer landing was thrown away
  whole. The oldest run of a drag now goes on beside the newest, and what an older
  run finished stands in for what the landed one owes. With a new value in every
  frame, a bore of 60 sides has 57 pictures in 2 s where it had none, one of 400
  sides 5 to 7, and a union of 12 touching blocks 26 to 28.
- **A row that says "within the spread" needs the spread on fewer cores too.** On
  4 cores the older run costs the last picture nothing that can be told from the
  noise; on 2 it is 16% and on 1 it is 38%
  (`a-drags-older-run-takes-cores-from-the-newest`, P2).
- **When an answer moves to a new place, every row that waits for it is read for
  the old one.** The last word of a replaced run comes beside the newest state
  now, and three helpers of the tests waited for it by itself: one was red in 1 of
  300 loaded runs, the others only saw less than they said they did.
- **It was asked to cure the drag among 200 blocks too, and does not**
  (`a-drag-among-200-blocks-is-drawn-less-often`, P2): as many pictures as its
  base within the spread, and perhaps a longer longest frame.

**2026-12-25 23:01Z. The track is handed back** (`ready`).

No P0 is open, and the one P1 needs a Mac to be seen at all
(`quit-on-a-mac-may-close-the-window-without-asking`; `cost: E`). For whoever
picks the track up:

- **Three designs would do the most for a person who makes a part**:
  `a-plane-at-an-angle-to-a-face-has-no-visible-way`,
  `making-a-sphere-takes-a-half-disc-and-an-axis-typed-by-hand` (the axis is a
  click since PR 10292; the half disc is what is left) and
  `typing-over-a-variable-unbinds-it` (easy once decided).
- **The window shows each result as it settles since PR 10950**, and four faults
  were found after it by looking for one thing: a value that a form, a tool or a
  test keeps, and reads again at each landing or counts by it. Read a new pane for
  that before its tests.
- **What a drag draws, and what its frames cost, is measured by
  `app::drive::drag_rate`** (the command is at its first row). Take the figures of
  a change and of its base in turn, on a machine with nothing else running.
- 2026-12-26 — **Three lag rows go to P1, as investigations.** (TESSLANE orchestrator, at Ev's word in chat) `an-offer-of-one-mate-solves-the-document-on-the-ui-thread`, `an-edit-in-a-document-of-many-features-or-edges-takes-fifty-milliseconds` and `a-held-pick-costs-tens-of-milliseconds-on-die`, all from P2. The ask is to find the cause and what a cure would take. A simple cure is made, and a really complicated one is deferred to a row of its own.

2026-12-24: **a note from the daily UX drive** (a session Ev set up in chat on 2026-12-23: each day it models a new part through the viewer, files what it trips over here, and takes ux up as orchestrator once it is `ready`).
- Today's part: a hex standoff (10 mm across flats, 30 mm long, 3.2 mm bore, 0.5 mm chamfer on the top edges), modeled end to end, saved and reopened.
- Filed: P1 `a-click-on-a-field-that-already-has-the-keyboard-puts-the-caret-in-its-text` (a new variable's 20 became 2030 mm, unsaid); P2 `the-drive-reads-a-twelve-digit-decimal-fraction-as-a-node-tag`, `a-regular-polygon-is-seven-typed-path-steps` (design), `the-expression-vocabulary-has-no-square-root-and-its-refusal-names-none`, `a-name-typed-into-a-field-reads-as-a-parse-failure-far-from-its-offer`, `the-profile-status-counts-from-zero-and-says-recourse`, `save-as-a-name-without-pncad-is-refused-in-store-words`; P3 `picking-the-first-verb-leaves-no-field-with-the-keyboard`, `a-long-profile-scrolls-its-loop-and-extrude-buttons-out-of-view` (design), `the-drive-examples-cold-build-takes-forty-minutes-and-runs-out-of-memory`.

2026-12-25: **a note from the daily UX drive.**
- Today's part: an L-bracket (L profile 40 × 30 mm with 4 mm legs, extruded 20 mm, a 5 mm hole through the long leg drawn on its face, a 3 mm fillet in the inside corner), on main `66cac6143c`.
- Filed: P1 `a-through-hole-cut-to-the-walls-thickness-lights-six-cautions` (design, COINCIDE's checks); P2 `a-hole-in-a-face-is-a-boss-turned-inside-out-by-hand` (design), `a-first-loop-on-a-face-lands-on-the-faces-corner`.
- Rechecked on this main: the caret row filed on the 2026-12-24 branch (`uxdaily/2026-12-24`) still reproduces. The drive's release build after a pull that touched topo took 58 min with `-j 2`.

2026-12-26: **a note from the daily UX drive.**
- Today's part: a flanged bushing (a half-section revolved a whole turn, a bolt circle of four 3 mm holes in the flange), on main `dc7e37f3b0`.
- Filed: P2 `a-bolt-circle-cut-from-a-revolved-flange-stops-the-drive-at-the-held-value-check` (parked: the test-build check of a held value panics on the subtract; first filed as a P0 crash, re-read the same day: only a test build has the check, and BOXFINISH's PR 11700 is likely its cure); P2 `a-pattern-of-a-cutter-drawn-on-a-face-forgets-the-body-it-stands-on`. Seen again, noted on their rows: `the-pattern-tool-asks-nothing` (a circular pattern turns about a fixed axis, not the flange's), `a-first-loop-on-a-face-lands-on-the-faces-corner`, `a-through-hole-cut-to-the-walls-thickness-lights-six-cautions`.
- Rechecked on this main: `a-click-on-a-field-that-already-has-the-keyboard-puts-the-caret-in-its-text` still reproduces. The drive's release build took 48 min with `-j 2`.

2026-12-27: **a note from the daily UX drive.**
- Today's part: a lofted funnel (a 5 mm circle at the base to a 20 mm circle above it), on main `0f3f16624b`.
- Filed: P2 `a-loft-stacks-its-sections-by-a-height-not-where-they-are-drawn` (design), P3 `a-plane-a-height-up-is-made-in-the-mate-editor` (design).
- Closed `a-bolt-circle-cut-from-a-revolved-flange-stops-the-drive-at-the-held-value-check`: replayed after BOXFINISH's PR 11700, the bushing's subtract commits; it now lights 9 cautions, noted on `a-through-hole-cut-to-the-walls-thickness-lights-six-cautions`. `a-click-on-a-field-that-already-has-the-keyboard-puts-the-caret-in-its-text` still reproduces. The drive's release build took 70 min after a toolchain update.

2026-12-28: **a note from the daily UX drive.**
- Today's part: an open box (a 60 × 40 mm rectangle extruded 25 mm, shelled 2 mm open at the top, three vertical outer edges filleted 3 mm), driven on the build of main `0f3f16624b` while today's main compiled.
- Filed: P3 `a-used-profiles-outline-is-drawn-over-the-finished-part` (design), P3 `the-shell-tool-opens-ready-to-commit-a-sealed-hollow`. The shell and the fillet built as asked.

2026-12-29: **a note from the daily UX drive.**
- Today's part: a keyed shaft (a 12 mm circle extruded 40 mm, a 4 × 3 mm keyway cut 10 mm into one end); the cut built. Seen again and noted on their rows: `a-first-loop-on-a-face-lands-on-the-faces-corner` (a 10 × 10 mm square on a 12 mm end cap), `a-through-hole-cut-to-the-walls-thickness-lights-six-cautions` (2 cautions), `a-used-profiles-outline-is-drawn-over-the-finished-part`.
- On main `7c27c45210`, the two rows of 2026-12-28 still reproduce. A lean typed into a circle's extrude was refused on the 2026-12-27 build; on this main it builds and draws its line, so no row is filed for it.

2026-12-30: **a note from the daily UX drive.**
- Today's part: a pipe elbow (a 90° hollow bend, 30 mm bend radius, 20 mm pipe, 2 mm wall, with a 20 mm straight run united onto one end), driven on the build of main `7c27c45210` while today's main compiled.
- Filed: P2 `an-elbow-tube-is-sized-in-torus-words`. Seen again, noted on their rows: `a-first-loop-on-a-face-lands-on-the-faces-corner` (the end cap's circles land at the bend's centre), `a-through-hole-cut-to-the-walls-thickness-lights-six-cautions` (12 cautions on the union).

2026-12-31: **a note from the daily UX drive.**
- Today's part: a plate with a counterbored hole (50 × 30 × 8 mm, an 8 mm bore 3 mm deep, a 3.2 mm hole through), driven on the build of main `7c27c45210` while today's main compiled. It built. No new row; seen again and noted on `a-hole-in-a-face-is-a-boss-turned-inside-out-by-hand` (a counterbore is six nodes), `a-first-loop-on-a-face-lands-on-the-faces-corner`, `a-through-hole-cut-to-the-walls-thickness-lights-six-cautions`.
- Rechecked on main `1d75033cb6`: `an-elbow-tube-is-sized-in-torus-words` and the plate's three notes reproduce as written.

- 2027-01-01, a note from the daily UX drive: drove a drawer pull (a
  swept bar, a boss mirrored across a datum, a hole in each boss) on main
  `c7662963ec`. Filed `a-circle-drawn-on-a-mirrored-bosss-cap-lands-on-the-boss-it-copies`
  (P1: the second hole is cut into the first boss),
  `tab-from-a-paths-last-field-lands-on-clear-and-enter-empties-the-path`,
  `a-datum-plane-is-picked-only-on-its-rim` and
  `the-wheel-zooms-on-the-middle-of-the-view-not-under-the-pointer`;
  evidence on `a-through-hole-cut-to-the-walls-thickness-lights-six-cautions`.
- 2026-12-28 — **`an-offer-of-one-mate-solves-the-document-on-the-ui-thread` closes on a row for the fix.** (cross-program sitting) Worked while ux is `ready`. Measured again beside the die: the offer is 0.28 s, and 223 ms of its run is the world's `Assemble`, which the offer does not read; the copy's reads alone give the same pose in 2.3 ms. No cure is simple: judged outside the memo the offer moves the cost to its press, and inside it every placement press stops taking the product from its trial. Deferred to `a-placement-trial-re-assembles-the-product-on-the-window-thread` (P1, `design: true`, the options and figures there), with the kernel's cure filed as `work/perf/an-assemble-with-one-member-moved-is-made-again-whole.md`.
- 2026-12-29 — **From EMBEDGATE, at Ev's word in chat:** `a-bend-too-tight-for-its-section-reads-as-an-arc-off-the-path` is filed, P1: Ev met a path sweep's refusal in ordinary use and could not tell what was wrong. Its likely cause is PYDOOR's row `a-bends-own-radius-is-told-as-a-second-one-by-a-rounding`.
- 2026-12-29 — **From EMBEDGATE, at Ev's word in chat:** `the-edge-where-a-sweep-and-a-ball-are-unioned-cannot-be-picked-for-a-fillet` is filed, P1: Ev could not pick the join of a union to fillet it. Not replayed; the row lists what to tell apart first.
- 2026-12-29 — **From EMBEDGATE, at Ev's word in chat:** `a-profile-stays-drawn-after-something-reads-it` is filed, P1: a profile that something reads is to leave the picture by default, as a body does, with its View toggle to bring it back.
- 2026-12-29 — **From EMBEDGATE, at Ev's word in chat:** `the-button-that-joins-two-mates-is-lost-under-the-refusals-text` is filed, P1: Ev saw only error text where two mates overlap, and missed the button that makes them one.
- 2026-12-29 — **From BORDERS, at Ev's word in chat:** `two-sweeps-along-one-curve-have-no-visible-way-to-be-lined-up-edge-by-edge` is filed, P1: Ev could not see how to mate two sweeps of one curved path by a pair of their edges. A way by a frame mate is in the row, read and not run.
- 2026-12-29 — **From BORDERS, at Ev's word in chat:** `orbit-and-pan-have-no-touch-gesture` is P1 now, with the gestures that Ev named (as on a map), and is given to a lane on `ux/touch-navigation`.
- 2026-12-29 — **From BORDERS, for Ev (in chat):** `a-traced-face-is-hard-to-change` filed, P1: how to change what a profile on a face traces is not clear, in the form or after.
- 2027-01-02 — **From PYDOOR:** `a-bend-too-tight-for-its-section-reads-as-an-arc-off-the-path` is closed by PR 12518. The refusal now opens "the bend at leg 2 is too tight for the section" and gives the radius and the size it has to be greater than.

- 2027-01-02: taken up again `active` by the daily UX session, acting as
  the UX orchestrator on Ev's word of 2027-01-02 ("oh yes please do take
  up the ux track, and prioritize fixing things over doing lots of extra
  modeling of parts"). This PR lands the rows the daily drives filed from
  2026-12-24 to 2027-01-01 on `ux/orchestrator`. First on the slate are
  the three open P1s from those drives:
  `a-click-on-a-field-that-already-has-the-keyboard-puts-the-caret-in-its-text`,
  `a-circle-drawn-on-a-mirrored-bosss-cap-lands-on-the-boss-it-copies` and
  `a-through-hole-cut-to-the-walls-thickness-lights-six-cautions` (design).
