# Round 3, part 2, designer A

## Recommendation now

**Ev's reading is right about the meaning. Shell does not need a new type to get it.** An opened shell *is* a surface made thick: the body's skin, less the opened faces.

> `shell(B, t, Open)` is the part of B in the wall that the kept faces make when each is thickened inward by t. Kept faces join each other as in the sealed hollow. Where the kept skin has an edge of its own, the wall ends there, square to it, and never outside B.

- **This is "square only" (state 2 of my last report), and I now prefer it to recording a choice** (`likely`, and close).
- **I would not add a surface type now** (`likely`). The kept faces already are a surface, and the document already has a kind for them: `Faces`, "a set of faces of one body".

**What moved me.** I had treated *flush* and *square* as two equal ways for a wall to end. Seen as a surface, they are not equal:
- **Square** needs only the skin itself: its edge and its normals.
- **Flush** needs three more steps: extend the skin past its own edge, thicken that, and cut it with the removed face's surface. The extension is what has no meaning beside a round, and that is why flush refuses there.
- So flush is "a longer part, cut off", and cutting is another tool's job (`[one-way]`). That also answers Ev's first question.

## Where a wall ends, under "thicken the kept skin"

| Part | The wall's end |
|---|---|
| Plain cup, pipe tee, side opening beside rounded verticals | Flat, in the opened face, since the walls meet it at 90° (or smoothly, where the end is square) |
| Drafted cup, wide mouth | Flat. Thickening alone would lean the rim up past the mouth, and "the part of B" trims it to the mouth's plane |
| Reducer, narrow end; a vase | A rim leaning by the wall's slope. For a flat one, cut with a plane just below it |
| Rounded box | A 52 × 32 hole with vertical 2 mm sides |
| Two adjacent openings | Their shared edge is not on the kept skin, so nothing is built there |
| Opened dome, tangent or nearly | A flat, or almost flat, annular end |

- **No angle, no test for "smooth", no choice, no jump.** Every row follows from the one sentence.
- **What still has to be said** is how two kept walls join at a crease. That is the sealed hollow's existing rule, not a new one.
- **The cost** is the reducer row: a flat narrow rim takes a second step and loses at most t of height, or the part is modelled longer. Today it builds flat in one step.
- **It is the easier state to leave.** A flush option can be added later without changing what shell means. Removing one would be harder.

## Should the kernel have a surface type?

**What it would mean.** A *sheet*: oriented faces joined along edges, not crossing itself, with a boundary and no inside. Its orientation is its own, since no material gives it one.

**Provenance of "solids only".**
- It is in the first design document (`51eceadb5`, 2026-07-16), as D1, "agreed": "Manifold solids only at first. Non-manifold (radial-edge) roughly doubles topology complexity; add … only if sheet/wire bodies demand it."
- That reason is about edges with **more than two** faces. A sheet's boundary edge has **one**. So the stated cost does not apply to a plain sheet, and `crates/topo/README.md` is wrong to say that sheets "would need an edge with more than two faces".
- `docs/KERNEL-VERBS.md` lists "Sheet and wire bodies" as missing, needing a design first, with "a thin solid" serving meanwhile.

**What it would buy, beyond shell**
- Thickening a surface that belongs to no solid, such as a drawn path swept into a strip.
- Splitting a body by a curved surface. `Split` takes only a plane today.
- Extruding up to a surface.
- Importing files that hold only surfaces, and sewing them into a solid.
- Building freeform skins patch by patch.

**What it would cost**
- **Validity.** Tier 2 is "closed solid", and tier 3 reads the material wedge at every edge and which side infinity is on. A sheet has neither, so it needs its own tiers and its own finished-body gate. The Euler operators need an edge with one face, or a stand-in for the missing one.
- **Booleans.** Union, meet and cut are defined by material. A sheet can cut or be trimmed, and joining two is sewing. These are new operations, not new arms of the old ones.
- **Documents and naming.** One more kind of variable, which almost every slot that takes a body must refuse. Boundary edges need names.
- **GUI and export.** Two-sided drawing, picking an edge that has one face, areas and no volume, and STEP's open shells.

**Do today's needs justify it?** No. I searched the tracker for sheets, surface bodies and thickening, and found no row that asks for one. Every worked case is a subset of one body's faces, whose side the body already gives. A sheet type would let an opened shell be written as "take the skin, drop a face, thicken", but the wall would end exactly as above. The type would not decide anything that the sentence does not.

**What would justify it:** a real need for a surface that is not part of a body. A curved splitting tool or importing surface models looks likeliest.

**The cheap step, worth taking now:** build the kernel routine as "thicken these faces of this body inward by t", with shell as its caller, taking no `open` rule of its own. If a sheet type comes, its thicken is the same routine.

## Alternatives, briefly

1. **Record the choice (`ends: Flush | Square`), my last recommendation.** Coherent, and the one to choose if a flat rim on a narrowing mouth in one step matters more than one meaning. It keeps two definitions and flush's refusals.
2. **Add the sheet type, and make shell sugar over it.** The same bodies as my recommendation. It is right if Ev wants surfaces in their own right, and too much if the only reason is shell.
3. **The fixed angle.** Withdrawn, as before.

## Questions for Ev

1. **"Shell means: thicken the faces you keep. So a wall ends at its own edge, square to it, and a flat rim on a mouth that narrows is a plane cut. Yes?"**
   - *Yes*: build this. The rounded box opens in one step.
   - *No, a narrowing mouth should come out flat in one step*: shell records which end the person wants.
2. **"Surfaces as a type of their own: not now, since nothing but shell would use one yet and shell does not need it. Agreed?"**
   - *Yes*: I correct the reason given in `[topology]` and the topo README, and file a row naming what would justify the type.
   - *No*: it gets a design of its own, and shell need not wait for it.

**Suggested text for `[topology]`**, in place of the last sentence of "Only manifold solids are represented":

> A surface with a boundary would need an edge with one face, and a body of touching sheets an edge with more than two. Neither is represented, and each is added only if something other than a solid's own faces needs it.

**Confidence.** `sure`: the type changes no wall's end in the worked cases. `sure`: the old reason covers only edges with more than two faces. `likely`: square only over a recorded choice. `likely`: no type now.

**Not checked:** I built nothing. The original provenance is the commit and its text; I did not look for a discussion behind it. My tracker search was by keyword.
