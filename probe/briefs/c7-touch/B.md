Designer report: a touch beside two copies of one row. Recommendation: stop comparing the two copies with each other, and compare each with the edge.

## For Ev

**Recommendation (`likely`).** The kernel should never ask whether two faces' copies of a boundary curve are equal. The edge is one curve because the topology says so, and each face is already certified to hold that curve within ε. How the faces meet is then read about the edge's own tangent, between the directions in which the two faces leave the edge. A tangency is proved when that angle is enclosed within the band over the whole edge.

**Terms.**
- A *wall* is a spline surface patch.
- Its *row* is one side of its control net, which is a boundary curve of the patch.
- The *edge's curve* C is the one 3-D curve stored on the edge.
- D₊ and D₋ are each wall's derivative across its row, pointing off the edge.
- A *box* is a range of parameter values that the kernel evaluates at once.

**What happens today.** Two neighbouring loft walls each store a copy of the row between them. The reader that decides crease or tangency first asks whether the copies are equal, value for value. If they are, it encloses `det(B′, D₊, D₋)`, with B the common row. If not, it cannot prove a tangency at all. Over a box, no value that moves is provably equal to another by its bounds alone. So a loft that moves with a parameter reads two rows where the same loft at one point reads one. A file whose copies differ by rounding fails in the same way.

**The rule behind the change.** `[verdicts.closeness]`: cells are one "only by topology or by structure", never by comparing values. `[intrinsic.absolute]`: everything is within ε "of what it describes, never merely close to something else that is". The copies describe the edge, so the edge is what each is compared with. C2's certificate already does this, in metres, for each wall.

**Why nothing is lost (`sure`, for a row certified over the whole edge).** Let S be a wall, with row S(u,0), and let δ(u) = C − S(u,0), so |δ| ≤ ε.
- Take a smooth b(v) with b(0) = 1, b′(0) = 0 and |b| ≤ 1, and set Ŝ = S + δ(u)·b(v).
- Ŝ is within ε of S everywhere. It holds the edge's curve exactly, and its derivative across the edge is still D.
- So `det(C′, D₊, D₋)`, normalised, is exactly the sine at which two surfaces meet along C, each within ε of its stored wall.
- That is what DESIGN asks of an angle: that what it decides is "true of the geometry to within ε" (`[tolerance.epsilon]`).

**The worry this answers.** Two rows within ε can turn from each other by about ε/h over a knot span of length h, far past the angular band. That turn is a ripple along the edge. It is a gap between the walls of at most 2ε, not an opening of the angle about the edge.

Worked example: two coplanar walls, 1 nm of ripple over a 0.1 mm span, across-directions skewed 45° to the edge, band 1e-9 at 1 m.

| Reading | Sine |
|---|---|
| each wall's normal from its own row | 1e-5, so a false crease |
| about the edge's own tangent | 0 |

**Alternatives, and why each loses.**
1. *Keep value equality.* It answers differently at a point and over a box, and it never reads a tangency in a file whose copies were rounded apart.
2. *Ask whether the copies have the same expression.* That works over a box for a body we built. It says nothing for a file, or at a plain enclosure, and it makes the class depend on how a value was spelled (`[intrinsic.contingent]`).
3. *Ask whether the copies are within ε of each other.* It is an extra question with its own way to fail: two copies each within ε of the edge can be 2ε apart. It also leaves the ripple unanswered.
4. *Store the row once, for both walls.* This is the strongest form for two spline walls. But a wall would no longer be a complete surface by itself. A line edge, or a wall against a plane, would still need the comparison with the edge.
5. *Keep each wall's own normal and allow for the ripple.* It charges ε/h to an angle that is not opening, so short spans refuse.
6. *Let the builder declare the row shared.* This fails `[intrinsic]`, and a file declares nothing.

**This changes a sentence behind your yes on PR 9374, question 1**, which said "at points both faces hold exactly". The principle you agreed to stays: stations never establish a class, and a tangency is proved over the whole edge. The word "exactly" goes. It is not how the other methods work today either: the wall-against-plane method accepts a row within the band of the plane, and the analytic method reads both faces at the edge's curve, which each holds within ε (`sure`).

**C7, replacing the bullet "A tangency is a closed condition":**

> - **A tangency is a closed condition**, so no bound on a rate can carry it from a point. It is proved only by enclosing, over the whole edge, the sine at which the two faces meet about it.
> - **Two faces meet at the edge, and not at each other's copy of it.** The edge is one curve by topology, and each face is certified to hold it within ε (C2). So the sine is read about the edge's own tangent, between the directions in which the two faces leave the edge. Whether their copies of the curve agree is never asked. A copy that strays from the edge within ε leaves a gap, which C2 measures, and not an angle. So what is proved is true of the two faces to within ε. A tangency is read this way only where the edge's place on each face is known in advance, as a row or a closed form: beside a tangency, a curve that was found numerically can lie within ε of both faces and still be far from where they touch.

**C2, replacing "What is certified is that it lies on each surface, by its image there, and that along its whole length the two walls either cross or touch.":**

> What is certified is that it lies on each surface within ε, by its image there, and that along its whole length the two walls either cross or touch about it (C7). Nothing else makes a row shared: each wall's copy is compared with the edge, and never with the other wall's copy.

## For the orchestrator

**Final state of the code**
- `contact::net_cover` takes the edge's carrier and each wall's *certified* image (`PcurveCache`, not a bare `Pcurve`), so an unheld row cannot be passed. The tangent comes from the carrier and each D from its own wall. Direction comes from the sign of each image's rate.
- Where the two rows have different knots (possible on a line edge), pieces are cut at the union of the breakpoints. Knots and weights are points at every scalar (C6), so comparing them exactly parts no lane.
- **The stations must read the same quantity.** `edge_wedge::sine_reading` uses each chart's own normal, which is the 1e-5 row in the table. Left alone, a station would refute a tangency that the reader proves.
- `sweep::loft::one_row` loses its net comparison. The loft always states the shared row, and `state_junction` falls back on the certificate's typed refusal. `OneWall::Nets` becomes that refusal. The collapsed-side test stays.
- `Posed::same_row` and `SpanLocate::same_structure` are then unused, and go.
- `pin_strips` stays: it is why a built loft's residual is an identity over a box.

**Measured** (throwaway worktree at `87a6aec594`, since removed). The patch dropped the value comparison but kept the plus row's tangent, and left the stations and the loft alone. So it tests removing the question, not the whole design. The body is a straight `w × 1` loft at v-degree 1, default ε, at `Sym<Interval>`.

| Sections | Half-width of w | Finish escalations, main → patched | `contact_touch Zero`, main → patched |
|---|---|---|---|
| 2 | 1e-12, 1e-10 m | 42 → 0 | none |
| 3 (smooth rims) | 1e-12, 1e-10 m | 87 → 0 | 3 → 9 |
| 3 | 1e-7, 1e-3 m | not run → 0 | not run → 9 |

- At 1e-3 m the box is far wider than ε, so those touches rest on identity and not on the band.
- `f64` and point `Interval` kept their contact verdicts, and still logged alike in count and tally. They log 8 (two sections) or 24 (three) more `contact_row_way` decisions, from my patch.

**This alone does not unblock the P1 (`likely`).** The patched box runs log fewer crossings than `f64` (4 against 16, and 6 against 24) and log `contact_touch Positive` instead. That is the signature of an undecided piece logged as a decided touch. The likely cause is `curvature_arm::chart_arm_over` reading no arm on a net with width. I inferred that and did not trace it. So zero escalations is not a certified leaf.

**Corrections to the brief**
- `same_row` does not guard a case where faces hold points exactly: neither of the other two identity methods does.
- The turn between the rows is real, but it is not the dihedral.
- The C7 sentence is agent-written (`7ff82c4a00`). Ev's yes was to question 1, whose wording has "exactly", so this needs an `[ev]` PR.

**Not checked**
- The union-of-breakpoints cover, the station change and a file with rounded copies: argued, not built.
- Whether every caller has a certified image in hand. `topo::edge_wedge::walk_of` uses the stored pcurve, or one derived at rest. I did not check that tier 3 certifies it before check 4.
- Arc junctions at an enclosure: a stadium section refuses at build with `CarrierWeightNotAPoint`, which is `work/inlane/an-enclosure-carrier-holds-point-weights-and-knots`.
- How far a rounded file's D turns where the first control leg is short (about rounding over leg). I expect an escalation there, not a wrong class.

**What would decide against this:** a body whose rows certify against the edge, where the reading about the edge's tangent and a dense sample of the stored walls' separation disagree by more than ε. I know of none.

**Off the question**
- The iso certificate (`pcurve_cache::seam_envelope`) wants a spline carrier's knots, and its weights unless both are constant, equal bit for bit to the row's. A file whose knots were rounded apart refuses there first. I filed nothing.
- I have not opened PR 9843. One tracker row I read mentions that it files `an-undecided-contact-piece-is-logged-as-a-decided-touch…`, and says nothing of its answer.
