## For Ev

**Recommendation (likely): ratify the text in the diff.** It replaces "a definite sign reads the lever from below" with a statement of what each sign claims about a function on the extent. Your doubt on PR 7634 was right: the sentence was sound for a Zero and false for a definite sign over a face.

**Terms.** The *extent* is the region a verdict is used over. Its *cover* is a set that holds it; its *known points* are points it holds (boundary vertices, samples of its edges). The *stand-off* `f(p)` of a point is its distance from the other carrier, the plane, surface or line the extent is held against. The band is `(ε, Kε)`. A *datum* is one number of the pair of carriers (an offset, a tilt), read at a *site*.

**What each sign is.**

- **Zero:** `sup f ≤ ε` over the extent. A statement about every point, so it is proved on the cover and passes down to the extent.
- **Definite, every point:** `inf f > Kε`, on one side. Also about every point, also proved on the cover.
- **Definite, some point:** `sup f > Kε`, so the extent is not within the band. It is proved at one known point, as `f` there, and passes up to anything that holds that point.

The asymmetry is the quantifier, not a convention: a bound on a superset serves "every", a value on a subset serves "some". The two faulty mints, the split's `Oblique` and the Boolean's `Apart`, are the some-point kind. `Oblique` cannot be the other: its datum is read at a vertex that lies on the plane.

**Why tilt × far distance proves neither definite kind.** A turn `ω` about a line through the site `o` moves `p` by `ω × (p − o)`, of size `|ω| · dist(p, line) ≤ |ω| · |p − o|`. Only the component along the other carrier's normal changes `f`. So with `L` the cover's far distance from `o`, `|f(p) − f(o)| ≤ |ω| L` for every point. That is a Lipschitz bound, the half-width of an interval about what the datum reads at `o`. Added to that reading it proves a Zero; taken from it, it proves the every-point sign (this is `geom_core::k_stats::decide_across`, in production for the plane×cylinder gap row). Alone it is a width, not a value of `f` at any point. (sure)

**Approved sentences that change, and the case that forces each.**

1. **The lever bullet's "a definite sign at the bound from below".** A strip 100 × 1, the plane hinged on its long side and turned 0.5ε per unit of depth. Every point is within 0.5ε. The far distance from a vertex is 50 to 100, so the split reads `Oblique` at 25ε to 50ε and refuses. The far points lie along the turn's line. (sure; the review's probe)
2. **PR 7619's "a definite sign of a datum that turns about a known line is levered from that line".** A ring: a cylinder face of radius 100 and height 1, against a cylinder whose axis is turned `θ` about a line through the ring's centre. At height `s` and azimuth `φ` the motion is `θ(0, −s, R sin φ)`, almost all of it along the ruling, which is tangent to the carrier. The stand-off is `θ s sin φ`, at most `θ/2`; the distance from the line is 100. Knowing the line is not the condition; moving squarely across the other carrier is. Two cases meet it exactly: a point straight out from a corner against another direction's line, and a point of a plane face against a plane through a line edge of it. PR 7619's own instance, two plane faces along a line edge, is the second and stays. (sure; checked in 60-digit arithmetic)
3. **PR 7634's two-directions sentence**, "each read from below and from above". Two arcs leave a vertex at angle `θ` and bend toward each other with relative curvature `κ`. They stand `sθ − κs²/2` apart, at most `θ²/2κ`, while the lever reads `sθ`. A sample of an arc is not on the tangent ray. The lever from below now holds only along an edge that runs straight out. (sure for the arithmetic)
4. **PR 7634's drawn-direction sentence.** The same strip, a direction drawn square to the long side. The face's far distance from the corner is reached along the hinge; the face runs 1 along the direction. A far vertex does not repair it: where the plane crosses the face it can stand on the other side. So the point must lie along the direction. (sure)
5. **PR 7634's record clause.** As written it lets a face's record hold a lever from below, which is the split's `FaceReach` and case 1. It keeps that lever only where the known points stand squarely across. (sure)

Also new: where a lever is known from both sides, the product is decided as one sum with what the datum reads at the line. A line edge that lies on the plane only to within the band otherwise leaves a definite sign holding `(K − 1)ε`.

**Two of these are decisions no first report recommended.** Item 3 takes the lever from below away from a curved edge, which reaches PR 7942's corner arm. Item 2 narrows a rule you approved. Both came from the ring and the arcs.

**What the text does not do.**

- It does not make the probed bodies answer. With the text alone the two mints stop minting a false sign and refuse in band instead, because the Zero's levered bound still reads 25ε to 50ε. They answer once a unit reads the Zero as the cover's own stand-off (for a plane, the cover's window along the normal, which `Cover::range_along` gives). The text permits that reading and ranks neither. (likely)
- It does not say which extent rule (a) uses on a curved face. That is the contact, as the apex ruling already holds, and belongs on the split's page.
- Nothing was built or run. Every claim about the code is by reading; the ring is the only thing computed.

**What I still hold apart.**

- By reading, a false `Apart` does reach consumers that act without refusing: the merge leaves the pair unmerged (`unglued_pair_verdict`) and rule (b) gives a wall read `Clear` its default, a null edge the join then cuts at. The other two did not trace these. The merge's outcome is not a wrong body, but two readers then disagree about one edge. (likely)
- The text speaks of tilts. Rule (a)'s bend rows decide "the wall definitely bends off the plane" as a sagitta at the face's far distance, read from above. That is the same class at second order. The lever bullet's rule covers it, but no sentence names it and no unit is asked to repair it.
- The Open item's last clause, "which serves their Zero only", is true only if PR 7619's unit stops levering a definite sign from the span's middle on a curved edge.

**Confidence.** The kinematics and the five cases: sure. That the some-point kind is all the consumers of `Oblique` and `Apart` need: likely. That the text is sound as a whole: likely.
