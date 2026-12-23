**Branch:** `ux/small-ends`. **Rows**, one PR, in this order. All are on main, under `work/ux/`.

1. `enter-on-a-number-field-reached-by-tab-drops-the-keyboard` (P2)
2. `the-re-pick-tool-does-not-show-what-is-picked` (P2)
3. `a-failed-shell-leaves-its-thickness-without-the-keyboard` (P3)
4. `a-lofts-height-is-labelled-section-2-station-slide-1` (P3)

**Row 1.** Enter on a field that has the keyboard opens it with its text selected. After Enter lands a value, Tab goes on from that field, and Shift+Tab goes back from it. README has the rule for what a button does with the keyboard ("Nothing moves under the pointer", second paragraph), and `widgets::clicked_away` has the code. A field is another case: say it there. Check the fields of Properties, of the profile editor, of the placement editor and of Variables.

**Row 2.** The re-pick tool opens on what the node reads now, lit as the tool that made the node lights its picks, and has the same `Select all edges`. Everything held is lit, and a second click lets one go. After the commit the node that was changed is selected. Look first at how much of the blend tool's seat it can use as it is; two implementations of one seat is what to avoid. README, "The re-pick tool writes a live node's operand slot", has its rules.

**Row 3.** A node's first value takes the keyboard whether or not the node built. Check every tool that commits a node with a value.

**Row 4.** The label a person reads: `height`, or what is right where there are more than two sections. The slot's name comes from `crates/editor-core/src/node.rs`, and people type slot names into nothing, but check the Python binding and any stored text before you change it. Sweep the other slot labels that Properties shows for the same (`v degree … structural`), and list what you left.
