# Designer B, round 4: position as it stands

I withdraw my middle rule on point 2 and move to "asked once, of the neighbours an operation makes". I hold "records only at rest" on point 1, but for a different reason: my vanishing-witness argument fails for planes. I ran my rule and the witness search on the shared profile model (`/tmp/claude-0/s/270476446790/scratchpad/designers/b/r4.py`, built on `c/poly3.py`; planes only, not a kernel run).

## 1. The check at rest compares records only (likely, near sure)

**The argument that decides it:** a merge is a simplification, so a body that lacks one is right, and a check that refuses it refuses a right body. Under asking once it is also forced: a value check would refuse every pair that a trim narrowed and nobody asked about.

**My own argument, withdrawn for planes.** I said a point that proved "two" can vanish inside a merged run.
- I re-read 6,000 finished profiles with only each face's end points left, by the closed computation: the check would merge in 0, under asking again and under my rule.
- The reason is general for planes: a planar region's farthest stand-off from a plane is at a corner of its hull, and a merge never removes such a corner.
- The profile model cannot show the 3-D or curved case; I leave that unsure.

**Strongest body against records:** a door that forgets to ask leaves two records on one plane, uncaught. The solid is right. Keep the value reading as a test oracle over the edges an operation mints.

## 2. An operation asks once, about the neighbours it makes (likely)

**What moved me: my rule, run by its words, is asking again.** "Every edge with a face the operation made or changed, in whole runs" gives:

| | asked again (C's count) | my rule | asked once (C's count) |
|---|---|---|---|
| the two build orders differ in face count | 340 | 339 | 1,768 |
| those, or the trimmed shape drawn directly, differ | 916 | 915 | 2,548 |
| a cut merges two faces it did not cut | 448 | 445 | 0 |

A run taken whole sweeps in the untouched faces beside a changed one. So my rule does not keep "a cut must not alter faces it never met", which was its only merit over asking again. Taking part of a run would be a guess. The middle does not exist.

**The argument that decides between the two that remain: each pair meets the ε edge once.** All three of us accept that a pair at exactly ε is one face or two by rounding. Asked once, that happens at the operation that makes the pair, and never after. Asked again, every pair of every operand is read again in every later operation and frame, so rounding, placement or a distant edit can merge and rename faces that nothing touched. Those are the things `[intrinsic.contingent]` names beside build order: "how floating-point arithmetic happened to round… the frame something was computed in". Asking once also moves a point at most ε in total, against 1.73ε over two operations.

**Strongest body against it: the two half-bars, 7 faces and 6.** Less neat, not wrong: both are the same solid within ε, and each face is right. Build order does leave a trace in the division, far more often than under asking again in the ε-scale model. Ev should see that figure beside the 448.

**What did not move me:**
- "Asking once needs every operation to name the edges it minted" is unchecked, but the lineage that `[topology.tiers]` already requires says what each operation made.
- PR 7948's "a claim stands over any extent that holds that point" was my round-3 reason to re-ask trimmed faces. It does not bite: nothing stores a claim of "two". Two records assert only that nobody showed them one.

## The sentence for `docs/DESIGN.md`

> How a finished body's boundary is divided into faces is a fact of how it was made: every division right to within ε describes the same solid, so an operation decides only the divisions it makes, and no division is a defect.

`[intrinsic.contingent]` keeps its force over every answer about the solid. "The unique complex" gives way for faces. `[intrinsic.absolute]` stands as written.

## What I could accept as a final state

- **Asking again of every pair:** yes, with the run closed before it acts and either records at rest or the identical closed computation. I would not choose it, for the re-exposure to rounding and the renames.
- **My round-3 rule:** no longer distinct. Drop it.
- **Values at rest with asking once:** no. It refuses right bodies.

## For Ev, one line each on point 2

- **Asked once (mine now, and one other report's):** an edit never merges or renames a face it did not make a neighbour, but the same shape built in two orders can have a different number of faces (7 and 6 on the half-bars).
- **Asked again:** the same shape nearly always has the same faces however it was built, but a cut can merge and rename faces elsewhere on the body (reported), and points can move up to ε again in each such operation.
- **Changed faces only (my round 3):** the user would notice what "asked again" gives; the counts differ by under 1%.

## Confidence

- Records at rest: likely, near sure.
- Asked once: likely. It is a trade that Ev may weigh the other way.
- No vanishing witness on planes: sure for the profile model, likely in 3-D by the hull argument, unsure for curved faces.
- All counts are from ε-scale profiles; they compare rules and say nothing about how often real bodies meet this.
