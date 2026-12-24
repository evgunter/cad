Designer C, on the `ConicBend` stop. **The recommendation stands. One claim in my report was wrong, and one reader's rule needs widening.** This is from reading the source; I ran nothing new.

**What I got wrong.** I said stop 4 is only the missing wall verdict, and that the sector stage is "unchanged" on "one". I had read the vertex-on-face arm (`vtxfac.rs`), which holds a `ConicBend` refusal until the glue has lumped the sector. The cut's corners meet vertex to vertex, and `pair_search` in `sectors.rs` has no such hold. It skips the bound readings only for the glued pair itself. Every other pair at that corner still has its bounds read.

**What the stop is (likely).** It is the cut edge, a spline, read against the other half's **cap plane**, not wall against wall:
- `BoundSide::read_down` calls `conic_bend_side` only against a plane face. A bound against a spline face takes the `Fitted` arm and reads `On` with no error.
- For a curve with no certified bend (`BendBounds::Unbounded`), `conic_bend_side` sets the lift to 0, so its margin is `−|slope·l|`: 0, or rounding below it. That fits your 0 to −5.6e-10.

So the edge lies in that plane, and the reader looks for a bend that is not there. Your trace can confirm it by printing the bound's edge and the face's kind.

**What changes in the design.** The verdict has to reach a sector's *bounds* as well as its face pair: **an edge that bounds a face glued one carrier with face F lies on F, so its side of F is `On` by the record, and nothing is measured.** The edge walk already applies this rule (`on_declared_shared_carrier` in `reduce.rs`). The two caps are planes glued at the same door, so the record is already there at this corner, and it covers a strut against its glued wall too. It belongs in `side_read`, before the departure and the bend, for every kind. It needs no new ruling: it is "decided once, then read by topology" (`[intrinsic.absolute]`).

I would not fix it by certifying a spline's bend, or by holding the refusal as `vtxfac.rs` does. The first measures again what the glue decided. The second still needs something to supply the answer.

A spline edge lying in a plane that is **not** glued to one of its own faces still needs PR 10300's kind of reading in this arm as well (`departure_side` appears to read nothing for it). That is a local fix.

**Still unknown:** whether join and merge stop next. I expect at least the class reading to refuse where the two halves' walls are separate records, because `one_record::worst_cell` reads each cell with `implicit_residual`, which is poison on a NURBS, and `region_bound` has no spline arm. The prototype will need both.
