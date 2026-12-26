# Review of PR 11262, last look

Head: `727fab3e2d`, against `b8e8614bfd` alone.

**Verdict: approve, once one kind of button says what comes (A).** The volumes are right in every kind of press that moved. D1, D2, d1 to d4 are cured by their own scenes. What else I found is older, or is left for a row, and those are listed.

Run on this head, main merged: 4,086 presses comparable with the last head (tables, grids, stories, mates), 67 of them with another volume or another answer to "held or not", 809 other in any way. No undo that is not exact, no save that opens as something else, no product that fails, no held press that moves anything. My table `t_wl2` was cut off near its end.

## To change before it lands

**A. The new presses on a list of a pattern, with a pattern of it and a shell of each copy, name bodies that do not come.** Demonstrated [`t_gn2`, `s_grid`]; new here, since the presses did not land before (or landed as another body). The group is not in the product.

| The list | Press | The button | What comes |
|---|---|---|---|
| less 1; also 0 and 2 | the pattern | "Place Shell **and [1]** into the world and add Shell …" | 3.696: six shells. Box 1 does not come |
| less 1; also 0 and 2 | member 1 | the same words, letter for letter | 3.464: box 1 and four shells |
| whole | the pattern | "Place Shell into the world and add **the pattern of the pattern** and Shell …" | 3.696: six shells, no pattern of the pattern |
| a grid's row; a grid less a row | the grid | "… and the grid but [0, 0] and [0, 1]"; "… and [1, 0] and [1, 1]" | 7.392: twelve shells |

Two presses with one button and two results is what this PR is about. The rule in force: the others come as what they have become, *and the button says so*. The likely place is the words for `brings` and `arriving`, which name the family and not what it has become. `Group List [less 1] [Stack, ShellOfLast] feature 0`, which the author names as known, is the same fault.

## The presses that moved

- *Landed, now "in the product already"* (D2, 30): right. Each such box is in the product, by the group.
- *3.000 to 3.696, and a member 1.000 to 2.232 or 3.464* (16): the bodies are right, and I would expect them. A group that lists the pattern and is not in yet comes as what it has become, as it does with a shell of each (1.848). What was there before set a second pattern beside its own group. The words are A.
- *"No one press", now lands 3.696* (2): right, and said: "replace the pattern with Shell". It is what a shell of each does to a group in the product.
- *Landed 2.000, now "the pattern is now … and Shell: click the one the bodies mated to it go with"* (5), and the 7 of that kind: to hold is right, since two versions are there and neither is said. The sentence speaks of mated bodies and there are none (row 6).
- *4.312 to 1.232, and 3.696 in the list of both* (d3): right.
- *A cut's tool* (d4, 21): true, and the advice brings the member.
- *Other advice, or silence* (10), *the pattern named and not "the copy of Assemble"* (15): right.

## `Shows`: is it the only reader?

For an add of a family, yes. Two others still ask one group, and answer apart from it:

- **The pane, and "Take out of the product"** (`in_product`, `listed_by`). Shell 1, box 0, the pattern: shells 0 and 1 are in, by two groups. An add of shell 0 says "in the product already". A take-out of shell 0 says that it is not in the product, and the pane (by inspection) does not say "in the product" for it. So it can be neither added nor taken out by itself. Demonstrated [`s_apart`]. Main and the last head cannot take it out either; what is new is only that the add now tells the truth. `listed_for`, which this PR adds, answers it.
- **`Door::of`, for a feature's member** (`in_product(*one)`, then `already`). The product has a pattern of the shells of 0 and 2, by a group. The pattern: "member 1 is used by member 1 of Shell, which the product does not have: add that instead". An add of that says "in the product already" (2.464, and shell 1 is not there). Demonstrated [`t_gla`, less 1]. Both sentences stood so at the last head; the false one is main's.

## Following the advice

82 random documents and all tables. The advice doubles a body in "Alone 7", and in one more: a group that is not in the product lists 0 and 2, or 0 alone, one by one, with a shell of each *and* a separate shell of 0: "add that instead" brings both shells of 0 (2.464). The add does that on main too, and its button names both. The advice for "0 and 2" is new here. Splits are flagged only where the halves touch.

**The row for "Alone 7" does not say it.** `adding-one-members-image-to-a-placed-group-swaps-all-its-originals` speaks of a mirror's images in a placed group that lists the originals. It has no word of a shell of each, of a pattern of a shell, or of advice that ends in a body twice. The PR's body has more than the row. The row needs that sentence and the scene.

## Rows to file or to widen (older than this difference, unless said)

1. "Alone 7", above.
2. The take-out and the pane read one group.
3. The add of a member of a feature that says "in the product already" where it is not.
4. **An add of the pattern puts a box in twice, where unions are.** Unions of 2 and 0, and of 0 and 1. Add the second union, then box 2 by itself, as the new advice says: 3.000, and all is there. Add the pattern: "replace the pattern with Union", 4.000, box 0 twice. Demonstrated [`r_a1` seed 5, `r_a3` seed 33]. The guard for n1 (`Group::doubles`) holds the case of the shells and not this one. So the author's "no add of a pattern puts a body in twice, but one" is not so.
5. With shell 1 in and box 0 in, by two groups, an add of shell 1, which is there, swaps box 0 for shell 0 (1.616 to 1.232). And with box 0 in, an add of the copy [0, 0] of a pattern of it stands on it (2.000 to 3.000), unsaid. Both the same on main.
6. "Click the one the bodies mated to it go with", where nothing is mated. I found no row that says it.
7. The advice about both shells of box 0, above.
8. A cut's tool added by itself, as advised, is taken out again by the next press on the pattern (3.000 to 2.000). The button says so.

## Main merged since

The double-body check ran in every table on this head. Beside the cases above, each add that has a body twice is an add of a feature over its box, or of a member that the button calls "beside", as on main. Unions in both orders of their picks after 60 adds, 177 pairs: the same volume, undone exactly.

## Checks

Hosted at `727fab3e2d`: all green. **Not run here**: the fast set, the slow rows, kernel rows, faults of my own, the app on a screen. What I say of the pane is read from its code.
