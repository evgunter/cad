# The call between the kernel and a font reader

A font reader is one WebAssembly file, named by the SHA-256 of its bytes.
A document names the reader that its text was written with, so a reader,
once published, has to work with every later kernel. **What this page
says of a published version never changes.** What grows is described
under [Growth](#growth).

## The file

A reader is WebAssembly 1.0 with these additions and no others: mutable
globals that are exported, sign extension, conversion from floating point
that saturates, functions of several results, bulk memory and reference
types. It has one memory and one table at most, imports nothing, and has
no start function. It exports:

| Export | Type | What it does |
|---|---|---|
| `memory` | a 32-bit memory | |
| `space` | `(len: i32) -> i32` | makes room for `len` bytes and gives the address |
| `outlines_1` | `(at: i32, len: i32) -> i64` | reads the request at `at`; gives the answer's address in the high 32 bits and its length in the low 32 |

The host makes a fresh instance for each request, calls `space` once,
writes the request there, and calls `outlines_1` once. So a reader keeps
nothing between requests, and an answer depends on the request alone. A
reader that traps has given no answer.

Every address and length is unsigned, though WebAssembly's own types do
not say so.

**What a host provides:**

- Every operation of WebAssembly gives what its specification says, and
  every NaN that one makes is the canonical one with its sign clear. The
  specification leaves that choice open, and a reader may depend on it.
- The host may stop a reader that takes more than it allows: of steps, of
  memory, of table, of calls within calls, or of an answer's length. Then
  there is no answer. This is the host's refusal and none of
  [these](#refusals), and it says that it was one.

The number in `outlines_1` is the version of the call.

## Records

A request and an answer are each a **record**: fields one after another,
nothing before, between or after them. A field is

    tag: u32   len: u32   len bytes

Every number, here and below, is little-endian, and nothing is padded.
The tags of a record strictly ascend, so no tag comes twice, and one
request has one spelling.

**A field that the receiver does not know refuses.** It is never skipped:
a reader that skipped "right to left" would draw something else than was
asked. So a field is left out exactly where its meaning is what this page
gives for its absence, and that meaning is fixed too.

## The request

| Tag | Field | Bytes |
|---|---|---|
| 1 | the font | a font file |
| 2 | the text | UTF-8 |

Both are required. Absent fields mean:

- The text is set in a horizontal line. Its direction is its own, by the
  first strong character that rules P2 and P3 of Unicode's bidirectional
  algorithm (UAX #9) find. Text that has none runs to the right.
- No language is named, and the font's own default features apply.
- A variable font stands at its default.
- The file holds one face.

## The answer

An answer is a refusal, which is tag 1 alone, or has tags 2, 4 and 5, and
3 where there is one.

| Tag | Field | Bytes |
|---|---|---|
| 1 | a refusal | `code: u32`, then what the code says ([below](#refusals)) |
| 2 | the font's units to an em | `u32`, not 0 |
| 3 | the height of its capitals | a number, over 0 |
| 4 | the fraction `k` | `u32`, at most 32 |
| 5 | the glyphs | [below](#the-glyphs) |

**A number** is an `i64` that counts 2^-`k` of a font unit, and its size
is under 2^53. So every number is exactly a binary64 as well. The `k` of
tag 4 holds for the whole answer, tag 3 included, and the reader chooses
it for each answer.

**An outline's numbers are the font's own**, and not rounded to whole
units. They are exact wherever a font states them outright. A font can
also have them worked out: by scaling a part, once or many times, or by a
matrix over every outline. Then a number is what the reader's arithmetic
comes to, in binary32 or finer, with a matrix's own numbers taken to
1/65536 or finer.

**The height of the capitals** is what the font states. Where it states
none, it is the top of the font's `H`. Where there is neither, tag 3 is
absent.

### The glyphs

`count: u32`, then each glyph, in the order in which they stand along the
line. In a horizontal line that is from left to right, for text that runs
to the left too:

    glyph: u32               the font's own number for it
    start: u32  end: u32     the bytes of the text that it came from
    x, y: number             where its origin stands
    advance_x, advance_y: number
    contours: u32            then each contour:
      x, y: number           where it starts
      segments: u32          then each segment:
        degree: u32          1, 2 or 3
        degree × (x, y)      its control points; the last is where it ends

- **The text is one line.** Its origin is 0, 0, x runs to the right and y
  up. `x, y` already holds the spacing, the kerning and any shift. The
  advances add up to where the next glyph would stand without a shift.
- **`start..end` is not empty** and falls between characters. Glyphs of
  one letter share a range, and a glyph that joins several letters has
  the range of them all. Two ranges are the same or do not meet, so a
  range does not name a glyph. In text that runs one way the ranges ascend,
  if it runs to the right, or descend, if to the left. Nothing is said of
  their order in text that runs both ways.
- **Together the ranges cover the text.** A character that gave no glyph is
  in the range of the one before it that did, or else of the first that
  did. Text in which none did gives no glyphs at all.
- **A contour is closed**, and its last segment ends where it starts:
  where the font leaves the closing line unsaid, the reader says it. It
  has at least one segment, so a lone point in a font is no contour.
  Points are measured from the glyph's origin. What is inside is where
  the winding number of the glyph's contours together is not 0.
- **A segment is a Bézier curve** of its degree, as the font states it.
  One whose points all coincide is possible, where the font states one,
  and so is a contour of such segments alone.
- A space has no contours, or some that enclose nothing. The text `""`
  gives no glyphs, and the font's tags 2 to 4.

### Refusals

| Code | What | Then |
|---|---|---|
| 1 | the request is not a record of this version | |
| 2 | it holds a field that this reader does not know | `tag: u32` |
| 3 | the bytes are no font that this reader can read | |
| 4 | the file is a collection of fonts, and not one | |
| 5 | the font does not have a character, the first such in the text | `character: u32`, `at: u32` |
| 6 | the font has a glyph for these letters, and no outline that can be read | `glyph: u32`, `start: u32`, `end: u32` |
| 7 | the font has no shape for letters that should show | `start: u32`, `end: u32` |
| 8 | a glyph has a number too large for the record | `glyph: u32`, `start: u32`, `end: u32` |
| 9 | the text holds a line break: U+000A to U+000D, U+001C to U+001E, U+0085, U+2028 or U+2029 | `at: u32` |
| 10 | the text runs both ways | `at: u32`, where the way first changes |
| 11 | the font asks for more work or nesting than its library allows | |

`at`, `start` and `end` are bytes of the text. Where several refusals
apply, which one is given is the reader's to choose, and like everything
else the same request always gives the same one.

**What code 7 refuses is a letter for which the font has no shape to
give**, as in a font whose letters are pictures.

- **A blank glyph refuses** where the font's character map gives that glyph
  to a character that should show. The character need not be the one that
  was typed: a reader's library splits `é` into its parts, or joins them,
  by what the font has, and either can be blank. Where a glyph's range
  holds only characters that may be blank (below), it is not judged.
- **What a font's own rules leave out, the font has said.** They may take a
  letter out, or put a blank in its place that is no character's own, as a
  font for programs draws the whole of `->` in the second glyph. Then the
  line has one glyph fewer, or the blank, and there is no refusal.
- **So a reader cannot see every lost letter.** Where the font's rules put
  in a glyph that is no character's own and is blank, for a joined form of
  Arabic in a damaged font or for two letters in one, it is served blank.
  Nothing in the font tells it from a letter that is drawn in the next
  glyph.
- **And it can refuse a sound one.** A font whose rules place a blank that
  its character map also gives to a character that should show is refused.
- **A glyph is blank** if its outline encloses nothing by this test, which
  is over exact points. In each contour, a segment that the contour also
  runs backwards over is taken out, once for each time. A contour whose
  points that are left lie on one line encloses nothing. Then the same is
  taken out between the contours that remain, and the glyph is blank if
  nothing is left. This does not find every such outline: a shape and its
  reverse with one side split in two pass as a shape.
- **These may leave nothing**, whatever their own glyph is: white space,
  the characters that Unicode says may be ignored (a joiner, a variation
  selector), U+2800 (braille with no dots) and U+1D159 (a note with no
  head).

## Growth

- **What a reader is asked** grows by a request field (the direction, the
  language, features, a variable font's axes, the face in a collection).
  An older reader refuses it by its tag, and a request without it means
  what it always did.
- **What a reader says** grows by an answer field or a refusal code. A
  kernel refuses one that it does not know, and need not guess: it runs
  only the readers that it lists, so whoever lists a reader teaches the
  kernel its fields.
- **A later reader may answer what an earlier one refused** (text that
  runs both ways, a collection, a font that asks for more work). A refusal
  says what this reader cannot do, and promises nothing of another. What
  an answer means is what is fixed.
- **A layout never changes.** A glyph that has to say more is a new tag
  beside 5.
- **What no record can hold** is a new export, `outlines_2`, beside this
  one or in place of it. A kernel keeps `outlines_1` as long as it lists a
  reader that has no other.
