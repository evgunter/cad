Designer B (pane)

## Recommendation (likely)

**The click stream has one reader at a time, and the Properties pane shows that reader and nothing else.** While a tool is open the pane draws the tool only; the selection's whole section (name, status, Delete, acts, values, Reads, Display) is not drawn until the tool closes. With no tool open the pane is the selection, as now. "One thing" = one *focus*: `Tool(open tool)` or `Selection(selection)`, a value derived in one place (tool if one is open, else the selection) that `properties_ui` matches on, as it already matches on `EditSurface`. Drawing both then has no spelling in the pane.

Reason: `tools.rs`'s module doc already gives the argument for one tool at a time: "They all consume the SAME selection stream ... with two open, one click fills a seat in each, and the picks a user believes they are making are not the picks the tools hold." The inspector is a second consumer of that same stream that the rule never counted. One click on the elbow's face seats a mate AND re-aims everything under the tool at the elbow. Ev's report is that sentence, observed.

## Premise check (§1)

1. **"A tool's picks move the selection" understates it: the selection moving IS the pick.** `Tools::feed` reads every `SessionOp::Select` (a viewport pick or a graph box; G6: a box "seats an open tool the same way"). So while a tool is open there is no click that selects without seating. The brief's third case ("a click in the graph on another node while a tool is open") is therefore not a separate case today: it is a pick. Only `SessionOp::Follow` (a link in a sentence) moves the selection unseated. Sure (read in `tools.rs`, `app.rs` near the `feed` call).
2. **What the issue is evidence of: "the focus" is named and nothing represents it.** README ("Using it") and `properties_ui`'s doc both say "the inspector of the focus", then list two things drawn in call order: `tools.open` and `session.selection()`. `Selection` means two things while a tool is open: what the inspector is on, and the last click handed to the tool.
3. **"A node's values are not a tool" is not the real line.** README ("A create gesture commits the node"): "Every value is edited afterwards on the node's one edit surface: its Properties slot rows, the profile editor, or the placement editor." So the placement editor IS a node's edit surface; it lives in `Tools`. The profile editor is the same kind of thing (both run `crate::offer::Offer`, "the live editors' one state machine") and lives under the selection. Ev's "a mate and a part" is two nodes' edit surfaces open at once; with Loft open over a selected profile it is a pick-collector plus the profile editor. `Tools` holds two kinds: gestures that make a node (hold picks, one commit, close) and editors of a live node (Place once placed; Repick).
4. **The same root already destroys work.** A held profile draft is dropped when the selection leaves its node (`Drafts::profile_edit`, `DropWhy::SelectionLeft`, "the selection left the profile"). With Loft open, picking profile B as a section drops a held draft on profile A: the tool's pick, read as a selection, closes the other editor. Likely (read, not run).

## The answer as a final state

- **Tool open:** pane = the tool's rows. Its pick lines already name each picked node as a link (G4). No Delete, no acts, no value rows of whatever was last clicked. Today a mid-mate pane offers **Delete** and **Add to the product** for the body just picked as a seat, and that copy's own `remove` / `edit placement` doors, which replace the open editor.
- **A pick the tool asked for:** goes to the tool, lights in the picture and graph as now, changes nothing else in the pane. The pane stops rewriting its lower half on every pick, which is also less movement than today (G7's "a place that looks the same every time").
- **A graph click on another node, tool open:** a pick, as now (item 1). If the tool does not take that kind, it says so (existing declined-pick notices). It never becomes a second thing to edit.
- **Wanting a picked body's value mid-mate:** close the tool, edit, reopen (`edit placement` on the copy). What that costs: the placement editor commits each change as made, so the document already holds every mate the door took; what is lost is the held draft, which is the changes since the last one taken, typically one mate row. Values that read a named variable are edited in the Variables pane throughout; it "does not move when the selection changes" and is not this pane.
- **A held draft when its editor is left: let go with a word, by one rule for both live editors.** Whoever closes a live editor that `holds_changes` (Cancel, another tool opened, another `edit placement`, a lead) says what was dropped, with the sentence the profile editor already says. Today `Tools::open` and `Tools::open_placement` replace an open placement editor's held draft silently, and the profile editor's goes at the first pick rather than at the act that left it. Opening a tool over a profile editor that holds changes lets the draft go then, said.
- **On close:** the focus is the selection again. I would have a closing Place/Repick select the node it edited (the placement; the re-picked node) rather than leave the last seat's body selected; creation commits already select what they made. Orchestrator's call, easy to change.
- **Everything that reads picks is in the one value.** The profile-on-a-face form reads `Select` too (`Drafts::selection_landed`) and is not in `Tools`; `open_on_face` closes no tool and `Tools::open` closes no form, so both can be open and one face click feeds both: the state `tools.rs` says "cannot be written down". It belongs in the same sum. Likely (read, not run).

What it leaves possible that should not be: nothing in this pane. It does not address which mate ROW reads the pick (`clicking-in-a-mate-row-does-not-focus-it`), which is the same rule one level down (one reader, plain which) and stands on its own.

Reversible: yes. The pane draws by one match; adding a parked state (below) later is additive.

## Worked example (Ev's session)

Today: Assemble → Place, pick tube1's copy (editor opens on its placement), add a mate, click the elbow's rim. Pane: mate rows; then "HollowTube 1", its status, **Delete**, **Add to the product**, outer radius / inner radius / bend radius as live fields, the elbow copy's mates with `remove` and `edit placement`. Typing in bend radius commits to the elbow under the open mate.
Proposed: mate rows only; the elbow is lit and named in the row's `to` seat. To change bend radius: close the editor, click the elbow, type, click tube1, `edit placement`. If the row was half seated, those one or two picks are re-made, and the close said so.

## Alternatives, each as a final state

- **A. Selection drawn read-only or folded under the tool (the row's shape 1).** Still two things in the pane, one greyed; the lower half still rewrites on every pick; "which is being edited" rests on telling greyed fields from live ones. Its door ("close the tool and edit the node") loses exactly what the recommendation loses. It is the recommendation plus an echo. What the echo buys (reading a radius while typing an offset) is better met by the seats being drawn (`a-mates-seats-are-said-not-drawn`). Lost.
- **B. Both drawn and live; touching a value closes the tool (shape 2).** Both are open until touched, which is what Ev reported. A click into a field to read or copy it destroys held picks, and the tool's rows vanishing above moves that field under the pointer that clicked it (against `pane::hold`'s rule unless hold covers it). Lost.
- **C. One focus, the other parked.** As recommended, plus: a tool can be parked (one line at the pane's head, "Place: tube1, mate 2 held · resume"), keeps its picks and draft, reads no clicks, and the selection is free until resume. Answers the mid-mate value change with no loss, and the one case where the loss is perverse: a draft the door refuses BECAUSE of the part's dimension (`Refusal::PlacementFails` over mismatched radii), where the visit to the part is how the draft would land. Cost as a final state: a third state (open, not reading) which is "two things open" in a weaker form and needs its own rules (a second tool opened over a parked one; a parked draft whose base the visit changed; the profile editor would want the same, and then drafts can pile up). Defensible. I lean against building it now: the loss it prevents is about one row, and it can be added on top of the recommendation if use shows the need (G7 is a check made by using).
- **D. The placement editor becomes the placement's `EditSurface`, drawn under the selected placement like the profile editor; `Tools` holds only gestures that make a node.** The most uniform model (item 3). It requires a mate row to borrow the click stream WITHOUT the selection moving, i.e. a pick that is not a `Select`, which reopens "the same single-select value, copied into tool state" (`app.rs`, citing the GUI plan's two-sequential-picks ruling). The recommendation does not foreclose it. Unsure; not for this fork.
- **E. Leave as is.** Coherent only if the pane is "two panes stacked". Ev has said it is not.

## Ratified text (§2)

- The order "the open tool first, then the selection, its acts, its own values": fork-log row 8950 records agent-written reconciliation text that Ev approved with 'Layout "sounds great!"'. Approved in passing, not Ev's words. In that round one designer's first position was the tool as "a card at the viewport's corner", i.e. not sharing the inspector; it was reconciled away without this consequence weighed. The same row's phrase "Properties an inspector of one thing" is what the recommendation makes true. Text to change: README "Using it" ("The Properties pane is the inspector of the focus, top to bottom: the open tool, if one is open ...; the selected node's name ...") becomes: the focus is the open tool while one is open, otherwise the selection, and the pane draws the focus alone. `properties_ui`'s doc follows. Ev's.
- G6 ("A box selects as a viewport pick does, and seats an open tool the same way") and GQ7 stand unchanged.
- Principle for the `[ev]` body: one reader per click, stated in `tools.rs` and unrepresentability per DESIGN `[unrepresentable]`. If no clause states "one reader per click" outside a module doc, the README's "One open tool" section is where it would be said in its general form.

Suggested questions for Ev: (1) While a tool is open, the Properties pane shows the tool alone, and the selection's section returns when it closes: yes/no. (2) Leaving an editor that holds an unlanded draft drops the draft and says so (yes), or keeps it parked for return (alternative C).

## Confidence

- One focus, pane draws it alone: likely. Root cause (two readers of one stream; "focus" unrepresented): sure.
- Drop-with-a-word over parking: likely, the closest call.
- Selecting the edited node on close: unsure, minor.

## For the orchestrator

- Brief error: I did not find the pane-order sentence in `GUI-DESIGN.md` (it holds G7 only). It is in `crates/viewer/README.md` ("Using it"), `properties_ui`'s doc and fork-log row 8950.
- Not checked (nothing built or run): how `pane::hold` behaves when the whole pane swaps on a Commit/Cancel/`edit placement` click made inside it (`hold::settle` is keyed on the selection and would need keying on the focus); whether seated BODIES (boolean, pattern, loft) are lit in the picture once the selection's own mark is the only one, since `Tools::held` returns faces, planes and edges.
- Off the question, unfiled (I was told to push nothing), all `work/ux`:
  1. `Tools::open` / `open_placement` drop a placement editor's held draft with no word.
  2. The profile-on-a-face form and a tool can both be open and both read one click.
  3. A tool's pick drops a held profile draft ("the selection left the profile").
  4. The placement editor's close button says Cancel, though every change the door took has landed and stays.
  5. Delete and Add to the product are live for a body just picked as a tool's seat (gone under the recommendation).
- All eleven tools read: the ten that are not Place hold picks only (their numbers are rows of the node they insert, per README "The seated tools whose values have a home"), so closing one loses picks, never a value; Place and the profile editor are the only holders of a draft.
