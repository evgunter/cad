# Designer report: the unfinished outline (UX, row `a-door-refused-draft-has-three-stale-behaviours`)

## Recommendation (likely)

**Let the document hold an unfinished outline, so there is no draft to lose.** The profile's door stops refusing a chain for its step order. Each step a person adds lands as its own undo step, as every other edit does. A profile whose outline is open, or whose steps cannot follow each other, is a *failed profile*: evaluation refuses it, typed, naming the loop and the step, and the picture draws its loops as far as they go (the stand-in Ev approved on PR 9035).

The reason: fifty presses were lost because the work was held outside the document, in viewer state that the selection owns. Any rule for that state's lifetime (keep it, ask, undo the discard) is a second store beside the document, with its own save, close, undo and visibility rules. Putting the work in the document needs none of them.

What it answers:
- **When the person turns to something else:** nothing happens. The outline is in the document, drawn, saved with the file, and there when the profile is selected again.
- **Undo:** nothing special. It steps back one landed step at a time, in the order things were done. The "draft first" order and the discard-on-leave both go, so the row's two standing defects close with it.

## Premise check

Checked by driving the ready binary (script and output in `~/.local/share/cad-work/designer-a-outline/s1.txt`, `s1.out`):
- **Confirmed:** the click on empty space discards the draft with the quoted line, and Undo then removes Profile 1 (`nodes` prints nothing).
- **Correction 1: "the document cannot hold it" is a choice of one door, not a limit of the document.** The same program type holds an open chain for a `Path` node (`ProfileProgram::open_lattice`). The document already holds a profile with no loops at all, and reports it `Ok` (driven: `Profile 1 Ok` right after "New profile"). Only `ProfileProgram::lattice`, asked at the edit and load doors, wants each loop closed.
- **Correction 2: the question as put assumes the draft.** The row's three "any of these would do" are all rules for the draft's lifetime. The issue is evidence of something one level down: the profile is the one node a person writes a step at a time after it is inserted, and the door refuses every state on the way. Everything in `drafts.rs` around `Offer::Pending` makes up for that: `take_back`, `undo_pending`, `takes_undo`, `undo_loses`, `let_go`, `DropWhy::SelectionLeft`, `offer::Stayed`, `waits_for_the_outline`, and the row in `loss.rs`.
- **Correction 3: "an unclosed chain is short-lived" was the reason given on PR 9035 for leaving this alone.** The drive disproves it, and the same reason should not be reused for whatever draft remains (see "the smaller version").

## The history, and whose words

- **PR 6388 (Ev's own words):** "it'd really be ideal to track edits live. can we make it, like, try to do it live, but if the result isn't valid it doesn't Apply?" Ev asked for live edits. The hold was a way round the agents' objection that the document could not hold a half-drawn profile.
- **PR 7075, `[recipe.doors]` (agent text; Ev: "yes this is good", "sounds good!"):** the point was that a door reads no values. "A profile's lattice of verbs" is in the list because it reads none. Whether an unclosed chain should be refused was not asked.
- **PR 9035 (Ev's own words):** "if we can represent this failed state at all then perhaps it should just be saved as normal ... in a way that can be undone". Then: "Only what no values make valid waits as a draft: an unclosed chain". That left the draft in place without weighing it.
- **PR 9782 (agent text; Ev: "yes, this sounds good!"):** "An unfinished outline goes the same way when a tool opens." Approved as part of the rule for tools' picks.

Each time this came to Ev the answer went one way: land what was written and show it failed. This recommendation is the same step for the last case.

## The answers as final states

### B. The document holds it (recommended)

**The rule:** what a person writes is in the document; an editor holds outside it only what costs one press to make again. The principle is the create rule itself (Ev, 2026-11-01): "the node's own editor takes it from there", "its evaluation is its preview".

**Final state:**
- The profile door checks kinds, reads, ids and cycles. A step order that cannot be replayed is evaluation's failure, with the sentence the editor shows today ("loop 0 is not closed: its last row has to end at "Start (close)"").
- The edit door and the load door still admit the same documents, and neither reads a value. So the principle of `[recipe.doors]` stands, and only its list changes.
- The editor's only state outside the document is a row with no verb yet (one press, no value), and a change still landing.
- `Offer::Pending` for profiles goes, with all the machinery named in correction 2. `Refusal::nothing_to_step` needs no editor case for profiles.

**What a person sees, in the knob drive:**
- Each corner lands. The outline is drawn after each one, as unfinished.
- A click on empty space deselects. The outline stays drawn, and a click on it opens the profile again.
- Undo takes back the last number or verb. Save writes the eight corners, and reopening shows them.
- A crash after Save loses nothing.

**Consequences:**
- **An existing profile being reworked fails while it is open.** Add a second path loop to a profile that a part reads, and the part's solid is off screen until that loop closes. The profile's own loops stay drawn, and so does anything upstream (a body it is drawn on). Today the draft keeps the solid on screen. This is the cost Ev accepted on PR 9035 for a half-typed value, but here it lasts for the whole loop. It is the main thing for Ev to weigh.
- A script or file with an ill-ordered program is admitted and fails at `evaluate`, not at `set`. The typed recording surface cannot write one anyway (`ProgramRefusal::Transition`'s own doc: "no recording surface produces this"). A corrupt file opens with a failed profile that names the step, where before the file was refused.
- A new profile's status while it is being drawn is a failure. It could be worded as unfinished, which is a wording choice.

**Leaves possible that should not be:** nothing I can name. A profile exported unfinished is refused, as any failed node is.

**Reversible:** yes. A door can be tightened later; files written meanwhile with open chains would then need a rule.

**Confidence:** likely on the direction. Sure that it removes the loss, the undo order and the discard. Unsure on the rework cost being acceptable; that is Ev's call.

### B-min. The smaller version: admit only an open chain

The door admits any *prefix* of a legal walk and still refuses a step that cannot follow the one before. It is the least change to `[recipe.doors]`: the item becomes "a step that a profile's chain cannot take".

**Why it lost:** a draft remains, for changes made on top of a refused order. The verb menu offers every verb at every row (driven: "end fillet side at ... refuses at the entry" is offered for the first row), so a person can pick one that cannot stand there and keep typing over it. All of that is draft again, with the same three behaviours and all of the machinery kept for a rare case. It is defensible if Ev wants the door to keep catching ill-ordered programs. The lifetime question then stays open for what remains, at lower stakes.

**Confidence between B and B-min:** unsure, leaning B.

### A. The viewer keeps the draft with its profile

`Drafts` holds one draft per profile. It survives the selection, until it lands, is discarded, or the document moves under it.

**Makes true:** the click loses nothing, and the solid stays drawn during a rework. `[recipe.doors]` is untouched.

**What it needs to be coherent:** a mark on the graph box for a draft that is not open, a line on Save that it is not in the file, a place in the close question, and Undo across drafts and history in the order done.

**Why it lost:**
- It is a second copy of the profile beside the document. Save does not hold it, and a crash loses it.
- It is what designers C and D argued against on PR 9035 ("needs its own graph mark, Save warning, close prompt and undo order"). Ev's comment there pointed away from it.
- It is the strongest alternative, and the one to take if the rework cost of B is judged too high.

### C. The selection does not leave a profile that has a draft

The click on empty space is refused, or asks first.

**Why it lost:**
- The picture goes dead while an outline is open, although looking at another body for a dimension is an ordinary thing to do mid-outline.
- A question on every stray click is worse than the stray click.
- Save, crash and undo order stay as they are.

### D. Undo takes back the discard

The discard becomes a step that Undo reverses.

**Why it lost:**
- The history would hold steps that are not document edits. That breaks "a change counts as kept only if opening the file now would bring it back, by Undo or Redo alone".
- The person must know to press Undo after a loss they may not have noticed.

### E. A path starts whole

A new path loop starts as a closed triangle, as a circle and a rectangle are whole, and corners are inserted into it. No door changes.

**Why it lost:**
- It needs three default corners that nobody keeps (against Ev, 2026-12-10: "a default exists only where people are likely to keep it").
- The draft comes back whenever the closing row is removed or an order is wrong.
- It could be added over B later, as a convenience.

## Ratified text I would change (for B)

- **`docs/DESIGN.md` `[recipe.doors]`:** drop "a profile's lattice of verbs" from the list (B-min: reword it as above). Add that a profile's step order is evaluation's, refused typed and naming the step, because an outline is written a step at a time and each step is an edit. The principle sentence, "A door judges the document, never one evaluation of it", stays.
- **`crates/viewer/README.md`, "A create gesture commits the node":** the bullet becomes "An edit lands as it is made: one undo step each." These go: "A change that the door refuses is held as a draft ... So an open chain is a draft that waits ... Undo takes back a held change first (`src/offer.rs`)."
- **Same page, "Working in it":** "An editor that is left while it holds an unfinished draft lets the draft go, and says so" stays for the placement editor and for tools' picks, but no longer covers a profile.
- **Same page:** "a selection that the program makes never drops unfinished work" likewise stays, for placements.
- **I did not read, and they probably need the same edit:** `crates/profile/README.md` (V1/V2 on what the doors check) and `crates/viewer/GUI-DESIGN.md`.

**A clarification to propose with it.** `[recipe.doors]` also lists "a loft's list of sections" and "a written count". By the same reasoning a loft with one section is unfinished, not malformed. No editor builds a loft in steps, so I would leave those and ask Ev only if the wording of the principle is wanted in general form. I do not know why those two are refusals at the door and not failures, beyond "they read no value".

## What the orchestrator needs to act

- **Not checked: what assumes a program at rest walks the lattice.** I did not compile or read all of it. Seen: `crates/editor-core/src/step_handle.rs` (its doc leans on "the door's lattice"), `clearance.rs` (an `unreachable!("the lattice held a pair above")`), `ProfileProgram::shape` / `walk` behind the strand report and step ids, and `eval/wire.rs`, which maps `ReplayErrorKind::Transition` to `None`. Each must refuse typed and not panic, and a program that cannot be walked needs an answer for which pieces it "can draw". This is build risk; it does not change the ranking. If it turns out large, B-min shrinks it to the end-of-program case.
- **Not checked: whether `Pending::Shape` (`CarrierInChain`) is reachable from the editor.** The verb menu I dumped offers no circle inside a chain, so I assumed not.
- **Assumed: evaluation of an open chain gives a typed profile error.** The editor's preview already separates `LoopEnd::Unfinished` from `LoopEnd::Refused` and draws the prefix. I did not confirm that the evaluator's sentence equals the editor's.
- **The placement editor's draft is left out.** It is a tool under PR 9782's rules, its draft is a few rows, and "a copy that would not stand is not written" is a value-dependent hold that designer C flagged on PR 9035 as its own question. It should not ride on this one.
- **Off the question, not filed:**
- The step row's verb menu offers verbs that the tip cannot take, against "An entry that cannot apply now is greyed, and its hover says what it waits for". Under B a wrong pick becomes a failed profile, not a held draft, so this matters more. It belongs beside `nothing-shows-how-to-add-a-paths-next-step` in `work/ux/`.
- A profile with no loops reads `Ok`. If B lands, "unfinished" should probably cover it too.
- **No error found in the brief** beyond the framing points above.
- **Nothing was changed in the worktree, pushed or posted.**

