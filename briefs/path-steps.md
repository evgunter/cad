**Branch:** `ux/path-steps`. **Rows**, one PR, in this order. They were filed on `ux/drive-first-parts` and reach main today; until then read them with `git show origin/ux/drive-first-parts:work/ux/<id>.md`.

1. `nothing-shows-how-to-add-a-paths-next-step` (P2)
2. `a-press-on-add-loop-lands-remove-loop-under-the-pointer` (P2)
3. `every-loop-of-one-shape-is-numbered-zero-in-the-picture` (P3)

**Row 1**
- An open chain shows its next step where a person looks for it: a visible `Add step` after its last row. The new row starts with the last step's verb where that verb may follow, so that a polygon's corner is one press and two numbers.
- The row must need no visit to a menu for the ordinary case. Count the presses for the knob's eight corners before and after, and put both numbers in the PR.
- The first number field of a new row takes the keyboard, if that agrees with README, "Nothing moves under the pointer" (its second paragraph). If it does not, say why and leave it.
- `Insert step after` stays in the ☰ menu, for a step in the middle.

**Row 2**
- README already says that "a second click on the same spot does not press what has come to stand there". The code keeps that only for a double click (`pane::hold::judge`). So the class is every button that loses something and comes to stand under a pointer that has not moved. `Extrude`, then `Delete`, is the other instance that the row names.
- Two things, both wanted. First, the rule in one home: a button that loses something (`widgets::losing`) takes no press from a pointer that has been on that spot since before the button arrived, until the pointer leaves the spot and comes back. It is seen to be waiting. Second, the add-loop buttons hold still when a loop is added, so that four presses add four loops.
- The keyboard is not affected: Enter on a focused button is a press that was aimed.

**Row 3.** A label that says which loop, where a profile has more than one. A loop of several steps keeps its step numbers, so say how the two are told apart. Look at it in a picture with five loops, one of them a path.

**Not yours:** what happens to an unfinished outline when the selection leaves it (`a-door-refused-draft-has-three-stale-behaviours`). That is being weighed.
