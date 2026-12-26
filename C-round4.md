# Round 4, designer C

**Modes: yes. Three now: flat, square (cut off) and mitred (Ev's halfway). Plain square later.** One choice per shell, always stored, required by the kernel, and set to square by the GUI. `likely`; `sure` that flat should refuse at a smooth edge and not borrow a square end.

## 1. Are modes right?

**Yes, and for a stronger reason than convenience.** Round 3 showed that no rule can have a flat rim on a box, no jump at a smooth edge, and no step at any corner. So the geometry does not determine the rim. What decides it is what the person wants the rim for.

- **`[intent.stored]`**: the document records what its author means, and this is something they mean.
- **`[intrinsic.no-guess]`**: where the geometry does not settle an answer, the kernel does not pick one.
- **`[simple.uniform]`**: each mode is one rule with no exceptions. The exceptions came from asking one rule to serve every purpose.
- **`[one-way]`**: not broken, if the modes are one construction with a parameter (section 5). They are different results, not two ways to the same one.

**Earlier reasons that fell:**
- *"Flat still needs an answer at a smooth edge."* Only when it was the sole rule. Now it can refuse and name square.
- *"Nobody has asked for the other rim."* Ev has, and each of the three has a part (section 3).
- *"It can be added later."* True, but every document would then have been written without its author's choice.

**A reason that stands:** every mode has to be built, named and tested. That is why I keep plain square out for now.

## 2. What each mode means

θ is the angle inside the part between the wall and the opened face.

- **Flat:** the opened face stays where it is, and each wall runs on until it meets it.
- **Square:** each wall ends straight across, along its own normals, or at the opened face if it comes to that first.
- **Mitred:** each wall ends where it is as far from the opened face as from its own face.
- **Plain square:** each wall ends straight across, even outside the part.

| | flat | square | mitred | plain square |
|---|---|---|---|---|
| smooth edge (180°) | **refuses**, names square | straight across | the same as square | the same as square |
| shallow angle (170°) | rim 5.8`t` wide; may refuse beside a round | straight across | nearly the same as square | the same as square |
| inside corner, 270° | flat, in the opened face's plane carried on | the same as flat | 135° from the wall | the same as flat |
| inside corner, 200° | 2.9`t` wide; may refuse | straight across | 100° from the wall | the same as square |
| walls that lean differently | they agree | small step, on a wall's inner side | they agree | step; fins where both widen |
| no closed hollow (shallow tray) | opens if deeper than `t` | opens if deeper than `t` | **refuses** | opens if deeper than `t` |

**No mode borrows another's end.** `[loud-failure]` forbids a fallback that answers where a method declined, and flat with a square end at smooth edges is the jump Ev has just turned down. Refusing costs little:
- On the rounded block, and on the box with rounded uprights opened at a side, **square gives exactly the body that "flat with a step" gave**, 2 mm flat rims included.
- Only one kind of part is lost: an opening with a smooth edge *and* a wall leaning in that must be flat. That is rare.

## 3. Is each worth having?

- **Flat: yes.** A bottle or reducer whose lid seats at the drawn height, above all when the part is imported and cannot be redrawn taller. No other mode gives that.
- **Square: yes.** The block with all its edges rounded. Mitred gives the same body there, but not once the part also has upright walls that should have flat rims.
- **Mitred: yes, for parts that fit together.** Take a hollow box made as separate panels, or as a tray and a lid plate. Shell the same solid once per piece, keeping that piece's faces, and the pieces meet in mitre joints with no gap or overlap. This is Ev's identity put to use, and only mitred has it.
- **Plain square: later.** It has a real part: a cone rolled from sheet, such as a lampshade, whose sheet edge is square even where the cone widens. But it differs from square only where the mouth widens, and there it brings back everything that made #10226 hard:
  - fins at the corners, which need a rule of their own;
  - a test for walls running into the rest of the part;
  - a result outside the part, so shell is no longer a subtraction.

  It is really "thicken these faces", and belongs with that operation if one is built. Adding it later changes no existing document.

## 4. Where the choice lives

- **One per shell.** Per edge is wrong: two ends of different modes at one corner bring back the disagreement that flat and mitred avoid. Per opened face is coherent, and is the step to take if someone needs a flat mouth and a square window in one shell, since two shells in a row cannot do that. I know of no such part yet, and going from one choice to one per face later is easy.
- **The document** always stores the mode, next to the opened faces. A sealed shell has no rim. If the type allows it, the faces and the mode should be one value that a sealed shell does not hold (`[unrepresentable]`). I did not check how `open` is read when its selection is empty.
- **The kernel:** `shell_open` takes the mode as a required argument, with no default. `shell` (sealed) takes none. I would make it required in Python too: a hidden default is a guess about intent.
- **The GUI** starts at square, shows it, and writes it into the document. The default is then only a starting value in a form, and changing it later alters no saved part. When flat refuses, the message offers square.
- **Saved documents:** those without a mode mean flat, since that is what main builds. The format has no versions and no migration before release (`crates/editor-core/src/persist/mod.rs`), so write `flat` into the checked-in ones in the same change, and let a document without a mode refuse to load. Do not read a missing mode as flat: that would be a second default, different from the GUI's.

## 5. One construction

**Yes, one number separates them.** Let `δ` be how far below the opened face the inner edge of the rim lies. That edge is where the distance to the kept face is `t` and the distance to the opened face is `δ`. The wall's end is the surface from the part's edge to it.

| mode | `δ` |
|---|---|
| flat | 0 |
| mitred | `t` |
| plain square | `−t·cos θ` |
| square | the same, but 0 where θ < 90° |

Everything else is shared: moving the kept faces, joining two walls as their faces join, gluing the rim, names, the checks and the refusals. For flat and mitred `δ` is constant, so corners meet by themselves. Only square uses the part of the joining rule that leaves a step.

Two limits:
- **Curved faces:** the table fixes the two edges of the end, not the surface between them. That is the opened face for flat, and the wall's normals for square. For mitred I would take the surface ruled between the two edges, not the exactly equidistant one, which is often a paraboloid or a parabolic cylinder. Pieces still fit, since both sides of a joint use the same ruled surface.
- **Plain square** has a negative `δ` where the mouth widens. It shares the formula, but not "the result lies inside the part", and not the corner rule. That is the cost named in section 3.

## 6. Names

The label is **Rim**, with a small picture beside each:

- **Flat**: "level with the face you removed"
- **Square**: "straight across the wall, and never above the face you removed"
- **Mitred**: "sloped halfway, so that matching pieces fit together"

"Mitred" is the workshop word for halfway. "Cut off square" describes how we got there, and a person choosing does not need it. If plain square comes, call it **Square, may stick out**.

## 7. Recommendation

**Give the opened shell a rim mode, one of flat, square or mitred, stored in the document and required by the kernel, with square as the GUI's starting value.** Each mode is one rule that refuses where it has no answer, and all three are one construction that differs in how far below the opened face the inner rim edge lies. Leave plain square until something thickens faces for its own sake. **Confidence:** `likely` on modes over one rule, on three rather than four, and on one mode per shell; `sure` that no mode should borrow another's end. **What moved me:** I had weighed modes as a way out of choosing a rule. Round 3's result that no single rule can serve makes the choice a real piece of intent, and Ev's identity gave halfway a part of its own.

**Text for O4 *Opened*:**

> *Opened* (`shell_open`). **An opened shell is the walls of the faces that are kept, and its author says how they end.** No one way of ending a wall gives a flat rim on a box, changes smoothly as an edge becomes smooth, and lets every two walls agree at a corner. So the way is part of what the author means, and the document stores it. The result never leaves `B`.
>
> - **Flat**: the opened face stays where it is, and a wall runs on until it meets it.
> - **Square**: a wall ends along its own normals, or at the opened face if it comes to that first.
> - **Mitred**: a wall ends as far from the opened face as from its own. The walls of two sets of faces then fit together with no gap and no overlap.
>
> A mode that has no answer at an edge refuses, and names one that has. None borrows another's end: flat refuses where a wall runs smoothly into the opened face, or does not reach it, and mitred refuses where there is no closed hollow.
>
> **The modes are one construction.** The inner edge of a rim is where the kept face is `t` away and the opened face is a depth `δ` away, and the mode says only what `δ` is. Two kept walls join as their faces do. At a convex edge each runs on into the other, and both are kept. At a re-entrant one each is carried on, its end included, until it meets the other. Where two square ends stand at different heights, the step is part of a wall's inner side. An edge between two opened faces bounds no wall, and is gone from the result.
>
> One routine makes the walls of a set of faces of a body, and shell is its caller. Any other operation that thickens faces calls the same one.

**Questions for Ev:**
1. Three modes now, with plain square left until there is an operation that thickens faces: yes?
2. Flat refuses at a smooth edge and points to square, which gives the body that #10989 first proposed there: yes?

**Order of building:** the mode itself with flat (main's code), then square, then mitred. An unbuilt mode refuses as `Unbuilt`.

**Not checked:** nothing is built. Joins between curved walls, and mitred ends where a cone meets a plane in an open conic, may refuse at first. The count of openings that square keeps is still owed. Start 18:37 UTC, end about 18:40 UTC, 2026-12-26. Token totals not readable.

