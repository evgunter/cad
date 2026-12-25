# Corner of a shell's opening, designer A

## Recommendation

**At a corner the two walls' ends run on, each across the other wall, until they meet. Where they do not meet, the step lies on a wall's own surface and never on a surface made up between them.** For the ordinary part this is one plain result: *a wall that stands square to the opening runs whole to the outer corner, and the leaning wall stops against its inner side.* (likely; sure for the case where one wall is square)

**Why.** The present sentence closes the step on "the joint", a surface through the old edge and its moved twin. The body has no such surface. It is the source of the cone, the quartic, the refused wedges and the 45° bite out of a flat plate's end. The two walls already have every surface that is needed.

## Terms

- **A, B**: two kept walls that share the edge `E`. `E` reaches the opening at the corner `V`.
- **a, b**: the edges along which A and B border the opened face.
- **A′, B′**: the walls' inner surfaces. **E′** is where they meet.
- **End of A**: the surface swept by A's normals along `a`, as O4 has it.
- **Upright**: A's end contains `b`. This is what "square to the opening" comes to at `V`, and it is read from kept faces and their edges only.
- **Shared piece**: the material that is within `t` of both A and B, by depth below each face's surface. At a convex edge the walls overlap there. At a re-entrant edge it is the gap that both run on to fill.

## The rule

Outside the shared piece each wall ends on its own end (unchanged). In the shared piece:

1. **Convex edge.**
   - Inside the body, the piece is there as far as *either* wall reaches. Outside the body, it is there only as far as *both* do.
   - Equivalently, the top of the piece is the middle one of three surfaces: A's end, B's end and the opened face.
   - The rest of the step lies on A′ or B′, where the shared piece stops.
2. **Re-entrant edge.** The ends run on into the gap and are trimmed where they cross. No step is left.
3. **Re-entrant edge, one wall leaning in and one out.** The ends touch only at `V`. The one that reaches further out takes the gap, up to its own face's surface carried on. The step lies on that surface.

What the convex rule gives:

| walls at a convex edge | result |
|---|---|
| both upright | one flat rim, as today |
| one upright | the upright one is whole to `V`; the other stops on its inner surface |
| equal leans, in or out | a clean mitre, no step (as PR 10930 builds) |
| unequal leans, same side | the ends meet along their crossing from `V`; a smaller step on the inner surface of the wall that leans less |
| one in, one out | a small patch of the opened face covers the shared piece, with a step on each inner surface |

**What it makes true (convex edges)**
- **Kept faces stay exactly as they were.** Along `a` and `b` two of the three surfaces agree, so the middle one is that edge. Nothing is bitten out of a kept face or added to it.
- **No jump in `t` or in lean.** The middle of three continuous heights is continuous. (sure)
- **No kind of wall is named.**
- **Few new curves.** With one wall upright, every edge is a crossing of two surfaces that the body, its offsets or its ends already have.

## Premise check

1. **The jump in `t` is not O4's solid; it comes from how the follow-up built it.** (likely; I could not see that branch)
   - I read "the joint" as the points equally deep below both walls. For a flat cap and a round wall square to it, that is the 45° cone.
   - For a bar of radius 20 (my guess at yours), `20·(1 − cos 30°) = 2.68`, which matches your 2.7. There the round wall's inner circle passes the opened plane.
   - Past 2.68 the bites from both corners join. The flat cap's end shrinks to a segment 2.68 high, of area 35.2 mm² against 80 at `t = 4`. It does not become whole.
   - So "the end is whole" above 2.7 is a different solid from the one below. O4's own is continuous, and worse to look at.
2. **"What closes the step" is one level too low.** The question is who owns the material that both walls cover. Once that is settled, the step has a place.
3. **The joint sentence was never put to Ev as a choice.**
   - It entered in commit `f95fd490ae9` (PR 10226), written by an agent.
   - Ev was told only that there is "a small step" of 0.17 mm, and answered "looks good!". So square ends and a small step are Ev's; its place is not.
4. **The trial branch `shell/flat-wall-keeps-corner` built this solid for the wedges.** Its row says all three wedges open. Its fault was choosing the wall by kind. "Upright" replaces that, and the table's other rows cover the cases where neither wall is upright.

## Ratified text to change (`crates/geom-brep/README.md`, O4 *Opened*)

- Replace the bullet "Where two walls that lean differently…" with:
  > Where two walls meet at the rim, each end runs on across the other wall until the two ends meet. Inside the body, what the walls share is there as far as either reaches, and outside it as far as both do, so no kept face is cut or added to. A wall square to the opening therefore runs whole to the corner, and one that leans stops on its inner side. In a re-entrant corner the ends fill the gap and meet in it. A step that is left lies on one of the two walls' own surfaces.
- "An opened face is not read at all" becomes "…decides nothing about how a wall ends". One corner needs its surface: convex, one wall leaning in and the other out. Ev valued "shell reads nothing of the opened face", so **say this openly in the PR**.
- Drop the *Not yet* on curved joints.

## What a user sees (computed; lengths in mm)

- **The block, bulge of 3 (radius 39, lean 22.6°), `t = 2`.**
  - Top and bottom plates end whole in the opened plane, 2 thick. The bulged wall's end is a flat strip 2 wide and 16 high between them.
  - Bulging out: the strip's inner edge is 0.77 inside the opened plane, and the plates' inner faces just reach further. **No step face at all.**
  - Bulging in: the inner edge is 0.77 outside, with a small flat triangle in the plane of each plate's inner face.
  - O4 today: a 45° cone cuts the corner of each plate's end.
- **The bar cut at 30° (thin piece, radius 20).** Caps are whole at every `t`, as segments of the opened plane. The round wall stands between them, with its inner edge `0.87·t` outside the plane. Nothing changes at 2.68 except that the hole closes.
- **The bar cut at 150°.** Caps are whole. The round wall's ends lean in, their inner edge 1.73 below the opened plane at `t = 2`.
- **A cup with a 5° wall beside an upright one, `t = 2`.**
  - The step is 0.175 at the inner corner, the height Ev was told. It is a triangle on the upright wall's inner surface, falling to nothing at the outer edge 2.0 from `V`.
  - 2° beside 5°: the ends cross from `V` to a point 2 deep in one wall and 0.80 in the other. A step of 0.105 is left.
  - 5° beside 5°: no step.
- **5° in beside 5° out.** A flat patch of about 2 × 2 at the corner, with one step down and one up, each 0.174. O4 today has one diagonal step of 0.351.
- **Re-entrant corner of an L-shaped tray, one wall upright, one leaning out 5°.** The leaning end runs on over the gap and meets the flat end along a line. No step.

**Your table.**
- **The 304 round sides beside a flat wall** should open. The plate is upright there, so the round wall's end is a plane cut by the plate's inner plane, which is a line. (likely)
- **Cone wedges** need a cone cut by a plane parallel to its axis. That is a hyperbola, the same kind of curve as their existing inner edge.
- **A box with only its upright edges rounded, opened at a side**, which PR 10930 refuses, comes out plainly. The cap is whole and the round's end stops under it. (likely)
- **"A wall that stands up from the opening"** also gets an answer. The flat side turns round the corner and has no end past it, so the riser stops on its inner side. The refusal loses its reason. (likely)

## Several opened faces at one corner

- Nothing changes: `a` and `b` may border different opened faces, and "inside the body" means the body itself.
- A wall that turns the corner, with both rim edges on one face, has its two ends meeting along its normal at `V`. No step.
- With three or more kept walls at `V`, apply the rule to each pair that shares an edge. Keep refusing, typed, where their shared pieces overlap and disagree. (unsure; not worked out)

## Weak points

- **At a shallow crease the run-on is long.** An end runs `t / sin θ` along the other wall's rim, for a wall angle `θ`: 4 mm at 150° with `t = 2`, and 23 mm at 175°.
  - This matters only where the leans differ in side, or one wall is upright. Two similar leans meet near `E′`.
  - It must refuse, typed, where the run-on passes the end of the rim edge. Example: a slanted mouth on a many-sided tube, at the facet where the lean changes sign.
  - PR 10930 may open some of these. **Count them before asking Ev.**
  - Stopping at the longer wall's own normals along `E` keeps this local, but leaves strips about 0.006 mm wide on ordinary drafted cups (2° beside 5°). I judged that worse.
- **Re-entrant, one in and one out**, jumps once: when the outward lean falls to zero, by `t·tan(lean)`. I found no rule on existing surfaces without a jump there. (unsure which way is best; rare)
- **An end that touches `b` only at `V`** (a curved opened face): "upright" must be decided over the whole run, not at the corner point.
- **Two unequal leans on curved walls** need a crossing of two end surfaces, which may be marched. Mark that *Not yet*.

## Alternatives

- **Keep the joint (O4 now), and build its surfaces.**
  - For: one sentence, local at every angle, symmetric, never reads the opened face.
  - Against: it needs surfaces the kernel lacks. It bites the end of a wall that is square. It jumps when a wall passes through upright, from a clean end to a diagonal cut.
  - This is the serious rival.
- **Union: the longer end always wins.** Simplest to say. An ordinary cup whose walls all widen gets a fin at each corner, `t·sin(lean)` high and standing on the neighbour's outer face.
- **The shorter end always wins.** It cuts into kept faces wherever a wall leans in.
- **The shared piece always ends in the opened face.** Uses only curves main already has. It puts a small square post at each corner of an evenly drafted cup, where the ends could simply meet.
- **The flat wall wins (the trial).** Names a kind, and says nothing for two flat or two round walls.
- **Main's flat rim everywhere.** No steps, but no answer for a rounded box, which is why Ev left it.
- **Refuse uneven corners.** Loses ordinary parts that open today.

**Reversal** is easy: the rule is in one place, the rim builder's corner step. Names of step faces and rim edges would change.

## For the orchestrator

- **PR body in one sentence:** "At a corner of the opening, the wall that is square to it runs whole to the corner and the leaning one stops against it; two that lean alike meet in a mitre." A sketch of the block's corner, before and after, will do more than the text.
- **One question for Ev**, with the mixed corner's use of the opened face named under it.
- **Topology the builder will meet:**
  - Inner surface A′ crosses rim edge `b`, so `b` gains a vertex.
  - Where a wall leans out, A′ has two faces, the cavity's and the step's, that touch at one vertex of valence four. The solid is still a manifold there.
  - Where it leans in, the step is just more of the cavity's face.
- **Test oracle:** in `shell_square_ends.rs`, `opened_bar`'s correction `lean·t³/6` per corner goes to zero. The volume is the caps whole plus the walls between them.
- **Rows that this answers:** the wedge row, the fillet-tangent side row, and the "stands up" refusal in `rim.rs`.
- **Errors in the brief:** `square_end.rs` is at `crates/topo/src/`, not under `shell/`. The 0.17 mm step survives, but its place moves.
- **Not checked:** nothing was built. The follow-up's code and the bar's radius are inferred. "Main opens" is your count. I assumed "the joint" means equal depth, since O4 leaves the surface through two curves undefined.
- **Script:** `/root/.local/share/cad-work/designer-10930-A/corner.py`.

Tokens: not readable from here. Start 04:09 UTC, end about 04:18 UTC, 2026-12-25.
