**Branch:** `ux/mate-rows`. **Rows (P1), one PR, a commit series per row, in this order:**
1. `work/ux/clicking-in-a-mate-row-does-not-focus-it.md`
2. `work/ux/a-mate-is-removed-by-ticking-struck-out.md`
3. `work/ux/changing-a-mates-kind-empties-its-seats-unsaid.md`

All three are the placement editor's mate rows (`crates/viewer/src/pane/create.rs`, the mate rows loop; `crates/viewer/src/placement.rs`). Each row's "Fix" section is the spec, and each says it needs no sign-off.

- Focus: any control in a row focuses it, the "mate N" radio becomes a plain label, and the focused row is drawn highlighted. A struck row is never the focused one. Say in a test what happens to focus when the focused row is removed, and when it is put back.
- Remove: a button that reads as the Properties pane's `remove`; a removed row that has not landed reads as removed, with a button that puts it back and none of its other controls. The act stays one change to the live draft and one undo step.
- Kind change: the row says which picks the new kind could not read and what to pick instead, and the emptied seats read as waiting. The sentence is true for every pair of kinds and every kind of pick, so test it over the whole table, not on one example.
- The highlight and the appearing sentence must not move anything under a resting pointer.
