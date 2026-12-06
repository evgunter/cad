## For the orchestrator

My recommendation to Ev is as in round 16 (state 1 not yet called; lean toward the first fallback), so no `For Ev` section.

**1. What moves me, and the question put to me.**
- Moved by the other reply: "summed over the tour and the dual corpus" in the time test (one n = 1 document should not send the kernel's design to a fallback); the point that a `Copy` number cannot release its row, so fill-as-you-go rows live to the step's end; and the weight they put on numbers entering from outside the scalar. I had that last one as a footnote and it deserves to be near the top of the list.
- Not answered in the other reply: who lists the numbers a step's result keeps. Their assumption "intermediates have rows only inside their step" needs exactly that, and their table's kept-rows line counts stored numbers the probe found by reading `Debug` output, which is not something a build can do.
- **Does the first fallback have the same hole at the same entries? Yes, and the hole belongs to neither way of keeping derivatives.** (likely; unsure on how much of DL5.2 is built)
  - The three composite functions are not a hole in either state. They are methods of the scalar trait. `Probe` hands them to `f64` bodies because `Probe` records nothing; a scalar that carries or records derivatives implements them, as today's dual does. Under the fallback that is the dual's existing code; under state 1 each needs its local derivatives written down, or runs its generic body at the recording scalar.
  - Bracket reads followed by `f64` math are decisions and margins. They leave the scalar and do not come back (DL5.1), so they make no stored number.
  - The real entries are numbers computed in concrete-`f64` code and then stored: the offset fit, fitted pcurve rows, whatever re-enters by a `from_computed`-style door. Today's dual does not carry a tangent through these either. It never runs that code: its lanes there are absent, and where the result is needed it refuses typed (`ApproxLaneUnsupported`, "cannot lift"). So the hole exists today, as refusals.
  - It belongs to "one gated build at a scalar that also runs the certifying code", which both state 1 and the first fallback are. The only difference is how the hole shows: under state 1 a number with no identity has no row by construction; under the fallback every re-entry door must set a poison derivative, and one that forgets reads as zero. That is a point for state 1.
  - What would separate the states from *today* is whether one gated build reaches such entries on paths today's dual avoids. That is a count the probe can make (item 2 below).

**2. Where I stand, one line each.**
- State 1: if the build can list a step's kept numbers at a cost the owner accepts, and the time test passes. Unsure; I put it below even.
- First fallback: otherwise, and it is where I lean on these counts (no tape, no listing, intermediates free). Unsure.
- Last fallback: only if no payload-carrying scalar can certify.

**3. One wording for state 1's condition.** The other designer's, with one clause added:

> memory and time hold: the build can list the numbers a step's result keeps, so that each step's working rows or tape are dropped at the step's end; with that, the largest single step's transient memory is at most 2 GB; and the build with its rows filled takes no longer, summed over the tour and the dual corpus at each document's own n, than one plain `f64` record plus n dual runs.

I drop my "otherwise the whole build's tape is at most 2 GB" alternative: the largest document fails it at 24 bytes or more per entry, so it is not a state worth conditioning on. If the listing cannot be had, state 1's condition fails and the first fallback stands. I expect the other designer can sign this; the fact that decides is item 3 below.

**4. What the read notes must say, merged, in the order that decides most.**
1. **Can a scalar that carries extra data beside its value hold the gates' certificates and certify as `f64` does?** No: the last fallback, whatever else.
2. **Numbers entering from outside the generic scalar.** Which entries produce *stored* numbers (not decisions), how many stored numbers trace to one, whether any lies on the path of a measured quantity in the corpus, and what today's dual does at each (carries a tangent, refuses, or never runs it). If one gated build forfeits sensitivities that today's dual delivers, that weighs against both state 1 and the first fallback together.
3. **Can the numbers of a node's value be listed** (a visit of every stored scalar in a body, an edge record, a pcurve row, a certificate), or what building that takes? Decides state 1 against the first fallback.
4. **Today's dual wall time against `f64`**, with the gates and without. Decides the time test and prices the first fallback.
5. **The distribution of n.** Sets K for the fallback, whether n > 8 occurs, and how rows are filled.
6. **Which certificate fields hold scalar-typed numbers.** Under the fallback they would hold derivatives.
7. **Bytes per tape entry as actually written.** Matters only for tape-mode headroom now.

- One check on my own item 1 bullet about the composites: I have read that `Probe` delegates them (the probe's note) and that `Dual` is a full `Real`; I have not read the dual's bodies for those three functions. If the dual also delegates them to the value channel with a hand-written tangent, the answer is the same.
