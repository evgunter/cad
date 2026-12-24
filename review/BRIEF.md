# PR 10295: the fix pass

Two reviewers read `6d2d8ce19` at the same time and without seeing each
other: `R1.md` (APPROVE-WITH-FIXES) and `R2.md` (NOT-MERGEABLE-AS-IS),
beside this file. The shaping agreed with HarfBuzz for both, a host
written from the page alone agreed with yours, and both readers rebuilt.
Read both in full. Their probes are on `newverbs/review-font-r1-probes`
and `newverbs/review-font-r2-probes`. The reader's bytes will change, which
costs nothing until this merges. My decisions:

## 1. A lost letter (R1 M1, m1; R2 MAJOR 1, MINOR 3)

**The principle is `[variables.text]`'s: a string means what its font says
it means.** So the question is never how much ink there is, but whether it
is the font that says "draw nothing here".

- A font's own rule may delete a letter, or put a blank in its place and
  the shape in the next glyph (`->`, `|||>`, `ccmp ... by NULL`). That is
  the font speaking, and it is served.
- A letter whose own glyph, the one that the font's character map gives,
  shows nothing is refused: a picture font, or a damaged outline.
- "Shows nothing" is that the outline encloses nothing, and not that it
  has no contour. Points that coincide or lie on one line show nothing.
- A joined glyph that stands for several letters and shows nothing, with
  nothing joined to it that shows, is refused.

I believe that this needs no quarter of a width. If you find that it does,
show me the font. Then make the promise true in every place where it
stands ("every letter that it was asked for"): what a line has is what the
font says of each letter, and what is refused is a letter for which the
font has no shape to give. Fonts for the tests are built small, by a
script or by hand, with a rule for each case, and `|||>` in a real font
that has it if its licence allows.

## 2. `CALL.md`, while it can still change

- **The ranges cover the text** (R1 m2, R2 MAJOR 2). Keep the sentence, and
  have the reader widen a range over what gave no glyph. **The host checks
  the cover, the order where it is promised, and that a refusal's place is
  in the text** (R1 m3, R2 MINOR 1).
- **Exactness** (R1 N1, R2 MINOR 4). `[variables.text]` wants the outline as
  the font states it, and a rounded coordinate is up to half a unit off.
  See whether the library can give the unrounded numbers, by any size or
  setting that it has. If it can, use that. If it cannot, the page and the
  docs say that a reader rounds and to what, and I will take it up with
  the row. Either way lift the ceiling on `k`, so that a later reader has
  room to be exact: 32, unless you see a reason for another number.
- **Say what is unsaid** (R1 m4, N4 to N7; R2 MINOR 7): what a host
  provides and may do (the WebAssembly features by name, canonical NaNs,
  caps), that addresses and lengths are unsigned, the direction of text
  that has no strong character, U+2800, "along the line" in place of "from
  left to right", and that tag 1 is a font file, whatever this version
  refuses. Vertical text and a face in a collection then break no
  sentence.

## 3. The rest, all to be fixed

- **R1 M2**: `smallvec` at a version that is two weeks old. Check the age of
  every crate that goes into a reader, and list them in the PR body.
- **Caps** (R1 m5, m6; R2 MINOR 2 and its first two notes): tables are
  capped, and so is what the host allocates to read an answer. A refusal
  by the step cap should come in seconds. Consider a cap that grows with
  the length of the text, since it is then still a function of the request
  alone.
- **R1 m8**: the first character that is missing, in the text's order.
- **CI** (R1 m7, R2 MINOR 5): a change of `wasmi`, of the root manifest or
  lockfile, or of `.cargo/config.toml` reaches the job. Better still, a
  build that cannot see the last. The nightly's `ref` too. Correct the
  comment.
- **Tests** (R1 Style, R2 MINOR 6): each surviving mutant of either list is
  killed by a row that fails for its own reason, or the PR body says why
  not. The rules of a reader need tests that the *next* reader will also
  be held to, since it starts as a copy of this one. The tags and codes
  written three times get one test that ties them. Compare with HarfBuzz
  where it is cheap: a recorded answer in the tests will do.
- **Style**: both lists, by your judgement, with a line each in the PR body
  for what you leave.
- `ReaderId` parses from its text, since a document stores it.

## 4. For the next unit's row

Two glyphs can share one range, so a piece's name needs a number beside
it; a contour can be one repeated point; and `Refusal` counts in bytes,
which a door turns into a place that a person can see. Add these to
`a-sketch-holds-text-in-a-font-that-the-document-carries`.

Then rerun what the PR body claims to have measured (native, ARM, the
browser, the rebuild, the damaged fonts with the new meaning of "shows
nothing"), merge main, and update the body with what became of each
finding. Leave it a draft. One of the two reviewers reads the fixes next.
