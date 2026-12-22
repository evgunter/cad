Designer A (pane)

## Recommendation (likely)
**The Properties pane edits one thing: the open tool if one is open, otherwise the selected node.** While a tool is open, the selection below it is only named, with its status and one button, `Edit <node>`. That button closes the tool and opens the node's editor.

Reason: with a tool open, a click answers the tool's question ("which face?"). It does not ask to edit what was clicked. The pane reads the same click both ways, so it opens an editor nobody asked for.

```
tool open                              no tool open
  [tool: prompt, picks, controls]        name (rename in place), status, Delete
  ---------------------------------      acts (Extrude, Add to the product, …)
  HollowTube 1   ok                      its own values
  [Edit HollowTube 1]                    Reads / read by, Display (folded)
```
Approved order (PR 8950): the tool still comes first, then the selection. What changes is that the selection's rename, Delete, acts, values and folds are not drawn while a tool is open. That needs Ev.

## Premise check
- **The report is right, and wider than mates (sure).** `properties_ui` calls `open_tool_ui`, then unconditionally draws the selection's rename field, Delete, acts and `edit_surface_ui`. Every tool shows it, not only Place.
- **It also edits one thing twice (sure from the code, not driven).** `edit placement` on a selected placement opens the Place tool on it. The same placement's slot rows and mate list stay drawn below.
- **The missing concept is "what is being edited".** The code has two values, `Tools::open` and `session.selection()`, and draws an editor for each. The selection is made to mean both "last thing pointed at" and "thing being edited". Those agree only when no tool is open.
- **The brief's "`Tools` already holds one tool at a time" has a hole (sure from the code, not driven).** The profile-on-a-face form is not in `Tools`. It is a flag, `Drafts::on_face_open`. `open_on_face` does not close a tool, and `Tools::open` does not close the form. `open_tool_ui` draws both, and one click feeds both (`Tools::feed` and `Drafts::selection_landed`). `tools.rs`'s module docs say its type exists to prevent exactly that.
- **The profile editor is not a tool.** It is the selected profile's edit surface, and it can hold a draft.

## The design as a final state
1. **One derived value, `Editing`: `Tool(kind)`, `Node(id)` or `Nothing`.** One function computes it from the open tool and the selection. The pane matches on it, so two editors have no arm to be drawn in. It is not stored: a stored copy would have to follow selection, undo and deletion by hand.
2. **The profile-on-a-face form becomes a `ToolKind`.** The part chooser stays outside: it is a floating window and takes no picks (its own comment argues this). The Variables pane also stays live: it edits the document's variables, not the selection.
3. **Drafts live as long as their thing is being edited.** `sync_profile_edit` and `pane::hold::settle` read `Editing` where they now read the selection.

### The four cases
| Case | What happens |
|---|---|
| A pick the tool asked for | Seated as now. The selection still moves, so the picture and graph light it. Below the tool, only the name/status/`Edit` lines change. |
| Graph click on another node, tool open | Still a pick (GUI-DESIGN G6: a box "seats an open tool the same way"). If the tool cannot use it, the tool says so where it does today. Either way `Edit <node>` is there. It never closes the tool. |
| Changing the picked body's value mid-mate | `Edit HollowTube 1`: the tool closes and the radii appear. Mates already made stay, since the Place tool commits each change live. |
| Tool open with a held or incomplete draft | Nothing happens to it until the person leaves. Leaving by `Edit`, by opening another tool, or by a creation that selects what it makes lets it go. The button's hover says beforehand what will go ("drops mate 2, which has one pick"), and a notice says it afterwards. |

Consequences:
- **A followed link still works.** A link (`SessionOp::Follow`) seats nothing and opens the node's status in this pane (G4, G6). That is why the name and status stay: hiding the whole section would make those links appear dead.
- **`Edit` is absent when the selection is what the tool already edits** (the placement a Place tool is open on, the node a re-pick is aimed at).
- **For a picked face, `Edit` names the feature that made it** (`Selection::node`), as the value rows do today. The placed copy's own door appears once the tool is closed.
- **Creating from the bar with a tool open** (Extrude, New profile) closes the tool, because the new node's editor is what opens. New plane/axis/frame already replace the open tool.
- **Opening a tool over a held profile draft** (an unclosed chain, a row with no verb) lets the draft go, said. Today the first pick does this anyway (`DropWhy::SelectionLeft`), so only the moment moves. `Draw on…`, opened from that same profile, is the case where it hurts most. Whether a draft should outlive its editor is already open in `a-door-refused-draft-has-three-stale-behaviours`, and this design works with either answer.
- **When a tool closes, the pane shows what the tool was about:** the node it made; for Place and re-pick, the node it was editing; otherwise the selection. Easy to change, so log it rather than ask.

### Worked example
Place is open on tube1, and mate 1 (axis) has landed. The person picks the elbow's rim for mate 2.
- **Today:** the elbow's radii appear live under the mate rows.
- **Proposed:** mate 2 shows its pick, and below it `HollowTube 1  ok  [Edit HollowTube 1]`. Pressing `Edit` closes Place, keeps mate 1, says mate 2 was let go, and shows the radii. Selecting tube1 and `edit placement` returns to the mates.

## Every tool
| Tool | What it holds | Lost by leaving early |
|---|---|---|
| Place | live-committed mates, plus a held or incomplete change | only that change |
| Boolean, Loft, Blend, Shell | a list of picks | the list |
| Split, Mirror, Pattern, Projection, Assertion, Re-pick | one or two picks (a pattern has form choices too) | those |
| Profile on a face | a face or datum, and a face to trace | the face to trace (`close_on_face` keeps the face drawn on) |
| Profile editor (not a tool) | live-committed steps, plus a draft the document refuses | only that draft |

Creation tools insert with default values and leave every value to the node's editor ("A create gesture commits the node"). So once the picks are complete, "commit, then edit the body" loses nothing. Leaving early costs picks only when they are incomplete.

## Alternatives, as final states
- **B. Selection's values drawn read-only under the tool.** Gain: you can read a radius while mating. Lost because the pane still shows two sets of similar rows, one of them dead, and you must work out which is live (G7's scanning question). It is the easiest to add later if reading values proves necessary.
- **C. Both live; touching a value closes the tool.** Lost because at rest it looks exactly like what Ev reported, and a stray click in a field drops a draft.
- **D. The tool takes the whole pane, selection not mentioned.** The strictest reading of "only one thing". Lost because followed links and statuses would have nowhere to show, and the way to the picked body becomes "cancel, then click it again".
- **E. A tool's picks do not move the selection.** Clean in meaning: a pick is an argument, not a change of subject. Not sufficient alone, since the node selected before the tool opened would still be live beneath it. Added to this design, the body tools' picks would light nothing (only faces, edges, vertices and planes have held marks), and `Edit <picked body>` would have no referent. Worth revisiting once every held pick is drawn (`a-mates-seats-are-said-not-drawn`).
- **F. Suspend the tool, edit the node, resume.** Strongest on lost work (a blend with 20 picked edges). Lost because two things are then open with one hidden: picks can die while out of sight, and a click's meaning depends on something not on screen. Closest call; reversible, since a resume could be added behind the same button.
- **G. Clicking elsewhere closes the tool.** Contradicts G6, and the tool cannot tell a wrong pick from a wish to leave.
- **H. Leave it.** Contradicts Ev's report.

## Ratified text
- **`crates/viewer/README.md`, "The Properties pane is the inspector of the focus…"** (approved in PR 8950; Ev on that layout: "sounds great!"). Proposed: "The Properties pane edits one thing: the open tool, or with none open the selected node. While a tool is open the selection is named under it, with its status and a door that closes the tool and edits it." Then today's list, as what is drawn for a node.
- **GUI-DESIGN:** no clause changes. G6 and GQ7 (single selection) stand. The nothing-moves rule stands: picks happen outside the pane, and pressing `Edit` replaces the contents, as a new selection does.
- **DESIGN-FORK-LOG** row 8950 is history; add a new row.

## What to ask Ev
1. While a tool is open, is the selection below it only named, with its status and an `Edit` button? (yes: this design; no: B or D)
2. Does leaving a tool let its unfinished picks go, said before and after, rather than keeping the tool waiting? (yes: this; no: F)

## Confidence
- Sure: the cause, and that the fix is one derived value rather than a rule per tool.
- Likely: name + status + `Edit` over D; dropping over F.
- Unsure: how often people want to read a value mid-tool, which is B's only case.

## Neighbouring rows
- `clicking-in-a-mate-row-does-not-focus-it`: same principle inside the tool, still needed, independent.
- `a-repick-form-opens-at-the-panes-top`: largely dissolved. The form replaces the rows instead of pushing them down. The pane should open scrolled to its top.
- `clicking-a-variable-drops-the-node-being-edited`: same root (selection read as "being edited"), but with no tool open, so not fixed here.

## Off the question (nothing filed)
- **Several creations do not select what they make.** `SessionOp::selects_what_it_makes` is false for boolean, pattern, fillet, chamfer, projection and assertion, while the README says a create gesture selects its node. After `Commit blend` the pane would show the operand. The new fillet's radius focus (`Drafts::slot_focus`) also looks dropped, because `sync_profile_edit` clears it when another node is selected. Read from code, not driven. My "pane shows the node it made" rule needs this fixed.
- **Place's exit is labelled `Cancel`**, though its landed mates stay. It matters more once closing the tool is the way out; `Close` would be truer.

## Limits
Nothing built or run; every behaviour above is read from the code at `9862f80ab`. I read no `analysis/` branch.
