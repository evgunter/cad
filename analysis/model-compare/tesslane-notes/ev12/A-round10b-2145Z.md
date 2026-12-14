TESSLANE fork 12, designer: what addendum 12 and the supplement change in my round 10 reply (already sent). Read only those two files. Nothing run.

**1. The end vertices, without a tolerance, and without identity 1.** The trace changes my means for the ends. Under one division, interior chord points are division points, and a rim's ends are its own, never imported into another rim and never columns. So near-equal *ends* of two rims (8v1 against 18v1, an ulp apart at π/2) produce no near pair at all: neither becomes the other's point. The one comparison left is an end vertex against a division point near it, which would leave an end piece of about 1e-16 and a degenerate triangle. I would settle it the way the ratified clearance bullet already settles nodes near the boundary, with no ε and no new constant:

> a division point closer to a rim's end than `BOUNDARY_CLEARANCE` of the division's step is not laid on that rim; the end serves

and the division is counted so that an end piece of up to 1 + `BOUNDARY_CLEARANCE` steps still meets each rim's own step. That is a derived number, written as derived. The column at that division point stays, since columns don't read ends.
- This is the clearance bullet's own rule ("a node near the boundary is not laid, and the boundary point already there serves"), applied to chord points.
- It replaces both identity 1 at ends and the ε band. The 40/79 pair at π/2, which the trace shows no exact quantity can decide, is then decided by a distance in steps, not by sameness.
- I withdraw "the body's ε band at ends" and "identity 1 first at ends". Identity 1 is no longer needed by either means.

In the sentence's means, after "each such rim takes the division's points inside its arc, and its own two ends", add: "a division point within `BOUNDARY_CLEARANCE` of its step of an end is not laid on that rim".

**2. The schedule note: feasible, so one division is the means, and the identity arm stays the fallback only.** Its condition (an edge whose face across reads the span) fits the sentence as written. A rim's "count asked" is then its finest piece's turn-equivalent count, and "the largest count any rim asks" already covers that. Its three costs are unit items, not text:
- `MAX_COUNT` is re-checked on N;
- N is read after `short_loop_floors` and `coincident_end_floors`;
- the patch memo's key needs reading.

One addition to §6 (ratified text): the floors' comment, if it says the floors set a rim's final count, now reads "a floor on the run's N".

**3. The rimless face: I take the other designer's "no words owed", on one condition.** The means must read "the lattice's columns are its run's division", so that a face with no rim has no run and the clause is empty. If the means says "the lattice's columns are the division's points" without "its run's", I keep my clause. In my round 10 sentence I'd make that edit: "…the lattice's columns are its run's division points" and drop "a face with no such rim keeps its lattice's own columns". The unit takes it as a pin, as the other designer says.

**4. The least set before Ev:** unchanged, except that item 5 (the near-pair trace) is done. Under one division it needs no more. The one-division arm should log, per rim: N, the end pieces as fractions of the step, and how many division points the clearance dropped.

**5. Agreed:** the supplement's caution that the 5 unguarded refusals are attributed to pole rows by inference. The guarded-then-lifted runs cover it.
