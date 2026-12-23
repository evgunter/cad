# An unfinished outline: what becomes of it, and what Undo does

## Recommendation (likely)

**The document holds an unfinished outline.** Each step the person writes lands as an ordinary edit, whether or not the outline is closed yet. Turning to something else then loses nothing, because nothing is held outside the document. Undo and Redo need no rule of their own: each takes one step of the one history.

**The rule behind it: what a person writes in several edits is not judged between them.** The document takes it as written, and evaluation says what it still lacks. This extends `[recipe.doors]` from a profile's numbers to its steps.

**The knob, stopped at corner 5 of 8:**

| | Today | Proposed |
|---|---|---|
| Click on empty space | the outline is gone | still drawn, open; click it or its box to go on |
| Undo after that click | removes the profile | takes back the last number or step |
| Redo | cannot return a step that Undo took from the draft | returns it |
| Save | writes the profile with no loops and says nothing | writes the five corners |
| Extrude 1 already reads the profile | keeps its old solid | fails, pointing at the profile, until the outline closes |

The last row is the price. Ev accepted the same price on PR 9035 for a circle typed across its outline.

## Corrections to the premise

1. **"The document cannot hold it" is a choice, not a fact (sure).** The document already holds a profile with no loops, status Ok. It also holds a profile whose replay stops at step 2 on a zero-length side. I drove that one: it lands, is drawn as far as it got, is saved, and is still failed on reopening. An unclosed chain gives the same `ReplayError` type. Only the edit and load doors tell them apart (`ProfileProgram::lattice`, whose walk ends in `Walker::end`).
2. **An unclosed chain is not the only draft that gets lost (sure, driven).** The row and PR 9035 list two kinds: an unclosed chain, and a row with no verb. There are more:
 - *A step that does not follow the one before it yet.* On a closed outline that an extrude reads, insert "fillet corner" after step 1. The draft is held, because the next `line to` cannot follow an open fillet. Rounding a middle corner takes several such rows, and one click loses them all. So a fix for unclosed chains alone leaves the defect.
 - *A circle picked on the first row of a longer path.*
 - *From the code, not driven (`drivers_hold`):* an arc form that drops an argument driven by an expression, and an expression that does not evaluate.
3. **The draft's Undo has no Redo (sure, driven).** `ProfileEdit` keeps `past` and nothing forward.
4. **The loss is not only the click.** Another edit to that profile drops the draft too (`DropWhy::DocumentMoved`, from the code). Save leaves it out without a word (driven: the file has `"loops": []`).

## Ratified text to change

| Text | Where it came from | Change |
|---|---|---|
| `[recipe.doors]`: the door refuses "a profile's lattice of verbs" | PR 7075. The list is agent text; Ev approved the proposal ("yes this is good"). Nobody discussed the step order itself | Drop it from the list and add the text below |
| Viewer README: "A change that the door refuses is held as a draft … an open chain is a draft that waits" | PR 6388. Ev: "try to do it live, but if the result isn't valid it doesn't Apply" | An edit lands as it is made; an outline is in the document as far as it is written |
| Viewer README: an editor that is left lets its draft go, and says so | PR 9782, written the day before. The fork log has it as "stated and not asked" | Now covers the placement editor and tool picks only |
| Profile README V2: "No authoring surface can write one [a verb that cannot follow], so it means a corrupt or hand-edited file" | not traced | False: the profile editor writes one whenever a corner is rounded mid-outline |

**Proposed addition to `[recipe.doors]`:** "What a person writes in several edits is not judged between them. So a profile's or a path's steps are held as written, and whether they make an outline is evaluation's to judge, reported as that node's typed error."

**Why PR 6388 does not stand in the way:**
- The designers' reason there for keeping half-drawn chains out was profile rule VQ9 ("checks bind twice"). PR 7075 retired VQ9.
- Ev has since leaned the other way, on PR 9035: "if we can represent this failed state at all then perhaps it should just be saved as normal in 1, in a way that can be undone?"
- `[recipe.doors]`'s stated consequences survive: both doors admit the same documents, a value edit owes neither door anything, and no edit is refused for a fault it did not write.

**What the doors still refuse:** reads that name nothing (a trace the profile does not hold included), bad ids, cycles, nested blocks, a written count, and a loft's list of sections, which one edit writes whole.

## The proposed state in detail

- **Two faults, two voices.**
- An outline whose steps all follow, and that only has not closed, is *unfinished*. It is said quietly while nothing reads the profile, and as a failure once something does. Otherwise removing the last row of an outline in use would take the part away with nothing loud on screen.
- A step that cannot follow the one before it is loud, as in the editor today.
- The viewer already has this distinction ("Unfinished is not wrong", `PreviewError::is_unfinished`). It would move to the node's status.
- **The picture.** The outline is drawn as far as its steps go, by the drawing that failed profiles already have (`drawable_prefix`, written for a chain "ending there unclosed").
- **The one thing still held is a row with no verb.** It has no value, so leaving drops it without a word, as now. Undo removes it only if nothing has landed since it was added.
- **The editor does not offer a change it could not write.** Two choices become greyed with the reason: a circle on a row of a longer path, and an arc form that would drop an expression.
- **Names.** A fillet that names an edge of a removed or unreachable step is reported stranded at that edit, by DM7 as written: the outline draws as far as its steps follow. A kept step's names come back with the repair, a removed step's with Undo. This makes more reports than today, because today they wait for the draft to land.
- **What goes away:** the profile editor's pending state and its own undo list, "Discard pending changes" for anything but empty rows, the greyed "Draw on…", and the profile's part of the close question and of the discard notices.

**Why it is right as a final state**
- There is one copy of each outline, one history and one judge.
- Losing an outline by turning away becomes impossible, rather than guarded against at each way out.
- A file, a script and the viewer agree on what the profile is.

**What it leaves possible that one might not want**
- A file can hold steps in an order that means nothing. It fails on that node, naming the step, instead of refusing to load.
- While an outline in use is reworked through a state like the open fillet, its solid is off screen.

**Reversible?** Yes before release. Files saved with an unfinished outline would then stop loading.

## The alternatives

1. **Keep the draft with its profile, one per profile** (the runner-up; coherent). It is there when the profile is selected again.
 - *For:* the doors do not change, and the old solid stays on screen during a rework.
 - *Against:* it is a second, unsaved copy of the profile beside the document. It needs its own mark in the graph, a word at Save, a Redo, and one undo order merged from two lists. Any other edit to that profile still drops it, and a crash loses it. PR 9035's later designers rejected this machinery and Ev agreed. Their claim that a draft waiting to close is not worth it rested on such drafts being short-lived, which the drive disproves.
 - *Choose this* if keeping the solid on screen matters more to Ev than having one copy.
2. **Admit only an unclosed chain**, and keep refusing a step that does not follow. Every step in a file would then have a meaning where it stands. It loses because rounding a middle corner is still a draft that one click drops, so the whole draft mechanism stays for the smaller case.
3. **Undo takes back the discard.** The history would hold two kinds of step, one of them not a document. Save, crashes and edits from elsewhere still lose the outline.
4. **A click on empty space does not leave the profile.** That guards one way out of many: a body, a graph box or a tool still drops the draft. If every way out were blocked, a person could not look at another part while drawing.
5. **Ask before leaving.** A question at every glance elsewhere, and "yes" still loses the work.
6. **A path tool that holds the outline until it closes.** Clicks would answer the tool, as in the placement editor. It reverses Ev's rule that a create gesture commits the node (2026-11-01), and closing the tool still loses the outline.
7. **Leave it.** Not coherent with "unsaved work is not lost without asking".

## The question for Ev

"Should the document hold an outline that is not finished yet, so that each step is saved and undone like any other edit?" On yes, build the above. On no, build alternative 1.

## Confidence

- Recommendation: **likely**. It over alternative 2: **likely**. It over alternative 1: **likely**.
- Evaluation already refuses both faults, typed: **sure** from the code (`ReplayErrorKind::Transition`; `chain_shape_random.rs` states that the walk and the replay agree at every prefix; I did not run it).
- The failed-profile drawing serves an unclosed outline unchanged: **likely**. I could not put one in a document to look.
- Nothing in `editor-core` relies on the doors having checked the step order: **likely**. The callers I read return a `Result`, and `trace.rs` checks for itself. I did not trace every reader.
- The names report works off an unfinished walk: **likely**. The walk keeps its list of pieces after each step.

## For the orchestrator

- **Scope.** This needs `editor-core` (both doors) and the profile README as well as the viewer. It is larger than the row's cost M.
- **All three behaviours in the row close with it**, the undo order included.
- **The placement editor is a separate question.** It also holds drafts, but a click in the picture answers it instead of leaving it, and its exits say beforehand what goes. The same rule suggests its held changes should land too. PR 9035's designer C raised that and leaned yes, unsure. A failed placement would first need its own picture.
- **Not checked:** how Python sees an outline refused at evaluation instead of at the edit, and whether an unfinished profile that nothing reads blocks an export.
- **Found, not filed:**
- Save's silence over a held draft, and the missing Redo. Both belong in this row.
- One refused step is said twice in the pane, in two vocabularies ("line to is not well-typed here" and "the LineTo verb is not a legal continuation of tip state Open").
- Nothing in the worktree changed. The driver scripts, dumps and pictures are in `/root/.local/share/cad-work/designer-b-outline/`: `a` is the loss, `b` Save, `d` the mid-outline fillet, `f` a failed profile saved and reopened, `g` Redo, `j` the circle.

