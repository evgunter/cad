# Round 3 reply: S (a solid, subtracted when placed) against F (a statement on a face)

**Final answer: F, narrowly. Confidence: unsure. It is close enough to go to Ev as a split.**

## The strongest argument for each

**For S: it adds no new way to do anything.** Taking material away is `−`, and where a thing stands is a placement (`[one-way]`, `[intent.statements]`). MIRROR-DESIGN P6 already says a hole feature is a placed cutter, and `docs/KERNEL-VERBS.md` lists the tapped hole in that row.
- *F's best reply:* a fillet is also a boolean by meaning and still has its own door, because it reads the part.
- *Verdict: weakens, does not defeat.* The reply only works if a thread reads the part too, which is the next question. For a tapped hole it does not, and S is plainly the simpler state there.

**For F: an external thread cannot be said as a solid without inventing a number.** A tap is a natural solid. A die is not: it is `sleeve − thread`, and the sleeve's outer diameter is a number nobody means. If it is smaller than the shank, the result is a threaded core inside a leftover tube, silently. So it must exceed the part, which means reading the part.
- *S's best reply:* build male threads additively instead: `head ∪ shank ∪ thread`, with one variable for the diameter. That needs no die.
- *Verdict: weakens, does not defeat.* It covers a bolt written from scratch. It does not cover threading a face that already exists: the middle of a shank, or an imported shaft. Those need the die and its invented bound, or a cut and a re-glue.

## The test: "does threading need the part to know what to remove?"

It holds for a tapped hole and fails for an external thread.
- **Counterbore:** no part needed; the cutter is the whole statement. P6 is right about it.
- **`Tube`:** no part at all.
- **Tapped hole:** no part needed. The tap alone makes the hole, pilot included.
- **External thread:** needs the part, for the outer bound above.

What each state reads or rewrites:

| | S | F |
|---|---|---|
| Axis | read, through a mate to the face's axis | read from the face |
| Diameter | nominal written; a pilot can read the thread's minor diameter | nominal written, face's read, and the relation between them checked |
| Which side is material | written again, as the choice of tap or die | read from the face |

## What a person does later

| Later edit | S | F |
|---|---|---|
| Hole 5.0 to 5.5 mm | builds; shallower thread; nothing said | same |
| Oversize hole tapped (6.5 mm) | the tap removes nothing; the body is a plain hole and the document says M6; silent | refuses, naming both diameters |
| Shank made longer | follows, if the die is mated to the tip | follows, anchored to the rim |
| Hole moved | the tap is the hole, so one thing moves | the thread follows its face |
| "Are you threaded?" | answerable through provenance: the faces come from a `Thread` node | answerable directly: the node names the face |
| Part patterned | native: a placed cutter in a binder, as P6 says | works, as a construction in the binder; needs a face per member |
| Countersunk after threading | a cone against the flanks, in a boolean | the same boolean |

- S wins the moved hole and the pattern. F wins the oversize hole.
- The silence in S is not special to threads: a plain hole placed off its part is silent today too. So that point is weaker than it looks, and I do not rest on it.

## Why F, and why narrowly

- Everything S does well, F can also say: a pattern, a pilot that reads the form's minor diameter, a hole that moves with its face.
- The one thing S cannot say without the part is structural: an external thread on an existing face, and which side is material.
- With F as the primitive, internal and external are one statement. With S they are two shapes of cutter, one of them with an invented bound.
- Against F: it is a second door that removes material, and it departs from P6 for the tapped hole. I did not trace whether P6 is Ev's own wording.
- F needs the thread's form as a value of its own (`metric("M6")`), so that a pilot and the `Thread` can both read it without a cycle.

## What would make S right

S is right if Ev holds that P6 covers threads and that threading an existing male face is rare enough to be written as a die with a stated outer diameter.

## The split, in one sentence for Ev

Should a thread be a cutter that is placed and subtracted, like every other hole feature, or a statement about a cylindrical face that reads its side and diameter from the part and refuses a face that cannot take it?
