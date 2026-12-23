**Branch:** `ux/undo-keys`. **Rows**, one PR, in this order. They were filed on `ux/drive-first-parts` and reach main today; until then read them with `git show origin/ux/drive-first-parts:work/ux/<id>.md`.

1. `the-keyboard-has-no-undo-or-save` (P2)
2. `a-click-on-the-body-seats-a-subtraction-the-wrong-way-round` (P2)

**Row 1**
- Undo, Redo, Save, Save As, Open and New on their usual keys (⌘ on a Mac, through egui's `Modifiers::COMMAND`), each said on its button's hover and in the Controls window. Redo takes both Ctrl+Shift+Z and Ctrl+Y.
- A key does exactly what its button does, through the same path, so it is refused with the same words when the button is greyed. Nothing may be silent: where the button would say why not, the key says it too.
- A text field that has the keyboard: its own undo goes first. Decide what happens when the field has nothing to undo, and say so in the PR. Text that is typed and not entered must not be lost without a word by Ctrl+S or Ctrl+Z.
- In the browser, Ctrl+S, Ctrl+O and Ctrl+N belong to the page. Take those that a page may take, and do not claim the rest on the hover there.
- One table holds each command, its key and its words, and the toolbar, the Controls window and the key reader all read it.
- `ux/keyboard-menu` is changing the toolbar's menus. Keep out of the menus, and merge main once, last.

**Row 2**
- A click on the body that the held boss stands on seats it as the offer does: first, as the body kept. Only where the first pick was the tool's own (`opened on the selection`); where a person picked both, their order holds.
- Then what the tool says must stay true. It says who is kept and who is removed at once, and nothing that a person picked changes seat without a pick.
- README, "The boolean tool takes a list of picks", has the offer's rule. Add yours beside it.
- Check union and intersect as well: the order there decides whose space the result is in, and whose name. Say what you found.
