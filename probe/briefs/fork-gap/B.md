## For Ev

**Recommendation (sure on the diagnosis, likely on the fix being the whole of this row): nothing about absolute values, roots, minima, maxima or the rounding charge needs deciding. The read already encloses all of them. The width comes from one missing invariant inside the read's own first-order form, and the fix is to state that invariant where the form is built. No ratified text changes, and I do not think this is a fork for Ev.**

Terms. A *box value* is a value over a parameter box, each member of the box being one ordinary model. The *read door* (`crates/geom-core/src/sym/read.rs`) decides a margin's sign over the whole box by enclosing the margin's expression. Its first method writes each node of the expression as a *first-order form*: `c + Σ kᵢ·εᵢ + r·δ`, with one `εᵢ ∈ [−1, 1]` per moving parameter and one lumped remainder `r·δ`, `δ ∈ [−1, 1]`. Beside the form it keeps the node's *range* `v`: the form's range intersected with the interval computed operation by operation. The *aim* is the point of a face the side reader's ray starts from; its *step* is how far the aim stands inside the face from its first edge.

**The premise to correct (sure; traced by running, at depth `1 ± 0.25`).** The row and the brief say the gap is lost in its own operations. It is not.
- Every one of the five has a rule in the door and none is opaque: `abs`, `sqrt`, `min`, `max` each have an arm in the door's rule table; the rounding charge is a literal times a norm, plain arithmetic; the clip at 0 is a `max` with a literal.
- In the trace the gap formula loses nothing. The sine `s` (0.99177) and the common normal `n` are constants, with remainders of 1e-15. The charge is 1e-15. `|e·n|/s` hands on exactly the width of `e`.
- The width is in `e`, the vector from the ray's start to an end of the top edge. Its `z` is `h − (h − step)`. The step is half the aim's distance to the nearest other edge, a point-to-segment distance (`solid_contain::edge_clearance`: the foot's parameter clamped to the segment, the chord divided by its length `sqrt(h²)`), then a minimum over the edges. It is 0.190983 at every member.
- The door reads the step's **range** well: `[0.190983, 0.309017]`. It reads the step's **form** badly: centre 0.357, linear part 0.003, remainder **1.486**. The clamp and the division by `sqrt(h²)` are where the remainder grows; the range stays sharp because a constant floor under the root and a constant cap in the minimum bound it whatever the remainder says.
- In `h − (h − step)` the linear `h` cancels, as the door is built to make it. What is left is the step's remainder, 1.486, not its range, 0.06. The operation-by-operation interval cannot help (`h − h` is wide there). So `e_z` reads `[−0.31, 0.81]` and the gap `[0, 0.88]`.

**What it is evidence of.** A node's form carries two enclosures of one real, the form and the range, and nothing keeps the form as tight as the range. The range learns from the form (they are intersected); the form never learns from the range. So a quantity whose range is sharp for a reason that is not first-order (a cap by a constant, a clamp, a root's floor) is charged at its remainder the next time something correlated is subtracted from it.

**The fix, as a final state.** One invariant of the form, held at its one constructor (`make`): *the remainder is never larger than the range's half-width plus the sum of the linear coefficients' magnitudes.* Where it would be, the form is re-centred on the range's midpoint with that remainder and the same linear part.
- Sound in one line (sure): at each member the real `x` lies in `v` and `Σ kᵢεᵢ` lies in `±Σ|kᵢ|`, so `x − Σ kᵢεᵢ` lies within `rad(v) + Σ|kᵢ|` of `mid(v)`.
- It reads no value, changes no site, adds no rule per operation, and costs one pass over the coefficients per node.
- With it, an undecided `min`, `max`, `abs` or clamp costs a later cancellation at most its own range. That is the sense in which "a quantity constant over the box is decided as the constant it is wherever that is sound" holds for piecewise operations: where the arm is decided over the box the door already takes the arm's form exactly; where it is not, the loss is bounded by how far the arms can be apart.

**Measured with the invariant in place** (eight lines, local, not pushed; the lined brick, ε 1e-9):
- all six aims read at `± 0.25`, the row's closing test on that fixture; before, the walls read to `± 0.1` (sure);
- the stop at `± 0.12` (the cap's turn about the crossing) goes as well: same cause (sure that it goes, likely on the cause);
- the walls next stop at `± 0.3`, at the cap's turn, on a margin whose value is invalid over the box; and at `± 0.45` the edge gap stops them again with an enclosure the invariant did not move. Neither is traced (unsure what they are). The caps' rays still carry the body to `± 0.46`.
- the door's own 33 rows pass, the two random-program rows that check every member's real against the enclosure among them (sure).
- Not run: the extrude door's slab (the row's other fixture; likely the same, the row measured the two alike), the whole suite, timing.

**The alternatives, and why each lost.**
- *Read such a margin as opaque.* Opaque means "no expression": a value found by iteration. These operations have expressions and sound rules. Reading them opaque would also throw away the `h − h` cancellation that lifted the walls from 0.05 to 0.1. Strictly worse (sure).
- *Enclose piecewise operations and roots some new way.* They are enclosed. No rule was found wanting on this margin (sure for this margin).
- *Re-pose the site* (the gap formula, or its charge). The formula is not where the width is; the charge is owed a re-posing on its own account and contributes 1e-15 here. E12 says the tier "touches no site" (sure).
- *Hang the aim from an edge that does not move.* It would hide this instance and leave the form's defect for the next margin; it also moves where aims land at a point. Not needed (likely).
- *Give the form a noise symbol per nonlinear operation* instead of one lumped remainder, so remainders cancel as linear parts do. More general: it would also cancel the ray's far end, whose remainder (1.25, from the body's reach) survives `top·(dir·n)` although `dir·n = 0`. Not needed by anything measured, forms grow with the expression, and the invariant does not foreclose it (likely).
- *Teach the walk `sqrt(x²) = |x|`*, so a chord over its own length reads as the unit vector it is. This is the upstream source of the step's remainder (the quotient `−h/sqrt(h²)` reads `[−1.54, −0.6]` where it is −1). A real looseness, probably common to every edge whose length moves, and worth its own measurement; it is not needed to close this row and is no substitute, since a remainder larger than the range can arise elsewhere (likely).
- *Change nothing.* The walls stay at a tenth of the height for a loss with a one-line proof against it.

## For the orchestrator

**Not a fork (likely).** It changes no ratified sentence: E12's "any certified enclosure of the value's expression" already covers a tighter form. It is the door's defect, READREACH's territory (`sym/read.rs` is in its `paths`); announce the seam. I would not open an `[ev]` PR; the For Ev section is written so it can be forwarded as an account if the orchestrator wants one.

**Provenance.** E12's door paragraph is PR 7852. Ev's own words there: "standardizing on this sounds good. how far does this reach?", "it *can* work (and can work in a unified, comprehensive way), while intervals could not", and a worry that "the compute time might be prohibitive". The phrase "no site is re-spelled for the box's sake" is not in ERROR-DESIGN (`grep re-spell` is empty); E12 says "no funnel site is edited" and "touches no site", and PR 7852's body parks the re-spelling rows on the door. Agent-written, approved in passing; nothing here leans on it.

**The change I measured** (in `make`, after `v` is computed, before the `Affine` is returned):
```
let (vm, vd) = mid(v);
let alt = (iv(vd) + iv(radius(&amp;ks, 0.0))).hi();
if alt &lt; r &amp;&amp; vm.is_finite() { return Some(Affine { c: vm, k: ks.into(), r: alt, v }); }
```
An implementer should state it as the type's invariant in `Affine`'s doc, add a row with a capped quantity under a cancelling subtraction (`h − (h − min(c, f(h)))` with `f` loose), and re-take both remeasure rows.

**How I traced.** A local print in `read_in`'s unsettled arm walking the `held` memo (op, range, centre, linear sum, remainder per node), run on a scratch copy of `remeasure_each_aim_per_face` at `± 0.15`, `± 0.25`. Tree restored; nothing pushed. Outputs under `/home/user/designer-scratch/` (`trace.txt`, `tight.txt`, `tight03.txt`, `topo-remeasure.txt`) on this session's box only.

**Errors in the brief and the row.**
- "Today it encloses them widely, or not at all": it encloses each soundly and here without loss; the loss is upstream.
- The row's "smallest unit" (make the tier enclose `abs`/root/`max`/charge) would find nothing to build.
- The row's "every member's gap is 0.19" holds only while `h &gt; 0.382` (below it the bottom edge is the nearest). True on every box measured.
- The gap's four end pairs are not alike: the two from the ray's start carry the step; the two from its far end carry `top = 2·reach`, a `max` over the body's extent with remainder 1.25. `both_enclose` takes the best lower end, so the start pairs decide once the step is tight.

**Measurements that would decide what is left** (a probe lane can run them, with the invariant in place):
1. The extrude door's slab, `remeasure_door_slab_each_aim_per_face`. All six at `± 0.25` closes the row's test; a wall short of it means the door's stored lines differ from `lined_brick`'s and the trace is to be re-taken there.
2. The wall's stop at `± 0.3` (`side_at_infinity_winding`, value decoration `Trv`, met `[−5.08, 4.21]`). My trace read the `held` memo and this read runs under `Domain::Checked`, so it shows nothing. Trace the `checked` memo: if a node declines at an `atan2` or a root whose argument holds 0 only by the remainder, it is this defect's kin or the `sqrt(x²)` one; if the turn really has no defined value at some member, it is READREACH's `an-invalid-value-the-door-reads-defined-and-straddling-is-undecided`.
3. The gap at `± 0.45`, `[0, 1.3222]` before and after to four places: the door's method did not narrow the value at all. Which node declines or is wide there.
4. Whole-suite with the invariant: which pins flip. Every flip should be undecided-to-decided; a decided sign that changes is a soundness bug in the change or a pin on a loose read.
5. Count, over the tour's unsettled asks, those whose expression holds `Sqrt(Powi(x, 2))` or `x / Sqrt(Powi(x, 2) + 0 + 0)`: whether the chord-over-its-length looseness is worth a rule.

**Off the question.** `edge_clearance` builds a zero-origin chord by `n × (b − a)` and normalises it (`Line::chord`) to take a distance in the face's plane; over a box that is the `−h/sqrt(h²)` above. If measurement 5 comes back large, the home of the fix is the door's root rule, not this site. I filed nothing: the brief says to push nothing.

**Assumed.** That `lined_brick` stands for the extrude door's slab (the row's table has them alike). That READREACH, not BOXFINISH, lands door changes.
