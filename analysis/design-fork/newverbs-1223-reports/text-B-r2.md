# Text fork, round 1: designer B's answers

**Summary: I move to the other designer's answer on 1, 2, 3 and 5, and on capital height in 4. I hold two points of my own: the width of a word is not an observed value, and a font's fill rule is not nesting parity.** What moved me is one fact I had not weighed: questions 1, 3 and 5 are one question, and their answer hangs together better than mine.

## 1. What the document records of a font: a carried value (changed)

**What a font is in the model.** It depends on the layout rule. Under a full shaper a font is a program (substitution and positioning tables run over the string), so it can only be its bytes. Under one glyph per character, a font restricted to a set of characters is a finite table: outline, advance, pair kerning. A table is a value. So the answer to 3 decides this one.

**Is it what `[assemblies.pins]` is about?** Partly. A font file is third-party content with versions, which is what a pin names. But a pin serves a reference to a *document that someone goes on editing*; the rule exists so that their edit never retargets you. A font brought into a part is closer to `[import]`: adopted once into the kernel's own vocabulary, after which the file is no longer read.

| Case | Carried table | Pinned file in the store |
|---|---|---|
| Lone document sent to someone | Replays | Refuses `NotHeld` unless the folder travels too |
| Colleague types a new character | Refused, listing the characters held, unless the author brought in the whole set or the colleague has the same file (checked by its hash) | Works |
| Two parts in the house font, one assembly | Two copies; a tool can report differing file hashes | One set of bytes |
| Font file updated | Old table stays; extending from the new file is refused, so the author re-imports, a recorded edit | Old pin stays; moving it is a recorded edit |
| Licence restricts embedding | Carries only the outlines used, as artwork converted to outlines does | Store holds and passes on the whole file |

- **What moved me.** (a) A part with a label would be the first lone part that needs a folder to replay. (b) With a pin, a font parser and a shaper run inside every evaluation, so a saved body depends on their versions. (c) A table in the profile's own segment kinds admits a face drawn in lines and arcs, which no font file can state (see 5).
- **Was my argument answered?** My objection was that copied outlines are a derived value stored beside their source. It is answered: the file is not in the document, so the table is the only statement there, as an adopted STEP body is. My other argument, that only a shaper reads a font as the font means, is not answered but scoped out (see 3), and I accept the scope.
- **What it costs, to say to Ev.** The colleague case, the duplicate in an assembly, and no route to shaped scripts. Moving to pins later is easy, since the hash is already held. The reverse move is harder.

## 2. A form inside a profile's list of loops (changed)

- **What moved me.** The profile already stores "one complete form" beside a chain (the profile README's V4: `Circle` and the like). Text is another, yielding several loops. Its position is then a `Point2` and `Direction2` of that sketch, so text can be centred in a drawn rectangle or sit inside a border in the same coordinates.
- A node that defines a profile is then a profile with one entry. The entry is the general form and my node was the special case.
- **Was my argument answered?** Mine was only that `[variables]` lets an operation define a profile. That shows a node is allowed, not that it is right.
- Their stencil example does not decide it: `subtract(plate, extrude(text))` says a stencil too. The shared coordinates do.

## 3. One glyph per character, advance and pair kerning (changed)

- **Latin**: right. Pair kerning is read once, when the font is brought in (the shaper may be used there), and stored as integers.
- **"fi"**: no ligature is formed. In a face designed around one, the f's hook can overlap the i's dot, and that pair then refuses until 6's union exists. A user will see this; say so.
- **Arabic, Devanagari and other shaped scripts**: refused by name where the font is read. Unshaped output would be wrong text, so refusal is the only honest answer under this rule. It is a limit by construction, not a deferral.
- **Determinism across shaper versions**: evaluation runs no shaper, so no saved body can move when one is upgraded. A new version can change only what a *new* import records. That is the argument I could not match: `[determinism]` promises only "same build", and a label is exactly what must not shift.

## 4. Size and placement

- **Capital height only** (changed from "both"). `[recipe.forms]` admits a form "only because it is how someone authors the value", and a drawing says "5 mm letters". Em joins if someone asks.
- **Placement: point, direction and anchor in the entry.** I agree an anchor is needed, for a different reason than theirs. Inside an entry, the text's centre cannot feed the text's own position, so the entry must say which of its points sits at `at`.
- **I hold one point.** They wrote that a word's width is an observed value that only an assertion may read. It is not: it is integers times the written height, in closed form, and `[operations]` says a value "read in closed form is what was written, not a measurement". So the text's points (ends of the baseline, box corners) can also be 2-D poses that later steps of the same profile read, to draw a border round a word. This is plain, and additive to their design.

## 5. With no file at hand: a built-in face of lines and arcs, and it stays

- **Changed.** In my design a face not made from a file would have been a second kind of font, so I had a bundled font file and a licence question for Ev. With a font as a table of profile segments, the built-in face is an ordinary `Font` value.
- **It is not a stopgap.** Its walls are planes and cylinders, so its booleans are the analytic ones: faster and more robust than spline walls will ever be. It is the right default for a part number even after file fonts work.
- It also makes their smallest version useful where mine was not. Mine admitted only fonts of straight lines, and I knew of none worth using.
- **Risk, plain**: someone has to draw about fifty good glyphs. That is a design artefact and wants a person's eye before it is called done.

## 6. Crossing contours and overlapping letters

We agree on the main point: a planar union of regions in `profile`, at replay, because letters overlap *between* glyphs and where they sit depends on the string. Until it exists, a crossing glyph or pair refuses, naming the characters.

- **Not resolved at import**, even inside one glyph. The crossing points of two quadratics are not on the font's integer grid, so the table would hold computed numbers in place of the font's own.
- **One correction to their fill rule.** They read regions by nesting depth: even depth is material, odd a hole. A font fills by nonzero winding. The two differ when a contour lies wholly inside another and runs the same way: the font means solid ink, and parity cuts a hole. The profile's rule should stay parity, since a sketched loop has no meaningful direction. So the door that reads the font must translate, dropping a contour that separates ink from ink. That depends on the glyph alone, so it belongs at import. (likely; I have not counted how many fonts have such a contour.)

## 7. What needs Ev

1. **A document carries its font as a value**: for each character its author brought in, the outline and spacing exactly as the font file states them, and nothing is looked up when the document replays. (Adds `Text` and `Font` to `[variables.kinds]`. On no: pin the file by its hash in the store.)
2. **A word is laid out one glyph per character, with the font's spacing and pair kerning.** No ligatures form, and a script that needs shaping is refused by name. (This is what makes 1 possible; ask them together.)
3. **Text is a form in a sketch beside its other loops**, sized by the height of a capital and placed by a point, a direction and an anchor. (Changes the profile README's V4.)

Plain, to decide and log: exact splines (already ruled in `[surfaces]`); several regions in a profile; the built-in face as the default; no engrave verb; names; the readable 2-D poses; showing a font's embedding flag at import; the nonzero translation at import.

## Units and the smallest version

I adopt their table. Their units 1 to 4 (regions, the kinds and entry with the built-in face, Python, the viewer) are the smallest honest version, and wait on nothing but Ev and PROFILE's region row. File fonts then add `font-import` and SPLINEWALL's spline segment and extruded wall. I still recommend splitting SPLINEWALL's segment unit, so that the segment arm text needs does not wait on the four authoring verbs it does not.

## Confidence

- 2, 3, 5 and capital height: likely.
- 1: likely, and it stands or falls with 3. If Ev wants shaped scripts in the final state, the answer to 1 becomes pins.
- The parity and nonzero difference: likely as a rule, unmeasured as to how often.
- Nothing here came from memory notes, and I read nothing in the scratchpad but the other report. No background work of mine was running.