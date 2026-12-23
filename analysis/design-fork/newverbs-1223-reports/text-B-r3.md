# Text fork, round 2: designer B

## Answer

**A `Font` is the bytes of a real font file, held as a value, and the font libraries read and shape it at every rebuild. A document either carries that value or reads it from a font document it pins.** I withdraw my round-1 agreement to the carried table laid out by our own rule. Confidence: likely.

Ev's three weights all point the same way, and two facts I under-weighed last round support them:

- The table does not escape the shaper's versions. It moves the dependence to the import door, where it is invisible: two people who bring in one font with two builds hold different tables, and a table extended later mixes two versions in one document.
- The table is the larger amount of our own code, and it is the "reimplemented font logic" Ev named (kerning extraction, ligature discovery, a script gate, our own layout rule).

## (a) What a `Font` is, and what runs at a rebuild

Three readings of "rely on the actual font":

| Reading | What a `Font` is | What runs at a rebuild | Coherent? |
|---|---|---|---|
| **1. The font is the value** | The file's bytes (whole, or a subset that is still a real font) | `harfrust` shapes the string; `skrifa` draws each glyph, unhinted, in font units | Yes. **Recommended** |
| **2. The font is read once** (the PR today) | Our table of outlines, advances and pairs | Our layout rule | Yes, but the font's own rules are re-expressed by us, partially |
| **3. Bytes, plus a stored shaped run** | Both | Nothing | No: one fact held twice, and uncheckable without the font |

**What reading 1 makes true.** A string means what the font says it means: kerning, "fi", accents built from combining marks, and Arabic as a right-to-left run all come from the font's tables with no code of ours. We keep only one restriction, because the shaper takes one run: a string of mixed scripts or directions refuses.

**When our font library is updated.** A saved part's letters can move only if we bump the pinned version in `Cargo.lock` and the new version reads that font differently.

- Outlines: extraction of an unhinted outline is fixed by the file format. A change there is a bug fix.
- Shaping: for Latin, the output is fixed by the OpenType rules and changes are rare fixes; complex scripts change more often. **I did not measure this** (it needs builds of several releases, and builds were ruled out).
- Is it worse than an update of our own code? No, in kind. `[determinism]` promises "same build and same inputs", and a kernel change already may move a body. The difference is authorship, and the guard is the same as ours: a golden test of shaped runs over the shipped fonts, so a bump that moves a body is seen in review.

Under reading 2 the same update changes nothing in a saved part, which is its one real advantage. Ev's reply reads as not wanting to pay for it in code and in distance from the font.

## (b) Sharing a font between documents

**One kind, two places it can be defined** (`[one-way]`): a text entry reads a `Font` variable, and evaluation gets bytes either way.

- **Carried**: the variable is free in this document and its value is the bytes. A part sent on its own replays.
- **Shared**: the variable is defined as a read of a named variable in another document at a pin (`DocRef`). That other document is an ordinary document whose only content is a free `Font`. `[assemblies.pins]` then applies unchanged: an updated font never retargets a part, and moving the pin is a recorded edit.

**What the kernel lacks for this.** Today the only cross-document read is `InstantiatePart`, which reads a pinned document's product body. Reading a *variable* of a pinned document is new. I would build it as the general thing (a house dimension is the same need) and admit, for now, only the kinds that live in no space: `Font` and `Text`.

Moving a font between the two places is a pair of refactors, as `[assemblies.split]` is for parts. A part that shares needs its folder, exactly as an assembly does; that is the author's choice, not a property of text.

## (c) Our code, and the measurements

**Measured** (fontTools on this box's fonts; scripts in my scratchpad):

| Font | Whole file | Outline tables | Layout tables | ASCII subset, layout kept | ASCII subset, no layout |
|---|---|---|---|---|---|
| DejaVu Sans | 741 KB | 568 KB | 61 KB | 15 KB | 9 KB |
| Liberation Sans | 401 KB | 273 KB | 82 KB | 10 KB | 8 KB |
| Hack | 302 KB | 260 KB | 0 | 14 KB | 9 KB |
| Ubuntu Light | 353 KB | 224 KB | 67 KB | 27 KB | 9 KB |
| Inter | 590 KB | 449 KB | 102 KB | 83 KB | 9 KB |
| JetBrains Mono | 260 KB | 178 KB | 33 KB | 51 KB | 8 KB |
| FreeSans | 1,801 KB | 1,218 KB | 427 KB | 55 KB | 10 KB |

- So a carried whole font is 0.3 to 1.8 MB (a third more as base64 in the JSON document). The PR's "25 to 40 KB" holds only for a subset.
- A subset with its layout rules kept is 10 to 83 KB, and it is still a real font, so the same code reads it. The Rust subsetter is `skera` (crates.io, 0.10.0, 15 releases since February 2026); I have not audited it.
- Library sizes, by line count of the registry sources: `read-fonts` 45,500, `skrifa` 36,500, `harfrust` 34,300. All MIT or Apache-2.0 (`harfrust` MIT only), all already in `Cargo.lock` through egui. `harfrust` tracks HarfBuzz 13.0.0 and has no `unsafe`.

**Estimated** (from the libraries' API: `ShaperData`, glyph positions as `i32` font units, `DrawSettings::unhinted(Size::unscaled(), …)` into a pen):

| Item | Reading 1 (bytes) | Reading 2 (table) |
|---|---|---|
| Open the font, map errors, read capital height | 100 | 100, at import |
| Shape one run, refuse a missing glyph or a mixed run | 100 | 100, at import |
| Pen: contours to exact segments | 120 | 120, at import |
| `Font` kind, persistence, hash, copy door | 200 | 200 |
| Table type, its validation and persistence | none | 300 |
| Kerning pairs and ligatures extracted by trial shaping | none | 250, and incomplete (contextual kerning, combining marks) |
| Script gate | none | 100 |
| Our layout rule | none | 150 |
| Extending a table, refusing a mixed source | none | 150 |
| Read a variable of a pinned document | 300 | 300 |
| **Total, ours to keep** | **about 800 lines** | **about 1,800 lines, plus a format** |

The text entry, names, anchors, regions and the planar union are the same in both.

## (d) The line-and-arc lettering, and what ships before splines

- **A font file cannot state an arc**, so under reading 1 the built-in line-and-arc face would be a second kind of font with its own table and layout rule: reading 2 in miniature. I no longer recommend it.
- **What ships first instead**: everything above, plus one font file of our own whose glyphs are straight lines only (chamfered block capitals, digits and marks, built by a script into a real TrueType file). Its walls are planes, which the kernel cuts today. A glyph with a curve refuses, naming SPLINEWALL's unit, until a sketch can hold a spline.
- That first version introduces nothing that later goes away: the straight-line face stays a valid, fast, robust font for part numbers.
- What is lost against the PR's plan: round letters before splines. If Ev wants those early, the line-and-arc face is the way, at the price of the second kind.

## (e) What needs Ev, and what is plain

Needs Ev:

1. **May a font be held as the font file's own data and read by the font libraries at every rebuild**, so that a string means what the font says, and a saved part's letters can move only when we update those libraries and they read that font differently?
2. **May a document read a named value of another document that it pins**, so that many parts share one font document, with carrying a copy still allowed?
3. **Before sketches can hold splines, is a built-in face of straight lines only acceptable**, or do you want round letters early enough to justify a second, hand-made kind of font?

Plain: whole file or subset when a font is copied in (start whole, add `skera` when size bites; a subset is still a `Font`); the golden test over shipped fonts; which permissively licensed font is bundled once splines land; adopting `skrifa` and `harfrust` in a kernel-side crate, once 1 is yes.

## What would change my mind

- A measurement showing that a shaper bump moves Latin output more than rarely.
- `harfrust` or `skrifa` proving non-deterministic across platforms. Nine `harfrust` source files use `f32`; I believe these are on variable-font paths, which we do not take, but I did not check.
- Ev valuing a saved part's immunity to library updates above relying on the font. Then reading 2 stands, and the table's code is the price.

Nothing here came from memory notes. No builds were run and the tree is untouched.