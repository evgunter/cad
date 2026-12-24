# Designer A, round 4

**Position.** The check at rest compares records only (**moved**). A later operation asks again of every run that holds a face it made or changed. That is B's rule by its words, and it gives the same bodies as my "every pair" (**held in substance, wording taken from B**).

New model: `/tmp/claude-0/s/270476446790/scratchpad/designers/a/r4.py`. Two sets of 20,000 folded profiles, runs closed: one drawn at the scale of ε, one with faces 100ε to 10,000ε wide, folds of 1e-5 to 1 rad, a quarter of them exactly flat. Planes only, not a kernel run, and not a survey of real parts.

## 1. At rest: records only (likely, near sure)
**What decides it is C's argument.** A merge is a simplification, so a body that lacks one is still described rightly, and `[verdicts.consumers]` makes only a contradiction a defect. My value check broke the principle I had signed.

**B's vanishing point.** I looked for a body and found none among plane faces: reading each finished profile with only its end points disagreed in 0 of 40,000. For planes a stand-off is greatest at a corner that remains, so merging alone cannot hide it. Two ways are left, by reasoning only: a curved face, whose farthest known point can be an interior vertex that the merge deletes; and an edge join, which can remove a vertex standing up to ε off. So B's argument is possible but unshown, and I do not rest on it.

**Strongest case against:** a door that forgets to ask leaves two records of one plane, uncaught. The solid is right and the result less neat. Keep the value reading as a test oracle.

## 2. Asked again of whole runs that hold a changed face (likely)

| rule | face count depends on order: ε scale | the same, part scale | merges a pair, neither face cut: ε scale | the same, part scale |
|---|---|---|---|---|
| every pair (A) | 76 | 229 | 295 | 128 |
| whole runs holding a changed face (B, by its words) | 76 | 229 | 295 | 128 |
| only pairs with a changed face (B's "held whole is not asked") | 853 | 552 | 0 | 0 |
| only new neighbours (C) | 4,646 (23%) | 1,982 (10%) | 0 | 0 |

*Order* compares "build, then cut" with "cut, then build".

- **B's two sentences are two rules.** "In whole runs" is mine exactly. "Faces it held whole are not asked again" is another rule. It cuts a run at an untouched pair, so it can move a face beside an in-band neighbour, which is the edge shift that made us link whole runs. By reading, that brings `MissInBand` back.
- **What decides it: `[intrinsic.contingent]`.** The order of building should be no input. It changes the face count in 10% to 23% of these profiles under C's rule, and in about 1% or less under this one.
- **Strongest body against: C's cut that merges two faces it did not touch.** It is real. But in all 40,000 profiles every run that merged held a face the cut did change. The two were kept apart only because the run was undecided as a whole, and the cut settled that run. So it is not a cut at the far end altering unrelated faces. The result is right to within ε, and reported. Drift, 1.73ε over two operations, is within PR 8544's bound per operation.

## The sentence
> How a finished body's boundary is divided into faces is a question about the solid and the surfaces it wears: an operation asks it of each run of neighbours that holds a face it made or changed, and the order of building is no input to it. Closeness is not transitive, so more than one division can be right, and none is a defect.

`[topology.conventions]` takes the second half in place of "unique". `[topology.tiers]` returns to my round 2 text (records, no value). `[intrinsic.absolute]` keeps my round 3 addition.

## What moved me, and what did not
- **Moved:** the simplification principle, on 1. The equal counts, on B's wording for 2.
- **Not moved by "asking again only reduces the dependence" (C).** True, but 76 against 4,646, and 229 against 1,982, is the point.
- **Not moved by PR 10745 as a parallel.** It objects to a cut *refusing* a sound body. This merges and reports.
- **Conceded to C:** asking once is simpler and moves less.

## Others I could accept
- **C's**, as final: every body it gives is right, only less neat. **B's by its words** is mine. **B's narrow reading:** no, unless a run is left whole when it holds an untouched pair. That variant merges no untouched pair and depends on order in 371 and 357, and I would take it as the compromise if Ev dislikes untouched merges.

## For Ev: what a user would notice
- **Mine, and B's by its words:** after a cut, a few faces now within ε of one plane become one, sometimes including two the cut did not reach; it is reported, and a reference to them must be re-bound.
- **B's narrow reading:** only faces the cut reached can merge; by reading, a cut beside a finely faceted round may sometimes refuse.
- **C's:** a cut never merges faces; the same shape built in another order can have a different number of faces, and an exported part can come back with fewer.

**Confidence.** 1: likely, near sure. 2: likely; it weighs neatness by order against leaving faces alone, so it is properly Ev's. Unchecked: curved faces, and that each operation's lineage names its changed faces. If it cannot, asking every pair gives the same bodies.
