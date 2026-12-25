# Designer B: the corner of an opening between two kept walls

## Recommendation (likely)

**An opened shell is the union of its walls, and each wall is whole.** The wall of a kept face is every point reached from the face by going in along its normal by at most `t`. At a corner of the opening the two walls overlap, and the solid has material wherever either wall has it. No joint surface is involved and no end is carried past its own wall.

The reason is that this is O4's own first bullet, read as a set: "those faces thickened by `t` along their inward normals". The step "along the joint" is a second rule that the first does not imply. It removes points that lie on a kept face's own normals, because they are past another wall's end. The 332 refusals in the brief's table (308 + 24) all come from that second rule.

I worked this by hand and with a small numerical check. Nothing was built in the kernel.

## Premise check

- **The step along the joint does not come with square ends.** It comes from giving each wall half of the overlap, split at the joint, and cutting each half by its owner's end surface carried on past the corner. Ev was told that a 0.17 mm step exists. That stays true under my answer; only what closes it changes.
- **The joint is not a defined surface in general.** The canonical one is where the moved edge passes as `t` grows from 0, the set equidistant from both faces. Between two planes that is a plane, and between a cap and a cylinder square to it, a 45° cone. Between a plane and a cylinder along its axis it is a parabolic cylinder. `rim.rs` uses the plane through the three corners instead (`fn step`), which is a different solid. So the text and the code already disagree wherever the joint is not flat.
- **The built rule reads the opened face a little.** Carrying a wall's end on to the joint follows the rim edge's curve past its end, and that curve is the opened face's.
- **The jump at `t` = 2.7 mm on the 30° bar may be where the hollow vanishes.** If the bar's radius is 20 mm (my assumption; it is the radius in `a_half_round_bar_with_a_slanted_mouth_opens`), the moved cylinder stops reaching the flat at `r(1 − cos 30°)` = 2.68 mm. Above that no cavity is left, and I would expect a refusal under any rule. I could not check what the follow-up builds there.

## The rule in full

Terms: `A`, `B` are kept faces sharing edge `E`, which ends at the rim corner `V`. `a`, `b` are their rim edges. `A'`, `B'` are the moved surfaces. A wall's *end* is the surface its normals sweep along its rim edge. Its *side along `E`* is the surface its normals sweep along `E`, from the same routine (`square_end`).

- **Convex `E`** (walls overlap): the solid is the union. Every face at the corner lies on a surface that already exists: the two ends, `A'` or `B'` continued past their shared edge, and a wall's side along `E` where the other wall has stopped short. At a 90° edge that side is the neighbour's own surface.
- **Re-entrant `E`** (walls part, and the closed shell fills the wedge out to the moved edge): the fill ends on the plane square to `E` at `V`. That plane holds both faces' normals at `V`, so it is the edge's version of "ends on its own normals". The corner is three faces: `A`'s end, a flat four-sided face, `B`'s end, meeting along the two straight normals at `V`.
- **Smooth `E`**: one normal at `V`, the ends share it, nothing else appears. This is as today.
- **Several faces at one corner, or an opening of several faces**: the same union. A face with only a corner on the rim needs no edge to end along; its wall is its slab.
- **A kept edge sharper than 90°**: a slab pokes through its neighbour, and is cut by the neighbour's surface as in the closed shell. I am unsure of the right statement past the neighbour's rim. It could refuse at first.

## What a user sees (`t` = 2 mm)

**The block, 30 × 20 × 20, bulge of 3 mm sagitta** (radius 39; the bulged side meets the opened side at 67.4° bulging in, 112.6° bulging out):

- *Bulging in*: the bulged wall's end is one flat rectangle, 2 × 20 mm, the full height. Its inner edge stands 0.77 mm proud of the opened plane. The lid and the floor each grow a flat triangle of 0.83 mm² over it, in their own plane.
- *Bulging out*: the lid and floor run whole to the opened plane. The wall's end is a 2 × 16 mm rectangle between them, 0.77 mm back at its inner edge. A 0.83 mm² triangle of each lid's underside shows.
- Every face is flat or on the two cylinders. The as-built rule has a 45° cone facet at each of the four corners instead.

**The bar, radius 20 (assumed), flat opened:**

- *Cut at 90°*: both walls are square to the flat. All ends lie in it, as on main.
- *Cut at 30°*: each end of the round wall is one flat strip along the whole bar, inner edge 1.73 mm proud. Each cap grows a triangle with a 4 mm base on the 20 mm chord. Nothing changes shape as `t` grows until the hollow vanishes at 2.68 mm.

**A cup whose neighbouring walls widen by 5° and 15°:**

- The ends rise 0.174 and 0.518 mm at their inner edges. Over the corner the two end planes cross in one crease from `V`, which leaves through the 5° wall's inner side 0.65 mm along.
- Two small faces close the heights there, one on each inner side continued: a triangle 0.65 × 0.17, and a strip 1.99 long, 0.52 to 0.34 high.
- **Cost:** each wall also stands above its neighbour's rim edge, as a triangle on its own side along `E`, 0.17 and 0.52 mm high. That triangle is 1.3° off the neighbour's outer face, because drafted walls meet at 91.3°.
- With 5° beside an upright wall, the leaning rim runs through to the neighbour's outer face, and the step is one triangle on the leaning wall's inner side.
- Narrowing by the same angles: the same crease, both ends below the opened face, and nothing stands past a rim edge.

**A re-entrant corner (L-shaped tray, walls drafted 5°):** two leaning rims and a flat four-sided face between them, square to the corner edge, with its far corner on the cavity's edge. The as-built rule carries both rims on until they meet in one crease.

**Plain plates opened at a round side** (304 of the 308): the solid is three extruded layers. Lid and floor are whole. Between them the side walls are bands with square ends. Every corner edge is a vertical line, a level line or a level arc.

**A cone wedge at its flat top:** the step lies on the flat wall's moved plane. Its edges are that plane's cuts of cones, which are hyperbolas, the kind the cavity's own edge there already is. I did not check that the kernel builds that kind at a rim.

## Why it is right as a final state

- **`[simple.uniform]`**: one sentence covers faces, corners, and closed and opened shells. There is no case for straight or curved joints, and no question of which wall gives way.
- **No new surface kind.** Step faces lie on surfaces the shell already makes, or on ones `square_end` makes for an edge. The as-built rule needs a joint that is in general no kernel surface.
- **Always defined.** It is a union of solids, so where the direct construction lacks a case, the definition still says what the body is.
- **Continuous in `t` and in the angles.** At 90° the faces shrink to nothing. Faces can appear, but no bite does.
- **Every kept face stays whole**, and the opened face is not read, not even its edge past the corner.

## What it leaves that one might not want

- A kept face can grow by a small triangle where its neighbour's end stands past it (block bulging in, bar at 30°). Its rim edge is then shorter than the old edge. The rim record and face naming have to say what that is. I lean to one face where the surfaces are one, as the ends are decided today.
- The 1.3° triangle on the outside of a drafted cup. It is the honest side of a square-ended wall, and one plane cut removes it with the rest.
- The volume differs from the as-built rule by `lean·t³/3` a corner where an end stands proud (1.1 mm³ on the block, 4.6 on the 30° bar), and by `|lean|·t³/6` where it stands back. `opened_bar` in `shell_square_ends.rs` would read `lean·t³/2` and 0.

## Alternatives, and why each lost

- **The step along the joint, with the true joint** (O4 as written): canonical, and no kept face grows. But the joint and its cuts are surfaces and curves of no kind, ordinary plates refuse, and it reads the rim edge past its end. *Reversible*: it is the same text with one sentence changed back.
- **The step along a chosen simple joint** (as built): the solid then depends on a choice the text does not state.
- **The lower end wins** (intersection): it cuts a notch out of a kept face wherever an end stands back. Out.
- **One wall gives way by its kind** (`shell/flat-wall-keeps-corner`): not symmetric, and it names kinds. The union needs no priority.
- **Ends carried on until they meet each other**: where one wall is square to the opened face, the two end surfaces meet along a rim edge, so there is nothing to trim against. It is not a rule for every pair.
- **Flat rims again** (main): it opens everything in the table, but Ev decided against it on PR 10226, and the rounded box does not open.

## Ratified text I would change

O4 *Opened*, the bullet "Where two walls that lean differently meet at the rim … a small face along the joint between the two closes the step". It came in with commit `f95fd490ae9` (2026-12-23). It is agent-written, and Ev approved it with "looks good!" on PR 10226, after being told of the step's size and not of what closes it. It changes what the clause decides, so it waits for Ev. Proposed sense:

> Where two walls meet at the rim, each is whole, and the shell is both together. The one that stands further shows its own inner side, or its side along the shared edge, past the other's end. The fill of a re-entrant edge ends square to that edge.

The first bullet should also say outright that the wall of a set is the union of its faces' walls.

## Confidence

- The union is what the first bullet means, and the joint rule is an extra: **sure**.
- The union needs no surface beyond those listed, for convex edges of 90° or more and re-entrant ones: **likely**. Worked for plane and cylinder pairs, and for the cone wedge by argument only.
- The corner volumes: **sure**. The numerical check gave 1.665 and 6.929 mm³ against `lean·t³/2`, and 0.555 and 2.309 for the as-built rule against `lean·t³/3`.
- Kept edges sharper than 90° at a corner: **unsure**.
- The bar's radius, and so the reading of the 2.7 mm jump: **unsure**.

## For the orchestrator

- I assumed "the bar" is opened at its flat, with caps and round wall kept, which matches the table's angles.
- I could not see the unpushed follow-up, so I do not know its cone step in detail.
- The existing refusals for an end that runs into the body, or meets another across the mouth, still apply. The union is slightly larger than the as-built solid where an end stands proud.
- No defects to file off the question.
- My script is `/root/.local/share/cad-work/designer-10930-B/corner.py`.

Token totals: not readable from here. Start 04:09 UTC, end 04:23 UTC, 2026-12-25.
