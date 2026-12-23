(UX second look, PR 10092) on 3ce923e14d8.

Verdict: one MAJOR, two should-fix, two nits. The rule is stated once in the code (`Drafts::standing`), but `fields_gone` misses one way that a field goes. The rest of the five points hold.
Tests: `ux/review-10092-tests` at 02a48f5deba, one new commit on your head: 16 tests, 4 failing at head. I tried the fixes for 1 and 2 locally and did not push them: with them, the three tests for 1 and 2 pass, and so do the rest of `variable_offer::`, `leaving::` and `shortcuts*` (84) and the `drafts::`, mate-row and offer tests in the lib. The only failure left was the test for 3.

MAJOR
1. **After an Undo, Create puts the name into the value that the variable's row came from, at 0, and the part breaks.** Sure. `drafts.rs:1817`
   Steps: rectangle, type `t` in width, Create. In `t`'s row type `gap`, Enter. Undo. The form still asks "create variable gap?"; pick length, Create.
   Result: width = gap = 0 m (it was 0.01 m), and "Profile 1 failed: a rectangle needs a definitely positive width (got 0 m)".
   Why: a name typed alone in a value's field names the value's own variable. Undo takes off only the name, so the VarId stays and only the row goes. `fields_gone` asks `doc.var(at).is_none()`, so the text still stands, in a row that nobody can see. `asked_field` finds no row, so the form offers every dimension at 0, and `naming_entry` still enters the text.
   Fix that I tried: `!props::listed(doc, *at)` in place of `doc.var(*at).is_none()`.
   Worth adding (not tried): where `asked_field` answers `None`, enter nothing.
   Tests: `an_offer_whose_row_is_undone_enters_nothing`, and `a_rows_text_undone_away_is_said` (the same line: the text also goes unsaid).

SHOULD-FIX
2. **The question outlives its text.** Sure. `pane/properties.rs:790`
   After Escape in the field, after that Undo, or after selecting away from a profile whose field held the text, "create variable gap?" still stands, now asking for any dimension. Create then declares a variable and enters nothing (apart from 1). So the asker goes with the text, and the offer that the person sees does not.
   Fix that I tried: also require `offered.asked.is_none() || self.drafts.asker().is_some()`. It hides the sentence only; the form stays open with the name in it. Whether the form should close too is yours to say.
   Test: `the_question_goes_with_its_text`.
3. **Text that a mate's offset refused goes unsaid when an Undo takes the mate.** Sure that it is unsaid; likely that you want it said, since a node's text is. `drafts.rs` `retain_placement_offsets`
   Steps: type `gap` in a landed mate's offset, then Undo until the mate goes. The row and the text go, and the line says nothing.
   Test: `refused_offset_text_undone_away_is_said`.

NITS
4. A profile field's refused text goes unsaid when the selection leaves the profile (`abandon_profile_edit_off`), and a click on a variable's row is enough. An extrude's text stays through the same click. Sure. The drop itself looks older than this lane.
5. The typed refusal, “5 mm” reads no variable, so gap is not declared for it, gives the reason but no way out, where its neighbours say "Recourse: …". Unsure that it matters: no path that I tried in the viewer reaches it.

THE FIVE POINTS
1. The rule: holds apart from 1 and 2. Tried and passing:
   - The same text at two fields: entered in the last. A second field refused with `5 deg`: the first keeps its offer, the second its text.
   - Escape in a value, a variable's row and a placement field: Create then enters nothing.
   - The variable undone away entirely: said, and nothing entered. A document saved and opened again.
   - Another node selected: `zz` is entered in the unseen extrude in one step. `zz + 2` is not entered, and the line says so.
   - Two placement fields, refusing `gap` with `hop`, `gap` or `5 deg`: each keeps its own.
   - Create while the picture is behind: entered or said.
   - `landed_as`: by reading, a new row's key is never used twice in one editor, so applying it again on each frame is safe. Your two landing tests pass.
   Not driven: Redo with text standing, a tool opened over an extrude's text, the pattern deleted under a count's text.
2. M1: fixed. A count named by `n`, `n + 1` or `2 * n` starts n at 4, in one step, and one Undo gives back an equal document. The same for a value driven by a variable (one step, one Undo). A defined variable starts at its own number (your test).
3. The typed refusal: no panic from eight entries through `DeclareInto`: `5 mm`, `5 mm + 1 mm`, `5 deg`, `t` (a cycle), an empty text, `(`, `gap2`, `0 * gap`. All but the last are refused with nothing written; `0 * gap` lands, since it does read gap.
4. A variable's own row: holds. `5 deg`, `t`, `t + 1 mm`, `5 mm +`, `gap` and `gap + 2` each stay with one reason, and Escape puts back 0.01.
5. The sweeps: both still go red. I took the two to be the glyph sweep and the Escape sweep, the second reader of the cheaper `source.rs` doors.
   - Glyph, about 2 s unoptimised here: red on a string, `\u{25be}`, a char constant, the graph pane, the quantity crate, a string's continuation line, and code after a block comment. Green on a comment and on test-only code, as it should be.
   - One miss: a string's continuation line that itself opens with `//`. `spells` documents it, and I would leave it.
   - Escape, about 1 s: red on `Key::Escape` and on `"Escape"`.
   - I did not plant in topo's `mint_pcurves` guard, which reads the same door.
