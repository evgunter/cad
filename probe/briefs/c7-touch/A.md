## For Ev

**Recommendation (`sure`): the kernel stops asking whether two faces' stored copies of a boundary row are equal. Each face is compared with the edge, and never with the other face's copy. How the faces meet is the angle they turn about the edge, read at one point of the edge at a time.**

**Setting.** A loft makes its walls as separate spline patches. Two neighbouring walls meet along a *boundary row*, a side of each patch's parameter rectangle, and each patch stores its own copy of that row's control points. To say whether the walls crease or touch there, the kernel first asks whether the two copies are equal number for number, and reads the angle only if so. It evaluates a document at one point (`f64`) and again over a box of parameter values, and certifies only if both runs decide alike. Over a box no moving number is known equal to another, so one run finds one row and the other finds two. A loft whose section moves with a parameter then never certifies.

**The rule behind it.** The body's topology already says that the two faces meet along this edge. `[verdicts.closeness]`: "Cells are one only by topology or by structure". `[intrinsic.absolute]`: everything is correct "within ε of what it describes", never "merely close to something else that is", and once topology is decided "nothing re-asks the question from values". Comparing the copies re-asks it, in the one form (exact equality) that means something different at each kind of number.

**What takes its place.** Write `C(t)` for the edge's curve.
- **Position.** Each face has an *image* of the edge, a path `P±(t)` in its own parameters. A certificate already bounds `|S±(P±(t)) − C(t)| ≤ ε` at the same `t`, for every `t`. That is all "both faces hold this row" needs to mean.
- **Angle.** Let `D±(t)` be the direction in which each face leaves the edge at `P±(t)`. The *turn about the edge* is the angle between `D₊` and `D₋` seen along `C′(t)`. Its sine has the sign of `det(C′, D₊, D₋)`, piecewise a polynomial in `t`, so its coefficients bound it over a whole stretch.
- **What may be proved.** A crease, where the bound clears the band. A tangency, where the bound over the whole stretch lies inside the band. Otherwise nothing: the stretch is halved, or the box is divided.

**What changes in what you agreed to** (PR 9374, question 1: a tangency is proven "only where the two faces' normals are compared at points both faces hold exactly").
- *Kept:* a tangency is a closed condition. No rate carries it from a point, and it needs a bound over the whole stretch.
- *Dropped:* "points both faces hold exactly" as a condition of the proof. Its reason was that a curve fitted near a tangency may sit off the true contact, where the normals differ by far more than the band. That is true, but there the bound does not fit in the band, so the edge goes unread. It is never misread. Exactness makes the proof *succeed*; it is not what makes it *sound*. (`sure`)

**Two copies within ε can turn from each other by more than the band. Why is this safe?** (`sure` for an offset that varies along the row; `likely` as the general statement.) An offset `δ` that varies over a length `ℓ` tilts one face's normal by about `δ/ℓ`. That tilt is the derivative of a displacement already bounded by ε, so it never accumulates into a gap: at distance `r` from the edge the faces part by at most the two offsets plus `r` times the turn. C7 already says that readings of different equations are not added.

*Worked example.* ε = 1 nm. Two walls in one plane; one copy of the row is off by a ripple of ε/2, period 1 mm; the patch lines leave the edge at 45°; the angle is judged at a reach of 0.1 m.
- Reading each face's own normal, as the kernel's sample points do today: a lean of 314 ε at the reach, a crease.
- Reading the turn about the edge: 0.
- The true gap: ε/2.

So the sample points must read the same turn. Otherwise they would contradict a correct proof.

**At each kind of number**
- **`f64` and `Interval`:** the same formula and the same decision. Rounding is far inside the band.
- **Over a box:** a crease is proved while its bound clears the band. A tangency is proved where the determinant is identically zero as an expression in the parameters, or where the box is narrow enough. Otherwise the box is divided.
- **A body from a file:** copies that differ by the file's rounding need no repair and no special case.

**Why it is right as a final state.** No step can part the two runs over whether two numbers are equal. Copies with different weights or knots stop being a separate case. A built body and an imported one are read alike, as `[import]` requires. One comparison, written twice, goes away.

**Alternatives, and why each loses**
- **Keep exact equality.** It is false over every box, and for any file whose copies differ in the last digit.
- **Call the copies one when they are the same *expression*.** This is the strongest rival: it repairs the box for bodies this kernel builds. But it still fails for a file's body, for unequal weights or knots, and at a plain `Interval`, where equal bounds do not prove equal values. It also keeps a question whose answer is not needed.
- **Call them one when they are within ε.** This uses closeness as identity, needs matching knots, and proves nothing about the angle that the direct bound does not.
- **Store the row once, shared by both patches.** Equality could not then fail, but a patch would no longer stand alone, and two patches may hold one curve in different knots.
- **Let the builder declare the row, or the tangency.** A builder may state *which curve* the edge is, and the certificate checks it. It may not declare the angle (`[intrinsic]`), and a file declares nothing.
- **Make the copies equal on import.** It moves geometry for no gain, and misses copies with different knots.

**C7, replacing the bullet "A tangency is a closed condition":**

> - **A tangency is a closed condition**, so no bound on a rate can carry it from a point. It is proved only by a bound, over the whole of each stretch, on how far the faces turn about the edge. The turn at a point of the edge is the angle, seen along the edge's own tangent, between the directions in which the two faces leave it, each read on its own face at that face's image of the point. Every reading of the class reads this turn, a station's too.
> - **Each face is compared with the edge, and never with the other face's copy of it.** A face holds the edge within ε, as a distance, at the edge's own parameter. That offset is not a turn, and is not read as one. Whether two stored copies are equal decides nothing.

**C2, added after "along its whole length the two walls either cross or touch":**

> Two walls hold one row when each holds the edge's curve along a row of its own chart, within ε at every parameter of the edge. Their stored copies of the row are not compared.

**The question:** may C7 drop "at points that both faces hold exactly by construction", and say instead that each face is read at its own image of the edge's point?

## For the orchestrator

**Measured** on a throwaway prototype on `87a6aec594`, unoptimised, default ε, not pushed. It replaces `same_row` with "same knot structure, knots decided equal in the band", takes direction from the two images' rates, and drops the value comparison from the loft's `one_row`.
- `m10_4…a_loft_section_seed_rides_the_section_to_the_measure`, pinned red on main, **passes**: its box certifies in one leaf, ~1 s.
- The same body with the half-width raised from ε/16 to 1e-9, 1e-6 and **1e-3 m** also certifies in one leaf, ~1.4 s each. So both P1 rows on this document should close together (`likely`; I did not check every assertion they make).
- 85 of 85 selected loft and pinned-corner rows in `sweep` pass. So do 31 `shared_row` rows and 8 `contact` unit rows in `geom-brep`, and three `loft_prism` rows in `editor-core`. The full suites and the demos were not run.
- The worked example's numbers are a numpy sketch, not a kernel run.

**Not measured, and would matter**
- **A tangency over a box.** I know of no boxed loft with a smooth junction: arc sections refuse at `Interval` over their weights. Test: a smooth junction at `Sym<Interval>`. If the determinant's coefficients do not reduce to zero, only narrow boxes certify. That is work for the identity test, and does not bring back the equality question.
- **An imported pair with perturbed copies.** Take a smooth two-wall body, offset one copy by ε/2 with a short knot span, and run tier 3. Today's stations should refuse or leave it unread; with the turn reading it should touch.

**What the code becomes**
- `net_cover`: delete `Posed::same_row`. Cut at the union of both charts' knots, mapped to the edge's `t` through each image, and read `det(C′, D₊, D₋)` with the carrier's tangent. Main uses the plus wall's `B′`; for a loft these are the same numbers.
- Knots that move are matched by a decision in the band. It is an identity at `Sym`; at a plain wide `Interval` it is undecided, and says so.
- `sine_reading`, `row_transversality` and the station fold read the same turn. An analytic face leaves along `n × C′`, which gives today's formula.
- Loft: delete the net test in `one_row` and `OneWall::Nets`. `SpanLocate::same_structure` then has no caller, so delete it too.
- Precedent: `topo`'s `seam_intersection` already takes a shared row from each face's own image, and never compares nets.

**A second lane split sits next to this one.** `state_junction` tries the shared row and, if its certificate refuses (`ContactUndecided`, `ContactTurns`, `NotTransverse`), stores the junction on one wall. A box that cannot decide the class then builds a different description from `f64`. `crates/geom-core/README.md` forbids it: "A certificate's verdict never selects a construction." I would state the row always, and leave an undecided class as a finding, or an escalation over a box. Not prototyped; it needs its own census, because some lofts build today only through that fallback.

**Corrections to the brief**
- "Compares the two normals at two points and not at one" describes every reading, stations included: each face is read at its own image. It is harmless when both are images of one edge point.
- The formula on main never needed the premise. `net_pieces` already uses one tangent for both walls, and each wall's own direction across.
- `curve_pair/walk.rs` (`one_spline_over`) asks a different question, whether two curves coincide. `pcurve_cache.rs`'s `same_value` asks whether a certificate may be reused. Neither should change for this.

**Provenance.** The sentence is agent-written (`7ff82c4a00`, 2026-12-15) and was accepted by Ev's "sounds great!" on PR 9374, question 1. Its present wording is from PR 9945. So this needs Ev.

**Defect off the question (`likely`; not filed, not run in the kernel).** An angle is judged at a reach that can be much longer than the wall's first knot span across the edge. Offset one copy by `δ` over a first span `h`, and the wall really does lean `δ/h` there, though it departs by only `δ`. At `δ` = ε/2, `h` = 1 mm and reach 0.1 m, that reads as 50 ε. It affects any net with a sub-ε ripple across the edge, under every answer above, so coarsely rounded files could still read a false crease or go unread. Copies that agree to 1e-15 m read about 1e-4 ε. It belongs with C7's reach, probably in EMBEDSMOOTH.

I did not open PR 9843 or its branch. While searching for this row I saw a few lines of `work/boxfinish/log.md` on the cause (value equality parts the lanes), and none on a fix.
