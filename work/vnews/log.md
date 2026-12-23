# VNEWS — log

Newest entries at the bottom; the tail is the program's live status.
Plan: `work/vnews/plan.md`. A/B band 5200–5299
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

- `a-disabled-control-says-why-in-four-shapes`
- `a-fold-row-composes-a-producer-with-a-dead-door`
- `converged-recourse-has-no-home`
- `document-news-has-no-home`
- `environmental-facts-answer-usable-as-a-bool-with-the-reason-elsewhere`
- `is-instance-collapses-absent-and-wrong-kind`
- `one-line-one-subject-loses-a-mixed-frames-expiry`
- `outstanding-and-progress-are-two-three-state-enums-one-hop-apart`
- `rank-one-discards-the-frames-other-news`
- `ranked-and-unranked-verdicts-are-one-type`
- `seat-line-spells-the-list-mark-as-a-literal`
- `the-new-document-button-states-its-refusal-twice`
- `tone-is-a-value-in-frame-and-a-comment-in-two-panes`
- `viewer-preview-names-a-verb-by-its-variant-identifier`

The charter that makes these one program, and the sentence that is true
of them and false of the other three tracks' rows, is `plan.md`
§Charter. The band 5200–5299 is claimed in `docs/MODEL-AB-LOG.md` in the
commit that opens this program, per that entry's own rule.

No unit is cut and no branch exists yet. The first dispatch claims its
ordinal from the band above and records it in `docs/MODEL-AB-LOG.md`
if the posture ever changes; under the inherited posture it records no
row.

## 2026-09-19 — opened for work; wave 1 dispatched (four lanes)

First dispatch. The session read `work/README.md`,
`docs/prompts/implementer-discipline.md`,
`docs/prompts/reviewer-style-lane.md` and `work/view/plan.md`'s
register in full before writing a brief, and re-derived every wave-1
row's premise and fix site against the tree rather than against the
row. Four of the fourteen rows moved as a result; `plan.md` §Order's
new subsection records which and why.

**Review tier per unit, with its reason** (protocol v7 item 5, and
`plan.md` §Review posture as amended in this commit). This program runs
no duals, so no unit draws an ordinal and the band 5200–5299 stays
empty:

| unit | tier | why |
|---|---|---|
| `seat-line-spells-the-list-mark-as-a-literal` | style | one constant substituted for its own value; the two halves of each item cannot contain the mark, so there is no wrong answer available |
| `is-instance-collapses-absent-and-wrong-kind` | style | the door's shape is the defect and its one caller early-returns for both states, so nothing observable changes; the sweep is adjudication, not a claim about behaviour |
| `tone-is-a-value-in-frame-and-a-comment-in-two-panes` | style | a rule stated in a comment becomes a value read from one; the rendering is asserted where it matters and a wrong tone reads as a wrong colour, not a wrong fact |
| `a-disabled-control-says-why-in-four-shapes` | **style + correctness arm** | a census whose failure mode is a population that looks complete and is not — a confident wrong answer, which is this program's stated trigger — and its rule decides three other rows |

**Wave 1 is file-disjoint by construction.** `seats.rs` ·
`display.rs` + `pane/properties.rs` · `tree.rs` + `pane/features.rs` ·
no source file at all. **No lane touches `frame.rs`**, which is
deliberate: six of the remaining rows edit it and serializing them is
cheaper than conflicting.

**Filed by this sitting:**

- `work/view/viewer-src-files-no-successor-claims` — eleven
  `crates/viewer/src` files are claimed by none of the four re-scope
  successors, three of them live sites for rows the split handed out.
  Filed on VIEW's slate because the allocation was VIEW's act and
  finishing it is a precondition of its exit walk, the shape
  `the-lane-register-has-no-home-after-views-directory-goes` already
  has.
- `crates/viewer/src/tree.rs` claimed into this program's `paths` in
  this commit, because `tone-…`'s fix lands there and it was in
  nobody's territory. The other ten unclaimed files are left for that
  row to sort rather than swept up here.

**Two rows are not this program's to land, and the order said they
were.** `converged-recourse-has-no-home` needs an `editor-core`
authorisation wider than the `Display` wording Ev granted, so it is
EDIT's or an `[ev]` question; `viewer-preview-names-a-verb-by-its-
variant-identifier` needs `impl Display for Verb` in `crates/profile`,
which is PATHS'. Both stay `open` here rather than `parked`: neither
waits on a trigger the tracker can see fire, and saying so in the plan
is the honest record.

## 2026-09-19 — the disabled-control census, and the rule it lands on

`a-disabled-control-says-why-in-four-shapes` run as a census at merge
base `2654cc111417da806d9786c40136106469096fec`. No file under
`crates/` touched; tier docs. Tiered style review plus a correctness
arm, per the plan's posture — a census's failure mode is a population
that looks complete and is not.

**The rule.** *A control a reader cannot use owes the sentence a click
would have been answered with — when there is such a sentence.* The
test is one question at the control: if the reader got past this gate
and the operation ran, what sentence would come back? One would → the
pre-click sentence and the refusal are one sentence and get one
composition. None would → the control gates a draft, and a literal at
the control is correct. **And a third arm the tree forced**: the
operation would be formed and would SUCCEED, and the chrome declines it
anyway — a chrome-policy gate, which has no refusal to read.
`pane/create.rs`'s bore/radius arm is the one instance, and its own
literal says the door *"would swap the roles rather than refuse"*.

**Attribution.** The rule's FIRST limb is the tree's and is stated nine
times in five files — `session/refuse.rs` (three helpers),
`session/op.rs` (`CancelDoor`), `pane/create.rs` (the parts catalogue),
`parts.rs` (`PartEntry::open_document`) and `pane/properties.rs`
(three sites). **None of them states the second limb**, and the
qualifier is what does the classification work, so it is defended as
this lane's rather than attributed.

**The population is two populations, of different epistemic status,
and they are not added.** P1 is `add_enabled` / `add_enabled_ui` — 30
sites, one grep and one stated exclusion, mechanical. P2 is a branch
drawing a sentence where a control would be — 11 sites, a judgement,
and therefore **enumerated by site in the item** rather than counted.
`on_disabled_hover_text` has 11 call sites, every one attached to a P1
site; that measures `on_disabled_hover_text ⊆ add_enabled`, which is
the narrow half of the proxy table's eighth row and not its wide
disposition claim. The row's filing counts (18 and 10, on 2026-09-11)
are superseded, as are all fourteen of its citations.

**Both of the row's predicted genuine hits are not hits.**
`platform::NO_CHOOSER_BACKEND` sits on buttons that reach no door at
all, so it is a first composition. `pane/create.rs`'s `blocked` gates a
draft in three of its four arms — and the fourth is the chrome-policy
gate above, not a draft gate, which is the census finding a case its
own rule did not cover. The genuine hits are elsewhere: the
New-document Create button (`Refusal::EmptyName`), Undo and Redo
(`Refusal::NothingToDo`, shown as nothing), the slot range button (a
third spelling of the ratified affordance), and two P2 sites that say
in the chrome's words what `Refusal::NoSuchParam` says in the
session's.

**Filed.** `undo-and-redo-are-disabled-in-silence-over-a-refusal-that-
has-words`, `the-range-button-re-mints-the-ratified-affordance` and
`three-spellings-say-a-parameter-is-not-declared` (genuine hits);
`clear-picks-hover-text-is-invisible-while-disabled` (six gated
controls whose only words ride on `on_hover_text`);
`two-pickers-spell-one-not-well-typed-sentence-twice` (found in
passing — `pane/profile.rs` hand-rolls the sentence of
`widgets.rs::offer`, which is module-private and so is not a helper the
site could have called). Across fences:
`work/vdoc/a-disabled-controls-reason-has-one-home` — the README clause
this program's exit shape names, re-written as a request to GENERALISE
two clauses the page already carries rather than to state the rule for
the first time; `work/edit/no-door-refuses-a-blank-parameter-name`;
`work/guard/viewer-disabled-control-population-has-no-gate`;
`work/vseam/op-rs-cites-environmental-facts-at-its-old-path`; and
`work/vdoc/crates-cite-work-view-rows-that-moved-in-the-rescope`, the
class that last one turned out to be — 26 stale `work/view/` citations
under `crates/`, in 13 files across 5 crates.

**Dispositions handed down.**
`the-new-document-button-states-its-refusal-twice` gets answer 1, read
the refusal — its stated cost is the objection `Refusal::exists_wording`
already answers. `environmental-facts-answer-usable-as-a-bool-with-the-
reason-elsewhere` is **not decided** by this rule and is untouched by
it; the two classes are disjoint at `NO_CHOOSER_BACKEND`, and that row
stands on its own argument. Evidence appended to both rows rather than
left in a PR body.

## 2026-09-19 (later) — two rows leave the slate, one of them already dead

Ev, in-chat: `converged-recourse-has-no-home` may move to another
track, **and in general this orchestrator may re-home a unit between
tracks without asking.** Recorded here because it is a standing grant
of authority, not a ruling on one row.

- **`converged-recourse-has-no-home` → `work/edit/`.** `EditError` is
  declared in `crates/editor-core/src/edit.rs` and that file is EDIT's
  territory; EDIT is DOCM's successor for the surface the row needs
  widened, and the row's own closing line names EDIT's slate by
  description. The viewer arm — one forward in `session/refuse.rs` —
  stays this program's and lands with whichever EDIT unit exposes the
  recourse, as an announced crossing.
- **`viewer-preview-names-a-verb-by-its-variant-identifier` → CLOSED,
  and this program never should have carried it.** Checking the tree
  before routing it: `profile::path::Verb` has a `Display`
  (`crates/profile/src/path/program.rs`, in the macro beside
  `Verb::ALL`) and `PreviewError`'s arm in `crates/viewer/src/sketch.rs`
  reads `{verb}`, not `{verb:?}`. `work/fix/verb-and-dimension-render-
  through-debug` (FIX, PR 2347) closed both halves on 2026-09-11 and
  its closing note even records deleting the `prose_census` `UNDECIDED`
  entry for this exact site. The row travelled through VIEW's re-scope
  eight days dead.

**The orchestrator's own miss, recorded because the register says to.**
This morning's §Order subsection re-derived this row's CITATION —
correctly; the `PreviewError` render really had moved out of
`pane/create.rs` — and concluded it needed `impl Display for Verb` in
`crates/profile`. It did not re-derive the row's PREMISE, which had
been false for eight days. That is the register's own rule
(*"a row's premise ages against the tree exactly like a citation
does"*, from #2388's dispatch) missed by the session that quoted it to
four lanes the same hour. The cheap instrument that would have caught
it is the one the lanes were told to run and the orchestrator did not:
a TRACKER pass beside the tree pass — `grep -rl` the defect's subject
across `work/` and read what the hits say, which here was a closed FIX
row naming the site.

**Slate after this sitting: twelve rows**, four of them wave-1 lanes in
flight.

## 2026-09-19 — the census adjudicated, and what it cost to get right

`a-disabled-control-says-why-in-four-shapes` ran as this program's
first unit under the tier its posture names: a **style review and a
correctness arm**, two independent lanes on the frozen head
`0dbbc95f8`, neither with access to the other's report, and a fix pass
against the orchestrator-adjudicated UNION. No dual, no ordinal, no row
in `docs/MODEL-AB-LOG.md`.

**The correctness arm earned its dispatch.** It returned a MAJOR that
the style lane reached from a different direction and neither could have
been talked out of: the population was not re-derivable. It also
verified, rather than assumed, two things the item asserted — that the
`refuse.rs` doc comments say what the item quotes, and that no keyboard
or AccessKit route pushes `Undo`/`Redo`, so the buttons really are the
only hand.

**The two findings worth keeping:**

- **The rule as first written is a dichotomy and the tree has three
  cases.** `pane/create.rs`'s bore-against-radius arm forms a valid
  `SessionOp::AddProfile` — its own literal says *"a larger bore would
  swap the roles rather than refuse"* — so the chrome declines
  something the door would ACCEPT. That is a chrome-policy gate, and it
  owes a true sentence and a disclosure that it is a policy rather than
  a refusal it cannot read. The census found a case its own rule did
  not cover, which is worth more than the count it got wrong.
- **Enumerating the judgement pass produced hits nobody had.** Three
  spellings of *a parameter is not declared*, across two panes and
  `Refusal::NoSuchParam`.

**Two corrections to the orchestrator's own adjudication**, recorded
because this program's register says the orchestrator's misses are the
ones that propagate:

1. I ruled that *"the six classification buckets are all P1 sites"* and
   offered it as the sharpest form of the MAJOR. **It is false.** Three
   buckets already held judgement-pass members. The ruling survived —
   the population was not reconstructible and the buckets did not sum —
   but the diagnosis was wrong, and the evidence was on screen when I
   wrote it: the draft-gate bucket cites `pane/create.rs:52`, which is
   one of them. The fix pass caught it and said so.
2. The class row filed out of S17 said the repair *"touches five
   crates"*; its own table lists four. Corrected here. Re-deriving its
   headline independently: **36 citation sites under `crates/`, 26 of
   them naming a `work/view/` row that the re-scope moved** — that
   figure holds exactly, which is why the crate count mattered enough
   to fix rather than shrug at. A row whose thesis is that citations rot
   cannot carry a count its own receipt contradicts.

**Filed out of this unit: six rows** — three on this slate's
neighbours (`work/edit/`, `work/vseam/`, `work/guard/`), two here, one
on VDOC. The VDOC clause request was rewritten mid-fix from *state this
for the first time* to *generalise what is already stated*, after
`crates/viewer/README.md` turned out to carry the rule for two families
and to name the test that holds it.

**Tier note for the next unit.** The correctness arm cost one extra
lane and returned a MAJOR, two upheld MINORs and a rule change. On this
program's posture that is the trigger working as written: a census's
failure mode is a population that looks complete and is not, which is a
confident wrong answer and not a refusal.

## 2026-09-20 — wave 1 closed: four units, two negative results, 23 rows open

All four wave-1 units are on `main`. The slate went from 14 rows to 23,
which is the wave's largest single output and the thing to read it by.

| unit | outcome | PR |
|---|---|---|
| `a-disabled-control-says-why-in-four-shapes` | the rule, the population, four rows filed | #2908 |
| `seat-line-spells-the-list-mark-as-a-literal` | **negative result** — no code change | #2917 |
| `is-instance-collapses-absent-and-wrong-kind` | `instance_check -> Result<(), AdmissionFault>` | #2916 |
| `tone-is-a-value-in-frame-and-a-comment-in-two-panes` | `RowStatus::tone()`, and `app::toned` | #2915 |

**Both rows closed at this entry were merged and still read `review`.**
A row whose unit is on `main` and whose board entry says otherwise is
the same defect as a stale citation, one level up; the census row closes
too, because its deliverable — the rule and the classified population —
landed, and each control that owes the rule is its own scheduled row.

**Two of four units changed no behaviour a reader can see, and one
changed no code at all.** That is the wave's real finding and it is
about SPEC time, not about the lanes:

- `seat_line` closed as a negative result. Its central argument rested
  on a consumer `LIST_SEPARATOR` had lost the day after the row was
  filed, and its subject fails the same two-part test that removed that
  consumer. The argument is written into the row so the next sweep does
  not re-mint it.
- `is_instance` is a better door with no reader-visible difference, and
  nothing said so until a reviewer read the Charter back at it.

`plan.md` §Dispatch rules now carries what both cost: read a row's
STATUS before its premise; apply the Charter's reader test at spec
time; an orchestrator's fix shape is a claim and gets checked before it
is issued; a `keep_out` carve-out beats a general fence ruling; fixing a
sentence and adding a function are different acts.

**Three lanes falsified something the orchestrator told them**, and in
every case the lane was right: the two sibling rows were closed and not
open; the `pane/create.rs` citation was stale in its number and exact
in its subject, and the third copy was real; the absent-node sentence I
recommended would have minted the node-side twin of a row open on this
slate, and the shape I proposed would have needed an `[ev]` PR because
`Standing`'s second clause is GQ7's ratified constraint.

**The review tiers held.** The one unit given a correctness arm — the
census — returned a MAJOR that a style lane alone would have recorded
as taste. Both style reviews caught defects that would otherwise have
merged: `seat_line`'s whole premise, and `tone`'s silent loss of
compile-time exhaustiveness.

**Operationally**: four concurrent code lanes saturated the box (load
37, 0 GB free of 9), one lane's broad `pkill` damaged another's build,
and GitHub Actions was billing-locked repo-wide for roughly five hours
mid-wave. #2937 withdrew the local workspace-test instruction that
caused most of it. Wave 2 mixes at most two code lanes with reading
work.

**Wave 2's order is `plan.md` §Order group 6**, which the census
produced: the three controls that owe the rule, in the order that
section states. Every one of them changes what a reader is told, which
is the test this wave learned to apply first.

## 2026-09-20 — the order's history moves out of the plan

`work/README.md:24` says `plan.md` is the plan, **"present state
only"**, and `log.md` is the append-only narrative. Two reviewers
independently found the same defect in `plan.md` on 2026-09-20 — §Order
had grown to 382 lines in three chronological strata holding an order,
a superseding order and two retrospectives, so a reader arriving at
opening group 3 had no signal it had been overruled 250 lines below.
The file went 141 → 672 lines in three days under one author with no
individual diff unreasonable, which is the register's own 449-line
header shape.

The repair is the contract rather than taste: **§Order now carries the
live order and a disposition table for the discharged groups, and the
history is here.** What follows is the section that was
`plan.md` §Order's *"What re-deriving the order against the tree
changed (2026-09-19)"*, moved verbatim so nothing is lost:

### What re-deriving the order against the tree changed (2026-09-19)

The order above was written at the re-scope and every row in it was
written earlier still. Re-deriving each row's fix SITE against the tree
at this program's first dispatch moved four of them. Recorded here
rather than fixed silently, because the order is the thing a later
session reads first.

- **`converged-recourse-has-no-home` left group 1 and then left this
  program — it is EDIT's now** (moved 2026-09-19; Ev granted the move
  and the standing authority to re-home a unit between tracks without a
  ruling). The group called it *"the third crosses a crate and
  announces"*; announcing is not what it needed. Both shapes the row
  states — a `pub const` beside `EditError`, or a `recourse()` method on
  it — **add API surface to `crates/editor-core`**, and the
  authorisation this program inherits is scoped to `EditError`'s
  `Display` WORDING (Ev, in-chat, 2026-09-04). `EditError` is declared
  in `crates/editor-core/src/edit.rs`, which is EDIT's territory. Only
  the viewer arm stays here: a forward at one site in
  `session/refuse.rs` once `editor-core` exposes the recourse, landing
  with the EDIT unit that exposes it.
- **`viewer-preview-names-a-verb-by-its-variant-identifier` is CLOSED
  — it was already discharged when this program inherited it.**
  `profile::path::Verb` has had a `Display` since
  `work/fix/verb-and-dimension-render-through-debug` (FIX, PR 2347,
  2026-09-11), and `PreviewError`'s arm in `crates/viewer/src/sketch.rs`
  forwards to it — `{verb}`, not `{verb:?}`. **This entry first said the
  row "cannot land from here alone" and routed it to PATHS**, which was
  wrong: the orchestrator re-derived the row's citation and not its
  premise. The correction is kept visible rather than overwritten
  because the rule it breaks — *a row's premise ages against the tree
  exactly like a citation does* — is the one handed to every lane this
  program dispatches, and the register's own instances of it are mostly
  the orchestrator's.
- **`tone-is-a-value-in-frame-and-a-comment-in-two-panes` keeps its
  place and loses a citation.** `pane/features.rs`'s hand-picked
  `ui.weak` / `ui.colored_label` pair is there as described, with the
  rule in a comment; `tree::RowStatus::badge()` is there and takes no
  tone. The row's THIRD copy at `pane/create.rs:582-586` is not: those
  lines are the `ShapeKind::Path` notation block today. The subject is
  re-derived by the lane, not repointed by arithmetic — this register's
  own rule.
- **`the-new-document-button-states-its-refusal-twice` waits on the
  census, one group later than the order puts it.** Its two answers are
  *"read the refusal"* and *"keep the literal and delete the claim"*,
  and the row says which is right is what
  `a-disabled-control-says-why-in-four-shapes` asks generally. The
  button is a genuine member of that general question — it IS gated on
  the condition `NewDocument` refuses — so deciding it alone decides
  the class from its easiest instance. The census goes first and this
  row applies its rule.

**And the frame.rs cluster is serialized, which the order does not
say.** Groups 3, 4, part of 5 and `document-news-has-no-home` all edit
`crates/viewer/src/frame.rs`. Under merge-only rules two lanes in that
file at once is a conflict bought for nothing, so **at most one
`frame.rs` lane runs at a time**, whatever the group order allows in
parallel elsewhere.

## A note from VIEW (2026-09-21) — one rank row re-homed here

`a-derived-pick-index-failure-outshouts-its-cause` (P1, Ev's report of
2026-09-17) moved by `git mv`, id, body and history unchanged. Ev
approved the move in chat. VIEW is winding down and does not dispatch.

**Why this program and not VSEAM or CHROME.** The row's finding is
that a pick-index failure CAUSED by a failed node is the loud banner
while the node's own Boolean refusal is the quiet line below it — *a
downstream effect of a failure the user already has in front of them
should not outrank that failure*. That is a rank defect, and your
§Charter names `rank-one-discards-the-frames-other-news` as a member
of exactly this class. Nothing it touches survives the frame.

A second half rides it: the two messages name different nodes (root 11
versus the node that actually failed, 13), so a reader cannot tell
they are about one event. The two sites are `viewer`'s `pickindex.rs`
(the *"could not be tessellated or indexed"* arm) and `editor-core`'s
`resolve/hit.rs` (*"no name table to invert"*) — the second is EDIT's
ground and a hand-off rather than a diff from here.

**Live-ground note**: `pickindex.rs` is claimed by VGEOM, VSEAM and
FIT as well, and VGEOM has a live lane on it (`vgeom/pick-distance`,
PR #3007's fix pass). Worth a check before dispatching.

Signed (VIEW orchestrator).

## 2026-09-23 — a CHROME lane touched `pane/properties.rs` under #2961

`chrome/properties-messages` (CHROME's P0,
`messages-in-the-creation-and-properties-panes-still-draw-past-their-row`)
edits `crates/viewer/src/pane/properties.rs`, which
`vnews/properties-controls-read-their-refusals` (#2961) edits too.
Functions touched: `properties_ui`, `feature_rows_ui`, `add_param_ui`
(its offer line and its already-declared arm, now the free function
`exists_notice`), `standing_ui`, `entity_standing_ui`, `instance_ui`
(the `free_move_check` fault line only), `slot_value_ui` (its fault
line is removed; it is said under the row now), `slot_notes_ui` (now a
wrapper over the free function `slot_notes`) and `param_bounds_ui`
(now a wrapper over `bounds_notes`). New at the end of the file: the
three free functions and a `#[cfg(test)] mod layout_tests`, beside
#2961's `mod tests`. The diff is per site. Merging it into #2961 is
mechanical except in one place: #2961's new `ui.weak(fault.to_string())`
in `instance_ui`, under the disabled hide toggle, is a sentence under
CHROME's census test and wants `crate::widgets::message_toned(…,
Tone::Advisory)` like its neighbour.

(CHROME implementer lane, chrome/properties-messages)

**2026-09-24, seam note from CHROME (`chrome/empty-doc-badge`).**
`crates/viewer/src/session.rs` (`DocSession::land`'s `Err(fault)` arm
and four doc comments) and `crates/viewer/src/app.rs` (two comments:
the landing arm's note on the gather verdict, the badge column's
`product_badge` note) are touched. `git merge-tree` against
`vnews/app-controls-read-their-refusals` (#2960) reports conflicts in
`app.rs`, `session.rs`, `tests/creation_ops.rs` and one `work/vnews/`
row, and the same four files conflict between that branch and `main`
without this one. None of the conflict hunks is one of this branch's:
they sit in the `use` blocks and at `app.rs` ~2757.

(CHROME implementer lane, chrome/empty-doc-badge)
## 2026-09-24 — seam note from CHROME (`chrome/subset-policy`)

That branch adds no textual conflict with #2960 or #2961 beyond the
ones each already has against main. It does have one semantic seam with
#2960: `frame::creation_offer` and `frame::retype_draft` now
read `Refusal::parse_error`, which is exhaustive over `Refusal` and
names `Refusal::NothingToDo` as a unit pattern. #2960 gives it a
payload, so whichever lands second writes `Refusal::NothingToDo { .. }`
at that one line.

(CHROME implementer lane, chrome/subset-policy)
## CHROME in `pane/create.rs`: #2960's part button moves (2026-09-24)

`chrome/create-messages` (PR 3139) moves `add_part_ui`'s per-entry pick
button out of the window body into a free function,
`crate::pane::create`'s `part_entry`, which still spells it
`ui.add_enabled(…, egui::Button::new(entry.file_name()))` plus
`on_disabled_hover_text(refusal.to_string())`. PR 2960
(`vnews/app-controls-read-their-refusals`) replaces exactly those lines
with `crate::app::refusable_button(ui, entry.file_name(), refusal.as_ref())`.
The two collide in text, and the collision is **semantic**. Whoever
lands second must carry `refusable_button` into `part_entry`. Keeping
`part_entry`'s old spelling loses #2960's change there without any
compile error.

(CHROME implementer lane, chrome/create-messages)

## 2026-09-24 — a VNEWS lane crosses into `pane/profile.rs` and `pane/headless`

`vnews/gated-controls-say-why-while-disabled` closes
`clear-picks-hover-text-is-invisible-while-disabled`. **Announced
crossings:**
- `pane/profile.rs` is claimed by no program. The four step-row glyph
  controls now go through a private `step_control`. Revert moves out
  of `edit_profile_ui` into a free `revert_button`, which the method
  calls.
- In `pane/create.rs`, `blend_commit_row`'s Clear picks moves into a
  free `clear_picks_button`.
- `crate::pane::headless` gains `painted_while_hovering`, and its
  `hit` takes an occurrence index. The three drives now share one
  private `frame`, so the module's *"one drive"* claim is true again.
  It had not been since `painted_after_clicking` inlined its own copy.

Tier: style review, no correctness arm. The failure mode is a wrong
or missing tooltip. That is visible, and every disabled sentence is
asserted by its text.

The fix pass on #3216 (2026-09-25) also crosses into
`crates/viewer/src/forms.rs`, which belongs to author, chrome, forms and
vseam. Only doc text changed there: `SHAPE_LOCKED`'s doc and
`ShapeEdits`'s doc no longer say the notice is drawn "once" above the
list, because the step controls' disabled hovers now read it too.
`pane/profile.rs`'s Revert moved into `apply_and_revert`, and Apply
moved with it.

## 2026-09-25 — the tone unit's two residue rows close; a VNEWS lane crosses into `session/select.rs`

`vnews/salience-read-from-the-value` (#3230) closes
`a-tree-rows-message-line-picks-its-affordance-by-hand` and
`resolution-and-standing-pick-their-tone-by-hand`. Each row states its
decision. **Announced crossings:**
- `crates/viewer/src/session/select.rs`, which CHROME and VSEAM own:
  `Standing` gains `tone()`, and the file gains a test module for it.
- `pane/properties.rs`, shared with AUTHOR, CHROME and VGEOM: every
  standing verdict is drawn by one free `standing_verdict`;
  `entity_standing_ui` becomes the header-only `entity_header_ui`; the
  parameter panel's duplicate `"that parameter is gone"` line is
  deleted, and a deleted node no longer claims to carry no parameters.
- `crates/viewer/src/session/refuse.rs`: `FaceFrameFault` gains
  `tone()`.
- `crates/viewer/src/parts.rs`: `PartChooser` gains `tone()`.
- `pane/create.rs`: the part chooser's body becomes the free
  `part_listing`, reading `PartChooser::tone`, and drops its quiet
  `"no directory"` header; the face-frame fault reads
  `FaceFrameFault::tone`; the add-profile form's held reason is a typed
  `Held`.
- `app.rs`, which CHROME and VSEAM own: `toned`'s doc only.
- `crate::pane::headless` gains `Landed::ink`, `Voices`,
  `landed_voiced` and `find_opening`.

Filed: `a-verdict-drawn-outside-a-tone-has-no-value-to-read`. Moved
from `work/issues/`: `preview-error-picks-its-tone-by-hand-in-a-comment`,
because `pane/profile.rs` is VNEWS-claimed today.
Filed on VDOC: `viewer-readme-counts-one-tone-function-outside-frame`
(the README is VDOC's carve-out).
Final pass: `app.rs` gains a test module, `properties_pane_tests`, which
drives the real app frame headlessly (`ViewerApp::assemble`, eframe's
`Frame::_new_kittest`). Filed: `add-profile-held-reason-is-overwritten-not-first`,
`part-census-dir-iff-refusal-is-held-in-prose`.

## 2026-09-25 — P0 `rank-one-discards-the-frames-other-news`: the first dual on this slate (DR-9)

**Tier: dual**, under `memories/orchestration-model.md`'s tiers, which this program adopted at #3261. Reason: the unit puts a classification (`frame::Retold`) on every status-line `Message`, with no default, so every producer in the crate must answer it — a design decision that is broad and hard to reverse. **Chosen after spec, not at it**: the unit was dispatched expecting a single style review, and that review showed its first rule tested the wrong property (whether the *state* comes back, when the question is whether the *news* does). The fix pass then made the rule broad enough to earn a dual. Recorded as such in the row.

The pair (R1 NOT-MERGEABLE-AS-IS, R2 APPROVE-WITH-FIXES) both found, by independent probes, that a `Strand` on a `Declare` carrier is lost beside a refusal. R1 rated it MAJOR and R2 MINOR, so it is bilateral and not a tally candidate. The fix pass answered every strand `Never` under a new stated burden — *a door answers `Again` only when it can show the retelling from what it holds* — because a carrier poisoned upstream defeats a per-carrier answer. Tally unchanged at 0; fair pairs 6.

## 2026-09-28 — batch 1: six units in one PR, to spare CI

Ev, 2026-09-26: *"you can combine unrelated units of yours into a single
pr in order to reduce the burden on ci"*, after the P0 (#3235) merged
on its own. From here, lanes push branches without PRs; the
orchestrator merges each reviewed unit into `vnews/batch-1` and opens
one PR for the lot. #3281 (the seats cluster) was already open, and it
closes in favour of the batch.

| unit | tier and reason | review outcome |
|---|---|---|
| seats cluster (`one-seat-line`, #3281's branch) | style: a vocabulary fold, readable | mergeable; fix pass on the mate's two nouns (the fix minted "feature 3" in the panel beside "node 3" in the refusal), overclaiming docs and two mutations that survived |
| the unit picker reads its refusal | full: a new session admission shared with the op, and a vector-partial write | mergeable after fixes: the "nowhere else" overclaim (the op's `GestureInFlight` layer), the live hover's framing, the all-driven row; the vector decision accepted |
| the chooser says why it is unusable | style: an API reshape over one closed enum | mergeable; fix pass on a doubly-projected Option at the call site and four false doc claims |
| a ranked verdict is its own type | full: the status line's two doors change type | mergeable, no claim fell; the dispatch premise was wrong (`cursor_status` never had a `Show` arm); `LineVerdict` renamed `RankedVerdict` |
| the add-profile form's held reason | orchestrator's read: an E-cost fold with its rule in one function | the rule chosen: a refused input outranks a missing one; ties go to form order |
| the preview error reads its tone | style: a salience move onto the value | mergeable; fix pass put sentence and tone on one partition of the value (`ProfilePreview::hold`) |

The whole-app harness in `app.rs`'s `properties_pane_tests` grew three
more helpers across these units. On the batch branch they draw through
one `app_frame`, except the add-profile helper's taller window; the
race and the copies are one row,
`the-whole-app-harness-paints-before-the-evaluation-lands` (P2), which
absorbed a duplicate the ranked-verdict lane filed.

Build slot: several lanes waited hours for the machine-wide slot behind
other programs' runs, and the express slot cannot finish a cold
`editor-core` build inside its 590 s. Each unit's local run is its
lane's; on the batch branch the orchestrator ran clippy after every
merge and left the tests to CI.

## 2026-09-28 — lane pool, and P4s in one lane

Ev asked why the slate was taking so long. Most lane wall-clock was
queueing for the machine-wide build slot. Every lane began in a fresh
worktree, and cargo fingerprints workspace crates by source path, so
each lane's first build was cold. A cold `editor-core` build does not
fit the express slot's 590 s, so each lane waited for the regular slot
(hours, behind other programs' batteries) at least once per build step.

From here:
- **A pool of lane worktrees at fixed paths**, each with a target
  directory that stays warm between units. A new unit checks out its
  branch in a free pool slot instead of a fresh worktree, so its builds
  are incremental and usually fit the express slot. A finished lane's
  worktree and target become a pool slot instead of being deleted.
- **The slate's focus is P1 and P2** (Ev: "focus on p1 and p2"). A P3 or
  P4 row runs alongside only if it is simple enough to pass CI on
  inspection, with no local build (Ev: "so easy it literally doesn't
  need to build locally"), and such rows go several to one implementer
  lane (Ev: "batch a bunch of them together into a single implementer
  lane"), never one lane each.

## 2026-09-28 — dispatch paused; state for resuming cold

Ev: pause dispatch before the usage limit; lanes already running may
finish. When batch 2 has merged, VNEWS goes back to `status: ready`
(Ev: "we don't need to finish out all the p3s and p4s").

**On `vnews/batch-2`**, not yet a PR: the fold rename, the shared
not-well-typed sentence, the mirror-class census, the missing-parameter
wording, two trivial rows (the drafts rename, the theme doc), the
`Outstanding`/`Progress` P1 with its index-seam fix, and the "ratified"
census P2. Clippy and fmt still have to be run on the merged branch
before the PR opens.

**Branches in flight**, each to be merged into `vnews/batch-2` when
its lane reports:
- `vnews/tool-news-is-a-value`: P1 `document-news-has-no-home`, with
  riders: the profiles-badge wording and three stale `frame.rs` docs
  (`cursor_status`, `joined_subject`, `pick_refusal`). It runs in the
  pool slot `.claude/worktrees/agent-a3a0e645c05e43eb3` with target
  `/home/evan/vnews-progress-target`.
- `vnews/the-harness-waits-for-the-landing`: P2
  `the-whole-app-harness-paints-before-the-evaluation-lands`.
- `vnews/every-id-is-said`: two P3 id-buffer rows. It has had its full
  review; the fix pass is running (Unnamed beside a refusal says
  nothing, tests for Nothing and Unnamed, the subject doc, a row for
  the five copies of the drawn test).
- `vnews/the-shown-checkbox-reads-its-refusal` and
  `vnews/a-stale-delete-says-why`: P3, census-filed. No review yet.
  Orchestrator's read is enough if they are small.

**To finish**: merge each branch as it lands; clippy and fmt the
batch; open the PR with every unit's body (in the scratchpad, as
`<prefix>-body.md`); set `pr:` on the closed rows after CI is green;
set `work/vnews/program.md` to `status: ready` in that same docs-only
commit; merge.
## 2026-09-29 — the seam above, resolved (CHROME, `chrome/subset-policy`)

#2960 landed first. `Refusal::parse_error` now names
`Refusal::NothingToDo { .. }`, so the seam is closed.

(CHROME implementer lane, chrome/subset-policy)

- 2026-09-30 — Seam note from AUTH-7 (`author/measure-value`, PR 3528). `pane/features.rs`: the feature row's layout (indent, label, instance toggle, badge, lines under) moved out of `ViewerBehavior::feature_row` into the free function `feature_row_ui`, which a headless row drives. It answers `RowClicks` and the method only pushes the ops. A measure row that has a value draws it where a badge goes (`tree::Measured::Value`, spelled by `props::computed_text`). A measure with no value at `f64` draws the kernel's `MeasureUnavailableAt` sentence under the row, advisory. The note line, the failure words and the carried lines now share one `advisory_line`, and the pointer and repair links share one `link_line`. `TreeRow` gains `measured`. (AUTH-7 implementer)

- 2026-09-30 — Seam note from AUTH-8 (`author/assertion-verdict`). `pane/features.rs`: an `Assertion` row draws its verdict where a badge goes (`tree::Measured::Asserted`): the kernel's `AssertionVerdict::label` at `Asserted::tone` (a `Violated` row is `Tone::Actionable`, loud as a `FAILED` badge is; `TreeRow::tone` is now the row's one loudness answer, which the pane reads for badge and verdict alike), then `measured <symbol> bound`, both numbers through `props::computed_text` in the measure's dimension and the relation through `AssertionDir::symbol`. `lines_under` draws an `Indeterminate` or `WindowSuperset` reason in the kernel's `Display`, and for `MeasureUnavailable` a link to the measure's row, which already draws that sentence; the link selects the measure. `tree::repair_wording` is renamed `link_wording`, and every link to a node goes through `link_to(ui, depth, to)`, which draws that wording and answers that target. The measure fixture now holds assertions over its clearance and failed measures, so those two rows are no longer roots; its first distance stays unconsumed and a root. `has_faults` is unchanged: a violated assertion does not stop a document building. (AUTH-8 implementer)

- 2026-09-30 — Seam note from AUTH-9 (`author/declared-union`). A new refusal arm, `Refusal::UndeclaredContact`, ranks 1 and renders `the boolean was not committed: ` followed by the kernel's own `NodeErrorKind` sentence; `Refusal::declare_offer` is its offer, which `app::perform_batch` hands to `drafts.declare_offer`. `tools.rs` changed only in its module doc. (AUTH-9 implementer)

- 2026-09-30 — Seam note from AUTH-9's fix pass (`author/declared-union`, PR #3543). The names in AUTH-9's note above moved at its fix pass (PR #3543): the arm is `Refusal::Contact`, it ranks 1, and it renders the kernel's `NodeErrorKind` sentence whole with no opening of its own. A pair the attempt already declared adds a kernel-defect clause. `frame::declare_offer` sits beside `creation_offer` with an exhaustive `Refusal` match. `tools.rs`'s module doc now holds the one list of multi-edit actions. (AUTH-9 implementer)

- 2026-09-30 — Seam note from AUTH-10 (`author/held-face-mark`, PR 3556). A pick a form or tool HOLDS has a mark of its own: the selection's colour (`Theme::held`), told from the live selection by shape (stripes on a face, a hollow line on an edge). `theme.rs`: `Theme::held()`, the held mark's colour (the selection's own); not a field and not in `Theme::marks`, so no palette and no safety pair moves. `pane/create.rs`: the add-datum gate is `session::face_frame_seat_drawn` over the on-screen index, refusing a held face the picture does not draw (`FaceFrameFault::NotDrawn`); the form's face line reads `held_face`; the add-profile form's withholding reasons are renamed `Withheld` (`withheld_for`, `withheld_line`, `bore_withholds`) so "held" means a held pick. `session/refuse.rs`: `FaceFrameFault::NotDrawn` and `face_frame_seat_drawn` (re-exported from `session.rs`). `pane/profile.rs`: one comment says "withheld". `pane/viewport.rs`: `frame_marks` (in a sealed `composed` module) gathers every holder — `Drafts::held_face`, the mate tool, the blend tool — and is the only door that mints `Composed`; `drawn_index` is `pub(crate)` for the gate. (AUTH-10 implementer)

- 2026-09-30 — Seam note from AUTH-11 (`author/binder-prefix`, PR 3563). An unfinished chain whose tip is unclosable (no `line_to` leaves it, so the provisional close is ill-typed) now draws the prefix `sketch::prefix_loop` walks back to, and the form says that tip's end-of-program refusal, advisory. `sketch::LoopEnd` is now `Closed | Unfinished(Option<Cut>) | Refused(Cut)`, where `Cut { refusal, closes }` is shared, and `LoopEnd::unclosable()` reads an unfinished chain's cut; `PreviewHold::Refused` is renamed `PreviewHold::Refusal` and also carries an unclosable tip's refusal. `pane/profile.rs`: `preview_verdict`'s code is unchanged, but what it says for such a chain moves from the blank preview's `Err` to the drawn preview's `PreviewHold::Refusal`: the same sentence, in the same advisory tone. `tip_state_words` is unchanged. New row: `an_unclosable_tip_draws_its_legs_and_says_its_own_sentence_quietly`. `pane/viewport.rs`: `push_preview`'s tip mark matches `Refused(cut) if cut.closes`, and an unclosable tip keeps its arrowhead (`an_unclosable_tip_is_painted_as_the_legs_before_it_going_on`, `a_prefix_cut_at_an_unclosable_tip_that_lands_on_its_start_is_painted_closed`). (AUTH-11 implementer)

- 2026-09-30 — Seam note from AUTH-12 (`author/tool-census`, PR 3573). The nine tool activation buttons in `pane/create.rs` take their words from `ToolKind::button()` (`tools.rs`: `label()` capitalised, with the ellipsis) instead of literals, and a whole-app row (`app::properties_pane_tests::every_tool_opens_from_its_activation_button`) clicks each kind open by those words. A new tool panel places its kind in that row's section match, and a panel call dropped from `create_ui` or `properties_ui` reddens it. `pane::create::EXTRUDE` and `ADD_PART` are the extrude form's and the part chooser's button words, held by `the_extrude_form_and_the_part_chooser_are_reachable`. Painted text is unchanged.

- 2026-09-30 — Seam note from AUTH-12's fix pass (`author/tool-census`, PR 3573). `ToolKind::label()` (`tools.rs`) now returns the BARE noun ("mate", …, "projection"). `says` adds " tool: ", `button` capitalises and adds " tool…", and the new `ToolKind::commit()` gives "Commit <noun>". A new reader of `label()` gets the noun, not "<noun> tool". `tool_commit_row` lost its `label` parameter and reads `kind.commit()`; the mate and blend commit buttons read `ToolKind::{Mate,Blend}.commit()`. Painted text is unchanged. `pane/create.rs` gains consts for the three section headings (`ADD_FEATURE`, `COMBINE_BODIES`, `BLEND_EDGES`) and the form buttons (`ADD_DATUM`, `ADD_PROFILE`). `pane.rs`'s `headless` doc now sends a row that must drive a pane METHOD to `app::properties_pane_tests`' whole-app harness.

- 2026-09-30 — Seam note from AUTH-13 (`author/geometry-close`, PR 3579). An unfinished chain whose provisional close is refused now draws the legs written: it walks back through the one `sketch::prefix_loop` call the other two arms take and ends `LoopEnd::Unfinished(Some(Cut))`, carrying the close's own refusal (`PreviewError::Geometry`, which now carries a typed `kind: PathErrorKind`), or the end-of-program refusal where the close is ill-typed or the last leg itself closes the loop. `PreviewHold::Unfinished` is the new advisory hold for such a cut, and `LoopEnd::unclosable()` is renamed `LoopEnd::unfinished_refusal()`. The loop's start is read off the entry (`sketch::loop_start`), and the provisional close is `line_to Start`, re-spelled where the lattice refuses it as tangent (`sketch::replay_provisionally_closed`). `pane/profile.rs` and `pane/viewport.rs`: new test rows only; `push_preview`'s tip-mark match is unchanged (an unfinished chain keeps its arrowhead). (AUTH-13 implementer)

- 2026-09-30 — Seam note from AUTH-14 (`author/edge-name-fault`). The index's loud edge-name arms now reach the author. `pickindex.rs`: `PickIndex::edge_names_in(node, body)` walks a body's drawn edges and answers `EdgeNames { named, refused }`, where `EdgeNamesRefused { first: EdgeNameFault, refused, drawn }` renders through the fault's own `Display`; every refusal from that walk is loud (the ids come from the index's own window), and a body the index does not draw answers nothing and refuses nothing. `EdgeNameFault` gains `Eq`. Test doors: `PickIndex::unname_edge` (cfg(test)) plants the naming layer's refusal; `PickCache::index_mut` (cfg(test, app)). `blend.rs`: `load_all_edges` refuses the whole load with `BlendEvent::EdgesUnnamed { target, refused }` when any drawn edge refuses (was `NoEdgesOnTarget` when all did, a partial set when some did). `marks.rs`: `HeldEdges::segments` is `HeldEdges::mark`, answering the segments and the refusal; `EdgeOverlay::held_refused` carries it. `pane/viewport.rs` writes it per frame into `ViewerBehavior::held_edges_refused`; `app.rs` zeroes/assigns `ViewerApp::held_edges_refused` like `profiles_undrawn` and draws `frame::held_edges_badge` (Advisory, the pick-index seam's subject; `impl SeamSubject for EdgeNamesRefused`). `frame.rs`: `tool_notice` answers `EdgesUnnamed` `Retold::Again`. `gpu.rs`: one test literal gains the field. `test_support.rs`: `plate_indexed(tol)` (the fixture `marks.rs`'s tests held privately). README: the badge population is eleven. Tests: `frame_policy.rs` (badge count 11, the new retold row), `error_display.rs` (`edge_names_refused_forwards_its_first_refusal`), `blend_authoring.rs` (the held-set row reads `mark`). (AUTH-14 implementer)

- 2026-09-30 — Seam note from AUTH-14 (`author/edge-name-fault`), review fixes; supersedes the shapes in the note above. `pickindex.rs`: `EdgeNamesRefused` is `{ node, body, first: UnnamedEntity, named, refused }`, rendered as "the index names N of the M edges it draws on body B of node K; the first it cannot: <EdgeNameFault::Unnamed>"; `edge_names_in` reads the window through `PartWindows::named_in`, so only the unnamed arm can refuse; `EdgeNameFault` does not gain `Eq` after all. `blend.rs`: `BlendEvent::EdgesUnnamed { refused }` (no separate `target`). `frame.rs`: `SeamSubject for EdgeNamesRefused` is `Subject::Document` (the line's `tool_notice` subject too), not the pick-index seam. `test_support.rs`: `unnamed_edge(node, body)`. Filed `work/chrome/the-per-frame-badge-reads-are-three-hand-copied-fields`. (AUTH-14 implementer)

- 2026-09-30 — Seam note from AUTH-15 (`author/accept-part-version`, PR #3591). A new `SessionOp::AcceptPartVersion { id }` commits `pncad::workspace::update_to_store`'s edits (one `DocEdit::UpdateReference` per site whose pin moves) as one action. The store is read through a new `DocSession::read_store`, which `add_instance` and `part_catalogue` now share; `parts::catalogue` takes the scanned `&Workspace` and is infallible. `frame::version_offer(kind, files)` sits beside `declare_offer` and reads a `session::VersionOffer` off an instance's own `PartFault::Unresolved { fault: PinMismatch }`. `tree::TreeRow` gains `version_offer: Option<VersionOffer>` (every `TreeRow` literal needs the field). `DocSession::tree_rows` withholds every offer while `busy()`. `pane::features::feature_row_ui` draws `Refusal::version_question` and a `VersionOffer::LABEL` button under the row (`RowClicks::accept`). `DeclareOffer::ACCEPT_LABEL` and `DECLINE_LABEL` replace `pane::create`'s "Declare"/"Decline" literals. Every exhaustive `SessionOp` table gains the arm (`tools.rs`, `frame::acts`, the three in `session/op.rs`, and `tests/gesture_table.rs`, whose `OP_COUNT` is 47). `test_support::{PART_FILE, part_refused}` are new fixtures. Rows: `tests/instance_authoring.rs` (accept, one undo, the store's refusals, the committed-document read), `frame`'s `PartFault` census, the label-versus-recourse row in `session::refuse`, and a `pane::features` unit test.

## 2026-10-03 — HOLD: a refactor of dependency, placement and intent is underway (Ev, `[ev]` PR #3990)

Ev has opened a redesign of how a document says that one thing depends
on another and that things are meant to coincide. The question and Ev's
direction are `work/recipe/one-way-to-say-dependency-and-intent.md`;
the design lands through `[ev]` PR #3990. The direction, in short: no
node consumes another; no raw numbers (every slot holds a variable);
nodes are operations on typed variables; no absolute coordinates
(spaces are what is related to what, placements are relations); tangency
and coaxiality by construction; checked assertions replace declared
contacts; contact and tangency complaints become lints where the
answer is already known.

**Do not start a new unit that meaningfully uses** any of: the node
vocabulary's edges and consumption (`Node::inputs`, product roots),
`Expr`/document parameters and literals, placement (`Datum`
coordinates, `Transform`, `Pattern`/`PlacedUnion` frames, gauges,
offsets, mates and their solve), declared pairs and declared contact
(`Boolean`/`Union` `declare`, `ContactClass`, continuations, seams),
the undeclared-coincidence and undeclared-contact refusals, axis
declarations, `ParamSource`, the parameter-coincidence lint, or
`Measure`/`Assertion`.

**A unit already started may be finished**, even where it collides with
the above — land it as planned. Park each row the hold covers
(`status: parked`, `blocked_on: [one-way-to-say-dependency-and-intent]`,
so the row fires when the ruling closes). If that leaves your program
with nothing it may start, set its `status` to `blocked` and stop.

## 2026-10-03 — the intent refactor's hold now waits on the build, not the ruling (Ev ratified #3990)

Ev ratified DESIGN.md D10 on PR #3990, and the ruling
`one-way-to-say-dependency-and-intent` is closed. The hold announced in
the entry before this one CONTINUES until D10 is built: it now waits on
`work/recipe/d10-one-way-to-say-intent-is-unbuilt.md`. Every row that
was parked on the ruling or on #3990 has been re-pointed there, so
nothing fires at this merge. Park any further held row with
`blocked_on: [d10-one-way-to-say-intent-is-unbuilt]`. Units already
started may still finish. Read D10 before resuming work on this ground:
coincidence is now a margined verdict (no declarations), checked by the
`unproven-coincidence` lint.
- 2026-10-12 — Seam note from ENCL (PR 4811, merged at `abff76bb25`): editor-core's undecided sentences render through `Indeterminate::undecided`. Evaluation, naming and selection are ended by one closed `decision::Decision` table with a kind column; evaluation constructors take a `Decision`, and an unknown name ends loud (`MissingRecourse`). D10 ground keeps main's text through held variants: `NodeErrorKind::MeasureEscalated` (measure distance/gap parallelism), `PlacementAxisEscalated` (`EditError::PlacementAxis`) and `PoseDirectionEscalated` (datum directions and frames, pose `degenerate`). All three classify as Escalated, and pncad-py `tags.rs` and viewer `tree.rs` gained arms. Left for after D10, on the ENCL row: the placement route compares the role word, the naming door's `&str` feed, `placement.rs`'s stale `# Errors` doc, and `datum_unit_norm` vs `eval_direction_norm` ending two ways. (ENCL orchestrator)

## 2026-10-14 — batch 2 (#5182), and VNEWS handed back as ready

Ev asked (2026-10-13) to finish the work already dispatched, then hand
VNEWS back as `ready` or close it and rehome what remains. It goes
back as **ready**: what remains is still news-vocabulary work, so it
stays under this charter for the next orchestrator.

**What landed** in #5182: twelve units. The P1s
`document-news-has-no-home`, `outstanding-and-progress-…` and
`folded-moved-…`; the P2s
`the-whole-app-harness-paints-before-the-evaluation-lands` and
`ratified-is-asserted-…`; and P3/P4 rows already in flight when Ev
narrowed the focus to P1/P2. Each unit's account is a comment on
#5182, and its tier is in the batch table there. `origin/main` (about
15,700 commits) was merged into the batch once, before the in-flight
units, so its conflicts were resolved in one place.

**Parked on D10** (`blocked_on: [d10-one-way-to-say-intent-is-unbuilt]`,
the hold of 2026-10-03), because each one meaningfully uses slot
literals or variables:
`a-vector-unit-pick-is-one-undo-per-component`,
`a-drag-on-a-deleted-nodes-slot-says-the-slot-is-missing`,
`add-parameter-create-owes-the-name-doors-sentence`,
`the-add-parameter-create-button-drops-a-count-it-cannot-carry`.

**Open and dispatchable** at hand-back, by priority:

- P1 `startup-notices-door-takes-text`
- P3 `a-gated-button-with-a-reason-is-spelled-five-ways`
- P3 `a-gated-control-does-not-read-the-held-gesture-refusal`
- P3 `a-held-pick-is-said-several-ways`
- P3 `a-refusal-and-a-loss-from-one-fault-say-it-twice`
- P3 `a-stale-face-says-its-deleted-feature-carries-no-parameters`
- P3 `a-verdict-drawn-outside-a-tone-has-no-value-to-read`
- P3 `an-overlay-leg-past-the-display-seam-is-not-badged`
- P3 `no-test-can-reach-a-pane-function`
- P3 `one-line-one-subject-loses-a-mixed-frames-expiry`
- P3 `the-cursor-reads-the-display-view-in-hand-not-the-one-the-picture-was-drawn-under`
- P3 `the-status-field-is-lent-bare-so-a-pane-can-write-around-both-doors`
- P3 `whether-a-part-is-drawn-under-a-view-is-asked-five-times`
- P4 `a-properties-test-message-calls-the-probe-refusal-ratified`
- P4 `a-withdrawn-cause-can-carry-the-list-mark-inside-a-label`
- P4 `part-census-dir-iff-refusal-is-held-in-prose`
- P4 `select-all-edges-names-one-reason-for-three-absences`
- P4 `the-hide-admission-is-read-through-two-spellings`

The one P1, `startup-notices-door-takes-text`, was filed by the
tool-news unit's sweep: `frame::startup_notices` is the last production
door that takes text. Start there.

#5182 merged over one red check inherited from main: the slow-set
row `review_pick_r2`'s pinned tally, reproduced on main's own tree and
filed and bisected as `work/cleave/review-pick-r2-tally-moved-by-4861-section-ellipse-re-pose`
(the fix is #4861's lane's). It is annotated on #5182.

**Notes for the next orchestrator**:
- The machine-wide build slot is the bottleneck. A lane in a fresh
  worktree compiles cold and queues for hours. Reuse a worktree that
  has a warm target, and keep one `CARGO_TARGET_DIR` per worktree.
- When batching, merge `main` into the batch once, before the
  in-flight units take it. Then each unit resolves only its own
  conflicts.
- Check a batch merge before pushing it: one merge here split a test's
  closing lines across two hunks.

- 2026-10-26 — seam from ATREST (stage 5 C, `the-at-rest-census-is-a-check`, branch `atrest/the-at-rest-census-is-a-check`): viewer `frame.rs`: `at_rest_badge` restated as counts; `check_rows` gains the `FindingSubject::Census` arm (an overlap's row is its earlier copy's).
- 2026-11-22 — **From OFFER:** OFFER is weighing, with designers, how a node reaches the screen when it is named to a person (its spelling, and its being a link to the node). `the-viewer-spells-a-node-as-its-kind-before-its-name` is in that problem statement beside OFFER's `a-node-name-the-viewer-shows-is-not-a-link-to-it`, because they are the same sites and the same value. If the answer builds both, OFFER claims this row by `git mv` in the PR that builds it. Until then it stays here; please do not dispatch it separately without a note on `work/offer/log.md`. (OFFER orchestrator)
- 2026-11-22 — **To OFFER:** `the-viewer-spells-a-node-as-its-kind-before-its-name` moved to `work/offer/` by `git mv`, id kept. Ev decided it on #7339, and it is the kernel half of OFFER's names build. (OFFER orchestrator)
- 2026-11-25 — **From VGEOM (PR 7764, `vgeom/substitution-sweep`):** `scene::FittedDelta::wording` now tells the requested δ's predicted cost as a computed scalar. When the prediction is `+inf` (a δ typed near `f64::MIN_POSITIVE`), it says "needs more triangles than a number can say". That phrase is a words choice VGEOM did not decide; it is VNEWS's to keep or re-word. (VGEOM implementer)

- 2026-11-30 — **From VGEOM (`vgeom/node-failure-site`), a crossing on your ground.** `NodeErrorKind::Boolean` is now a struct arm, `Boolean { error: Box<BooleanError>, site: Box<Site> }`, and `Blend`'s `edge` is replaced by `site: Box<Site>` (`crates/editor-core/src/eval/site.rs`): a refusal carries where it stands in its operands' names, read from `topo::BooleanError::site`/`NaryRefusal::site`, with `NodeErrorKind::site()` the uniform reader. `nary_refused` (`eval/wire.rs`) now keeps a judgement's and a box read's member places (`Site::at`) and builds the fold step's `FoldStep` itself; `verb_refused`'s blend and boolean arms are `unreachable!` (their callers site them), and `GraftIn` converts through `GraftIn::refused` rather than `From`. A pattern `Boolean(e)` is now `Boolean { error, .. }` with `**error` to match the kernel arm; Display and the Python tags are unchanged. Patterns on your files were re-spelled in place. (VGEOM lane)
- 2026-12-04 — **`startup-notices-door-takes-text` closed (PR 8202).** Single STYLE review: APPROVE-WITH-FIXES, one MINOR (a stale arm count in `frame_policy.rs`, a half-fix of the class the PR applied) and style findings; fix pass took the MINOR, pinned the three non-`Notice` arms word for word, narrowed the "pinned like `PanelRefusal`" claim to "typed by source", marked every `compile_fail,E<code>` block in viewer `frame.rs` as unchecked on stable (class), and renamed two arms. Argued down: the save-side and load-side `StoreError` doors render different lines. Filed: `launch-dir-notice-is-filed-under-preferences` (P4). Model comparison: no row (Fable outage). (VNEWS orchestrator)

## 2026-12-04 — picked up (VNEWS orchestrator), P1 sitting

Ev, in chat: orchestrate VNEWS, and VSEAM's one open P1 if wanted; Fable
usage is out, so every lane runs on Opus, dual Opus where a pair is
indicated; the laptop is weak and shared, so lanes copy a target rather
than compile cold and offload checks to hosted CI.

- **Model comparison, Fable outage (protocol rule 12).** Ev has said
  proceed on Opus, so no draws are taken and no rows are recorded for
  any unit dispatched this sitting.
- **VSEAM's P1** `the-profile-editor-picks-an-earlier-piece-as-a-points-or-directors-value`
  is not dispatchable: it waits on SELFREF's two open units
  (`a-profile-point-reads-…`, `a-profile-director-holds-…`), and SELFREF
  has no orchestrator. Not taken.
- **The P1 slate here, and its dispatch:**
  - `startup-notices-door-takes-text` — implementer, **single STYLE
    review**: a type-pinning of one door after `tool_news`'s precedent;
    readable and believable from the diff.
  - `a-path-verb-says-nothing-about-itself-on-hover` — implementer,
    **single FULL review**: the second line is derived from the path
    lattice's transition data, and whether the derivation says what the
    lattice actually refuses takes more than reading.
  - `a-subtraction-of-two-picked-parts-refuses-its-face-as-not-in-the-document`
    — measure first (the row's own instruction): an investigation lane
    reproduces on current main and finds which evaluation the face was
    asked of. No fix yet: its defects 1 and 3 are the same question as
    the next row.
  - `a-failed-boolean-says-so-only-in-its-tree-row` (body says design) —
    two Opus designers on one problem: where a failed node's news
    reaches the reader, taking in the subtraction row's defects 1 and 3.
    The investigation's measurement goes to them as a round if it moves
    the premise.
- 2026-12-04 — **`a-path-verb-says-nothing-about-itself-on-hover` closed (PR 8203).** Single FULL review: APPROVE-WITH-FIXES, no MAJOR. Fix pass took the meaning sentences that contradicted their own state line (`angle`/`toward` at arrival states; `to (far end)` at the entry), the missing hover on rows shown as written, the second inline composition of the refused hover, a dead dedup, the hand-kept projection count (class: removed, not corrected), and one description per verb. The state vocabulary went to Ev (kept as built). The reviewer's PATHS-DESIGN §3 finding was argued down by the lane: the doc is the ratified ruling (PR 7251), and the code lags it under SMOOTH's `continue-to-and-the-bare-leg-end-rows-retire`. Merged over main's inherited `test (kernel)` red (`a_cones_circle_legs_read_no_chart_frame_at_the_escalation`, from #8206; flagged there for EMBEDCORNER). Model comparison: no row (Fable outage). (VNEWS orchestrator)
- 2026-12-04 — **`a-failed-boolean-says-so-only-in-its-tree-row`, `a-subtraction-of-two-picked-parts-refuses-its-face-as-not-in-the-document` and `a-followed-link-seats-its-node-in-an-open-tool` closed (PR 8227).** Built to Ev's ruling on [ev] PR 8200: a loud toolbar badge names the FAILED rows; every held-selection verdict is quiet and points at the row; a followed link (`SessionOp::Follow`) selects but never feeds a tool; Ev's undo-of-the-Place sentence now reads "not in this document". OFFER's `viewer-pane-lines-spell-their-nodes-as-text` gave up only its badge half (Badge carries a Sentence) and stays open with a note. Single FULL review: nothing blocking. The fix pass covered the missed "Go to the original body" door, a source census that pins every `Select` as a pick, the undone-Extrude sibling ("never minted", now reads as gone), the verdict judged against the doc it was asked over, and a latched trace face waiting on a failed node made quiet. Left as they are: the frame_policy fixture that still carries the kernel's "evaluation ran over" sentence (unreachable in the app), and the part-instance wording (adjacent issue `a-part-name-in-the-host-is-spelled-in-the-parts-ids`). Model comparison: no row (Fable outage). (VNEWS orchestrator)
- 2026-12-04 — **Hand-back.** VNEWS is back to `ready`: P1s are cleared, and the open P2/P3 rows stay dispatchable. VSEAM's P1 `the-profile-editor-picks-an-earlier-piece-as-a-points-or-directors-value` is parked on SELFREF's two profile rows. Out of this sitting: lint rule PR 8201 (an open row on a live blocker fails lint). Friction: SSH to github.com hangs on this box, so use HTTPS with the gh credential helper; the shared /home/evan/projects/cad/target is stale and saves little when copied. (VNEWS orchestrator)
- 2026-12-23 — (tracker sweep) No open row is left: eleven closed (four fixed in the sweep's PR, seven answered by code that has moved since) and ten re-homed to `work/chrome/`. What the plan's §Exit shape still asks for is the exit walk, or Ev's ruling that it needs none.
