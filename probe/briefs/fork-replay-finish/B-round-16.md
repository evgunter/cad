## For Ev

**The counts do not yet call state 1, and they move my lean toward the first fallback (derivatives carried inside each number). One requirement of state 1 was hidden in the text we signed; it is stated below.** (likely)

- The counts' main fact: a build does about 2,600 arithmetic operations for every number it keeps. A table beside the body has to give every one of those intermediates a row or a tape entry and then throw it away. Derivatives carried inside the number cost nothing for intermediates: they live and die with the number.
- The hidden requirement: to drop a step's intermediates at the end of the step, the build must be able to list the numbers the step's result keeps. Nothing in the tree can list the numbers of a body today (the probe's earlier note: nothing maps an edge record or a pcurve row). Without that, the tape is kept for the whole build.

## For the orchestrator

**1. What the numbers decide, by thresholds stated before them.**
- *Ended:* the other designer's "tape at most 10× the step's output" (2,600:1; already dropped). My round-8 "the recorded build is at most 2× the plain `f64` build": counting alone is 2.86× on the corpus and 3.10× on the tour, before anything is written. I replaced that test in round 9, but I stated it first and it fails.
- *Held:* "the largest single step's transient memory is at most 2 GB", in tape form: 29.7 M ops × 16 to 32 B = 0.48 to 0.95 GB (computed from a measured count).
- *Ended for larger n:* filling rows operation by operation. 29.7 M ops × n × 8 B = 238 MB × n, over 2 GB once n > 8 (computed).
- *Not decided:* the signed time test (against one `f64` record plus n dual runs). It needs today's dual run time and n.

**2. What state 1 costs.** Assumptions, each marked:
- (A1, would have to be made true) Every operation result in a step has a tape entry until the step ends; the tape is then pushed one parameter at a time (ops × 8 B working space, reused) and dropped. This needs the step's kept numbers listed at the step's end, so each gets a lasting identity and row. Nothing maps a body's numbers today (`M27-Q0-note.md`, point 2b). The geometry traversal that moves a body (`topo::transform::map_isometry`) maps by meaning, not number by number.
- (A2, true in the tree) Steps exchange only node values, held objects (`M27-Q0-note.md`, point 4), so no step reads another's intermediates.
- (A3, assumed) 16 to 32 B per entry; n up to about 10.

| | ops (measured) | largest step (measured) | transient tape, A1 (computed) | whole-build tape if A1 fails (probe's figure) | kept rows, n = 10 (computed) |
|---|---|---|---|---|---|
| median document | 1.34 M | not given | at most 21 to 43 MB | 21 to 43 MB | 1,383 × 80 B = 0.1 MB |
| tour plate | 6.13 M | 3.04 M | 49 to 97 MB | 98 to 196 MB | 0.26 MB |
| largest document | 104.3 M | 29.7 M | 0.48 to 0.95 GB | 1.67 to 3.34 GB | 5.3 MB |

- Time (assumed, from the measured floor): a taped build is at least 2.9 to 3.1× `f64` for the bookkeeping alone. Writing the entries adds more: the corpus tape is 10 to 21 GB against 2.31 s of `f64` work, so memory traffic alone is likely another 1 to 3× (assumed). Each push reads that tape once per parameter. I expect a taped build of 4 to 6× `f64` plus n pushes of roughly 0.5 to 1× each (assumed, not measured).
- The first fallback on the same counts: no tape, no listing, no identity. Each operation does K more multiply-adds; a body holds 1 + K numbers per kept number (largest document: 65,738 × 8 B × (1 + K), under 5 MB at K = 8, computed). Its time is priced by today's dual run against `f64`, which the probe has been asked for.

**3. The signed text.** No sentence of the state-1 text changes. One condition should be worded otherwise. "Memory and time hold" becomes: "the largest step's transient memory is at most 2 GB where the build can list the numbers a step's result keeps, and otherwise the whole build's tape is at most 2 GB; and the build takes no longer than one plain `f64` record plus n dual runs." On the second wording the largest corpus document fails at 24 B or more per entry and passes at 16 B.
- For Ev to weigh, since it bears on the type argument I made in round 12: the listing state 1 needs is the same "visitor over every stored record, kept in step by hand" that I counted against a parallel table in round 10. If it has to be built anyway, it also makes the literal `(d, certify(b))` split possible from an inline build. If it is not built, state 1 is the whole-build tape.

**4. What I need from the read notes before calling the state.**
- Whether the numbers of a node's value can be listed, or what building that takes (decides A1).
- The wall time of today's dual run against `f64`, with gates and without (prices the first fallback and the time test).
- The distribution of n (K for the fallback; whether n > 8 occurs).
- Which certificate fields hold scalar-typed numbers (under the fallback they would hold derivatives).
- Bytes per tape entry as the probe would actually write one (16 against 24 decides the largest document if A1 fails).

**Where I stand:** state 1 if A1 can be made true at a cost the owner accepts and the time test passes; otherwise the first fallback, which these counts favour on both memory and time. Unsure which; I would not call it before the notes above. I expect the other designer may read the counts as passing state 1 on memory; A1 is the point I would ask them to answer.
