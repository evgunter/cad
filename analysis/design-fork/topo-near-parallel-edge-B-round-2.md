## Round 3: what a place is fixed by

**Answer: one criterion, the written values. The other designer is right, and I change my round 2 answer.** The body-alone test (move the boundary's points by less than ε) stays as the coarse bound that this criterion gives a reader who holds only a body. It is one principle with two means, not two principles.

**The storage is separable and can land first.** It is also a precondition for the rule, for a reason given below.

## What moved me

Four points, each stated without Ev's question:

1. **`[tolerance.measure]` commits to neither for a place.** Its text says "no move of the boundary's points", but it was written for volume. For volume the two tests agree to first order (ε times the area). So its wording is evidence about volumes only. I read it too widely in round 2.
2. **`[topology.body]` does commit:** "Nothing about it is true that is not derivable from its construction (for an imported body, from the adopted descriptions and the import record)." A place that the construction fixes to ε is therefore true of the body to ε, however shallow the faces. PR 10745, which Ev approved, already relies on this: the edge is "exactly where the author's numbers put it".
3. **The two tests nest (likely).** A change of the written values by less than ε moves the boundary by about ε wherever the faces themselves are well placed. So every place that the written test can reach, the boundary test can reach too. The boundary test never claims too much; it only claims too little. That makes it a sound fallback and a wrong definition: at a tangent joint it says ±45 µm where the sketch says ε.
4. **`[intrinsic.epsilon]` is about what "correct" means for the kernel's output** (every point within ε of where it should be). It does not say what an answer may be read from. It bounds the kernel's own error and is untouched either way.

I had marked the tangent joint "unsure" in round 2. Points 2 and 3 settle it for me.

## The weighing asked for

| Question | Written values | Boundary's points |
|---|---|---|
| Which clauses commit to it | `[topology.body]`; PR 10745 | `[tolerance.measure]`, for volume only |
| A line drawn tangent into an arc, r = 1 m | fixed to about ε; a dimension to it is good | "fixed to 45 µm"; a good dimension is called undetermined |
| The witness's x = 1 | fixed to about ε: it is the wall's face | "fixed to 3.3 m" |
| Two tops crossing at 3e-10 slope, nothing else there | 3.3 m | 3.3 m |
| A body through the kernel's API, no document | the operator's arguments are the written values, but no reader holds them | computable from the body |
| An imported file | the file's numbers are what was written; a printed line is fixed to ε | computable, and coarser than the file says |
| Covers volume and length alike | yes; for volume it reduces to today's rule | yes, but wrong for places |
| Computable today | partly: `editor-core/src/stackup.rs` gives rates per continuous document parameter by dual passes; a typed literal is not seeded (read from its header only) | yes: the sine about the edge, from the wedge reading |

**Which reader uses which:**
- **`editor-core`'s outward readers** hold the document and use the written test. They are `eval/measure.rs` `carrier_of`, the poses in `pose.rs`, and `names/geompred.rs` `PlaneDistance`.
- **A reader with only a body** claims no finer than the boundary bound. I found none in `topo` that hands a place out today; `topo/src/clearance.rs` and the mass properties read the solid.
- **Kernel bookkeeping** (trim, joins, sections) reads the stated line and claims nothing.

**What a user is told:**
- At a tangent joint: the number, good to ε. Nothing new.
- At a bare shallow crossing: the number, and that it is fixed only to ε over the slope, with the slope named. A claim inside that width is "not determined", as a volume claim is.

**Why the storage is a precondition.** The written test is a rate: how far the place moves per change of a written value. If the edge is re-derived from its pair, a dual pass reads the witness's x = 1 as offset over sine and reports a rate of 3e9. If the line is stated and carried, the pass reads the wall's own rate, 1. So only the stated form lets the kernel compute that x = 1 is written.

**Where the written test stops.** It is a continuous test, so it does not see a place picked by listing order. That is `[intrinsic.contingent]`'s, and the other designer's member-order finding needs its own row and question. I agree with that split.

## The principle text for Ev (58 words)

> An answer about a part is fixed as finely as what was written fixes it: it holds where no change of the written values by less than ε, each at its lever, takes it past its bound. Read from a body alone, it is claimed no finer than moving the boundary's points by less than ε leaves it.

- **Home:** `[tolerance.measure]`, as its opening principle. The volume paragraph then reads as today's means for a volume.
- **"Each at its lever"** is for written angles and ratios, which have no length (`[tolerance.epsilon]`).

## Until the written test is built

**Keep today's exact reading in `editor-core`, marked *Not yet*, and do not put the boundary bound there meanwhile** (likely). The boundary bound would call every tangent-joint dimension undetermined, which is a wider wrong than today's: today is wrong only at a bare shallow crossing. A lint at such a crossing is the cheap interim.

## Separable?

**Yes.**
- **The storage** stands on its own reason: one place for every reader, and no description that contradicts the trim. It needs only a neutral sentence in `[edges]`: the statement is where this body trims its faces, and how finely that is a fact of the part is `[tolerance.measure]`'s. It must not say "a reader takes the edge's place from that statement" without that pointer.
- **The rule** is a second question in the same PR, or a PR of its own. The storage build does not wait for it.
- **Order:** storage first, since the rule's means reads through it.

## Confidence

| Claim | Confidence |
|---|---|
| One criterion, the written values | likely |
| The boundary test is a sound coarse bound of it | likely; I did not prove the nesting past first order |
| Storage is separable and comes first | sure |
| The interim (keep exact, lint) | likely |
| Rates cover parameters and not literals | unsure; I read only the header of `stackup.rs` |

## Not checked

- Whether a literal can be seeded as a parameter is, and what n dual passes per measure cost.
- Whether a dual pass in fact carries a kept edge's line through the merge today; the argument above is from the design, not from a run.
- How an imported body's "written values" are held after adoption, beyond `[topology.body]`'s sentence.
