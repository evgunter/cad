# Text: what it is in this kernel

## Recommendation

**Text is a form of outline inside a profile. It is not a verb or a kind of body.** (sure)
- A profile's list of loops may hold a *text* entry beside a circle or a rectangle. The entry records a string, a font, a letter height and where it sits.
- Evaluation turns it into loops. Extrude, subtract and union then do what they already do. "Engrave" is a viewer or Python convenience that writes those three nodes.

**The font is a value the document carries, not a reference to a file.** (sure that nothing is looked up at replay; likely on the form)
- The carried value is a table: for each character, its outline and its advance width, plus kerning for each pair. Numbers are kept exactly as the font file states them, in the font's own integer grid.
- It covers only the characters its author brought in. A character it lacks is a typed refusal, just as for any font that lacks a letter.

**A glyph's curve is built as the exact spline the font states, never fitted with arcs.** (sure)

**The smallest honest version needs no splines.** It is one built-in engineering face (capitals, digits, `- . / + # ( )` and space) drawn in lines and arcs, which today's kernel builds exactly. It waits only on a profile being allowed several regions. (likely)

## Corrections to the premise

1. **"Fitted with arcs, which needs nothing new" is not a neutral first step.**
   - `[surfaces]` already rules that a wall swept from a segment with no kind of its own "is the exact rational surface".
   - `[intent.stored]` makes the glyph's curve the description. A fit adds a tolerance nobody wrote, and the body would change under saved documents when splines land.
   - On PR 10012 Ev called the fitted loft "pretty busted", and the reply there is to rebuild it on the exact `path_sweep`. This is the same case.
2. **"A word as one operand" already half exists.** `Node::Subtract`'s tool is a list, so one node cuts many bodies. What is missing is one *sketch* of several regions. The three booleans are the tour calling the kernel directly.
3. **The row misses overlap.** I parsed printable ASCII in the TrueType files on this box, by a flattened crossing test in a throwaway script.
   - Of about 100 distinct files with curves, 32 have at least one glyph whose contours cross. Work Sans, JetBrains Mono, Outfit and Crimson Pro are among them.
   - DejaVu, Liberation, Lato, IBM Plex and Hack have none.
   - A font fills by *nonzero winding* (a point is ink where the contours wind round it a nonzero number of times). A profile refuses crossing loops.
4. **`docs/KERNEL-VERBS.md` says "Rib, text: nothing but the work".** That is wrong for text: regions and splines both stand in the way.

## The design as a final state

**The entry**: `Text { text, font, height, at, along, anchor }`.
- `text` is a variable of a new kind `Text`, and `font` of a new kind `Font`. `[variables]` says every slot that admits more than one value holds a variable, and a part number or a house font is what a person shares and changes. Both are only ever free: no formulas over strings.
- `height` is a `Length`: the height of a capital, which is what a drawing means by "5 mm letters". The font carries its capital height in grid units. Em size could join later as a second written form (`[recipe.forms]`), if someone authors that way.
- `at` is a `Point2` and `along` a `Direction2`, like any profile point and direction.
- `anchor` says which point of the line sits at `at`: start, middle or end across, and baseline or mid-capital up. It has to be in the form. Centring a word needs its width, and a measured width is an observed value that only an assertion may read (`[operations]`).

**Layout is one small fixed rule in `editor-core`**: one glyph per character, moved on by advance plus kerning. No shaping engine runs at replay.
- Scripts that need shaping (Arabic, Devanagari), and ligatures, are out. The door that reads the font refuses such a script by name.
- Storing a shaped run beside the string would state one fact twice.

**Regions follow from nesting.** A loop at even depth bounds material, and one at odd depth bounds a hole. So a word is several regions, and a plate outline with a word inside it is a stencil whose "O" centre is a separate piece.
- This replaces `MultipleOuterLoops` and `NestingTooDeep` with one rule.
- Extrude, revolve and path sweep give one body of several solids. Loft refuses more than one region, since nothing pairs them.

**Joints.** Font coordinates are integers, so whether two pieces join smoothly is decided exactly on the grid and declared as a tangent joint. Nearly smooth joints are real corners.
- At 5 mm capitals the least such margin I measured was about 7e-9 m, and two files fell under 1e-8 m. That is below K·ε at ε 1e-9, so a rare glyph will refuse.
- At ε 1e-6 many will. That refusal is honest.

**Overlap.** Text means its filled area, and script fonts join letters by overlapping *between* glyphs. So overlap is resolved at replay, by a planar union of regions in `profile`, not when the font is read. Until that is built, a crossing glyph or pair refuses, naming the characters.

**Names.** A wall is named by the entry's minted id, the character's place, *the character*, its contour and its piece. If "CUT" becomes "SCUT", a reference to the wall of the first "C" goes unresolved instead of silently moving to the "S".

**Editing.**
- Typing a character the carried font lacks is one undo step: extend the font from the same file, then set the text.
- The font value keeps its name and its file's SHA-256, so an extension from a different version of the file is refused and not mixed in.
- On a machine without the font, any string over the carried characters still works, and the refusal lists them.

**Where code lives.**
- `profile`: regions, and later the planar union.
- `editor-core`: the entry, the two kinds and layout. It parses no font.
- A new crate, `font-import`, beside `step-import`: turns a font file into a `Font`. `pncad` and `viewer` use it.
- Its parser is `skrifa` (MIT/Apache by my recollection; confirm). It is already in `Cargo.lock` through egui 0.36, as is `harfrust`, which can supply kerning. This adds rows to the crate landscape, and no kernel crate gains a dependency.

**Licences.** Carrying only the outlines used is what a PDF subset does, and exposes far less than redistributing a font file. The reader should surface the font's embedding flag. That is a judgement, not legal advice.

**Building the pocket.** Draw the text on the face's own frame and extrude inward (`distance < 0` puts the start cap on that plane).
- The pocket's rim is then the sketch's exact curve.
- The tour's tools straddle the face instead. With spline walls that would make each rim a plane-against-spline section, which `crates/geom-brep/README.md` puts on rung 3 (a certified *fitted* carrier) although the exact curve is known.
- `work/sectarms/a-carried-plane-spline-chords-at-rest-certificate-costs-half-a-second` prices such an edge at about 0.5 s in a debug build. A glyph averages about 16 pieces, so a ten-letter word would cost over a minute.
- That the flush pose avoids the section for spline walls is **likely, not checked**.

**Reading direction.** A face has no "right". The viewer's tool must ask for an edge as well (a `Flag`), because `[variables.poses]` forbids reading a carrier's reference direction.

## Alternatives, and why each lost

| Alternative | Why it lost |
|---|---|
| **Name the font and look it up on the machine** (from my knowledge: OpenSCAD, CadQuery; FreeCAD stores a path) | The model stops being a function of the document (`[pure-model]`). A missing font is silently substituted, or the part breaks |
| **Pin the font file by hash and let the folder's store serve it**, as `[assemblies.pins]` does for parts | The strongest rival. It is reproducible, any string works, and it reuses a rule we have. But a lone document sent to someone does not replay, which is the row's bar, and the store would hold and pass on whole font files |
| **Embed the whole font file** | Any string works anywhere. But it costs from 0.1 MB to many MB per document, redistributes the font, and puts a font parser and shaper inside evaluation. Carrying a font's full character set in our table gives the same benefit where the licence allows |
| **Convert to plain loops when written** | Loses the string, so a part number cannot be edited (`[intent.stored]`) |
| **A `Text` node, or an `Engrave` verb** | A second way to make a profile or a cut (`[one-way]`), and text could not share a sketch with other loops |
| **Arc fitting, now or as a stopgap** | See the first correction |
| **One profile per letter, as a family** | Works today, but one sketch becomes many, and a stencil cannot be said |

**Reversibility.** Nothing is released, so all of this can change. Carried outlines are the easiest to leave: a later move to pins needs only the hash already held.

## What needs Ev, and what is plain

**Needs Ev** (one `[ev]` PR):
1. A document carries a font as a value, covering the characters its author brought in, and nothing is looked up at replay. This adds `Text` and `Font` to `[variables.kinds]`, which is ratified. *On no*: pin the file by hash.
2. Text is an entry in a profile, sized by capital height, with no engrave verb. It can be folded into 1 as the setting. The profile README's V4 (a stored loop is a chain or a complete form) gains the form.

**Plain; decide and log:**
- Exact splines: already ruled in `[surfaces]`. Cite it in the PR; do not ask it.
- Several regions per profile: the row notes that no ruling forbids it, and the code says "deferred". I found no ratified text against it.
- The fill rule, the names, the font crate, the anchors, and the built-in face's look.

## Units

| # | Unit | Where | Cost | Waits on |
|---|---|---|---|---|
| 1 | A profile holds several regions, by nesting depth; extrude, revolve and path sweep build each | PROFILE's existing row, raised from P3 to P0 | M–H | nothing |
| 2 | `Text` and `Font` kinds, the text entry, layout, names, persistence; the built-in line-and-arc face | NEWVERBS | H | Ev; 1 |
| 3 | Python writes text; tour and guide use it | NEWVERBS | M | 2 |
| 4 | Viewer: text in the profile editor, and an engrave/emboss tool on a face and an edge | NEWVERBS | M | 2 |
| 5 | Probe: an extruded spline prism, flush and straddling, through subtract, union, mesh, volume and STEP, with times | SPLINEWALL | M | its extrude unit |
| 6 | `font-import`: TrueType and CFF into a `Font`; extending; refusals | NEWVERBS | M | 2. A curved glyph refuses until 7 |
| 7 | Spline segment, and its extruded wall | SPLINEWALL, already filed | H, H | OVOID's ellipse segment; PROFILE's planar reader, itself parked behind PLANAR |
| 8 | Planar union of regions, for overlapping glyphs and script fonts | PROFILE, new row | H | 7 |

- **1 to 4 are the smallest useful version**: a part number engraved or embossed from Python and the viewer, exact, and identical on any machine. It introduces no concept that later goes away, because a glyph's outline uses the profile's own segment kinds. A font from a file is then more data plus one more segment kind.
- It does **not** meet the row's "a word set in a font" for a font of the person's choosing. So keep the P0 row open on 6 and 7, or split it.
- `validation-pair-pass-has-no-pruning` (PROFILE, P2) starts to matter: ten letters are about 160 segments and 13,000 pairs.
- SPLINEWALL's two units are P1 and parked. If text stays P0, its blockers inherit that.

## Confidence and gaps

- **Not checked**: anything that needs a build, above all the flush spline pocket and any boolean at 160 spline walls. CFF fonts were not measured.
- **Overlap count**: a flattened test, so tangential touches may be missed. The sample is this box's fonts, LaTeX and test fonts included.
- **Joint margins**: these use the shorter control arm as the lever, which approximates the PATHS arm.
- **Knowledge of other CAD systems and of font licences** is from memory.
- **Assumed**: engraving on curved faces, text along a curve, multi-line text and single-stroke toolpath fonts are out of scope. Several lines are several entries.

## Defects off the question (not filed; I had read-only access)

- A plane square to an extruded spline wall's rulings cuts it in the profile's own curve, yet the section table sends it to the fitted rung. That is a fit where an exact form exists. It belongs to SECTARMS or SPLINEWALL.
- `docs/KERNEL-VERBS.md`'s "Rib, text" row, as above.

Nothing I used came from stored memory.
