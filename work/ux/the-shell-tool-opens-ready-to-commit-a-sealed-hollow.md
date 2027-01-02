---
id: the-shell-tool-opens-ready-to-commit-a-sealed-hollow
kind: issue
title: the Shell tool opens on the selected body with Commit live for a sealed hollow, which leaves nothing to see, before any face to open is picked
status: open
opened: 2026-12-28
priority: P3
cost: E
---


Found by the daily UX drive of 2026-12-28 (an open box: a 60 × 40 mm rectangle extruded 25 mm, shelled 2 mm open at the top, its vertical outer edges filleted 3 mm), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `0f3f16624b`.

## Finding

With the extruded box selected, `click "Reshape"`, `click "Shell tool…"`
reads "a sealed hollow of Extrude 1: no face picked to open", with
**Commit shell** live. A person who presses it before picking the top
face gets a box with a hidden cavity and nothing changed on screen; a box
open at the top is what nearly every first shell is.

The tool opening on the selection is the rule (README, *A tool opens on
what is selected*), and a sealed hollow is a real result; but the one
press that commits it is the press a person makes when they have not yet
read the paragraph above the buttons. Commit could wait for a face or for
the body to be picked in the graph (the line's own words: "Or pick the
body alone in the recipe graph for a sealed hollow"), or say "Commit a
sealed hollow".

Filed by the daily UX drive.
