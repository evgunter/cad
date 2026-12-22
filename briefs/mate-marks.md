**Branch:** `ux/mate-marks`. **Rows (P1), one PR for the first two, in this order:**
1. `work/ux/a-mates-seats-are-said-not-drawn.md`
2. `work/ux/a-vertex-cannot-be-found.md`

Then, as a second PR stacked on the first (branch `ux/mate-marks-2`): the drawing half of `work/ux/a-coaxial-mate-has-no-visible-path.md`.

- With a mate row focused, each seat's entity is lit on its body: `on` and `to` of one role in one colour, a different colour per role, and the row's words shortened to the role and a swatch of that colour. The long address moves to the hover. Colour is not the only cue: the pair must be tellable without it.
- `ux/mate-rows` is changing how a row takes focus at the same time. Read the focus the editor already keeps (`tool.active()`), so the two meet at merge.
- Vertices: while a row with an empty point seat is focused, the candidate vertices are drawn, the pick radius widens there only, and the vertex under the cursor lights before the click. The seat says what fills it.
- One mark should also serve `committed-nodes-do-not-light-the-faces-they-reference`; shape it so that it can, and build that row only if it comes free.
- For the second PR, my rulings: a torus face keeps offering the torus's own centre axis, because a seat names something the face has, and the tube's axis at a clicked point is not such a thing. What fixes the finding is that hovering draws the axis, plane or point the pick would give, before the click. Each kind's button says in its hover what the joint does. Offering kinds by what was picked is not built.
