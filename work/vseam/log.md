# VSEAM — log

Newest entries at the bottom; the tail is the program's live status.
Plan: `work/vseam/plan.md`. A/B band 5400–5499
(`docs/MODEL-AB-LOG.md` owns every live experiment number).

## Opening state (2026-09-17) — opened in VIEW's re-scope

Opened by VIEW's orchestrator as one of four successors on VIEW's
ground, per `work/README.md`: *residue is re-homed before the sweep …
to a new program opened for it when the residue coheres into a track of
its own (a dozen items on one territory are a successor's opening
slate, and the closing program opens it)* (Ev, 2026-09-06).

**VIEW is not closed by that act and is not closed by this one.** Its
`Order`'s six units are done, deferred or handed off; its ninety-four
live rows were review accretion on one crate, and four of them cohere
into tracks. VIEW stays open with eight rows, its exit walk is a
separate ratified step, and `docs/DOC-LEDGER.md` records the sweep when
it happens.

14 rows arrived from `work/view/`, each by `git mv` with its body,
its id and its history unchanged — no row's prose was edited on the way
past, and the item schema carries no `program:` field, so a re-home is
the move and nothing else:

- `adjacent-same-typed-arguments-are-the-same-swap`
- `evalservice-coalescing-rule-is-prose-no-implementor-is-held-to`
- `index-request-and-index-inputs-are-one-concept-twice`
- `new-document-owes-the-reframe-open-gets`
- `no-persistent-setplacement-session-op`
- `patternrulespec-is-a-partial-mirror-with-no-growth-alarm`
- `pick-priority-filter-vocabulary`
- `projection-fault-has-no-sweeper`
- `refused-a5-gate-eats-the-body-the-fit-then-regathers`
- `revolve-tool-unreachable-no-axisinplane-form`
- `session-save-is-two-acts`
- `the-two-drags-name-their-gestures-in-two-shapes`
- `ui-thread-work-after-the-index-seam`
- `viewerapp-document-derived-state-has-no-boundary`

The charter that makes these one program, and the sentence that is true
of them and false of the other three tracks' rows, is `plan.md`
§Charter. The band 5400–5499 is claimed in `docs/MODEL-AB-LOG.md` in the
commit that opens this program, per that entry's own rule.

No unit is cut and no branch exists yet. The first dispatch claims its
ordinal from the band above and records it in `docs/MODEL-AB-LOG.md`
if the posture ever changes; under the inherited posture it records no
row.

## 2026-09-19 — Ev's Save As row landed (PR 2858)

Orchestrated from a session taking Ev's high-priority GUI rows across
the paused viewer programs. Not an A/B-protocol unit, by Ev's
instruction. The Fable implementer hit the account limit mid-work; Opus
finished from its uncommitted diff, keeping the rule, the helper, the
prefs key and the tests. It dropped a zenity/portal backend split, which
the headless test showed the probe cannot decide. The review was
style-only. Its fix pass took ten findings. The main ones:
- the door also owns remembering
- one home for the empty-parent rule
- the sibling prefs keys rendered through TOML, which fixed an older
  unescaped-preset bug
- a rename sweep over prose and open rows
- a GUARD row for the gate's `current_dir` blind spot
- the chooser-probe row restated to match its evidence

Candidate order kept as document → remembered → launch; flagged to Ev.
The profile-editor row is still in flight.

## 2026-09-19 — Ev's profile-editor row landed (PR 2862)

Orchestrated from the same session as PR 2858. This was not an
A/B-protocol unit, by Ev's instruction. The Fable lane hit the account
limit mid-work, and Opus finished the unit from its uncommitted diff.

It had a full review, correctness and style. The review found:

- **MAJOR:** the editor hid the slot rows, which were the only GUI door
  to driving an argument by an expression, per-slot units, and the
  range probe.
- **MINOR:** the greedy write order refused edits that had a valid
  order (7 of 52 in the reviewer's probe).
- **MINOR:** a disabled `DragValue` clamped a document's split-circle
  count to the authoring cap.

The fix pass fixed all three:

- the slot rows are kept, folded; the per-field version is filed;
- the write order is now an exact memoized search, capped at 12 writes;
- the clamp is off for document values.

It also:

- added the base-program guard in the op;
- merged the doubled preview pipeline into one;
- gave the lowering map one home;
- moved the editor into its own module;
- wired VGEOM's `except` seam.

The delta review held on all six checks. It ran on reading only,
because the build slot never freed in 1h45m. It found one new MINOR
(an outline freezes during a slot-row drag), filed rather than cycled.
Two NOTEs are recorded here:

- `ORDER_SEARCH_CAP`'s "fraction of a second" is unmeasured (worst
  case about 49k `apply` calls);
- the cap path's apply loop is a second copy of `commit_action`'s.

The shape lock waits on Ev (EDIT's whole-program-edit row).

## 2026-09-21 — the gesture concept gets a type

`vseam/gesture-naming` closed two rows on `session/op.rs`:
`the-two-drags-name-their-gestures-in-two-shapes` (P1, D) and
`op-rs-calls-the-panels-admission-test-its-own-copy` (P1, E).

The six driving operations kept their three payload spellings; what
they are spellings OF became `GestureName`, in the op vocabulary they
all belong to, with `ValueGestureName` and `FreeMoveName` as its two
halves. `SessionOp::names_gesture` is the one place an operation
becomes a name and is exhaustive over the enum, so an operation that
joins a drag cannot skip the question. The session's private
`GestureName` is gone; the value drag's two doors compare the public
`ValueGestureName` and keep their two-arm exactness.

The chrome half is where a convention became a type:
`GestureVocabulary`'s four fields are private to `widgets.rs`, and
`value_gesture` / `free_move_gesture` are the only way to build one, so
a panel spells its target ONCE and writes no operation. The three
`pane/properties.rs` sites are each one call now.

Order item 7 said this row waits on
`two-hand-written-copies-of-the-g1-gesture-machine`; that trigger had
fired — `crates/viewer/src/g1.rs` is on `main` at `d0bc79735f` — while
the row's own file still read `status: review`. Read `git log` before
believing a status, which is the register's own standing hazard.

Three rows landed with it, and one gap was filed. The gap is a
mutation that stays green: shifting the instance a free-move
vocabulary names, uniformly, passes the whole viewer suite, because
nothing reaches `ViewerBehavior`'s panel methods from a test. Filed as
`the-chrome-vocabulary-is-not-held-to-the-target-the-panel-draws`. The
hole predates the unit — `properties.rs` spelled `instance: node` four
times inline — so the unit narrowed it rather than opening it.

The prose row was a word: the Properties pane holds no copy of the
admission test, it calls `display::instance_check`, the same function
`drawn_targets` runs. The bullet's real claim — which document each of
the three asks — is untouched.

### The review of #2965, and the two mutations it should have caught

"Merge with corrections", three of them inside closed rows. The
strongest was a defect in the evidence rather than the code: the
census's *read-and-mint are inverse* arm is a **fixed-point** check,
not an identity one — it reads a name off an operation and checks that
minting from THAT name reads back the same — and its containment arm
compares variants, not payloads. So an idempotent wrong answer
satisfies both. A `names_gesture` whose slot arm returned
`RecipeNodeId(0)` for every slot drag passed the whole viewer suite.

The repair is an **anchor**: `a_name_is_the_payload_it_was_read_off`
mints from hand-written names and reads them back, so the round trip
starts somewhere `names_gesture` did not write. The first attempt at
this row asserted injectivity only and skipped the `i == j` case, so it
was green under the very mutation it was written for — caught by
running the mutation rather than by reading the row, which is the rule
about asserted-somewhere and asserted-here landing one level up, on a
row written to close a gap.

The second: a probe's typed arm — the keyboard's one-shot
begin/preview/commit — was still hand-written beside the constructor,
and naming another instance in it passed everything.
`free_move_gesture` mints it now, and
`the_typed_arm_names_the_gesture_the_drag_does` reads the names back
off it.

Two general shapes, for whoever writes the next evidence:

- **A round trip anchored at the function under test is a fixed point.**
  It answers *is this map idempotent*, which every constant map is.
  Anchor it at a value the test wrote.
- **A fix that mints a vocabulary owes the arms beside it.** The unit
  replaced the drag's four operations and left the typed triple
  hand-written one argument over — not a fresh instance of the defect,
  an adjacent one left standing, with the PR's prose claiming
  otherwise.

Also corrected: `properties.rs:399` -> `:392`, the one citation this
diff broke and its own census missed; the filed row's receipt said 15
`widgets::tests` rows where the command prints 6 (15 is `widgets::`,
which includes `field_tests`) and "four times inline" where the base
spelled the probe's target six times. The unreachability argument in
that row is now a proof rather than a citation: `ViewerBehavior` and
`instance_ui` are both `pub(crate)`, so no test in `crates/viewer/tests/`
can name them at all.

Swept while there: `session.rs`'s *"the panel's own admission test"*,
the nearest relative of the sentence the prose row calls false, in a
file this PR already edits. `widgets.rs`'s module doc universal now
carries the rule that produces its exceptions (a function taking no
`ui: &mut egui::Ui`) and their count.

**The alarm fired on a real arrival, in the merge that followed.**
AUTH-2's value-field rework landed on `main` mid-review and added
`SessionOp::SetParamUnit` and `SessionOp::SetParamText`.
`names_gesture` refused to compile (`E0004`) until both were answered,
which is the exhaustiveness property this unit exists to buy, bought by
a diff that had never heard of it. Both are direct edits and drive no
gesture. The same merge moved every gesture-vocabulary site; the five
that exist now — three in `pane/properties.rs` and two new ones in
`widgets.rs`'s `field_tests` — are all minted from a name, and
`GestureVocabulary {` has no literal outside `widgets.rs`.

**And a real arrival is better evidence than a planted one.** The
dispatch asked for the alarm to be proved with a planted 43rd variant.
A planted variant proves the compiler is exhaustive, which was never in
doubt; what the charter's claim needs is that the alarm is SITED where
arrivals actually land, and only an arrival nobody arranged can show
that. `SetParamUnit` and `SetParamText` are that arrival. Generalises:
when a guard's claim is about where it sits rather than about what it
computes, a planted input tests the computation and says nothing about
the siting.

**A merge of two green branches can carry a finding neither one's CI
saw, and this program has no rule for it.** The AUTH-2 merge arrived
with two clippy findings that CI's own
`cargo clippy -p viewer --features app --all-targets -- -D warnings`
would have failed on — a `type_complexity` on the probe pair's return
and a redundant closure — and both were fixed in the merge commit here.
Neither side could have seen them: `type_complexity` fires on a return
type that only exists once this branch's `free_move_gesture` meets
main's re-shaped call sites, and CI runs on each head separately.
`merge-tree` answers *does this apply*, not *is the result green*, and
nothing in the gate answers the second question for a branch that has
not pushed its merge yet. The instrument that works is the one used
here: merge `main` in, then re-run the receipts on the MERGED tree
before pushing — which the register already says for a different
reason (a stale base) and which turns out to buy this as well. The
whitespace-run hit filed as
`work/authtail/fmt-re-minted-a-continued-literal-into-the-assertion-message`
arrived the same way and is the same shape, one step less severe: it
was green on both sides because no gate greps for it at all.

## 2026-09-21 — the plan recorded a wait, a count and a parked PR, all stale

Found by the review of #2965, which was asked to check whether VSEAM's
Order still named a wait that had ended. It did, and three more claims
beside it.

| claim in `plan.md` | what was true |
|---|---|
| Order item 7 *"waits on `two-hand-written-copies-of-the-g1-gesture-machine`"* | that row's PR #2672 merged 2026-09-15; `g1.rs` has been on `main` since |
| §Inbound *"**Four** rows in `review`"* | the list under it holds **five** |
| §Inbound *"their lanes are in flight"* | all five PRs had merged before the sentence was written |
| *"#2762 is parked on a ruling from Ev"* | the ruling landed 2026-09-17 and #2762 merged carrying it |

All four corrected. The rows themselves were closed by PR #2976.

**The shape is one shape.** Every one of these is a *status recorded in
prose* that outlived the event it described, and prose has no lint. The
row files have `status:` frontmatter that `work.py lint` reads; a plan's
sentence saying a thing is in flight is checked by nobody, so it stays
true-looking for as long as no one re-derives it.

It compounded in a specific way worth naming: the cut (#2806) declined
to re-home these five rows **because** they read `review`, so a stale
frontmatter field became a stale plan sentence became a program's
schedule waiting on a trigger that had fired. Three artefacts wrong from
one un-updated field.

**What would have caught it.** `work.py lint` can see a row whose
`status:` is `review` while its `pr:` is merged — that is a query against
the tracker plus the forge, not a judgement — and it is the check that
would have fired six days ago. Filed as
`work/meta/a-row-in-review-whose-pr-has-merged-is-lintable.md`; META owns
`scripts/work.py`, so this program reports it rather than writing it.

## 2026-09-21 — two rows in from VIEW, on the charter test

VIEW is winding down and does not dispatch; Ev approved emptying its
slate. Two of its rows are this program's by §Charter, moved by
`git mv` with ids, bodies and history unchanged.

- **`face-selection-carries-a-bare-stable-name` (P1, D).**
  `session/select.rs`'s `FaceSelection` carries `pub name: StableName`
  — a face by its door's rule (the picking door refuses
  `SelectionRefusal::NotAFace` before a selection exists) and not by
  its type. So `matetool.rs`'s `picked_member` calls `FaceName::new`
  on a name the picker already proved is a face, and answers
  `MateToolError::PickIsNotAFace` for a state the door forbids. Filed
  by EDIT's `edit/mate-head-kind`, which made a mate head's entity
  kind a type one layer in. Both files are this program's —
  `matetool.rs` came here in #3003.

- **`startup-notices-need-holding-to-badge` (P1, D).** `ViewerApp::new`
  renders the preferences store's load notices once into the status
  line and drops them, so the first batch the user acts on clears the
  sentence with no way back. **VNEWS's charter excludes it in as many
  words** — *"nothing it touches survives the frame that produced
  it"* — and this row's whole content is that the notices must be
  HELD. Its blocker is a lifetime question: a preferences notice is
  true until the file changes, nothing in the viewer watches the file,
  so a badge would stand for the session with no event able to retire
  it. That is this program's subject, not a wording one.

Neither is dispatched. `startup-notices` is a design question before
it is a unit; `app.rs` is shared with CHROME, AUTHOR and VGEOM, so
its seam is announced when it goes out.

## 2026-09-22 — one row in from VIEW, and its stated reason to wait is spent

`opoutcome-committed-doc-says-at-most-one` (P4, E) moved by `git mv`,
id, body and history unchanged. Filed onto VIEW's slate by AUTHOR's
AUTH-3 lane on 2026-09-21; VIEW does not dispatch, and `plan.md` §What
is left of this slate says a row landing on its ground goes to the
successor whose charter covers it.

**Why here and not VDOC**, since the fix is one doc sentence and
changes no viewer behaviour, which is VDOC's charter exactly: VDOC's
`paths` are `crates/viewer/README.md`, `crates/viewer/tests/*` and
`crates/viewer/src/lib.rs`. **`session/op.rs` is not among them and is
in this program's**, so a VDOC lane could not edit the file its own fix
needs. Territory decides where charter cannot.

**The row's reason for deferring is already spent.** It says *"the row
beside it (`opoutcome-superseded-has-no-production-reader`) is already
reading this type's fields … taking both in one sitting is cheaper
than taking this alone."* That sibling is **closed** on `main`. So this
is a lone one-line unit now, not half a pair — worth knowing before
someone schedules it expecting company.

The finding itself is sound and was checked: `OpOutcome::committed`'s
doc says *"at most one per op"*, while `DocSession::delete_node`
commits one `DocEdit::DeleteNode` per doomed node through
`commit_action` and has answered with several for as long as the
cascade has existed. AUTH-3's `ProfilePlane::NewXy` added a second
such door but did not make the sentence false; it was false before.
Nothing reads it as a bound — the row records that the twenty-one test
sites assert a length rather than assuming one.

## A row from EDIT (2026-09-29) — `layer3-recipenodeid-aliases-across-rewinds`, re-homed by `git mv`

EDIT re-homed this row to your slate because VIEW left the tracker and
your program claims the file it lands on. The work left is the layer-3 rewind walk over `history.rs` and the session state, reading EDIT's `Doc::has_minted`.
EDIT's side (the door it reads) is built. Id and priority kept; the
row's last section says what moved.

— EDIT orchestrator


- 2026-09-30 — Seam note from AUTH-9 (`author/declared-union`). The boolean door now evaluates the boolean it is about to record synchronously, outside the seam (`session::probe::evaluate_with`, now `pub(crate)`, with the landed run as the memo), and records it only if it does not refuse an undeclared contact of its own; the seam then evaluates the recorded document as before, so a committed boolean is evaluated twice. Filed as `work/doors/the-boolean-door-evaluates-its-boolean-twice.md`; either fix touches the seam's landing contract. `combine.rs`, `tools.rs` (module doc only) and `session/probe.rs` changed. (AUTH-9 implementer)

- 2026-09-30 — Seam note from AUTH-9's fix pass (`author/declared-union`, PR #3543). `evalseam.rs` now holds the one spelling of a session run's options (`options`) and the evaluation taken beside the seam (`evaluate_beside`), which replaces `session::probe::evaluate_with`. `same_resolver` is `pub(crate)`. The session records the resolver of each request and its landed run (`requested_resolver`, `LandedRun::resolver`), and primes the boolean door's judge and the range probe only from a landed run under the same resolver (`DocSession::memo_under`). The probe now resolves through `NoFile::seam()` like the seam does, instead of `None`. (AUTH-9 implementer)

- 2026-09-30 — Seam note from AUTH-10 (`author/held-face-mark`, PR 3556). A pick a form or tool HOLDS has a mark of its own: the selection's colour (`Theme::held`), told from the live selection by shape (stripes on a face, a hollow line on an edge). `matetool.rs`: `MateToolState::picks`, which `line` now reads. `blend.rs`: `BlendTool::mark_segments` is gone; `BlendTool::held_edges` hands the set to `marks::HeldEdges::segments`, which holds the one-pass walk. `pane/viewport.rs`: `frame_marks` (in a sealed `composed` module) gathers every holder — `Drafts::held_face`, the mate tool, the blend tool — and is the only door that mints `Composed`; `drawn_index` is `pub(crate)` for the gate. `pane/create.rs`: the add-datum gate is `session::face_frame_seat_drawn` over the on-screen index, refusing a held face the picture does not draw (`FaceFrameFault::NotDrawn`); the form's face line reads `held_face`; the add-profile form's withholding reasons are renamed `Withheld` (`withheld_for`, `withheld_line`, `bore_withholds`) so "held" means a held pick. `session/refuse.rs`: `FaceFrameFault::NotDrawn` and `face_frame_seat_drawn` (re-exported from `session.rs`). `pane/profile.rs`: one comment says "withheld". `app.rs`: a committed `Open` or `NewDocument` drops the add-datum form's face latch (`Drafts::document_replaced`); `properties_pane_tests` gains `cap_of` and `clicked` (the mate panel row and `painted_with_tool` now use them) and rows for the held face, the consumed-body refusal, the document replacement, the mate picks and the blend lane; `held_reason_said` is `withheld_reason_said`. (AUTH-10 implementer)

- 2026-09-30 — Seam note from AUTH-11 (`author/binder-prefix`, PR 3563). An unfinished chain whose tip is unclosable (no `line_to` leaves it, so the provisional close is ill-typed) now draws the prefix `sketch::prefix_loop` walks back to, and the form says that tip's end-of-program refusal, advisory. `sketch::LoopEnd` is now `Closed | Unfinished(Option<Cut>) | Refused(Cut)`, where `Cut { refusal, closes }` is shared, and `LoopEnd::unclosable()` reads an unfinished chain's cut; `PreviewHold::Refused` is renamed `PreviewHold::Refusal` and also carries an unclosable tip's refusal. `pane/profile.rs`: a new pane row for the sentence; `preview_verdict` is unchanged. `pane/viewport.rs`: `push_preview`'s tip-mark match is re-spelled over `Cut`, and two new rows paint an unclosable tip's prefix. (AUTH-11 implementer)

- 2026-09-30 — Seam note from AUTH-12 (`author/tool-census`, PR 3573). The nine tool activation buttons in `pane/create.rs` take their words from `ToolKind::button()` (`tools.rs`: `label()` capitalised, with the ellipsis) instead of literals, and a whole-app row (`app::properties_pane_tests::every_tool_opens_from_its_activation_button`) clicks each kind open by those words. A new tool panel places its kind in that row's section match, and a panel call dropped from `create_ui` or `properties_ui` reddens it. `pane::create::EXTRUDE` and `ADD_PART` are the extrude form's and the part chooser's button words, held by `the_extrude_form_and_the_part_chooser_are_reachable`. Painted text is unchanged.

- 2026-09-30 — Seam note from AUTH-12's fix pass (`author/tool-census`, PR 3573). `ToolKind::label()` (`tools.rs`) now returns the BARE noun ("mate", …, "projection"). `says` adds " tool: ", `button` capitalises and adds " tool…", and the new `ToolKind::commit()` gives "Commit <noun>". A new reader of `label()` gets the noun, not "<noun> tool". `tool_commit_row` lost its `label` parameter and reads `kind.commit()`; the mate and blend commit buttons read `ToolKind::{Mate,Blend}.commit()`. Painted text is unchanged. `pane/create.rs` gains consts for the three section headings (`ADD_FEATURE`, `COMBINE_BODIES`, `BLEND_EDGES`) and the form buttons (`ADD_DATUM`, `ADD_PROFILE`). `pane.rs`'s `headless` doc now sends a row that must drive a pane METHOD to `app::properties_pane_tests`' whole-app harness.

- 2026-09-30 — Seam note from AUTH-13 (`author/geometry-close`, PR 3579). An unfinished chain whose provisional close is refused now draws the legs written: it walks back through the one `sketch::prefix_loop` call the other two arms take and ends `LoopEnd::Unfinished(Some(Cut))`, carrying the close's own refusal (`PreviewError::Geometry`, which now carries a typed `kind: PathErrorKind`), or the end-of-program refusal where the close is ill-typed or the last leg itself closes the loop. `PreviewHold::Unfinished` is the new advisory hold for such a cut, and `LoopEnd::unclosable()` is renamed `LoopEnd::unfinished_refusal()`. The loop's start is read off the entry (`sketch::loop_start`), and the provisional close is `line_to Start`, re-spelled where the lattice refuses it as tangent (`sketch::replay_provisionally_closed`). `pane/profile.rs` and `pane/viewport.rs`: new test rows only; no production change on those two files. (AUTH-13 implementer)

- 2026-09-30 — Seam note from AUTH-14 (`author/edge-name-fault`). The index's loud edge-name arms now reach the author. `pickindex.rs`: `PickIndex::edge_names_in(node, body)` walks a body's drawn edges and answers `EdgeNames { named, refused }`, where `EdgeNamesRefused { first: EdgeNameFault, refused, drawn }` renders through the fault's own `Display`; every refusal from that walk is loud (the ids come from the index's own window), and a body the index does not draw answers nothing and refuses nothing. `EdgeNameFault` gains `Eq`. Test doors: `PickIndex::unname_edge` (cfg(test)) plants the naming layer's refusal; `PickCache::index_mut` (cfg(test, app)). `blend.rs`: `load_all_edges` refuses the whole load with `BlendEvent::EdgesUnnamed { target, refused }` when any drawn edge refuses (was `NoEdgesOnTarget` when all did, a partial set when some did). `marks.rs`: `HeldEdges::segments` is `HeldEdges::mark`, answering the segments and the refusal; `EdgeOverlay::held_refused` carries it. `pane/viewport.rs` writes it per frame into `ViewerBehavior::held_edges_refused`; `app.rs` zeroes/assigns `ViewerApp::held_edges_refused` like `profiles_undrawn` and draws `frame::held_edges_badge` (Advisory, the pick-index seam's subject; `impl SeamSubject for EdgeNamesRefused`). `frame.rs`: `tool_notice` answers `EdgesUnnamed` `Retold::Again`. `gpu.rs`: one test literal gains the field. `test_support.rs`: `plate_indexed(tol)` (the fixture `marks.rs`'s tests held privately). README: the badge population is eleven. Tests: `frame_policy.rs` (badge count 11, the new retold row), `error_display.rs` (`edge_names_refused_forwards_its_first_refusal`), `blend_authoring.rs` (the held-set row reads `mark`). (AUTH-14 implementer)

- 2026-09-30 — Seam note from AUTH-14 (`author/edge-name-fault`), review fixes; supersedes the shapes in the note above. `pickindex.rs`: `EdgeNamesRefused` is `{ node, body, first: UnnamedEntity, named, refused }`, rendered as "the index names N of the M edges it draws on body B of node K; the first it cannot: <EdgeNameFault::Unnamed>"; `edge_names_in` reads the window through `PartWindows::named_in`, so only the unnamed arm can refuse; `EdgeNameFault` does not gain `Eq` after all. `blend.rs`: `BlendEvent::EdgesUnnamed { refused }` (no separate `target`). `frame.rs`: `SeamSubject for EdgeNamesRefused` is `Subject::Document` (the line's `tool_notice` subject too), not the pick-index seam. `test_support.rs`: `unnamed_edge(node, body)`. Filed `work/chrome/the-per-frame-badge-reads-are-three-hand-copied-fields`. (AUTH-14 implementer)

- 2026-09-30 — Seam note from AUTH-14 (`author/edge-name-fault`), third pass. `pickindex.rs`: `PartWindows::in_target` and `named_in` both cut their run through the new `PartWindows::laid_out`, which panics (`unreachable!`, naming the window and both list lengths) when a window runs past the entities or names laid out with it, instead of answering an empty run that reads as a body with no edges; `a_window_past_its_names_is_not_an_empty_body` is its `#[should_panic]` row. (AUTH-14 implementer)

- 2026-09-30 — Seam note from AUTH-15 (`author/accept-part-version`, PR #3591). A new `SessionOp::AcceptPartVersion { id }` commits `pncad::workspace::update_to_store`'s edits (one `DocEdit::UpdateReference` per site whose pin moves) as one action. The store is read through a new `DocSession::read_store`, which `add_instance` and `part_catalogue` now share; `parts::catalogue` takes the scanned `&Workspace` and is infallible. `frame::version_offer(kind, files)` sits beside `declare_offer` and reads a `session::VersionOffer` off an instance's own `PartFault::Unresolved { fault: PinMismatch }`. `tree::TreeRow` gains `version_offer: Option<VersionOffer>` (every `TreeRow` literal needs the field). `DocSession::tree_rows` withholds every offer while `busy()`. `pane::features::feature_row_ui` draws `Refusal::version_question` and a `VersionOffer::LABEL` button under the row (`RowClicks::accept`). `DeclareOffer::ACCEPT_LABEL` and `DECLINE_LABEL` replace `pane::create`'s "Declare"/"Decline" literals. Every exhaustive `SessionOp` table gains the arm (`tools.rs`, `frame::acts`, the three in `session/op.rs`, and `tests/gesture_table.rs`, whose `OP_COUNT` is 47). `test_support::{PART_FILE, part_refused}` are new fixtures. Rows: `tests/instance_authoring.rs` (accept, one undo, the store's refusals, the committed-document read), `frame`'s `PartFault` census, the label-versus-recourse row in `session::refuse`, and a `pane::features` unit test.
- 2026-10-02 — Seam note from RECIPE: `layer3-recipenodeid-aliases-across-rewinds` asks a question now in front of Ev on `[ev]` PR #3871 (DI1 under digest ids). Both designers recommend retiring the minting-entry walk; if Ev agrees the build becomes closing tools on replacement, rows pinning the rule, and the counter-era prose. Hold the build until #3871 answers. (RECIPE orchestrator)
- 2026-10-02 — Seam note from RECIPE: Ev ruled `[ev]` #3871 as recommended. DI1 now says a holder keeps the bare node id and asks the document in hand; a replacement (`Open`, `NewDocument`) clears every holder, tools included. `layer3-recipenodeid-aliases-across-rewinds` no longer builds the minting-entry walk: what is left is closing tools in `app.rs`'s replace arm (issue 1384's window), rows pinning undo-past-mint drops / redo restores / a sibling's different insert is foreign / a sibling's identical insert keeps, and the counter-era prose (`seats.rs` survival paragraph, `revolvetool.rs`, `combine.rs`, `blend.rs`, `Doc::has_minted`'s doc). Re-price it. (RECIPE orchestrator)
- 2026-10-21 — Re-banded with Ev in chat: `layer3-recipenodeid-aliases-across-rewinds` P0 → P4 and H → E (the re-price the 2026-10-02 notes asked for: digest ids remove the aliasing, `app.rs` clears tools on both replacements, and what is left is counter-era prose and two DI1 rows); `a-number-fields-focus-round-trip-writes-its-rounded-text` P0 → P4 (`number_text`'s read-back fallback removed the reported case); `dragging-a-profile-argument-freezes-its-outline` and `the-rectangle-and-circle-templates-reopen-as-paths` P0 → P1. Each row carries a dated section saying why. (VSEAM)
- 2026-10-21 — Re-banded the P1s with Ev in chat: `session-save-is-two-acts` P1 → P0; `evalservice-coalescing-rule-is-prose-no-implementor-is-held-to`, `face-selection-carries-a-bare-stable-name`, `patternrulespec-is-a-partial-mirror-with-no-growth-alarm`, `adjacent-same-typed-arguments-are-the-same-swap` and `open-dialog-ignores-its-directory-on-an-old-portal` P1 → P3; `index-request-and-index-inputs-are-one-concept-twice`, `refused-a5-gate-eats-the-body-the-fit-then-regathers`, `startup-notices-need-holding-to-badge` and `app-rs-gained-a-toned-door-from-a-vnews-unit` P1 → P4. Each row carries a dated section saying why. (VSEAM)
- 2026-10-26 — (tracker sweep) `notindexed-sentences-are-held-only-by-a-difference-and-a-substring`: its `priority`/`cost` had fallen below the header's closing `---`; moved into the front matter, as the new `work.py` check requires.

- 2026-10-26 — seam from ATREST (stage 5 C, `the-at-rest-census-is-a-check`, branch `atrest/the-at-rest-census-is-a-check`): viewer `session.rs`/`evalseam.rs`/`app.rs`: the landing keeps the product body always, so `fit_request` hands `FitSubject::Landed` on every gathered landing; `FitSubject::Ungathered` stays for a pair no landing holds.
- 2026-10-31 — Picked up the track (status `active`). Asked in chat to check the P1 bands. I re-read each P1 against `work/README.md`'s band definitions and checked it against the tree. Re-banded `ui-thread-work-after-the-index-seam` P1 → P3: what is left is measured responsiveness cost and a `SceneMesh` design question, not P1's class. Banded the unbanded `the-chrome-vocabulary-is-not-held-to-the-target-the-panel-draws` P3, E: it is a guard, and AUTH-12's in-crate harness has removed the blocker its body recorded. Confirmed seven P1s and re-priced the legacy `D` rows among them (`an-action-of-several-edits…` M+design, `the-rectangle-and-circle-templates…` M+design, `the-profile-editors-fields…` H, `viewerapp-document-derived-state…` M). `new-document-owes-the-reframe-open-gets` is now a one-line fix (the `replaced` predicate exists, and the re-frame still sits under `opened`). Flagged to Ev rather than changed: `a-picked-half-rim-blends-half-and-refuses` reads as P0 by the definition, but Ev set it to P1 on 2026-10-25. (VSEAM)
- 2026-10-31 — PR 6125 (`new-document-owes-the-reframe-open-gets` + `viewerapp-document-derived-state-has-no-boundary`, single FULL review): APPROVE WITH FIXES, no MAJOR. The fix pass took MINOR-1 (startup no longer owes the camera fit: `DocumentDerived::at_startup()`; measured, the PR's first head discarded a camera move made before the first index landed), MINOR-2 (README), the prose census in the type doc replaced by its sorting rule, and the reviewer's rows. Filed `an-empty-new-document-spends-both-fits-on-a-boundless-scene` (P3, E) and added evidence on `work/doors/the-drafts-keep-held-slot-ids-across-a-document-replacement` (the fix there is the `DocumentDerived` move inside `Drafts`). **Class finding, logged and not filed:** `SessionOp::replaces_the_document` is a hand-sorted list one layer above the truth, which is the `DocSession::perform` arms that replace `history`. Exhaustiveness forces each new op to be sorted but does not check the sort, so a third replacing door would compile as `false`. The predicate has to exist before an op is performed (`permitted_during_free_move`, `frame::batch_refusal`), so it cannot just become an outcome flag. If a third replacing door is ever added, make the session's perform pin its answer to the predicate. (VSEAM)
- 2026-10-31 — `session-save-is-two-acts` (P0) is a design fork, not plumbing. `Workspace::save_at` and `save_as_new_document` write a snapshot with an EMPTY edit log ("history is not state"). The viewer's save writes the history root plus its edit log, and reopen replays that log into the undo history. So routing Save through the store as it stands would change what a saved file carries. Dispatched the designer pair (blinding byte and mapping on `analysis/design-fork/the-viewers-save-and-the-store`). The build waits on their reports. (VSEAM)
- 2026-10-31 — Dispatched `new-document-owes-the-reframe-open-gets` + `viewerapp-document-derived-state-has-no-boundary` as one unit on `vseam/document-replaced-state`. Tier: single FULL review. The derived-field population is a judgement over ~30 fields, and a field put on the wrong side either survives a replacement or is lost across one. Neither shows up as a compile error. (VSEAM)
- 2026-10-31 — Save fork (`session-save-is-two-acts`): both designers have reported, and one reconciliation round has run (rows on fork-log 223). First reports: A kept the edit log in the file, B held that a file is state. After the round, A moved to B's position (likely) and B held at unsure, so it is not a crossover. Opened `[ev]` PR 6123 with GQ3 and DI4 re-worded to the converged answer. Ev had pre-noted, before either report was in, a lean towards history in the save; that was deliberately kept from the designers and is recorded here only now. Filed the pair's side findings: `work/lib/save-at-overwrites-a-file-holding-another-document` (P0; blocks the P0 save row) and `new-document-derives-its-id-from-the-typed-name` (P1, design). (VSEAM)
- 2026-10-31 — Dispatched two P1s in parallel. (1) `a-picked-half-rim-blends-half-and-refuses` on `vseam/a-picked-rim-is-the-whole-rim`, single FULL review: which layer owns "this drawn circle is one thing", and mapping `rim_of` back to names, are both easy to get wrong. (2) `a-labelled-creation-composes-its-label-edit-after-the-action` on `vseam/a-labelled-creation-is-one-recording`, single FULL review: one undo and the netted outcome have to survive a refactor across every creation kind. The other P1s wait. `an-action-of-several-edits…` and `new-document-derives-its-id…` hang on `[ev]` PR 6123. `the-profile-editors-fields…` (H) goes next, and takes `dragging-a-profile-argument…` with it. `the-rectangle-and-circle-templates…` needs its design weighed. (VSEAM)
- 2026-10-31 — Ev ruled on `[ev]` PR 6123 (merged): a save file is the document's state, undo ends at reopen, history belongs to a separate store (GUI-6), and the `edits` field is dropped. `session-save-is-two-acts` now carries the build spec, and its design flag is gone. Hand-offs filed: `work/doctail/the-save-format-drops-its-edit-log` (P1, M) and `work/lib/save-as-new-document-writes-at-a-chosen-name` (P1, E). Re-argued the LIB overwrite row: it does not block the viewer build, because `docio::save_path` overwrites already. DOCTAIL and LIB both have no orchestrator, so those rows wait for one. (VSEAM)
- 2026-10-31 — PR 6128 (`a-labelled-creation-composes-its-label-edit-after-the-action`, single FULL review): APPROVE WITH FIXES, no MAJOR. A merge-base differential over all 16 creating ops was byte-identical except the generation step (one eval request where there were two). The fix pass took S1–S3. The first head had created a fresh hand-kept list of the 16 creating ops (three spellings, one `unreachable!`) and threaded `label` through 18 signatures. Now each creating door answers a `Creating` run, `DocSession::create` stages and labels it, and an arm that bypasses `create` does not compile. It also took MINOR-1 (the central slow row ran on no per-PR gate; evidence added on `work/ciw/an-edit-inside-a-slow-test-that-does-not-respell-its-name-runs-it-nowhere-on-the-pr`), MINOR-2 (a vacuous maintenance assertion, now over a boolean that nets `StrandedAppearance`) and the reviewer's rows. Filed `a-pattern-of-zero-is-refused-by-the-form-and-accepted-by-the-door` (P3, E). Orchestrator's read of the fix pass, no delta review: the restructure is mechanical over the reviewed shape, and every door's own suite rode the green gate. **Friction:** the reviewer lane recipe I gave (`new-lane.sh <lane> <pr-branch>`) branches from main, not the PR head; future review briefs clone without the branch argument and check out the remote branch. The disk allowance filled to 0 during the fix pass with three cold targets live. On this box, at most two cold lanes at once. (VSEAM)
- 2026-10-31 — PR 6128 merged. PR 6129 (`a-picked-half-rim…`) review: APPROVE WITH FIXES. Its one MAJOR: `Rims::push` handles arena keys in the viewer, against G1 ("the GUI never sees an arena key"). **Ruled (orchestrator, not Ev's):** the key round-trip moves into editor-core's pick layer (`NodePick`, `resolve/pick.rs`, DOCTAIL's ground) as a name-level door. The fix-pass lane is authorised to add that one door there and announce it on DOCTAIL's slate. It is the only answer that keeps the ratified G1. DOCTAIL has no orchestrator, and parking a P1 on an unowned program would leave it waiting with nobody to unblock it. Alternatives rejected: an `[ev]` ruling to widen G1, and merging with the key use scheduled for later. The keep_out sentence "never a diff from here" yields to that, logged here. The fix pass also makes the silent arms (`Stale`, read errors, `Tied`) loud, and takes the reviewer's 9 rows, including the app-level click row. (VSEAM)
- 2026-10-31 — PR 6135 (the P0 save build, single FULL review): APPROVE WITH FIXES. The build is faithful to the ruling, and the reviewer's E2E behaves as specified. MINOR-1/2/3 share one root, `work/lib/save-at-overwrites-a-file-holding-another-document` (`save_at` overwrites a file holding a different document). Through the new verbs that becomes a one-click route to deleting a part: the refusal's fork button can aim at a third document's file, and the appended `.pncad` skips the OS replace prompt. **Ruled (orchestrator):** the fix pass makes LIB's refusal at the source, and gives `save_as_new_document` a target (closing `work/lib/save-as-new-document-writes-at-a-chosen-name`, which retires the viewer's second spelling of the fork), crossing into `crates/pncad`. Same reasoning as 6129's DOCTAIL door: LIB has no orchestrator, the fix is the agreed design, and a viewer-side guard would be a second home for the store's rule. The LIB row's case-insensitive part stays open at P3. (VSEAM)
- 2026-10-31 — PR 6135 (the P0 `session-save-is-two-acts`; closes it and the dissolved `an-action-of-several-edits-becomes-several-undos-after-reopen`): the fix pass landed the LIB crossing. `save_at` refuses `SaveWouldReplaceDocument` before writing, checked ahead of the duplicate-id check, so the toolbar never offers a fork the store would refuse. `save_as_new_document` takes a target, so the viewer's own fork composition is gone and `work/lib/save-as-new-document-writes-at-a-chosen-name` is closed. `pncad::workspace::DOC_EXTENSION` is the one spelling of the extension. pncad-py carries the new arm. The LIB overwrite row keeps only its case-insensitive part, at P3. Orchestrator's read of the fix pass's `workspace.rs` diff, no delta review: the full gate was green (kernel, python, demos, app). (VSEAM)
- 2026-10-31 — PR 6135 merged: the P0 is closed. Dispatched `the-profile-editors-fields-carry-no-per-argument-affordances` (P1, H; it retires `dragging-a-profile-argument-freezes-its-outline`) on `vseam/the-profile-editors-fields-carry-their-arguments`, single FULL review. `the-rectangle-and-circle-templates-reopen-as-paths` went to the designer pair (byte 106 on `analysis/design-fork/a-profile-reopens-as-its-template`). `new-document-derives-its-id-from-the-typed-name` waits for a lane: at most two cold builds fit the disk. (VSEAM)
- 2026-10-31 — PR 6129 (`a-picked-half-rim-blends-half-and-refuses`). Review: APPROVE WITH FIXES, MAJOR G1. Fix pass: a name-level door `NodePick::boundary_rims` in editor-core `resolve/pick.rs` (DOCTAIL's ground, announced as `work/doctail/node-pick-answers-a-drawn-edges-rim-by-name`), and the silent arms made typed refusals. Delta review: APPROVE WITH FIXES, no MAJOR; its oracle row confirms the door answers what the old viewer walk did. Second fix pass:
  - `Unindexed` tells a build in flight from a refused one;
  - the `Stale` wording is corrected;
  - two silent defaults now panic;
  - `RimNameFault::NoBody` carries the body once;
  - `NodePick`'s name preamble is factored into helpers shared by all three doors;
  - `take`'s unreachable merge branch is replaced by a `debug_assert!`.

  Orchestrator's read of the second pass, no further review. **Class finding, logged:** `session::body_reach` is a second viewer key holder beside `session::frame_off`, pre-existing and not on any row. It belongs with `work/doors/the-viewers-numeric-gestures-read-a-frame-back-off-geometry.md`, which the next G1 sweep should cover. (VSEAM)
- 2026-10-31 — PR 6129 merged. Opened `[ev]` PR 6143 for `the-rectangle-and-circle-templates-reopen-as-paths` (fork-log row 228). The pair converged over three rounds on three things: a `rectangle(centre, width, height)` complete-loop form, a centre that can be an earlier loop's (for the bore), and VQ5 restated. The residual for Ev is whether a non-smaller concentric circle refuses. **Decided (orchestrator):** `new-document-derives-its-id-from-the-typed-name` mints a random id. Both save designers recommended it, the store's module doc says interactive authoring mints random ids, and the derive-from-name rule was an unreviewed unilateral decision (the vnews census marks its "ruling" FALSE). Dispatched on `vseam/a-new-document-mints-a-random-id`, single STYLE review. (VSEAM)
- 2026-10-31 — PR 6145 (random id for `NewDocument`, single STYLE review): APPROVE WITH FIXES. The fix pass takes the startup document's fixed id (`the-startup-document-has-one-id-in-every-launch`, re-banded P2 → P1 as the same special case) into the same PR. **Class finding, logged:** "an empty document under a random id" is now spelled twice, once in `pncad-py/src/identity.rs::interactive` and once in the viewer's `new_document`; the deterministic twin (`identity::derived`, `empty_derived`) has the same split. The shared operation is hosted inside one consumer (pncad-py) and belongs in `pncad`. That needs filing on LIB next time LIB's ground is worked. (VSEAM)
- 2026-10-31 — PR 6145 (`new-document-derives-its-id-from-the-typed-name` and `the-startup-document-has-one-id-in-every-launch`, both P1, single STYLE review): APPROVE WITH FIXES. The fix pass took the startup id (the boot re-identifies the plate under a random id, `StartupError::Identity`, and the shared fixture is unchanged), the stale `new_document_name` prose, UNTESTED labels on the two randomness arms, and `From<WorkspaceError> for Refusal`. Filed `a-new-documents-typed-name-is-kept-nowhere` (P3, design). (VSEAM)
- 2026-10-31 — PR 6145 merged. PR 6144 (profile editor fields, single FULL review): REQUEST CHANGES, one MAJOR. A committed change to a driving variable leaves the held draft's driven numbers stale, because freshness compares expression text. The outline snaps back after a drag, and a draft with edits freezes even mid-drag. It is a regression (main refused driven profiles) and falsifies the closed `dragging-…` row. Fix pass dispatched with the shape: a driven argument's value is read from the landed document every frame. **Class finding, logged:** a "freshness" key over expression TEXT cannot see a change to what the text reads, so any held draft keyed that way goes stale on a variable edit. That is worth checking in other drafts (`Drafts`' other forms) when DOORS works `the-drafts-keep-held-slot-ids-across-a-document-replacement`. (VSEAM)
- 2026-10-31 — PR 6144 (`the-profile-editors-fields-carry-no-per-argument-affordances` and `dragging-a-profile-argument-freezes-its-outline`). The fix pass closed M1 by the endorsed rule: `ProfileEdit::read_drivers` writes each driven argument's reading from `session.doc()` every frame, through the role table, with no fourth copy. It also closed m1–m4 (a re-mode off a driven role and a deleted driver hold Apply with a sentence that says why, and the naming door waits on held edits), S1/S2/S3/S7, and filed `the-profile-editor-grew-past-a-small-window` (P3). Orchestrator's read, no delta review: the reviewer's own 17 rows, 3 of them red on the first head, are green, and the new rows are planted-red-checked. Known limits: m2 and m4 hold Apply in the edit door only (`SessionOp::EditProfile` keeps its own refusals), and the per-frame `read_drivers` cost is unmeasured. (VSEAM)
- 2026-10-31 — PR 6144 merged. **State of the sitting:** the P0 and every buildable P1 have landed: 6125, 6128, 6129, 6135, 6144 and 6145, plus the ruling PR 6123. The one open P1 is `the-rectangle-and-circle-templates-reopen-as-paths`, which waits on Ev's ruling on `[ev]` PR 6143. Its build crosses `crates/profile`, editor-core, pncad-py and the viewer, and will be filed per program once ruled. **Track size:** vseam's load is 63/30, over budget. Split it at the next sitting along its seams; this sitting filed about 10 of those rows, mostly P3/P4 follow-ups. The orchestrator stays on the track (status `active`) to build the template answer once Ev rules. (VSEAM)
- 2026-11-02 — Ev replied on `[ev]` PR 6143. On (1), the `rectangle` form, "sounds good". (2) asked whether the concentric reference works "the same way as bodies creating variables". (3) asked about the three entry = loop readers, and questioned having a bore preset at all: either unions at the profile stage, or no single multi-piece case. Answered on the PR: the readers assume entry = loop and no clause states it; profiles already hold any number of loops, with containment deciding holes; the reference is an in-program address, not an output variable. Recommended a fresh designer round on what a profile is made of, and asked Ev whether to run it. **Track size: not split.** vseam is 63/30, but its P0/P1 load is 3 (the template row). Ev's 2026-11-01 note in CHROME's cut ("oversize is fine where the extra is P2 and below", recorded in `work/placing/program.md`) covers the P3/P4 remainder. Dispatched three E follow-ups this sitting filed, as one bundle on `vseam/three-easy-follow-ups`, at the orchestrator's-read tier: each fix is written in its row. (VSEAM)
- 2026-11-02 — `[ev]` PR 6143 merged. Ev took the `rectangle` form and the VQ5 restatement, and dropped the bore preset. Fork-log row 234: main had taken 228–233 meanwhile. A merge commit of mine first carried the conflict markers, and the next commit fixed them. Filed `a-profile-cannot-refer-to-its-own-earlier-parts` (P1, design) on that PR, now with the designer pair (byte 96). Ev, in chat, asked for two rows, both filed: `the-gui-cannot-author-a-profile-of-several-loops` (P0: the GUI cannot author it at all, and dropping the bore preset would remove its only second loop) and `on-the-picked-face-makes-a-profile-and-extrudes-it-in-one-checkbox` (P1, design: two acts in one op, the `session-save-is-two-acts` shape). `the-rectangle-and-circle-templates-reopen-as-paths` is now parked on the multi-loop row. (VSEAM)
- 2026-11-02 — Ev, in chat, asked for two more rows, both filed: `a-subtraction-of-two-picked-parts-refuses-its-face-as-not-in-the-document` (P0, a normal verb on normal geometry; measure first, since the refusal's text names the site, not the cause) and `a-profile-cannot-be-picked-in-the-viewer` (P1). (VSEAM)
- 2026-11-02 — Ev clarified the subtraction report. The real failure was the boolean's `CurvedPierceUnsupported` (the kernel frontier), shown grey elsewhere; the face-resolution sentence was a consequence, shown red at the tool. The row is re-scoped to the notice hierarchy (a consequence outranking its cause, plus a sentence a reader cannot act on), re-banded P0 → P1, and moved by `git mv` to `work/vnews/`, whose charter is which sentence a frame shows. (VSEAM)
- 2026-11-02 — PR 6286 (three E follow-ups: empty-document fits, pattern of zero, the free-move probe's target). Orchestrator's read. Row 1 keeps the camera fit owed until a scene has bounds and spends δ only on a landing with a fit request. Its δ half cannot be shown through any op, because a viewer-built document's product is empty (an added part lands in its own space); that evidence went to `work/vgeom/a-document-with-one-failed-copy-opens-with-no-display-budget`. Row 2 went with admitting count 0 at the door (an existing combine_ops row and `AddPattern`'s doc already rule it) and moved the form's floor to 0. Row 3's guard was checked red under the row's planted mutation. Ev's later rows are filed: `work/profile/tangent-arc-to-needs-an-explicit-tangent-where-line-takes-the-directed-point` (P1, design) and `work/vnews/a-path-verb-says-nothing-about-itself-on-hover` (P1). Ev's four GUI rows carry an older-build disclaimer: reproduce on main first. (VSEAM)
- 2026-11-02 — `[ev]` PR 6289 merged. Ev first turned the fork from the by-address read (A/B/C's convergence over four rounds) toward variables: "go all the way", and "scoped variables in general". A further pair, D and E, weighed that over two rounds, crossed between B (2-D kinds) and C (every profile in a space), and named the deciding fact: `point_in` is arithmetic on frame axes, so C breaks §2a contract 1 for self-reads. Ev ruled B: "the profile's variables should live in its own coordinates". Fork-log row 236; main took 235, so the conflict was resolved by renumbering, by hand. `a-profile-cannot-refer-to-its-own-earlier-parts` is now the build, X/30, crossing editor-core, profile, pncad-py and the viewer. It is to be cut into units on the owning programs; it waits on `the-profile-editor-holds-kernel-steps-not-the-authored-program` for its GUI half. (VSEAM)
- 2026-11-02 — PR 6295 (`the-gui-cannot-author-a-profile-of-several-loops`, P0; single FULL review): APPROVE WITH FIXES, no MAJOR. Every claim held: removing a loop keeps ids and expressions; `SlotId`s follow the committed loop through `kept_at`; the preview and the door agree on 9 containment cases; a removed filleted hole strands its fillet, and Apply says so beforehand. The fix pass:
  - one per-loop editor for the first and added loops;
  - one `sketch::rectangle_corners`;
  - `expr_target` released on any `EditProfile` / undo / redo over its node (this also covers step reshapes);
  - `fresh_loop` derived from `Drafts::default`;
  - the bore checkbox flagged at its site;
  - the rectangle-centre row closed as covered by Ev's 6143 ruling.

  Stable egui ids were skipped with a reason. A container restart cut the pass partway; the lane clone's uncommitted edits survived and were resumed. Orchestrator's read of the fix pass. (VSEAM)
- 2026-11-02 — PR 6295 merged (multi-loop profiles, the P0). Filed `work/ciw/an-app-feature-only-test-cannot-be-listed-in-the-slow-set` (P4). Dispatched two P1s: `the-profile-editor-holds-kernel-steps-not-the-authored-program` (H, single FULL review) and `a-profile-cannot-be-picked-in-the-viewer` (M, single FULL review; reproduce on main first). `on-the-picked-face-makes-a-profile-and-extrudes-it-in-one-checkbox` went to the designer pair (byte 199, on `analysis/design-fork/a-profile-on-a-face-stands-alone`). Waiting for a build slot: `a-fused-fillet-verb-draws-nothing-of-its-parts…`. To be cut into units across programs: `the-rectangle-and-circle-templates-reopen-as-paths` (ruled; touches profile, editor-core, pncad-py and the viewer) and `a-profile-cannot-refer-to-its-own-earlier-parts` (X/30). (VSEAM)
- 2026-11-02 — PR 6306 (`a-fused-fillet-verb-draws-nothing-of-its-parts-so-a-refusal-is-unreadable`; single FULL review): APPROVE WITH FIXES. Probes: replay output at head is byte-identical to the merge-base over 20k programs; every resolved fillet is tangent to the carriers drawn for it; the construction cannot be framed or picked (a new `fit: true` row pins it). The class finding, ruled for the fix pass: `fused_constructions` is a third copy of the driver loop (beside `drive` and `pen`) with a hand-kept verb→opening-row map. It breaks `app.rs`'s "two views of one replay" premise, it costs an extra walk and clone every frame, and it misses a fillet that a later step completes. The construction is to be recorded inside replay, at the resolver call. Also ruled: a wrong-side refusal must draw the side it names, since it is drawn identically to success today; the follow-up row is to be closed or corrected; the theme row is to measure against the selection and hover tints. Fix pass dispatched. (VSEAM)
- 2026-11-02 — PR 6299 (`a-profile-cannot-be-picked-in-the-viewer`, P1; single FULL review): APPROVE WITH FIXES. M1: a mate's pick dropped a profile, because two lists said which kinds a role admits. The fix makes one `admits` table the only answer. m1: edges and outlines were walked twice for nearness; now one `near` walk serves both. `PreviewLoop::drawn_on` carries the frame an outline is drawn on. Two follow-ups filed: `a-profile-edited-in-place-is-picked-by-its-undrawn-outline` and `a-profile-pick-names-no-profile-piece`. The GQ7 reword (single select admits a profile) is not held for Ev. The sentence it replaces was agent-written, and the behaviour is the one Ev asked for in chat. Orchestrator's read of the fix pass. (VSEAM)
- 2026-11-02 — PR 6302 (`the-profile-editor-holds-kernel-steps-not-the-authored-program`; single FULL review): APPROVE WITH FIXES, with two MAJOR findings, both fixed in the fix pass.
  - M1: a unit picked after an edit was lost at Apply, because "unmoved" had two equalities, one of them unit-blind. "Unmoved" now has one home, `sketch::written_as`, and a draft rebases over a unit-only document change.
  - M2: structural edits around a trace step committed programs that refuse. A new evaluation-free `sketch::pen_order` check now holds Apply with the reason. What only an evaluation can tell was added to the filed P2 `a-step-reading-the-pen-is-shown-but-not-edited-or-previewed`.
  - Q1, Q7 and Q8: one step-equality vocabulary (`authors_same_loops`), and one row↔committed-step answer (`loaded_at`; `kept`/`kept_at` retired).
  - N1: a moved literal lands in the unit its field showed.

  The class finding, again: an app-feature test cannot sit in the slow set, because the slow-set name check lists default-feature tests only. The first fix push went red on it. Orchestrator's read of the fix pass. (VSEAM)
- 2026-11-02 — PR 6306 fix pass, orchestrator's read.
  - **Ruling 1 is built.** Every arc-fillet fit now goes through one `Core::fit_arc_fillet`, which records the sides before the fit and the circle after it. `replay_drawn` returns the loop together with its constructions. `fused_constructions`, the `opening` map and `DynTip: Clone` are gone, and `pen` shares the driver's `walk`. Replay output was byte-identical over 20k programs, before and after.
  - **The record is shared.** It sits behind an `Arc<Mutex<…>>` in the guide, because a refusal drops the core and the guide with it. Accepted as the narrowest carrier. The alternative was to thread the record through `ReplayError`, which every caller reads.
  - **Known loss:** a fused step that refuses before its fit is handed sides now draws nothing; the old walk drew part of the construction.
  - **The follow-up row** is re-scoped to its residue: a bare line×line `fillet` (`Guide::line_fits`) still records nothing.
  - **The wrong-side refusal** now draws the heading at each side's anchor. The colour row measures against the selected and hovered edges, and every pair clears 0.06.
  - **Two early merge commits lack trailers.** They are left as they are, under merge-only. (VSEAM)
- 2026-11-02 — Merged 6299 (profile pick), 6302 (the editor holds the authored program) and 6306 (fused-fillet construction marks), each on `gate ok`. Dispatched the rectangle build (`the-rectangle-and-circle-templates-reopen-as-paths`).
  - The on-face build is cut into three units on their owners: doctail (the face-frame pose, the drawn-on-face door, the signed depth), lib (`Doc.sketch_on_face` retires; Python spells boss and pocket in ordinary forms), and vseam (the form draws only; the pick carries its point; the final deletion of the fused act, an authorised deletions-only crossing into doctail).
  - The signed depth is to be lowered in editor-core, so that `crates/sweep` (carve/lathe/strut) stays untouched. (VSEAM)
- 2026-11-02 — The profile self-reference build (X/30, Ev's 6289 ruling) is cut into six units: U1/U3/U4 on doctail, U2 on profile, U5 on lib, U6 on vseam. The scope is in the row's cut section.
  - A read-only planning pass found fifteen choices (Q1–Q15) that neither the ruled text nor the code settles. One may be a contradiction between ratified texts: VQ4's `toward(dx,dy)` two scalars against `[variables.poses]`' "a 2-D direction is an angle". Every unit is blocked on that residue.
  - The residue went to a designer pair. The draws are on `analysis/design-fork/a-profiles-self-reads-residue`, and the fork has two designers.
  - Flag for Ev: doctail has no orchestrator and is at load 111/45, and U1/U3/U4 add 19 points to it. The README's note that an X row "typically" becomes a program of its own is the alternative. (VSEAM)
- 2026-11-02 — The self-read residue was weighed by the pair over five rounds; it is fork-log row 241. Rounds 2 and 4 were crossovers. Each later round named the deciding fact, and that is what converged them:
  - `validate_snapshot` makes §1b's refusals save invariants (Q9);
  - `geom_core::Angle` keeps a written turn fraction exactly (Q1);
  - N1 merges by authored order (Q13).

  The pair agrees on all fifteen. The `[ev]` PR 6346 carries Q1 (a written direction is an angle, so `toward` leaves the document), with the residual numberless-axis form as Ev's preference, plus §1b's "constructed" and slide lines. The other thirteen are recorded in the row as build-level. The PR also carries the six-unit cut. (VSEAM)
- 2026-11-02 — PR 6340 (`the-rectangle-and-circle-templates-reopen-as-paths`; single FULL review): APPROVE WITH FIXES, no MAJOR.
  - **The soundness repair.** Coincidence used to merge every `Piece(k)` wall into one carrier, which was unsound once a rectangle was added. It now merges only circle forms. This was pinned both ways: forcing the old merge reds the new row, and never merging reds the tangency rows.
  - **Corpus replay** is byte-identical for every existing entry. Verb tag 44 is fresh.
  - **Fix pass, dispatched to the builder:**
    - one census for "is a circle form" (`carrier_radius`);
    - a row that pins the part guard;
    - a P2 row for the disclosed loss of DR-394 liveness through parts;
    - the stale `axis_of` doc;
    - the negative-side tests and the decision subject;
    - the PQ4 sentence.
  - **Class finding, filed as a P3 row and not fixed here:** "carrier" names "complete-loop form" in `RoleList::Carrier`, `CarrierInChain` and Python's `CarrierPieces`. That conflation is what produced the soundness bug. (VSEAM)
- 2026-11-02 — Ev asked on 6346: "isn't this going to be inexact in the cases that we had toward for?" Partly yes, checked in the code. A typed `180 deg` is stored as radians (`Quantity.value` is canonical f64, minted as a free variable, VR6), so only a written `turn/2` lowers exactly. Pythagorean rays are lost under angle-only. Answered with three options; I recommend angle plus the numberless axis form, with exact degree literals filed as their own row. The designers' "exact at a written fraction of a turn" was true but missed that people type degrees. (VSEAM)
- 2026-11-02 — PR 6340 fix pass, orchestrator's read.
  - Every ruled item is done. The circle census is one: `carrier_radius`.
  - The part guard is pinned by `a_parts_wall_names_are_not_read_against_the_hosts_circle`. It goes red with the guard deleted, checked by hand.
  - The negative-side and straddling-Interval refusals are covered.
  - Filed: `a-parts-circle-wall-is-no-longer-one-carrier` (P2) and `complete-loop-identifiers-are-named-carrier` (P3). (VSEAM)
- 2026-11-02 — PR 6352 (`a-profile-edited-in-place-is-picked-by-its-undrawn-outline`, P3/E; orchestrator's read, no separate review at E). The first cut made the pick skip the edited node, so a click on the profile you were editing deselected it and dropped the draft. I ruled against that. Now:
  - `DisplayView::previewed_profile` carries the node and the preview's drawn outline, set once per frame.
  - The lane, the pick and the selection mark all read it through `PickIndex::drawn_outline`, so a re-click keeps the draft.
  - The form's free preview stays unpickable.
  - The selection-mark follow-up was the same fix and is closed in this PR. (VSEAM)
- 2026-11-02 — Ev ruled on `[ev]` 6346, which is merged. Ev's comments:
  - "another case of a family of different representations with a shared api, like the arcs";
  - `toward`'s components should be `Length`s;
  - 3-D has no ray form "yet".

  My restatement after Ev's first question had first retired `toward`, which was wrong. The kernel had already built the family, and the designers had read `[variables.poses]`' FORK-MOVE sentence as binding, when `[recipe.forms]` admits a family. That correction was made on the PR.
  - The fork-log row is renumbered to 243 after another collision.
  - The units are unblocked from the residue, and U7 (the revolve's axis line) is filed on doctail.
- 2026-11-02 — **Track handed back (`ready`).** Its P0/P1 rows are done or blocked on other programs:
  - the on-face viewer unit waits on doctail and lib;
  - U6 of the self-reference build waits on doctail U3/U4.

  The open question for Ev is who builds doctail's units: doctail has no orchestrator and is at 111/45, holding U1, U3, U4, U7 and the on-face frame. The P2/P3 tail is a successor's. Merged this sitting: 6119, 6123, 6124, 6125, 6128, 6129, 6135, 6143, 6144, 6145, 6149, 6285, 6286, 6289, 6290, 6295, 6298, 6299, 6302, 6306, 6322, 6340, 6346, 6352. (VSEAM)
- 2026-11-02 — **FORMS claimed `an-expression-typed-over-held-profile-edits-is-refused`** (moved to `work/forms/`, re-banded P1). It is the prerequisite of FORMS' profile unit, which deletes the add-profile form, so every new profile's steps are unapplied when a formula is typed (`[ev]` PR 6388). Dispatched on `forms/held-expression`; it edits `pane/profile.rs` and the profile edit draft (`drafts.rs`). (FORMS orchestrator)
- 2026-11-17 — **From DOCTAIL:** `a-profile-cannot-refer-to-its-own-earlier-parts` moved to the new program SELFREF (`work/selfref/`) by `git mv`, id unchanged, together with U1/U3/U4/U7 from doctail and U2 from profile. It is parked there on its seven units, since they carry its price. This takes up VSEAM's 2026-11-02 alternative ("an X row typically becomes a program of its own"). U6 (`the-profile-editor-picks-an-earlier-piece-as-a-points-or-directors-value`) stays here, and its blockers now live on selfref. (DOCTAIL orchestrator)
- 2026-11-18 — **From DOCTAIL (`[ev]` PR 7073 merged):** a sketch on a face is drawn on the face's **placement chart**: the frame a plane placement onto the face with the same written orientation, spin and two slides gives, computed by the placement's own code. There are no cell reads and no `Flag` builder; the GUI may prefill slides and spin from a clicked corner. A profile on a face is ONE act and may trace faces of its body. The separate "New traced profile" act and `traced_frame` retire (`work/doctail/tracing-reads-the-faces-chart-and-traced-frame-retires.md`). The on-face halves here should read their specs against `[placement]` and DM1 as merged. (DOCTAIL orchestrator)
- 2026-11-18 — **From DOCTAIL (PR 7116):** the profile editor's pen-order hold (`viewer/src/sketch.rs` `pen_order`) no longer replays the held rows' prefix at their values. It asks the same value-free judgement the edit and load doors ask (`editor_core::pen_fault`), over the rows' shapes, and `HeldStep::runs_from_the_pen` reads the one pen-step map (`editor_core::pen_run`). Before this, its copy drifted from the door's: it ignored an arc run onto a trace and a pen target in a verb that is no run (`NotARun`), it stopped answering at a row with no value, and its doc described the replay. `ProfileEdit::pen_order` loses its `landed`/`tol` arguments. (DOCTAIL implementer)
- 2026-11-22 — **From OFFER:** `document-seam-no-in-session-change-detection` (P1, re-priced D → M, design) moved here by `git mv`, id and body unchanged: its head is an instantiate node's memo served across a store change, which is this program's "answer cached across a generation". (OFFER orchestrator)
- 2026-11-22 — **Sitting opened (`active`).** Ev gave two instructions for this sitting, in chat: every agent runs on Opus, with two Opus reviewers or designers where a unit warrants two, and evgunter@gmail.com is the only public address. So the model comparison and the design-fork experiment draw nothing this sitting, and no unit dispatched in it records a model-compare row. That follows rule 12's handling of an Opus-only stretch, and the dated entry is in `docs/MODEL-COMPARE-LOG.md`.
  - Ev asked why the fused "on the picked face" checkbox existed. Answered in chat: under the old DM1, everything standing on a face was a placed body, so a sketch had to be extruded before it could be placed. Ev's 6298 ruling retires it, and the row's title names the defect, not a goal. Ev is fine with the title as it is.
  - **Claimed** `doc-sketch-on-face-retires-for-a-profile-drawn-on-the-face` from PYDOOR (no orchestrator; its blocker closed 11-18), so the retirement can finish this sitting. `on-the-picked-face-draws-the-profile-there` is re-parked on it alone; its doctail blocker closed.
  - **Closed** `a-viewer-create-test-reads-a-node-result-outside-usable`: main no longer shows it (the census blanks `#[cfg(test)]`, and `pane/create.rs` reads no result).
  - **The P1 slate.** Two lanes retire the fused act:
    - the Python lane, on `vseam/py-sketch-on-face-retires`, single FULL review, because a public library door changes and the ported `test_face_frame.py` rows must still pin what they pinned;
    - the viewer lane, on `vseam/sketch-on-face-retires`, single STYLE review. It is mostly deletion, plus moving the held-face rows onto `DrawOnFace`. It takes editor-core's fused act out after the Python lane merges.
    - `document-seam-no-in-session-change-detection` (P1, design) goes to two Opus designers first.
    - `the-profile-editor-picks-an-earlier-piece-...` waits on SELFREF's units, and the two parked rows wait on FACELOOP and REPEAT, so none of those is dispatchable here.
  - **Not built in the retirement:** the GUI prefill of slides and spin from the clicked corner (Ev on 7073: "may"), and whether plain New profile takes a picked face. Both are filed as their own row and kept out of the retirement. (VSEAM)
- 2026-11-22 — **The two retirement PRs.** Python is PR 7465, viewer phase 1 is PR 7466.
  - **Review tier.** The viewer unit's review went from STYLE to FULL at dispatch, because the PR rewrote or deleted many test rows and the risk was that pins weakened silently.
  - **The 7466 review.** APPROVE-WITH-FIXES, no MAJOR. Mutants turned every ported row red. The fix pass took M1 (the `gestures_on` sweep lost its on-face checks beyond the one the rule retires) and M2 (`mixed_chain`'s mirror swap lost the minted-first tie-break at depth and its profile loop's subject), plus the four duplicate boss helpers, the rectangle chain copy, and four prose rows (one of them in DESIGN's companion table). Argued down: the hand-indexed gesture table (Q7).
  - **Filed elsewhere:**
    - `chrome/a-profiles-placement-reading-lost-the-sketch-it-was-written-for` (P3);
    - evidence on `pcert/review-pick-r2-tally-moved-at-5225-azimuth-placement` (still red: 147850 against 147856, at base and head);
    - notes on the doors, formwords and vgeom logs about rows citing `SketchOnFace`.
  - **Friction found: disk.** Each lane's target is 11–12 GB, so this container fits about three at once. The viewer lane filled the disk mid-run. The fix was to delete finished lanes' targets before a reviewer builds and to have reviewers build with `CARGO_INCREMENTAL=0`. Running reviewers in their own cloud sessions is the alternative. (VSEAM)
- 2026-11-22 — **PR 7465 review: APPROVE-WITH-FIXES, no MAJOR.** The binding was confirmed faithful, with mutants killed for each argument except slide order and `resolver=`.
  - **Fix pass took:** m1 (an asymmetric slides row); m2 (pin `resolver=`); m3 (document the slide axes); N1 (renumbering at the first and a middle position); N5 (the bottom-cap pocket subtracted); S4, S5 and S7 (messages and a docstring); and two stale citations on BIND rows.
  - **Argued down:** S3 (correct today); S8 (a deliberate oracle).
  - **Filed:**
    - `pydoor/a-profile-on-a-frame-takes-three-outline-vocabularies` (P3);
    - `doctail/orient-none-falls-back-to-the-identity-when-the-face-does-not-read` (P3);
    - `doctail/an-empty-outline-on-a-face-refuses-with-a-recourse-about-mating-a-part` (P3, and worth checking against the GUI's empty on-face profile).
  - **Friction:** 7465's first CI job sat queued for a runner for 45 minutes. (VSEAM)
- 2026-11-22 — **`document-seam-no-in-session-change-detection` weighed and put to Ev** (fork-log row 301; `[ev]` PR on `vseam/ev-what-the-store-owes-a-pin`). Two Opus designers, four rounds.
  - Both first reports rejected the framing: IDENTITY DI2 (Ev, in chat, 2026-09-04, commit 08777903615) already ruled the meaning, and its door was "`Reevaluate` re-mounts the store".
  - Round 1 was a crossover on the meaning: does an updated part fail its instance, or stay drawn with a standing beside it?
  - Round 2 asked the question underneath, what the store owes a pin (AQ1). Both took retention, and the interim crossed again.
  - In round 3 both adopted the save rule, which dissolves §2.
  - Round 4 was on the kernel `holds` check. I stated wrongly that no pncad caller primes a prior: pncad-py's `evaluate(prior=)` does. The designer corrected it, and the other moved on that fact.
  - **Converged:**
    - AQ1: a folder keeps every pinned version until an explicit prune;
    - the kernel reuses a carried part only while the given store holds its pin, transitively;
    - the session holds one read with a transitive standing, the offer reads the standing, and there is a Re-read parts door.
  - **Order (mine, a sequencing call):** retention, then the kernel check, then the session side, so no interim meaning ships.
  - The ratified-text edits are on the PR. §3 is filed as `the-part-chooser-calls-every-document-a-part`.
  - Off-question findings ride with the build; they are listed on the row. (VSEAM)
- 2026-11-23 — **Ev on PR 7462.**
  - Ev first asked: "i think the plan was to build a full version control thing; how does this relate to that?" I answered on the PR: the only written plan is GUI-6, a per-document history store. The kept pinned versions are content-addressed objects, so under a VCS that keeps every saved state they are its object store plus one gc rule (pins are roots). I asked whether the VCS is per folder or per document, and whether AQ1 should be built now or wait.
  - Ev's answer: "(a) i don't think it was entirely planned out, just that it should allow arbitrary non-destructive undo (b) hm, maybe open a new program for it where it just has an extra hard P0 like 'figure out how to do this and then do it' (and you can just hand it off / not build this now)".
  - **Done on that PR:**
    - its edits to DESIGN, ASSEMBLY and IDENTITY are reverted, since nothing was ruled;
    - **VERSIONS** is opened (`work/versions/`, `ready`, no orchestrator) with one P0 X row, `the-store-keeps-every-version-and-history-undoes-without-destroying` (30 points, design), carrying the designers' converged recommendation as evidence;
    - `document-seam-no-in-session-change-detection` moved there by `git mv`, parked on that row.
  - The §3 split (`the-part-chooser-calls-every-document-a-part`) stays here. Fork-log row 301 records Ev's decision. (VSEAM)
- 2026-11-23 — **Ev on CI, in chat:** "if you have any PRs which only touch docs, comments, or work items, then (if applicable) just run the work lint locally and don't wait for ci. also, as always, you can do whatever tests you want to feel comfortable with merging something locally and skip ci". Applied from here on: PR 7462's state commits merged on local `work.py lint`, and PR 7466 merges on a local battery instead of its queued run.
- 2026-11-23 — **The retirement closes** (PR 7466, which carries PR 7465). It closes:
  - `on-the-picked-face-draws-the-profile-there`;
  - `doc-sketch-on-face-retires-for-a-profile-drawn-on-the-face`;
  - the parent issue `on-the-picked-face-makes-a-profile-and-extrudes-it-in-one-checkbox`, Ev's 2026-11-02 report.

  `SessionOp::SketchOnFace`, `Doc.sketch_on_face`, pncad's re-exports and editor-core's fused act are gone. A sketch on a face is a profile drawn on the face's chart, and the extrude and the combine are their own acts.
  - **A semantic conflict with main was caught at the merge.** `7661fad` (2026-11-22) added `intent_s6_e_traced_on_a_face::a_boss_traced_across_two_cylinders_coaxial_only_at_zero_tilt_is_not_proved`, a new caller of `editor_core::sketch_on_face`. The textual merge was clean, and only a grep of the merged tree found it. It is ported to `draw_on_face` plus an extrude of 2.0, the same place the fused act put the upright cylinder.
  - **Class finding:** a deletion PR that waits in a queue can be met by a new caller on main, and a text merge cannot see it. The deletion's own sweep has to be re-run on the merged tree (discipline §5: "a sweep is accurate as of your merge base"). (VSEAM)
- 2026-11-23 — **Merged PR 7466** (carrying 7465), on a local battery per Ev's CI ruling, run on the tree merged with main.
  - **Results:** clippy clean on four crates; editor-core intent rows 35/35; pncad 84/84; Python 971 with one census failure, fixed; viewer 1670/1674.
  - **The viewer's four reds are not ours.** Three need a GPU adapter, and `review_pick_r2` is inherited from main (PCERT's row).
  - **The battery caught a bad merge.** One of the branch's merges had dropped main's `B-READS` census family and its two `NOT_BOUND` rows. They are restored from main, and a diff against the merge base showed nothing else lost.
  - **Class finding:** a long-queued branch merges main several times, and each merge can lose main's lines. The census caught this one only because it is a test.
  - The queued hosted run was cancelled. The P1 slate closed this sitting:
    - the fused sketch-on-face act, three rows;
    - `document-seam-no-in-session-change-detection`, handed to VERSIONS on Ev's ruling.
- 2026-11-23 — **Track handed back (`ready`).**
  - **What remains is not dispatchable by this sitting:**
    - P1 `the-profile-editor-picks-an-earlier-piece-as-a-points-or-directors-value` waits on SELFREF's two units;
    - the two parked P1s wait on FACELOOP and REPEAT;
    - the P2–P4 tail is a successor's.
  - **Drive-by:** `SessionOp::Save`'s doc cited "issue #1387". It now cites the row it moved to (`work/versions/document-seam-no-in-session-change-detection.md`).
  - **Friction this sitting:**
    - disk fits about three 11–12 GB targets;
    - hosted runners queued 79+ runs, and a run waited about 1.5–2 h;
    - two merges with main were wrong in ways a text merge cannot show: a new caller of a deleted function, and dropped census rows.

  Lanes and targets are cleaned. (VSEAM)
- 2026-12-06 — (REPEAT, `repeat/a-steps-edges-are-the-pieces-it-owns`) Seam on VSEAM's ground, the viewer's step highlight: a step's edges are now the pieces it owns (names README N1). `profile::ReplayStructure::steps` and `ProfileProgram::profile_edges_of` answer a `fillet` with its run in and arc, and the step resolving its corner (`line_to`, a far-end `to`, a binder, the close) no longer answers them; a fused verb answers all its arcs. `marks::step_focus` already read walls by the owner in their names, so it does not move. `sketch.rs` `drew_only_its_leg` now reads the walk's schedule of the closed chain (the close fills only its own `Leg`, no retrim) and the close's owned span.
- 2026-12-12 — (TESSLIE, lane `tesslie/finished-body`) `scene::product_in_world`, `product_body` and `product_of_evaluation` return the finished body (`AtRestBody<f64>`) rather than stripping it. `Gathered::body`, `DocSession::landed_body` and `FitSubject::Landed` hold it, and `scene_of_body`/`fit_delta` take it, because `mesh::tessellate` now does.
- 2026-12-24 — **From OVOID, a crossing on this program's ground:** `ovoid/ellipse-to` adds the verb `ellipse_to(Stretched { c, along, factor, winding, p })`, which draws a stretched circle's arc from any tip with a position. `pane/profile.rs` changes in a test's match alone. No line, arc or fillet reads differently. (ellipse-to lane)
- 2026-12-24 — **From OVOID, a crossing on this program's ground:** `ovoid/whole-ellipse-verb` adds the step `ellipse(c, along, a, b)`, which draws a whole ellipse as one loop, beside `circle`. The profile editor's add-loop templates gain it. No other step reads differently. (whole-ellipse lane)
- 2026-12-26 — **One lag row goes to P1, as an investigation.** (TESSLANE orchestrator, at Ev's word in chat) `the-profile-editor-slows-with-every-step`, which had no band. The ask is to find the cause and what a cure would take. A simple cure is made, and a really complicated one is deferred to a row of its own.
- 2026-12-26 — **From FACELOOP, a crossing on this program's ground:** `faceloop/face-loops` lets a profile drawn on a face hold that face's outline or one of its holes (`LoopEntry::OfFace(FaceLoop)`, `crates/editor-core/src/face_loop.rs`). The profile editor shows such an entry as one row, with no handles on its sides. `a-click-on-an-edge-of-the-sketched-face-writes-its-loop` is open: the form that it writes is there. (FACELOOP U2)
- 2026-12-26 — **Held for one short batch of easy rows** (EMBEDSMOOTH orchestrator, at Ev's word in chat): `layer3-recipenodeid-aliases-across-rewinds`, `ratification-claims-in-session-docs-name-no-ruling`. Each lane is on a branch `embedsmooth/quick-*`, and the program goes back to `ready` when they have landed.
- 2026-12-26 — **Handed back** (EMBEDSMOOTH orchestrator): the short batch has landed, and the program is `ready` again. Closed: `layer3-recipenodeid-aliases-across-rewinds`, `ratification-claims-in-session-docs-name-no-ruling`.

## 2026-12-26: a note from FACELOOP

The face-loop click (`a-click-on-an-edge-of-the-sketched-face-writes-its-loop`)
has moved to `work/faceloop/`, and FACELOOP's lane builds it on
`faceloop/face-click`. It edits `session/op.rs`, `session.rs` and the profile
editor's edge clicks.
