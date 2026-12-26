# Round 4, designer A

**Yes, make it a choice, with three values now: flat, square (cut off) and mitred (halfway). Leave plain square for later.** One choice per shell, always stored, required by the kernel and by Python; only the GUI has a default, "square". Each value keeps to its own meaning and refuses where it has none.

## 1. Are modes right?

**Yes.** Round 3 showed that a flat rim on a box, no jump at a smooth edge and clean corners cannot all be had. So the geometry does not say which rim is meant.

- **For:** `[intent.stored]`: which rim you want is something you mean, so it is written down. `[intrinsic.no-guess]`: the kernel does not pick where the geometry does not decide. `[loud-failure]`: a rim you named either comes out as named or refuses.
- **Against, and answered:** `[one-way]` and `[simple.uniform]` would forbid four constructions. They do not forbid one construction that is handed the surface to end on (section 5). On a box flat and square give the same body, which is harmless: they mean different things, and part as soon as a wall leans.

In round 2 I said that it was right that nobody recommended a choice. My reasons then:

| Reason | Now |
|---|---|
| Flat still needs an answer at a smooth edge | **Fell.** As one value among several it can refuse and name another |
| Square would have almost no use | **Fell.** That assumed flat had a square end built in, and that shallow angles were rare |
| No real part needs a second rim | **Fell** (section 3) |
| It gives opening two meanings | **Fell.** There is one meaning, "keep these walls", and a separate fact, how a wall ends |
| Square brings back the corner rule | **Stands**, but only for square, and only at some corners |

What sank those reasons was one mistaken assumption, that a single rule could serve every part.

## 2. What each mode means

All angles are `θ`, inside the part, between the kept and the opened face.

- **Flat:** a wall ends on the opened face's surface.
- **Square:** a wall ends on its own normals along the edge, or on the opened face if that comes first.
- **Mitred:** a wall ends on the strip from the edge to that edge's place in the closed hollow.
- **Plain square:** a wall ends on its own normals along the edge, even outside the part.

| | Flat | Square | Mitred | Plain square |
|---|---|---|---|---|
| Smooth edge | **refuses** | square end | the same square end | the same |
| Shallow angle (`θ` = 170°) | rim 5.8`t` wide, or refuses if the wall never arrives | square, none of the face left | nearly square | square |
| Inside corner, 270° | flat, `t` wide | the same | slopes at 135° to the wall | as square |
| Just over 180° (190°) | wall cut back to a feather under its own face | square | nearly square | square |
| Corner of unequal leans | clean | small step if one leans in | clean | step, and fins where walls lean out |
| No closed hollow | works | works | **refuses** | works |

**No mode borrows another's end.** A mode that sometimes gives a different rim is the silent switch that Ev disliked.

**So flat refuses at every smooth edge.** I argued twice for a square end there, and I drop it: my reason was that the parts would otherwise not open at all, and now they open with square. The box with rounded upright edges opened at its side needs no mixture either. Under square its top and bottom rims are flat, since those walls stand at 90°.

The refusal should be actionable: *"This wall runs smoothly into the face you opened, so it has no flat rim. Choose Square."* For mitred with no closed hollow: *"The part is too shallow for a mitred rim at this thickness. Choose Square or Flat, or a thinner wall."*

## 3. Is each worth having?

- **Flat: yes.** A bottle, a reducer, or a housing drafted so that its mouth narrows, where a lid or gasket must sit at the drawn height. No other mode gives that.
- **Square: yes.** The block with rounded edges opened at its top, with full wall thickness right up to the opening, and at its side with flat rims above and below. Mitred gives the first, but slopes the second's flat rims.
- **Mitred: yes, for one kind of part.** Panels that fit together: open every face but one, once for each face, and the six pieces of a box meet in 45° joints with no overlap and no gap. That is Ev's identity put to use. It is also the only mode with clean corners at every lean *and* no jump. It is a poor choice for an ordinary cup, and its menu line should show that.
- **Plain square: later.** Its part would be a flared tray in bent sheet, whose edges are cut square to the sheet. But it is the only mode that leaves the part, so it alone needs a test for running into the rest of the body, and its corners grow fins where walls lean out. A real sheet tray has its corners cut open anyway. Adding it later changes nothing else, so I would wait for someone who needs it.

## 4. Where the choice lives

- **One per shell.** I moved here from "one per opened face" in round 2. I know of no part that needs two in one shell, and two modes at one corner would need rules for how they meet. Going to one per face later only adds; going back would not.
- **The document stores it with the opened faces, as one thing**: a shell is closed, or opened at these faces with this rim. A closed shell then has no rim setting, so a meaningless one cannot be written (`[unrepresentable]`).
- **The kernel and Python take it as a required argument, with no default.** The kernel's two verbs already fit: `shell`, and `shell_open(body, t, faces, rim)`.
- **The GUI preselects "Square" and writes it into the document.** A later change of the default then alters no saved part. When a mode refuses, the tool can offer the one that the refusal names.
- **Saved documents.** The format keeps no version and no migration, and nothing is released. A document without the setting refuses to load, and ours are regenerated **as "flat"**, which is what main builds, so their bodies stay the same.

## 5. One construction

**Each mode is a choice of one surface per edge: the surface on which the wall ends.** Everything else is common:

1. Move the kept faces in by `t`.
2. Join kept walls as the closed shell does.
3. **For each edge between a kept and an opened face, ask the mode for the end surface**: the opened face, the strip of normals, whichever of the two comes first, or the strip to the closed hollow's edge.
4. Carry each wall to its end surface, or trim it there.
5. Where two ends disagree at a corner, apply one rule: at an outside corner both walls run on, at an inside one each stops at the other.
6. Merge ends that share a surface, name them, run the checks.

All four are values of this, and the mode is read only in step 3. Step 5 is general code that finds nothing to do for flat and mitred.

**Two costs.** Mitred also needs the closed hollow's edges, so it runs the moving step with the opened faces moved too. Plain square needs the extra test of section 3. Main's present code for flat (opened faces not moved, one hollow) can stay underneath as a shortcut, if it is held to give the same bodies. I have not checked how well PR 10930's code fits this shape.

## 6. Names

A setting called **Rim**, with a small picture for each:

- **Flat**: "level with the face you removed"
- **Square**: "square to each wall, never past the face you removed"
- **Mitred**: "sloped halfway between the wall and the face you removed; a box gets a sharp edge"

I would not show "halfway" or "cut off": they describe the construction. "Mitred" is the joiner's word for exactly this cut. If plain square comes, "Square, past the face".

## 7. Recommendation

**Give the person the choice of rim: flat, square or mitred, one per shell, stored, required everywhere but preselected as square in the GUI, with every mode refusing rather than borrowing.** I changed my mind because round 3 proved that no single rule keeps all three properties, and because each of the three has a part that the others get wrong. **Sure** that a choice beats any one rule here; **sure** that flat should refuse at smooth edges; **likely** on one per shell and on leaving plain square out; **likely** on mitred, whose use is real but narrow. Build order: flat is there already but for its argument and its refusal at smooth edges, then square, then mitred.

**Text for O4 *Opened*:**

> *Opened* (`shell_open`). **An opened shell is the walls of the faces that are kept, and its author says how a wall ends where it borders an opened face.** The geometry does not say it: no one rule keeps a box's rim flat, changes steadily as an edge becomes smooth, and lets the ends agree at every corner.
>
> A **rim** is a choice of the surface on which a wall ends, along each edge between a kept face and an opened one. Today there are three:
> - **flat**: the opened face's own surface;
> - **square**: the kept face's normals along the edge, or the opened face where that comes first;
> - **mitred**: the strip from the edge to its place in the closed hollow.
>
> **A rim that has no such surface refuses, and names one that has.** None borrows another's end. A flat rim has none where the two faces meet smoothly, or where the wall does not reach the opened face. A mitred one has none where there is no closed hollow.
>
> **One routine makes the walls of a set of faces**, and is handed the surface that each ends on. Nothing else in it depends on the rim. Where the ends of two walls disagree at a corner, the walls join as their faces do: at an outside edge both run on, at an inside edge each stops at the other. An edge between two opened faces bounds no wall, and is gone from the result.
>
> The rim is stored with the opened faces, and no door of the kernel has a default for it.

**What Ev still has to answer. One question:** *"A shell's author picks its rim: flat, square or mitred, each refusing where it has no answer. Yes?"* Say in the same place that plain square waits for a part that needs it, so that Ev can object. Where the choice is stored, the names and the build order are easy to change later, so I would decide and log them.

**Not checked:** nothing was built or computed anew this round; the numbers are from round 3. I read `persist/mod.rs` only as far as its statement that the format has no version and no migration. Token totals are not readable from here. Round 4 ran from 18:37 UTC to about 18:40 UTC, 2026-12-26 (last clock reading 18:37:53, before writing this).
