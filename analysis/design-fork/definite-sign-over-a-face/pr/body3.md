**Answered by Ev on 2026-12-01: "i think this is good, but the README has a lot of specifics when the 'correctness with existential vs universal quantification' framing seems clearer". The decision below stands; the text is re-said in the quantifiers. Then Ev asked of "a definite sign says either … or …": "are these represented differently?" They are not today, and they are two claims, so the text now names two: a definite sign is every point past the band on one side; apart is some point past it, a type that holds its point. One question left: is this the wording you meant?** The comments of 03:26Z and 04:46Z have the text.

**The question: may "Float rounding" say what a definite sign over an extent is, as below?** A reviewer demonstrated that the lever text lets a tilt times an extent's far distance prove that two faces part where they are within the band everywhere ([the comment on PR 7634](https://github.com/evgunter/cad/pull/7634#issuecomment-7294837218)). Three designers agree on one text after four rounds. It narrows two sentences you approved, so it is yours.

## The decision

Write `f(p)` for a point's **stand-off**: its distance from the other carrier, the plane, surface or line the verdict holds the extent against. An extent is known from outside as its cover (a set that holds it) and from inside off points known to lie on it. The band is `(ε, Kε)`.

1. **A Zero** says `sup f ≤ ε` over the extent. A claim about every point, so it is proved on the cover and passes down: the cover's stand-off, or a bound on it from above.
2. **Two more claims, with two names** (first written here as "a definite sign is one of two claims"; Ev's question made them two).
   - *Every point*: `inf f > Kε`, on one side. Also proved on the cover, as a bound from below on its stand-off.
   - *Some point*: `sup f > Kε`, so the extent is not within the band. Proved at one known point, as `f` there: a margin, with no arm. It passes up to anything that holds the point.

   The asymmetry is the quantifier: a bound on a superset serves "every", a value on a subset serves "some".
3. **A tilt times a lever is a width, not a value.** A turn `ω` about a line through the site `o` moves `p` by `ω × (p − o)`, of size `|ω| · dist(p, line) ≤ |ω| · |p − o|`, and only its component across the other carrier changes `f`. So with `L` the cover's far distance from `o`, `|f(p) − f(o)| ≤ |ω| L`. Added to what the datum reads at `o` it proves a Zero; taken from it, the every-point sign (a door in production today, `k_stats::decide_across`); alone, no definite sign.
4. **A lever is known from both sides only where a known point stands at that length from the line and moves squarely across the other carrier.** Two cases, both exact: a point straight out from a corner along one direction, against the line of another direction out of that corner; a point of a plane face against a plane, from the line edge the two planes meet along. There the product is decided as one sum with what the datum reads at the line (an edge on the plane only to within the band otherwise leaves a sign read at `Kε` holding `(K − 1)ε`).

The two faulty mints, the split's `Oblique` and the boolean's `Apart` at its tilt rung, are the some-point kind read as a tilt times a far distance alone.

## What this changes that you approved

- **PR 7619**, "a definite sign of a datum that turns about a known line is levered from that line". Knowing the line is not the condition. Counter-example: a cylinder face of radius 100 and height 1 against a cylinder whose axis is turned by θ about a line through the ring's centre. A point at height `s` and azimuth `φ` stands off by `θ · s · sin φ ≤ θ/2`; its distance from the line is up to 100. The rest of the motion slides along the rulings. The sentence's own instance, a dihedral of two plane faces along a line edge, survives as case 4's second.
- **PR 7634, the two-directions sentence and the record clause**: a lever from below only "along an edge that runs straight out of that point". On a curved edge the direction is the tangent and a sample of the edge is not on the tangent ray, so its chord from the corner times the sine is no point's stand-off. **None of the three first reports recommended this**; it came out of the second round. It reaches the unit building the corner's arm (PR 7942): its lane confirms that on a curved edge its bound from below bounds the edge's far distance from the vertex and no known point's stand-off, exact on a line edge. The unit lands as it is, no worse than main there, and a curved edge's definite sign becomes a unit of its own.
- **PR 7634, the drawn-direction sentence**: one sentence added. On the reviewer's 100 × 1 strip a direction drawn square to the long side runs 1 inside the face while the face's far distance from the corner is 50 to 100, so a definite sign on it is the stand-off of a point of the extent *along the direction*.

## Rejected

- **Lever a definite sign from the turn's line.** Two of the three first reports proposed it. False off the plane (the ring), and where the line is not known beforehand its direction is `n₁ × n₂` over the sine being decided.
- **Lever it at the extent's least width through the site.** Sound and axis-free, but loose on every face long in some direction, and the Zero side stays as it is.
- **Whole-face readings decide Zero only.** Every oblique face would refuse, and PR 7926 routes a pair read apart to the distinct-carrier lane.
- **Repair the two mints and leave the text.** The text would license the next one.

## What it does not do

- With the definite sign repaired alone, the reviewer's two bodies still refuse, now honestly in band: the Zero's tilt-times-far-distance bound reads 25ε to 50ε where the truth is 0.5ε. They answer once the Zero is read as the cover's stand-off (for a plane, the cover's window along its normal). The text licenses that reading and ranks neither; which carriers get it is the unit's.
- **Nothing was run.** The rule is unbuilt; the outcomes above are arithmetic on the reviewer's committed probe outputs.
- By reading, not by a run: a false definite sign today reaches three readers that act without refusing (the merge leaves the pair unmerged; the glue door's distinct-carrier arm; a split rule's default for a wall read clear).

## How to read the diff

The branch first merges PR 7619's text into PR 7634's, so the bullet reads whole; that merge is the union of the two texts you approved. The new text is two commits (`e17f72025d`, then `6fa1b30ede`, which re-says it in the quantifiers): the tail of the lever bullet, the consumed-extent bullet from "Its lever is" to its end, and the page's one `Open` item. PR 7926's sentence in the same bullet is unaffected and is merged when either lands.

After a yes: a definite sign over an extent becomes a type minted only from a known point or from a datum less a swing, and a far-distance lever a type only a Zero door accepts; then the Zero read as stand-off for plane pairs; then the curved edge's definite sign. Evidence, the rounds and the sites of the same class: `work/oneround/log.md`, entries of 2026-11-30 from 23:12Z, and the row `work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`.

## The designers, each on the final state

<details>
<summary><b>Designer A</b></summary>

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

</details>

<details>
<summary><b>Designer B</b></summary>

**Decision (likely).** A definite sign over an extent is not a tilt read at a length from
below. Either it is a bound from below on every point's stand-off, read over the cover, or it is
one known point's own stand-off. A tilt times a far distance, on its own, proves neither. All three
designers sign one text. It rewrites the end of the lever bullet and of the consumed-extent
bullet, and replaces the `## Open` item.

**Terms.**
- **Extent:** the region a verdict is used over. It is known from outside as its **cover** and
  from inside off **points known to lie on it**.
- **Stand-off of a point:** its distance from the other carrier.
- **Zero:** every point stands within the band. It is read over the cover from above.
- **Definite sign, the every-point kind:** every point stands past the band on one side. It is the
  datum at the site less the levered tilt, read over the cover, as `decide_across`'s floor does
  today.
- **Definite sign, the some-point kind:** the extent is not within the band. It is read at a known
  point, as that point's stand-off, with no arm.

**Why a tilt times a far distance proves no definite sign (sure).**
- A turn θ about a line moves a point `p` by `θ · dist(p, line)`. That is at most `θ · |p − o|`
  for any `o` on the line. Only the part of that motion along the other carrier's normal is
  stand-off. So `θ · far distance` bounds every point's stand-off from above: a Zero.
- Example: a 100 × 1 face hinged on its long side and turned 0.5ε per unit of depth. It stands
  within 0.5ε everywhere, yet `θ` times its far distance from the corner reads 25ε to 50ε. That is
  the false `Oblique` in the split probe, and the false `Apart` in the boolean probe, both refused
  on main today.
- A datum of two carriers past the band (an offset, a centre's separation, a tilt at an arm) by
  itself says the carriers part somewhere, not that the face holds a point where they do.

**Approved sentences that change, each forced by one counter-example:**
- **PR 7619, "a definite sign … that turns about a known line is levered from that line".**
  - Counter-example: a cylinder face of radius 100 and height 1, against the same cylinder turned θ
    about a line through its centre. A point moves up to `100θ`, mostly along its ruling. Its
    stand-off is `θ s sin φ`, at most `θ/2`.
  - New text: a point's stand-off is the tilt times its distance from the line only where it moves
    squarely across the other carrier. That keeps 7619's own instance, the dihedral of two plane
    faces along a line edge.
- **PR 7634, the two-directions sentence.**
  - Counter-example: on a curved edge, a sample of the arc is off the tangent ray. Two arcs leaving
    at θ and bending toward each other with relative curvature κ part by `sθ − κs²/2`, not `sθ`.
  - New text: the lever from below holds only along a straight edge.
- **PR 7634, the drawn-direction sentence.**
  - Counter-example: on the 100 × 1 face, a direction drawn square to the hinge runs 1 inside the
    face, but the face's far distance is about 50.
  - New text: the definite sign is the stand-off of a known point along the direction.
- **PR 7634, the record clause.** "May hold that extent's lever, read from below" licenses a face's
  record to hold exactly the lever that misread the 100 × 1 face. It now holds a lever from below
  only along a straight edge out of its site, which keeps PR 7942's corner arm.

**What the text does not do.**
- It makes the false signs impossible to state. It does not make the probed bodies answer. With the
  definite signs fixed and nothing else, they become honest in-band refusals.
- They answer only once a unit reads the Zero as the cover's stand-off; for planar faces that is
  the cover's extent along the plane's normal. The text allows that reading and does not require it.
- Nothing was built or run. The probe outcomes are predictions from the committed outputs and the
  arithmetic. The ring was checked by derivation, and by one designer to 60 digits.

**Confidence.**
- The kinematics and the four counter-examples: sure.
- The two kinds as the whole of what a definite sign over an extent says: likely.
- That the two faulty mints then need a known point: likely, by reading. `Oblique` is always the
  some-point kind, because its datum is read at a vertex that lies on the plane. The pair door's
  `Apart` can be either kind: an offset less the tilt's bound gives the every-point kind, and the
  tilt alone gives neither.

**Held apart from the others:** nothing.

</details>

<details>
<summary><b>Designer C</b></summary>

**Decision: sign the text (likely).** A verdict over an extent is a claim about one function on it.
That function is each point's *stand-off*: the point's distance from the other carrier, meaning
the plane, surface or line the verdict holds the extent against. Today's tilt times far distance
is only a bound on it, from above.
- A **Zero** says sup stand-off ≤ ε. It is read over the extent's cover (its outside), either as
  the stand-off itself or as a bound on it from above.
- A **definite sign** is one of two claims:
  - *every point* stands past the band on one side. This is read over the cover, from below: the
    datum at its site less the tilt levered from above (`k_stats::decide_across`'s floor, in
    production in the intersect, locus and join rows).
  - *some point* stands past the band. This is read at a point known to lie on the extent, as that
    point's own stand-off: a margin, with no arm.

**Why a tilt times a far distance proves neither kind (sure).** A turn θ about a line A through o
moves p by θ·dist(p, A) ≤ θ·|p − o|. Only the part of that motion along the other carrier's normal
is stand-off. So θ times the far distance bounds every point's stand-off from above, which proves
a Zero. It puts no point past the band. Taken from a datum it can prove the every-point kind;
alone it proves nothing definite.

Worked case, the review's strip: a face 100 × 1, and a plane hinged on its long side and turned
0.5ε per unit of depth.
- Today: 0.5ε × 50 reads `Oblique` at 25ε and the split refuses.
- Under the text: every known point stands at most 0.5ε off, so there is no definite sign.

**The approved sentences that change, and the case that forces each.**
- **PR 7619, "a definite sign of a datum that turns about a known line is levered from that line."**
  Counter-example: a ring, a cylinder face of radius 100 and height 1. The other cylinder's axis is
  turned θ about a known line through the ring's centre. A point at height s and azimuth φ moves
  θ·(0, −s, 100 sin φ): almost all of it slides along its ruling. It stands off by θ·s·sin φ ≤ θ/2,
  while its distance from the line is up to 100.
  - Replaced by: a definite sign is levered from a line only where the point is known to stand at
    that length from it and to move along the other carrier's normal.
  - Two cases meet that, both exact: a point straight out of a corner, against another direction
    out of it; and a plane face against a plane meeting it along a line edge. 7619's own instance,
    the dihedral of two plane faces, survives.
  - That reading is decided as one sum with what the datum reads at the line. An edge that is On
    only to within ε otherwise leaves a sign read at Kε holding only (K − 1)ε.
- **PR 7634, the two-directions sentence ("each read from below and from above").** From below now
  only along a straight edge. Counter-example: an arc leaving the corner at angle θ to the other
  direction and bending toward it with relative curvature κ stands sθ − κs²/2 off, so a sample at
  s is not θ·s off.
- **PR 7634, the drawn direction.** A definite sign on a drawn direction must be read at a point
  along that direction. Counter-example: on the strip, a divider square to the hinge runs only 1
  inside the face, while the face's far distance (about 50) is reached along the hinge.
- **PR 7634, the record clause.** A record holds its lever from below only where its known points
  meet the condition above: an edge running straight out of the site. Counter-example: the strip
  again. A face record holding its far distance from below is today's `FaceReach`, which mints the
  false `Oblique`.
- **`## Open`.** The dihedral's question becomes what each face is held against along a curved
  edge. The span's middle serves only Zeros.

**What the text does not do.**
- With the definite sign repaired alone, the probed bodies still refuse, now honestly, in band:
  the far-distance Zero reads 25 to 50ε against a truth of 0.5ε. They answer only once a unit
  reads the Zero as the stand-off over the cover (for planes, the cover's window along the
  normal). That is the unit's work, and the text only permits it.
- Nothing was built or run. Every outcome here comes from reading the code and from arithmetic.
- The mints still need changing: `face_alignment`'s `Oblique` and the pair door's `Apart` become
  some-point readings at known points, as `torus_pair_witnessed` already does for tori.

**I hold nothing apart from the other two.**

**Confidence.**
- Kinematics and the four counter-examples: sure.
- The two kinds of definite sign, and `decide_across` as the every-point kind: sure.
- The text as a whole: likely.
- The probes answering after the cover-stand-off unit: likely, not run.

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01EdpJs4dRmhgaKbdqQzfNmw
