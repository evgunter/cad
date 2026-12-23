# Round 1 reply: a stored piece of a certified curve

**Overall:** the recommendation stands. I give up my "two conditions" on loops, and I correct what I said about the decision record. Everything is from reading the tree; nothing was run.

## 1. A loop's rounding: the other report is right for `f64`, and this is separable
- **My argument was answered.** Fitted components are marched only at `f64` (`SsiLane::<f64>::marched`). An `f64` certificate already charges no evaluation rounding: `certify_branch` reads the carrier's ends "on the f64 lane a point, not an enclosure", and `decided_miss` says the same. The base opening and a clamped view are two such readings of one stored loop. So no condition or charge is due (sure).
- **One sentence in the other report is wrong:** "at an enclosure scalar a view encloses the exact curve". `periodic_nurbs.rs` says two views' `Interval` enclosures "can be disjoint", because second-turn knots are stored rounded. This matters only once a box scalar certifies a loop, which none does today.
- **So file a row**, owed when a box scalar first carries a loop: whole-turn shifts exact, by placing the knots on a 2⁻⁵² grid. It is not part of this decision.
- **Change with this decision:** the module doc's "Nothing rests on their agreeing" and "whoever certifies an edge certifies it on that edge's own view". They should say the certificate is of the stored loop, and a view is a reading of it.

## 2. A read may pass where deriving afresh refuses: acceptable, and import need not differ
- **It is a difference in completeness, not soundness (likely).** The wider proof really does cover the piece. A tube proof that fails on the piece shows no second branch.
- **The "is this edge too shallow for its size" question is not lost.** The edge door's own transversality check (check 4) still asks it of every edge, native or imported. Only limb 3's lever differs.
- **New fact: import marches the same section (sure).** `step-import`'s `served_pair` calls `at_eps.carry(SsiLane::marched())` and takes the component's carrier. It then drops the certificate and turns a loop into its base-opening net. If it kept the component's carrier and certificate as the join does, native and imported edges would rest on the same proof. The gap comes from import discarding a proof it holds, not from the design. This belongs in the build or a row beside it.
- **What remains:** a body whose support changed, such as a moved one, proves each piece over its own span and can still meet the near-knot refusal. That exists today.
- **O5 should say** that a read may stand where proving the piece alone would stop at a limit. This also answers the other report's alternative C (certificates per knot span): its one advantage was equal verdicts for native and import, which keeping the certificate at import gives without the machinery.

## 3. Limb 3 on a sub-span
The other report was right to ask for exact words, but its worry that the arc could leave the sub-chain and re-enter does not arise for whole boxes. `ssi/one_arc.rs` proves that **each box holds exactly one piece** of the solution set and that consecutive boxes' pieces share a solution. Any run of consecutive boxes therefore holds one connected arc. Wording:

> Over a piece of the span, take the consecutive boxes of the tube that cover the carrier there. The two surfaces meet in those boxes in exactly one arc. It is part of the one arc proved for the whole span, and it runs past each end of the piece, or ends where the whole arc does.

- At a node the last box is the node's own, as C2 already says.
- Where a closed form replaces the tube (`tube_bounds`), its clearance from the rest of the section restricts in the same way.
- Confidence: one arc in the sub-chain, sure from the module's stated proof; "runs past each end", likely.

## 4. The decision record: `f64` and box runs agree on split edges
**My first report was wrong here.** I said they agree "as long as both read or both derive". In fact the driver compares an `f64` witness with a leaf at **`Sym<Interval>`**, and `Sym::same_value` is always `false`. So `f64` reads while the leaf always derives. The other report's condition, that both lanes read at the same doors, fails for the same reason.

They still agree, because a *passing* record does not depend on the span:
- `within_band::read` logs only its answer: one `within_band` Zero per operand, "the same at every scalar that answers alike".
- Limb 3 adds at most one row, `ssi_tube_transversality` Positive, and only for a spline carrier whose section has no closed-form bounds.
- **Closed-form carriers, split or not:** always two Zero rows, in the pair's canonical order. The parent's record equals the child's, so read and derived logs match (sure from the code; pin it).
- **Fitted carriers:** the third row can come or go between whole and piece, and a certificate born in the march would hold the search's rows. Neither meets a box run, since no box scalar can march (likely).
- **Where the leaf's own derivation refuses,** the leaf bisects or refuses. That is loud, never a false certificate.

**Rule:** a read replays the record of the proof it rests on. **Pins:** for closed forms, keep today's equality between the replayed record and deriving the piece. For fitted carriers, re-prove the certificate over its own span and compare the outcome only. Add a drive row that splits an arc edge over a box. If a box scalar ever marches, this must be reopened; put that in the code docs.

## What moved me
- **From the other report:** the `f64` rounding argument (1); its demand for exact limb-3 wording (3); its finding that `SplineArc::of_section` already trusts a component's certificate on a bare `Some`, which this rule should replace; and its call for private fields on `CarriedComponent`.
- **From checking its doubts:** the import fact (2) and the `Sym` fact (4). Neither report had them.
- **Unchanged:** storage as whole curve plus span, `cut_arc` removed, exact reversal counted as the same curve.

## O5 text I would propose
> **O5 — A certificate is read only for what it proves.** It is a fact about exact data, its *support*, and one about a curve is proved over a span of it. One that the kernel derived in this process is read wherever its support is bit for bit the same, and for any piece of that span, since what holds at every point of a curve holds at every point of a piece. So it may stand where proving the piece alone would stop at a limit of the kernel; it never claims more than was proved. Everywhere else it is derived again, by the routine that first made it (`OffsetFitLane::recertify`).

The rest of O5 ("None is read from outside the process…") is unchanged. The limb-3 wording goes in C2 as a clarification; it decides nothing new.

## The one question for Ev
> **When a curve has been proved to lie on two surfaces over a span, may an edge on a piece of that span rest on that proof, even where proving the piece by itself might stop at a limit of the kernel?**

- **Yes** (recommended): O5 as above; chords and split edges hold the proof they were cut from.
- **No:** every piece is proved by itself, as today. Only the four run-back copies can then be saved, 12 proofs to 8.
