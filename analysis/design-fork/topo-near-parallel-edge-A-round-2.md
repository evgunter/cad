# Round 3: what a place is fixed by

By reading and arithmetic; nothing was run.

## Answer

- **One criterion: a place is fixed by what was written** (likely). "Written" means the document, the API call, or the imported file's own descriptions.
- **My round 2 test for it was wrong, and I withdraw it.** I said that a length claim holds where no ε-move of the written values takes it past its bound. The other designer's rule fails for the same reason: neither can borrow the volume claim's rule.
- **The storage can land first.** The two questions are separable.

**The principle I would put to Ev (56 words):**

> No answer turns on something the kernel picked. A place is fixed by what was written and what follows from it, and not by how shallowly two faces meet there. Where nothing written fixes a place and the kernel has to choose one, the choice is a convention, and nothing told about the part reads it.

## What the ratified text commits to

- **`[topology.body]` commits to the written side.** "Nothing about it is true that is not derivable from its construction (for an imported body, from the adopted descriptions and the import record)." What *is* derivable is true of the body. The witness's x = 1 is derivable, and so is a tangent joint.
- **`[intrinsic.epsilon]` moves points, not surfaces.** Every point lies within ε "of where it should". An edge's points are among them, and where they should be is what its description states. So an edge that states x = 1 is good to ε there.
- **`[tolerance.measure]`'s claim rule covers volume, and its form does not transfer.** It works because the volume claim's author states a tolerance beside the bound. A length claim states none.
- **`[verdicts.bound]` already rules length claims**: `≤` holds where the length is "no more than ε past its bound", and `=` is both bounds at once.

## Why the body criterion fails

1. **It contradicts the storage we agree on.** It moves the two faces by ε and re-derives the edge as their crossing. But the reason to state the line is that the edge is *not* the pair's crossing. In the witness, moving the top by less than ε leaves the line x = 1 within about ε of both faces. What moves by a metre is the crossing, which this edge never was.
2. **It breaks ordinary parts.** The width ε/sin θ has no threshold. At an edge where faces turn by 5° it is 11.5ε, past the K·ε band, so no `=` claim to that edge could hold.
3. **Read literally, it breaks a box.** Moving two corners by ε each changes their distance by 2ε. So "no move takes it past" is never met by a true `=` claim at ε. My round 2 rule has the same defect.
4. **A drawn tangent joint** at r = 1 m would be known only to 45 µm, against a sketch that says exactly where it is.

**What it gets right:** its width covers every pick, because member order and rounding can only move the edge inside the strip. Mine does not detect a pick: moving the written values never shows that another member order would have put the edge 28.6ε away. So picks have to be cured where they are made. A reader cannot find them.

## One principle for volume and length

Yes, stated in points: **ε moves the points of the thing measured.**
- For a volume, those are the boundary's points as a set. Which face owns them is no matter, so the edge's place drops out.
- For a length to a cell, they are that cell's points, each good to ε. That is the ε already in `[verdicts.bound]`.

So `[tolerance.measure]` and `[verdicts.bound]` need no new claim rule.

## Bodies with no document

| Body | What is written | What the kernel can compute |
|---|---|---|
| From the API | the operator sequence and its arguments | the place; its rates too, if the caller builds at a dual or interval scalar |
| Imported | the file's printed curve, adopted | the place, to the import's tolerance; no rates, since there is nothing to replay |
| From a document | the recipe | the place; rates (`editor-core/src/stackup.rs`) and replay over a box (`drive.rs`) |

The body alone yields ε/sin θ. That is an upper bound on how far a pick could have moved the edge. It is useful as a diagnostic, never as a verdict.

## Badly conditioned crossings

Two slabs' tops that cross at a 3e-10 slope do cross where the written values say.
- **That the place would move a metre if a height changed by 0.3ε** is a sensitivity, which ERROR-DESIGN E4 already reports, with where it holds. It is no reason for the claim to be undetermined.
- **That rounding places it about 2e-5 m off** is a pick, and breaches the principle. The number owed is within ε of the written place, and f64 cannot show that here. A reader should say so. *Not yet*, and I am unsure of the means. An interval build shows the width. At f64 the bound is the rounding over the sine, not ε over the sine, and a stated line does not record which kind it is.

This is the weakest part of my answer, and it wants a row.

## What a user is told

- **At a tangent joint:** the distance as drawn. A claim on it is decided at ε like any other, and a pose or mate read off it is taken as it stands.
- **At the witness's x = 1:** the same.
- **At a bare shallow crossing:** the distance, with its rate where sensitivities are asked for. Where rounding alone could move it past ε, the answer says that it is not established.
- **At a closed edge's own vertex:** nothing. A pick there means the edge, as today.

## Does the storage wait for this?

**No (sure).** Under either criterion the kernel's own readers take one stated line, and no reader takes the pair's. The pair is still stored, so either criterion can be read later. Two sentences of PR 11426 must not prejudge it:
- `[edges]`: say that the statement is where this body trims its faces, and that every reader sees that one place.
- The body: drop the claim that a fillet follows the edge. The filleted solid is the same to about 2ε.

Ev's comment was made on that PR, so I would put the principle there as the second question. Its build is separate: the member-order pick, `PlaneDistance`'s use of a carrier's origin, and the rounding case are each a row.

## What moved me

- **Moved, against my round 2:** `[verdicts.bound]` already gives a length claim its ε, and the box-corner arithmetic shows that the volume rule cannot replace it. Both hold without reference to Ev's comment.
- **Moved, in wording:** from "written values moved by ε" to "what was written". `[intrinsic.epsilon]` moves points, and a value may be an angle or a count.
- **Conceded to the other designer:** their criterion catches picks and mine does not. That is an argument for curing picks at the source.
- **Not moved:** that a tangent joint and x = 1 are fixed. `[topology.body]`'s sentence is the reason, and it cuts against reading "a body is never a source of truth" as "its edges' places are no facts".
- **Their fallback, measuring from the sketch's point instead**, is open to a document's author. It is not open to an importer or an API caller holding only a body.

**If Ev prefers the body criterion:** the storage is unchanged. Length claims would then need a tolerance of their own, as volume claims have, or every shallow edge becomes undetermined.

**Missing context:** whether Ev has ever ruled on a dimension to a tangent point. I did not search for one.

