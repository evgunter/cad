## Recommendation (likely)

**I move to the other designer's answer for the split: the place is decided, not picked, and a dimension to that edge answers x = 1 with the decision reported beside it.** I keep one thing from my own: a place that is *computed* at a shallow angle with no decision behind it carries a width, and a claim inside the width is not determined. So there are three kinds of place and three answers.

## 1. What moved me, and whether my argument was answered

My round 4 argument was that the written values do not fix the place, so no outward answer may read it. Three facts answer it, each stated without Ev's question:

- **The tolerance is a written value.** `[tolerance.boundary]`: "ε belongs to the document." So "the corner is on the plane at this ε" is a reading of what was written, not something added to it. The run shows the dependence directly: x = 1 at ε = 1e-9, x = 0 at 1e-11.
- **Every document within ε that builds gives the same place.** Rows 1 and 2 of the other designer's run (corner 0.3ε above, corner 0.3ε below) both give x = 1. Past ε the split refuses, and past the band the edge is elsewhere. My "±3.3 m" was the instability of the exact reading, which `[verdicts]` disclaims. At the document's ε the place is flat.
- **The design's stated treatment of a Zero decided from values is build, answer and report** (`[coincidence.door]`: "the `f64` build glues it all the same … and the lint reports it"). I proposed a different treatment without a reason to depart from it.

**What was not answered, and I keep:**
- **The record is the whole cure, and it does not exist.** "No split listed a coincidence." Until it does, x = 1 is silent, and that is the breach.
- **The bare shallow crossing.** Two tops crossing at a 3e-10 slope with no corner near: no verdict decides that place, rounding moves it by about 20,000ε at f64 (the other designer's round 2 figure), and a written change under ε moves it a metre. Nothing is reported there, because nothing was decided.

I also withdraw "the dual rate is unsound" from round 4. Through a decided Zero the rate of 1 is the right rate for the part as decided.

## 2. What a dimension to that edge answers

**x = 1, and the split reports that it read the corner as on the plane, with how far the edge then stands from the exact crossing (the corner's height over the sine: 1 m).**

**Why that is not an accident presented as a fact:**
- **The accident is the coincidence, and the coincidence is what gets reported.** The corner 0.3ε off the plane is the near-miss in what was written. The edge's place is its consequence.
- **Given the decision, x = 1 is the only answer.** The top does not rise above the plane, so the floor begins at the wall's side. No other place in the strip is consistent with the verdict.
- **The author can settle it:**
  - Build the corner and the plane from one construction, or assert the corner on the plane (`[assertions.quiet]` lists "a vertex on a split's plane"). Then x = 1 is written and the finding goes quiet.
  - Move the plane clear. Then the edge is the crossing and nothing is reported.
- **Against Ev's sentence:** the location is not arbitrary. It follows from one verdict that the user is shown and can overrule.

**How a reader tells this edge from one exactly at x = 1:** it does not need to tell row 1 from row 2. Both rest on the same unproven Zero and both report. The edge that reports nothing is the one whose corner is on the plane by construction, and the record is what separates it. A mark on the body could not.

## 3. The principle, in four sentences

> No answer about a part turns on a place that the kernel chose by convention. A place is fixed by what was written, at the document's ε: by the written values, and by each coincidence that the kernel decides from them. Each such decision is reported unless the construction establishes it. A place that is computed, and that a change of the written values by less than ε moves by more than ε, is told with that width, and a claim inside the width is not determined.

| Kind of place | Example | A dimension answers |
|---|---|---|
| written | the tangent joint; A minus B's x = 1 | the number |
| decided | the split's x = 1 | the number, with the decision reported |
| computed, badly conditioned | a bare crossing at a 3e-10 slope | the number with its width; claims are three-valued |
| convention | a seam, a closed edge's vertex | nothing reads it |

**Clauses that change:**
- **`[intrinsic]`:** the new clause above.
- **`[coincidence.door]`:** a split records every corner that it reads as on its plane from values, whether or not pieces touch there.
- **`crates/topo/README.md`:** "a verdict of zero that only places topology is derived" is retired for that case. Its provenance is unchecked by either of us.
- **`[tolerance.measure]`:** the width rule extended from a volume to a length read off a computed place.
- **`[topology.conventions]`, no snapping:** the other designer's added sentence, that an edge through a held corner can stand far from the crossing.
- **`[edges]`:** the PR's bullet says the statement is where the body trims its faces.

## 4. Correctness within ε: a cell's place, or the solid's points

**The solid's points.** A cell's place is correct where it follows from the written values through the kernel's verdicts.

- This follows from the second sentence of the principle. In the split the edge is a metre from the exact edge and is still right.
- **It is not a separate decision, but it should be shown to Ev in the same question.** `[intrinsic.absolute]` says "within ε of what it describes" and can be read either way for a cell. One sentence there, pointing at the new clause, is enough.

## 5. How many findings the reported form adds

**By reading only. I ran nothing, since a count needs builds over a corpus and two other agents share the machine.**

- **Records** rise by one for each corner on a cutting plane. That is common: any cut through existing corners or a midplane.
- **Findings** should be few (unsure). `[coincidence.structural]`'s second rung proves a Zero that is an identity in the variables. A cut at z = 10 through a floor typed at z = 10 is one, and stays quiet.
- **A finding is left only where:**
  - the corner's height comes through a computed value (a rotation, a numerical routine's output, which is "one opaque symbol per call"), or
  - two different written numbers agree within ε.
- **The risk is rotated parts:** a cut through corners of a part placed at a typed angle goes through trigonometry. Whether the second rung sees through that is the thing to measure first.
- `work/borders/a-split-records-an-on-vertex-only-where-it-leaves-two-runs.md` is the row to measure under.

## Storage, and the reply to Ev

- **Storage stands unchanged:** the line in each chart, as the trim. It is the same record in A minus B and in the split.
- **Reply to question 2:** the other designer's draft is right, and I would send it. It says the kernel decided the place, that it cannot do better without reading a sign inside ε, and that the fault is the silence. I would add one sentence: at a shallow crossing with no corner near, nothing is decided, and there the place is told with its width.

## Confidence

| Claim | Confidence |
|---|---|
| Decided, answered and reported, for the split | likely |
| The computed kind needs its width | likely |
| Findings stay few on ordinary parts | unsure |
| Correctness is of the solid's points | likely |

**Missing context:** whether the second rung proves corners of rotated parts, and what a boolean's unrecorded Zero does at a shallow edge (`work/borders/a-boolean-zero-decided-and-consumed-in-place-reaches-no-row.md`). I built nothing and changed nothing in the clone.
