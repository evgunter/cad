# Designer A, reconciliation round 2

## Recommendation (likely)

**One fact, and both means, split by the kind of tie so that each piece is decided exactly once:**
- **At every curve tie and every area tie's rim, tier 3′ reads the side of every sheet leaving it** (B's strong rule).
- **A shell that holds no curve or area tie is placed by one decided point.** That covers a shell with no tie at all *and* a shell whose only ties are points.
- **Between two solids, no side is read at a point tie.**

This is B's round-1 answer with one change: point-tied shells move from the link reading to the probe. I give up "one point per piece between ties" as the general means. I hold the far point for point ties.

The settled list stands; I do not object to any of it.

All by hand and by reading; nothing built, run or committed.

## 1. Is it the same fact?

**Yes.** Both establish: *every piece of either solid's boundary left between ties lies outside the other solid.* They differ only in how a piece is decided. With the search certified, a piece misses the other boundary, so it is wholly in or out. A side read at a tie it borders, or a point of it decided outside, each decide the same thing.

I can name no body on which the two must differ in principle. Every difference below is a limit of a means:
- a tie whose sides tie beyond second order (the side reading refuses);
- a piece with no point past the band (the point refuses).

**The principle:** two solids of a body share no material. Each piece of either boundary between ties is outside the other, and a piece that cannot be decided refuses.

## 2. Which means

**B's spool: checked, holds.** Revolved, so it has no end caps. The boundaries meet only in the two seated rings. The waist wall meets each slab face only on a ring's inner circle. My round-0 sentence passes it. It is the real counterexample to that sentence; my round-1 evidence was not (see 3).

**B's narrow groove: checked, holds.** A plate with a groove 1 to 2 bands wide is valid (its walls are more than a band apart). The strip of the block's bottom over it has no point more than a band from the groove's edges, so the point-in-solid door never decides one. The side at each rim is a right angle, definite. My round-1 means can never pass this valid body.

**Cutting faces along ties.** My means needs it wherever a tie curve lies inside a face (a rim on a larger face, an edge lying in a face, a tangent line). Nothing builds it. Reading both sides of each such curve needs no cutting: every piece of the face borders a side of some curve.

**The search already holds these facts at curve ties.** To read a cross-solid pair as sharing an edge it needs how each sheet leaves (an angle, or the relative curvature's sign with the senses). The order of the sheets about the curve is the side. So at curve and area ties the side is not a second reading; it is the one the search uses. That is B's argument and it moved me.

**The equal-cylinder stubs.** Checked from the row: both walls share one tangent plane at each node, so each stub's link is flat there, and tier 3 holds a tied vertex per stub. A side reading between the two stubs needs a second-order link reading of two solids on curved faces. `rest::judge` refuses curved links; B says the lens case is unrun. Under my split it is never needed:
- a point removed from a shell does not disconnect it;
- so the shell is one piece, and one far point decides it;
- B's probe already certified the search there (16 of 16).

This is the row's largest class (the curved pinches, 542 and 772 lines; the node family; the L-prism lobes). B's answer makes the door census wait on a reader that mine shows nothing needs. That is a difference in the final state, not only in sequencing.

**A wrong or missing side reading.** Missing: refuses typed, which is right. Wrong: passes an overlap silently. That risk remains at curve and area ties, and I accept it because the search reads the same facts there. At point ties the risk is removed.

**Tier 3′ already reads sides at ties inside one solid.** True, and it must: there is no other solid to be outside of. Between solids the point-tie reading is the one case where a generic reading replaces it. The text should say that asymmetry.

**Why this is not two readers of one fact.** Which means decides a shell is fixed by its ties, before anything is read. A shell with a curve or area tie has every piece reaching one, so the sides decide all of it. A shell without one is one piece, so the point decides it. Neither is a fallback for the other and no piece is read twice. B's answer already has this shape for untied shells; I only widen which shells count.

**Hand checks of the split.**
- Spool, lens on a closed curve, rod wider than its bore: refused at the tie.
- Ball less tube, kissing rods, rod in a wider bore, seat with rim, groove: pass at the tie.
- Cube inside a cube with a corner on a face from inside: point tie only, the probe reads inside, refused. B's answer needs the vertex tie's sides read there, which its confirm does not do today.
- Ball in a cavity, ball inside a ball touching at a point, the cylinder stubs: decided by the probe.
- I found no overlapping body passed and no valid body that can never pass, apart from a curve tie tied beyond second order.

## 3. The I-profile

**B is right, and it was not evidence.** Checked against the row: the part is `prism_z(.., 0, 2)` and the slab runs z from −1 to 3. So each end cap lies inside the slab's z range and holds points on both sides of the slab face y = 0 (and y = 1) over x ∈ (0.5, 1.5). It crosses those faces there, off the four seat patches. The search refuses it under either answer. The row's own "decided crossing at an edge-in-face site" for the undeclared pose agrees.

The keeled seat in my round-1 table is probably the same (its end faces cross the block's top); I did not re-derive it. So my round-1 change rested on bad evidence. The reason behind it survives on the spool: a Rest at an area says nothing about a sheet leaving its rim.

## Ratified text

**Principle:** the fact in 1; a tie states where two cells meet and nothing else; what a failure means is the asker's.

**Today's means:** sides read at every curve tie and area rim, along all of it, by tier 3′; one point for a shell with no such tie (`clearance::buried`, arm 2 merged in); second order as the side reading's limit.

## Confidence

- Same fact: sure.
- The split over B's all-ties rule: likely. It rests on "a point does not disconnect a shell", which is sure for the one-vertex-per-cone shells of PR 4057.
- The split over my round-1 answer: likely (the groove, the cutting).
- The spool and groove claims: sure by hand. The I-profile correction: sure.
- That the side at a curve tie falls out of what the search keeps there: likely, not built.

## For the orchestrator

- Under the split, B's prerequisite "the whole-link reading must take both solids" drops out of the door census's list. The other two rows B names stay.
- README C2's "a point two solids share a key at is read whether or not anything names it" would change: the search reads it as a shared vertex; no side is read there between solids.
- Read this round: `/root/.local/share/cad-work/xs-round2/round1-b.md`, and `/home/user/cad/work/atrest/declared-only-meetings-clear-at-the-census-gate-unread.md` again. No memory used.

