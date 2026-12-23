# Text: designer report

## Recommendation (likely)

**Text is a source of a profile. The document records the string, a font pinned by the hash of its bytes, and a size. Evaluation shapes the string with the pinned bytes and lowers each glyph contour to exact line and polynomial-spline segments, whose control points are the font's own integers times one scale.** Engrave and emboss are not kernel verbs: they are extrude then subtract or union, written by the façade and the viewer tool.

Five parts follow from that sentence:

1. **A `Text` node defines a `Profile`.** It reads a string variable, a font reference and a size `Length`. Its origin is the baseline's start and +x is the advance direction.
2. **The string is a new free variable kind** (`Text`, a Unicode string stored as written). `[variables]` asks for it: the slot admits more than one value, and a part number is a value people name and share.
3. **The font is content-pinned bytes in the store**, exactly as `[assemblies.pins]` treats a referenced document: SHA-256 of the file, face index, served only when the bytes hash to the pin, `NotHeld` otherwise. No operating-system font lookup by name anywhere in evaluation. A system font is used by importing its bytes into the store, which is a recorded edit. A bundled font is the same thing with bytes the library already holds.
4. **Outlines are exact, never fitted.** TrueType contours are quadratic splines and CFF contours cubic, with integer control points in font units. Every coordinate is `integer × size / unitsPerEm`, so the lowering is generic over the scalar `T` and replays bit-identically. Layout (advances, kerning, ligatures) is integer arithmetic in font units, done by a shaper.
5. **A profile is a planar region that need not be connected and may nest** (an island inside a hole). A glyph's region is the set of points of nonzero winding number over its contours, which is what the font formats define.

## Premise corrections

- **"Fitted with arcs, which needs nothing new" is not a coherent final state.** An exact form exists, and `[surfaces]` already rules "a wall swept from a segment with no kind of its own is the exact rational surface". Ev's comment on PR 10012 (2026-12-23), that the Klein bottle's fitted loft "is pretty busted and should probably be rethought", is the same judgement on a fit where an exact construction exists. Text's curved letters therefore wait on SPLINEWALL; see "Waits".
- **"Its outlines copied in" stores a derived value.** `[intent.stored]`: derivation runs one way. A document holding outlines cannot have its string edited without the font anyway. "A file" and "a bundled one" are one mechanism, pinned bytes.
- **Several outer loops is not enough.** "i" is two regions, "%" three, and "©", "®", "回" and a slashed zero nest an island in a hole. Many fonts (variable fonts, composites with accents, cursive faces) ship contours that cross each other and rely on the nonzero rule. The missing concept is the region of a fill rule, not a count of outer loops.
- **There is no "text verb".** The row's "Done when" is met by a profile source plus existing operators. `[repetition]` already says the document stores no preset.
- **Text needs the spline segment, not the NURBS legs.** The SPLINEWALL unit bundles the `Segment` arm with four authoring verbs. Text lowers straight to segments and uses none of the verbs.

## Why each part is right as a final state

- **Pinned bytes** make the model a pure function of the document (`[pure-model]`; the memo argument in `[assemblies.pins]` carries over word for word). A machine without the font installed replays because the bytes travel in the document's folder. A machine without the bytes refuses, typed, and never substitutes.
- **Exact integers times one scale** mean the only continuous number in a text is the size the author wrote. Nothing is a dimensioned literal (`[variables.literals]`), and interval and dual replay are the same function.
- **A shaper from the start** (`[one-way.readings]`): what a font says a string looks like is defined by its layout tables. Character-to-glyph plus advances is a second, different reading: "AV" unkerned, no ligatures, Arabic and Indic scripts wrong. `harfrust` (a Rust port of HarfBuzz, MIT) and `skrifa`/`read-fonts` (MIT or Apache-2.0) are already in `Cargo.lock` through egui 0.36.1, behind the viewer's `app` feature.
- **Refusals, all typed** (`[loud-failure]`): a character the font lacks (no tofu box, no fallback font); a string of mixed direction or script; a line break; contours that cross, until the planar union exists.
- **Hinting is never applied**, and a variable font is read at its default instance only. Both keep outlines integer.
- **Alignment is a pose read, not an option.** The node's 2-D poses (baseline start, end, centre, box corners) are poses of its profile (`[variables.poses]`), and the placement mates to one.
- **Names** key a wall by (text node, cluster offset in the string, contour, segment), so appending a character keeps earlier names (`[identity]`: the string is a structural parameter).

## One worked example

`text = "R2"`, size 3 mm cap height, font pinned `sha256:ab…`, on the top face's frame; `subtract(plate, extrude(t, depth))`.

- Today: no way to say it. Each letter is hand-drawn in lines and arcs, extruded and cut on its own.
- Under this: the shaper returns two glyph ids and integer advances. "R" gives two contours (outer, and the counter inside the bowl), "2" one. Each contour becomes a loop of line segments and quadratic spline segments, with control points such as `(412, 1456) × 3 mm / 1456`. The profile has two regions, the first with a hole. One extrude gives a two-lump body, and one subtract cuts both. Change the string to "R3" and only the second lump's faces are renamed.

## Alternatives, and why each lost

- **Arc-fitted outlines** (certified or not). Lost above. It would also be code built to be deleted once the spline segment lands.
- **Text as façade sugar that writes profile steps.** The document then holds hundreds of control-point variables and no string. Loses on `[intent.stored]`.
- **Outlines or shaped glyph positions cached in the document.** A derived value stored beside its source; the two can disagree.
- **Font named, resolved on the machine.** Breaks replay; the row already rules it out.
- **Font bytes embedded in every document** rather than in the store. The same bytes repeated per document, and a second pinning mechanism beside `[assemblies.pins]`.
- **A font converted on import to a document of glyph profiles**, pinned by `DocRef`. Reuses pins with nothing new, but drops the layout tables or re-invents them, and is a second representation of the font.
- **Text yields a family of one-region profiles**, extruded in a binder and passed whole to the subtract's tool seat. This is coherent and needs no change to what a profile is. It loses because the author writes a binder for every label, and the family's size depends on font bytes rather than a written `Count`. It also leaves a hand-sketched word (PROFILE's row) unanswered. **Defensible second choice**; it is easy to move from it to the recommendation, harder back.
- **String as a field of the node, not a variable.** Smaller, but `[variables]` reads against it, and a serial number shared by a label and a drawing wants one name.
- **`engrave` and `emboss` as nodes.** A second way to say extrude and subtract (`[one-way]`).

## What needs Ev, and what is plain

Needs Ev (each binds future work):

1. **A new variable kind, `Text`** (`[variables.kinds]` lists the kinds). String expressions (format a `Count`, concatenate, for serial numbers in a binder) are not proposed now. They would extend the expression sublanguage and should be asked only when a row needs them.
2. **A font is pinned content in the store**, extending `[assemblies.pins]` from documents to an asset that is not a document. This is the first such asset; images and imported outlines would follow the same rule.
3. **Dependencies and licences**: adopt `skrifa`/`read-fonts` and `harfrust` in a kernel-side crate (the Crate landscape table is ratified text). Whether the library bundles a default font, and under which licence. The landscape says the kernel is "copyleft-free in every build configuration"; the SIL Open Font License binds derivatives of the font itself, so Ev should say whether it counts. The viewer already links egui's default fonts in `app` builds. A font under Apache-2.0 or the Bitstream Vera terms avoids the question (likely; I did not check any candidate's current licence file).
4. **Embedding permission.** A font's `OS/2.fsType` field can mark it "restricted licence embedding", and copying it into a shared store is distribution. I recommend the import door refuses such a font, typed, and shows the field otherwise. This is a policy choice more than a design one.

Plain (take and log):

- Profile as a region of several components with nesting. No ratified text limits a profile to one region: the profile README says "a set of closed loops", and the only source of the limit is a code comment on `MultipleOuterLoops` ("deferred past M2"). The checkout is shallow, so `git log -S` could not date it.
- Size as a form family (`Em`, `CapHeight`) under `[recipe.forms]`; cap height refuses where the font states none.
- Engrave and emboss as sugar; the viewer tool; naming keys; pose outputs; where the crate sits (above `profile`, below `editor-core`, no scalar parameter in the font-reading half).
- One spline segment per run between consecutive on-curve points, control points as the font wrote them.

## Units

1. **Measure a font corpus** (M, nothing merges): for a handful of fonts, lower the printable ASCII glyphs and report crossing contours, nesting depth, segment lengths against ε, and joints the profile gate would call tangent or cusped. Decides whether unit 7 belongs in the first slate.
2. **`Text` kind and the font store** (H; editor-core, `pncad::Workspace`): the kind, `FontRef`, pin, `NotHeld`, the import door, the bundled font.
3. **Font reading crate** (M): bytes, face and string in; integer contours and positions out; the typed refusals.
4. **A profile of several regions** (H; PROFILE's row `a-word-sketched-as-one-profile-refuses-multiple-outer-loops`, raised to this band): validation, every sweep's multi-lump result, loft's refusal of mismatched sections.
5. **The `Text` node** (H): the nonzero-winding reading over non-crossing contours, lowering at `T`, names, poses.
6. **Python and the viewer tool** (M each).
7. Later, each its own row: contours that cross (a union of loops in one plane, on the planar reader); text along a path or wrapped on a cylinder; string expressions; variable-font axes; single-stroke fonts, which yield a `Path` and not a region.

## Waits on other slates

- **SPLINEWALL unit 2** (the spline `Segment` arm; itself blocked on OVOID's ellipse segment and PLANAR's reader build) and **unit 4** (the extruded spline wall). I recommend splitting unit 2 into the segment arm with its validation, which text needs, and the four leg verbs, which it does not.
- **Unmeasured**: a boolean between an extruded spline wall and a plane normal to its rulings, with the tool's cap glued coplanar to the target face. SPLINEWALL's measurement unit covers walls of revolution only. Someone should add the extruded case.
- **PROFILE** for unit 4, and its tangent-joint refusals on short legs, which font outlines will hit.

## Smallest honest version

Units 2 to 6 with line segments only: the whole document half, the store, shaping, regions, naming, Python and the tool. A glyph with a curve refuses, typed, naming SPLINEWALL's unit. It replays anywhere and needs no rework when splines land, since documents do not change. Its usefulness is limited: only a font drawn entirely in straight lines builds, and I know of none that is suitably licensed and would be chosen for a part label. The first version a person would call text needs SPLINEWALL 2 and 4, so text's P0 should pull those two up.

## Confidence and unchecked claims

- Pinned bytes, exact outlines, no fitting: **sure**.
- Shaper from the start; profile as a region: **likely**.
- `Text` as a variable kind rather than a node field: **likely**; rests on reading `[variables]` literally.
- **Unsure**: whether real fonts pass profile validation. At 3 mm cap height one font unit is about 2 µm, so one- and two-unit features sit inside the band at ε = 1e-6 m. Unit 1 answers it.
- **Unsure**: cost of a boolean with several hundred spline walls (a ten-letter word). Nothing measures it.
- Not checked: that `harfrust` and `read-fonts` build without serde and are deterministic across platforms (expected: integer and fixed-point arithmetic); the licence of each egui default font; how `InstantiatePart` stores its `DocRef` (I assumed a node field, and modelled `FontRef` on it).
- No builds were run. Nothing was filed; no defects found off the question.
- Nothing in this report came from memory notes; the session's memory folder was empty.