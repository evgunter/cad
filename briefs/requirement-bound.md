**Branch:** `ux/requirement-bound`. **Rows**, one PR, in this order. Both are on main.

1. `work/ux/a-distance-or-gap-requirement-has-no-field-for-its-bound.md` (P1)
2. `work/ux/the-assertion-tools-four-measures-say-nothing-of-themselves.md` (P3)

**Row 1**
- A person can type the bound of every kind of requirement on the requirement's own Properties, as they type any value: with a unit, as an expression, with a variable, with undo.
- The row says why it is so: a clearance's bounds are slots of the node, and a `Claim::Value`'s value and bound are payload, because a slot's address fixes its dimension and this one takes the dimension of what is measured. So this may be a question about the model and not about the pane. Read `docs/DESIGN.md` and `crates/editor-core/README.md` on slots and on assertions, and `a-clearance-claim-and-a-zero-gap-value-say-one-thing-two-ways`, before you write a line.
- If the honest answer is that the bound becomes a slot whose dimension is read from what it bounds, build it if no ratified text says otherwise. If there are two good answers, or a ratified clause has to change, **stop and send me the problem** (what is so, why, what each reading breaks), without building either.
- Whichever it is: the file format, the Python binding (`crates/pncad-py`, its census test) and the exported text are the same claim, so check each.
- The default bound of 0 mm makes a new `gap` read "Violated" at once. README, "Values start at a default", has the rule. Look at what a clearance starts from, and make the three agree where the rule lets them.

**Row 2.** One sentence each on hover, in the shape of the path verbs' (`sketch::verb_hover`), by what a person would use it for. On a wall, `gap` reads −2 mm where `distance` reads 2 mm: the words have to make that no surprise. `solids` with faces picked is greyed, with the reason on its hover, in place of being refused after the press.

`ux/requirement-broken` has the verdict's words and where a broken one is shown. Leave those.
