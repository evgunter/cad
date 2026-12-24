# The call between the kernel and a font reader

A font reader is one WebAssembly file, named by the SHA-256 of its bytes.
A document names the reader that its text was written with, so a reader,
once published, has to work with every later kernel. **What this page
says of a published version never changes.** What grows is described
under [Growth](#growth).

## The file

A reader imports nothing, has no start function, and uses no threads and
no vector instructions. It exports:

| Export | Type | What it does |
|---|---|---|
| `memory` | a 32-bit memory | |
| `space` | `(len: i32) -> i32` | makes room for `len` bytes and gives the address |
| `outlines_1` | `(at: i32, len: i32) -> i64` | reads the request at `at`; gives the answer's address in the high 32 bits and its length in the low 32 |

The host makes a fresh instance for each request, calls `space` once,
writes the request there, and calls `outlines_1` once. So a reader keeps
nothing between requests, and an answer depends on the request alone. A
reader that traps has given no answer.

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
| 1 | the font | a font file that holds one face |
| 2 | the text | UTF-8 |

Both are required. Absent fields mean: the direction is the text's own,
no language is named, the font's own default features apply, and a
variable font stands at its default.

## The answer

An answer is a refusal, which is tag 1 alone, or has tags 2, 4 and 5, and
3 where there is one.

| Tag | Field | Bytes |
|---|---|---|
| 1 | a refusal | `code: u32`, then what the code says ([below](#refusals)) |
| 2 | the font's units to an em | `u32`, not 0 |
| 3 | the height of its capitals | a number, over 0 |
| 4 | the fraction `k` | `u32`, at most 16 |
| 5 | the glyphs | [below](#the-glyphs) |

**A number** is an `i64` that counts 2^-`k` of a font unit, and its size
is under 2^53. So every number is exactly a binary64 as well. The `k` of
tag 4 holds for the whole answer, tag 3 included.

**The height of the capitals** is what the font states. Where it states
none, it is the top of the font's `H`. Where there is neither, tag 3 is
absent.

### The glyphs

`count: u32`, then each glyph, in the order in which they stand from left
to right, for right-to-left text too:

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
  the range of them all. In text that runs one way the ranges ascend, if
  it runs to the right, or descend, if to the left. Nothing is said of
  their order in text that runs both ways. Together they cover the text, unless
  it holds only characters that may be ignored, which can give no glyph.
- **A contour is closed**, and its last segment ends where it starts:
  where the font leaves the closing line unsaid, the reader says it. It
  has at least one segment, so a lone point in a font is no contour.
  Points are measured from the glyph's origin. What is inside is where
  the winding number of the glyph's contours together is not 0.
- **A segment is a Bézier curve** of its degree, as the font states it.
  One whose points all coincide is possible, where the font states one.
- A space has no contours. The text `""` gives no glyphs, and the font's
  tags 2 to 4.

### Refusals

| Code | What | Then |
|---|---|---|
| 1 | the request is not a record of this version | |
| 2 | it holds a field that this reader does not know | `tag: u32` |
| 3 | the bytes are no font that this reader can read | |
| 4 | the file is a collection of fonts, and not one | |
| 5 | the font does not have a character | `character: u32`, `at: u32` |
| 6 | the font has a glyph for these letters, and no outline that can be read | `glyph: u32`, `start: u32`, `end: u32` |
| 7 | the font draws nothing for letters that should show | `start: u32`, `end: u32` |
| 8 | a glyph has a number that is no whole count of 2^-`k` units, or is too large | `glyph: u32`, `start: u32`, `end: u32` |
| 9 | the text holds a line break | `at: u32` |
| 10 | the text runs both ways | `at: u32`, where the way first changes |
| 11 | the font asks for more work or nesting than its library allows | |

`at`, `start` and `end` are bytes of the text. Where several refusals
apply, which one is given is the reader's to choose, and like everything
else the same request always gives the same one.

Code 7 is what keeps a damaged font, or one whose letters are pictures,
from dropping a letter without a word. White space, and the characters
that Unicode says may be ignored (a joiner, a variation selector), may
leave nothing. So may a letter whose neighbour is drawn across its place,
as a font for programs draws `->`.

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
