Text fork, round 1, designer A: I hold on carrying the font, the profile entry and the built-in face; B moved me on ligatures, the em form, the winding rule, restricted fonts and splitting SPLINEWALL unit 2.

My first report argued two points thinly: it did not say why a font is unlike a pinned document, and its default coverage was too small.

## 1. What the document records of a font: a carried value (likely)

**What a font is here.** A table from characters to outlines, plus spacing: shape data an author chose from outside. A font file is a foreign format for it, as a STEP file is for a body. The rule that fits is `[import]`: read the file once at a door into the kernel's own terms, refuse by name what cannot be expressed, and never read foreign bytes at evaluation.

**It is not what `[assemblies.pins]` is about.** A `DocRef` says *which document*, by an id that survives its edits, and *which version*, by a hash. The rest of that machinery (a head, "behind", offering the update) serves a thing with an editing life of its own. A font file has no id and no head here. Only "hash to bytes" would carry over.

**B's arguments, answered:**
- *"Outlines copied in store a derived value."* A value is derived when its source is in the document. Nothing else in the document states the outlines, so nothing can disagree with them. The objection is right against storing *placed* glyphs beside the string, which I do not do.
- *"The string cannot be edited without the font anyway."* Right against my default of only the characters used. **Changed:** the door brings in printable ASCII as well as the characters used. I estimate 25 to 40 KB, from the 2,000 to 5,000 points measured per font.
- *"Bytes repeated per document."* True. For a table this size I accept it.

| Case | Carried table | Pinned bytes in the store |
|---|---|---|
| A lone document is sent | Replays | Refuses `NotHeld` unless the store goes too. Today a part with no instances needs no store, so a label would change what sending a part means |
| A colleague types a new character | Works for anything carried. Otherwise refuses, listing what is carried; anyone with the file can extend it | Works for any character in the font, if they have the folder. **Better here** |
| Two parts in the house font | Two equal tables; the source file's hash shows they are one font | One copy of the bytes, two pins. **Tidier here** |
| The font file is updated | Nothing moves. Re-reading is an edit in each document; mixing two versions in one table is refused | Nothing moves. Moving the pin is an edit in each document. Equal |
| A licence restricts embedding | The door refuses. Otherwise only outlines are passed on | The door refuses. Otherwise the whole font program is passed on, and the store only grows |

**The cost I should state.** The store keeps a version as the document's whole canonical bytes, one history entry per action, so the table repeats in history. Compression or sharing inside the store can fix that without changing what a document means.

**What decides it for me:** the body depends only on the document and our own code. With pinned bytes it also depends on a third-party parser and shaper.

**What would change my mind:** needing Arabic or Indic text in the first design (see 3). I would then carry a subset font *file* with its layout tables and shape at evaluation. Still carried, not pinned.

## 2. An entry in a profile's list of loops (likely)

B did not weigh this option, so my argument is unanswered. Nothing in B's report depends on text being a node.
- A word inside a border, or a stencil, is one sketch. With a node it is always two profiles and a boolean.
- A text node would be a second producer of `Profile`, and would repeat what a profile already has: its frame, points and directions.
- The list already holds complete forms, and `LoopProgram::Each` already lets one written entry draw many loops.
- A sketch holding only a text entry *is* B's node, so nothing is lost. The viewer can offer it as "Text".

## 3. One glyph per character or listed ligature, with kerning (likely)

**Moved in part.** B is right that a font's own tables say what a string looks like, and that my rule drops ligatures. So the table's keys become short character *sequences*, longest match first. "fi" is then an ordinary entry, brought in where the font substitutes it by default.
- **Latin, Greek, Cyrillic**: advance, pair kerning and ligature entries give the expected line. Contextual alternates are not applied. An accented letter with its own code point is just a character; a loose combining mark refuses.
- **Arabic, Indic**: letter forms depend on neighbours, so the table cannot express them. The door refuses the script by name. A wrong line is never built.
- **Determinism**: `[determinism]` promises equal bits only for one build, so a shaper at evaluation would not break it. But a dependency bump could change a saved part's letters with no edit. That risk is live: `harfrust` 0.12's README lists conformance issues that "need to be fixed", so its output is expected to change. Used at the door, the shaper's answers become data once.

## 4. Size and placement

**Size: both forms, moved by B.** `CapHeight(Length)` and `Em(Length)` as one family under `[recipe.forms]`. Capital height is the default. It is recorded when the font is read: the font's stated value, else the height of its "H", else the capital form refuses.

**Placement: hold the anchor.** B's "alignment is a pose read, not an option" does not centre a word:
- The centre depends on the string's width. To put it at a point, the text's own position would have to read its own centre: a cycle.
- Mating the body to that pose fails for a free profile, whose 2-D poses "lift nowhere" (`[variables.poses]`).
- With an anchor, a centred label stays centred when its string changes.

B's poses are still worth adding: start, end and centre as points that *later* steps read, such as a border round the word.

## 5. No file at hand: the built-in face, in the final state (likely)

- Not a stopgap. An outline is written in the profile's own segment kinds, so a face of lines and arcs is an ordinary font value. Its walls are planes and cylinders, cheaper and more robust than splines at any date.
- It is copied into the document like any font, so redrawing it later changes no saved part. As our own drawing, it raises no licence question.
- **It answers the gap B states**, that no suitable straight-line font exists. B's smallest version builds no letter anyone would choose; this one builds part numbers.
- **It depends on 1.** TrueType and CFF have no arcs, so under pinned font files it would need a second font format. If Ev chooses pins, the first useful version waits for splines.

Its look and character set are ours to choose and easy to change.

## 6. Crossing contours and overlapping letters: at replay, in `profile` (likely)

We agree on the place. Resolving it when the font is read cannot work for letters that overlap *each other*, since that depends on the string.

**Moved to B's rule.** Text's region is where the winding number is not zero, and a profile's regions then follow from nesting. I had used nesting depth alone, which is wrong where a contour lies inside another that runs the same way: it adds nothing and must be dropped, not made a hole. My scan found one such glyph in each of a few fonts (the "8" in Bricolage Grotesque, the "0" in Smooch Sans).

Until the planar union is built, crossings refuse and name the characters. B's corpus unit is largely done: about a third of roughly 100 TrueType files here have a crossing glyph in ASCII. So the union belongs in the slate that brings font files, not in "later". CFF, and segment lengths against ε, are unmeasured.

## 7. What needs Ev

1. **A document carries the letters of the font it uses, so it builds the same anywhere, and typing a character it does not carry is refused until someone with the font adds it.** On no: pin the font file by hash in the folder's store, and a lone file no longer builds.
2. **Text is written in a sketch beside its other outlines, as a string, a font and a letter height, and the string and the font are variables that can be named and shared.** This adds two kinds to `[variables.kinds]`.

State in the body, not as questions: outlines are exact (`[surfaces]` rules it); scripts that need shaping refuse; the first version has only the built-in face.

Plain, to log:
- Several regions, the winding rule, names, anchors, both size forms.
- Refusing a font marked restricted. B lists this for Ev; it is one check at one door and easy to change.
- `skrifa` and `harfrust` in a `font-import` crate beside `step-import`, off the kernel's graph. B's kernel-side placement is what made this Ev's question. The crate-landscape rows land with the build.

## Changes to my units

- Adopt B's split of SPLINEWALL unit 2: the spline segment with its validation, which text needs, and the four leg verbs, which it does not.
- The extruded-spline probe stands; B asks for the same measurement.
- The planar union moves up beside `font-import`.

Not checked: the table's real size, how many default ligatures common fonts have, and anything needing a build.