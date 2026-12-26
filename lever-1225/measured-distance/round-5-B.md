# Designer B, round 5

**I sign three forms: `offset(b, from a)` for every point, `nearest(b, from a)` for the closest point off `a` carried on, and `clearance(a, b)` for the closest points of the two parts as they end.** The first two are values, the third a verdict. That is C's set, with `miss` renamed. I give up my two-form version. Nothing was built or run.

**What moved me**
- **`clearance = 0` cannot say "they touch".** It holds over an overlap too, so it is a true sentence about the wrong picture. I had leaned on the interference staying loud elsewhere, but `[assertions.quiet]` asks for the same thing said, sign included.
- **Two sets need two words.** For the leaning pins, the axes carried on pass at 0 while the pins stay about 10 mm apart. One `clearance` for both would bring back the confusion that we are removing.

## 1. "Everywhere": `offset(b, from a)`, one direction (`sure` on one form, `likely` on the word)
- **A reader who knows the mathematics** reads `distance` as the minimum, which is the reading Ev wrote first. `gap` has no meaning there, and suggests the narrowest place. `offset` carries no minimum.
- **A reader who knows CAD** reads "b is offset 5 from a" as all of b, on a's side. That is right with nothing else on the page.
- An unsigned value without roles is not a reason to keep `distance`: `offset` from a point or an axis is unsigned already, and an author who means both directions writes two.

## 2. The closest approach of two carriers: a value (`sure`)
- **E3's reason does not reach carriers.** The minimum is not computed because the closest pair may be anywhere on two bounded parts, and only a sweep finds it. Two lines have a formula. So "no node holds the value" stays true of `clearance` and says nothing here.
- **One word whose value exists "where a closed form does" is wrong.** Whether a formula may read it would then turn on how it is computed, which an author cannot see. With two words the rule is about meaning: carried on gives a value, as it ends gives a verdict.
- **The word: `nearest`.** Ev did not know what `miss` was, nor whether it was a minimum. A superlative answers that on the page, and it takes the same `from a` as `offset`.

## 3. A closest point, signed: `nearest`, with the sign (`sure`)
- An edge on a ball or across a rod reads 0 at a touch and −1 mm where it goes 1 mm in. A leaning edge over a plane reads its lower end, now under a word that says so. Nothing measured today is lost except `distance` of two cylinder faces, which becomes the offset of their axes.
- **The finding picks the form**, so its author only reads it: `offset = 0` where the two touch all along, `nearest = 0` where they touch at one point.
- **The open row `a-clearance-claim-and-a-zero-gap-value-say-one-thing-two-ways` closes: they say two things, and both stay.** `clearance` says how near the parts come as they end, and is a separate claim, not one of the measures. It never quiets a contact, because `= 0` holds over a touch and an overlap alike. Where someone types `clearance = 0`, the tool should offer the `offset` or `nearest` that the finding would mint.
- **Still unsayable:** two large faces that touch over a small overlap and lean past ε over each whole face. My round 4 answer covered it only through `clearance = 0`. It needs its own row.

## 4. The seven lines

| Case | I sign |
|---|---|
| Cap over the wall | `offset(cap, from wall) = 5 mm` |
| Boss on the beam | `offset(boss top, from beam top) = 5 mm` |
| Rod on a plate | `offset(rod, from plate) = 0` (I give up `clearance = 0`) |
| Pin in a bore | `offset(pin, from bore) = 0.02 mm` |
| Two bores 50 mm apart | `offset(axis of b, from axis of a) = 50 mm` |
| The two struts | `nearest(axis of s, from axis of t) = 0` |
| 1 mm clear | `clearance(a, b) ≥ 1 mm` |

I drop "whole axis": an axis has no ends. Only as the `b` of an `offset` is it read along its own part, and the viewer draws which.

## E3's paragraph
> **How far `b` is from `a` is asked in one of three ways.** Write `⟨a⟩` for `a` carried on past its edges: its whole plane, axis, cylinder or sphere. Write `s(q, ⟨a⟩)` for the distance of a point `q` from it, positive outside `a`'s material and negative inside, and unsigned where `a` is a point or an axis.
>
> - **`offset(b, from a) = h`: every point of `b` stands `h` off `a`.** `s(q, ⟨a⟩) = h` for all `q ∈ b`, to within ε. It is a number with a rate. Where the points differ by more it refuses, and gives the least, the greatest and the angle. Where `b` or `a` is round, it speaks of the line or point where the two would be tangent, and `h` is the same all along `b`.
> - **`nearest(b, from a) = h`: the closest point of `b` stands `h` off `a`.** `h = min { s(q, ⟨a⟩) : q ∈ b }`, an axis `b` being its whole line. It is a number, and reports its place. It has a rate where that place is unique and `h` is not an unsigned 0.
> - **`clearance(a, b) ≥ h`: the two parts, as they end, are nowhere closer than `h`.** `min { d(p, q) : p ∈ a, q ∈ b } ≥ h`, and likewise `≤` and `=`. It is a verdict at a bound. The closest pair may lie anywhere on both, so a sweep decides the bound and no value exists. It has no sign, so it never says that two parts touch and do not overlap.
>
> An offset's number is the mean of its points' distances. So neither it nor the verdict depends on how a face was made or where it was drawn.

Round 3's *today's means* follow, for `b` alone. In `[assertions.quiet]`: contact is `offset = 0`, or `nearest = 0` at a point; flush pair and coinciding poses are `offset = 0`; axes that meet are `nearest = 0`; interference is `offset ≤ b` or `= b`, `b` negative.

## What I would sign though it is not my first choice
- **C's `miss`** for `nearest`: the form is the same.
- **A's `least` as a modifier**, on `offset` (`least offset(b, from a)`). It shows best that the two are one formula with two quantifiers. It is second because the bare word then hides which quantifier it has.
- **C's `thickness`**, sugar for an offset between faces that look away from each other. The need is real, since a 10 mm plate reads −10, but it can be its own change.
- **Not** `distance` or `gap` as the word for "everywhere", nor one word that sometimes has a value.

**For Ev:** the three forms, and the words `offset` and `nearest`. **To check before building:** that every contact between edges, or an edge and a round face, falls to one of `offset` and `nearest`; I have not gone through those rows.
