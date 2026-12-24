# Designer A, round 1

## 1. Phase 0: it is a pinch, and the other report's algebra misses it

**Answer.** The root is right and the reading of it is not. At phase 0 one wall has no normal at the root, so the sine jumps there and does not pass through zero. (Sure, in the numpy model; no kernel run.)

**From the formula.** Let `A(v) = (1−v)·A0 + v·A1` be the arriving wall's side derivative at the strut, `B(v)` the leaving wall's, and `d` the strut direction. The other report's product is `det[A(v), B(v), d]`, the *numerator* of the sine. It is zero when A and B are parallel, and also when A or B is itself zero.
- At phase 0, A0 = (0, −30) and A1 = (0, +11.31), so A = 0 at v = 0.7262. That is exactly the report's root.
- Just below the root the arriving wall's normal is (−0.34, 0, 0.94), and just above it is (0.34, 0, −0.94).
- All four struts do this, at 0.726 or 0.780.

**Both kinds of wall agree.** With today's weights, the wall's derivative at the strut is the same `A(v)` plus a multiple of `d`: the term `v(1−v)·w₁′·(p₁−p₀)`, where p₀ and p₁ are the strut's ends and w₁′ is the arc weight's slope there. Its cross product with `d` is unchanged, so roots, pinches and signs are the same under PR 10406.

**How common.** A pinch is a special placement, one angle per side of the corner. But it is the boundary between two *open* ranges, and one of those is invalid geometry. I swept the phase in 15° steps and counted self-crossings in level sections of the whole body. Both kinds of wall gave the same table:

| Circle's phase | At the struts | Level sections cross themselves |
|---|---|---|
| −180° to −60° | no turn | no |
| −45° to −15° | flat turn, on two or four struts | no |
| **0°** | **pinch, all four** | no |
| **15° to 75°** | **fold, all four** | **yes, 2 to 10 crossings** |
| 90° | pinch, all four | no |
| 105° to 135° | flat turn, on four or two struts | no |
| 150°, 165° | no turn | no |

- **The rule** (for this case, a corner joined to a smooth point; signs from the algebra, crossings from the sweep). The strut *folds* when the smooth point's tangent lies in the range opposite the corner's fan of tangents. It *pinches* on that range's two ends. It turns *flat* on part of the rest. For a right angle the fold range is a quarter of all directions.
- An axis-aligned rectangle with a circle at phase 0 or 90° lands exactly on a pinch. So it is rare as a set, and common as drawn.

**A danger for the split.** A fold also has one simple root, so a split that looks only at the sign would cut 15° to 75° and could finish self-crossing bodies. The gate does not ask the embedding question yet, and today's mixed refusal stops these bodies by accident. **The cut must first decide that the faces meet flat there: `A·B` definitely positive, with both derivatives definitely nonzero.**

**The probe at phase 0 or 15° could pass and prove nothing.** The reader's regularity test (`RowRegular`) asks only that a normal does not vanish *everywhere* along a span. A pinch may therefore read as an ordinary closing crease (read, not run). Please probe −30° as the positive case, and 0° and 45° as controls that must refuse.

**What the final state does at phase 0.** It refuses, with the *same* story as a fold. This changes my first report, which called a pinch "valid but unbuilt". What moved me is the table: a pinch is the exact boundary of the flat-or-fold decision, and `[tolerance.recourse]` gives exactly-on and in-band one story.
- The refusal names the two sections and says that this side runs opposite to the piece it is joined to.
- It offers `wrap`, which builds this pair, or another start.
- In the Loft tool the person should not meet it, provided the pre-fill counts `in_order` as not building here. PR 9154 fills `wrap` where `in_order` does not build.

## 2. Where the cut is made: I move, in part

- **I concede the timing.** An end-of-build stage is too late. The shared row's certificate refuses a turning row (`ContactTurns`), so the loft would first store a lesser one-wall description and then cut it. The cut belongs where an edge is given its at-rest description, and each piece is then described as what it is.
- **I hold the scope.** "The door that states the shared row" is too narrow. The tilted D and the elbow turn on a cap's rim, which is no shared row, and an imported edge is neither.
- **Proposed:** one cutting operation, called by whichever door gives an edge its at-rest description, import included. Tier 3's refusal catches a door that forgot.

## 3. Recording: yes, as the cut's own record

- Naming needs to know which edge became which pieces and at which vertex, as it does for a join. So the operation returns that, and the loft's `seam_edges` holds each strut's pieces in order.
- The viewer reads this. I would add no separate list of "turning seams": it would state one fact twice.
- I would raise no warning either. An L whose notch opens turns with no twist, so a turn is not evidence of a mistake.

## 4. Ratified text

We agree on DESIGN `[topology.conventions]`, on C7, and on nothing in PR 9154 changing. I accept the other report's extra edit to `crates/topo/README.md`, "Edges at rest are maximal". What differs:
- **C7 and DESIGN must say "through flat"**, meaning the faces share a tangent plane there and leave the edge to opposite sides. "Where that changes, a vertex stands" also covers folds.
- **"Every solid a match defines builds"** should go from the PR body. Some matches define walls that cross.
- **A touch that returns to the same side** gets no vertex. By PR 9884 it is one crease to within ε, and its refusal today is already filed (`a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease`). The other report puts it under the same rule and refuses it until a case arrives. Today's behaviour is the same, so only the wording differs.
- **DESIGN `[edges]` and SELECT-DESIGN GS-Q2:** I still propose the small edits in my first report.

## Where it stands

- **My argument on phase 0** was not answered, because the other report had not seen it. It now stands on the formula and on the count.
- **What moved me:** the certificate's order (2), and my own table (the pinch's standing).
- **Possibly still split:** the scope of the cut (rims and imports), a separate list for the viewer, and the touch's wording. None changes the question for Ev.
- **For the PR's example,** use phase −30°, not 0°, and show 0° as what still refuses.
- **Confidence:** pinch and fold sure in the model; the standing of a pinch likely; flat pieces passing tier 3 likely, pending the probe.
- Script: `/tmp/claude-0/s/229924427431/scratchpad/designer-a/r.py`.

