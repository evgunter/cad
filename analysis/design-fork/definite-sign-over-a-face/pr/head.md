**The question: may "Float rounding" say what a definite sign over an extent is, as below?** A reviewer demonstrated that the lever text lets a tilt times an extent's far distance prove that two faces part where they are within the band everywhere ([the comment on PR 7634](https://github.com/evgunter/cad/pull/7634#issuecomment-7294837218)). Three designers agree on one text after four rounds. It narrows two sentences you approved, so it is yours.

## The decision

Write `f(p)` for a point's **stand-off**: its distance from the other carrier, the plane, surface or line the verdict holds the extent against. An extent is known from outside as its cover (a set that holds it) and from inside off points known to lie on it. The band is `(ε, Kε)`.

1. **A Zero** says `sup f ≤ ε` over the extent. A claim about every point, so it is proved on the cover and passes down: the cover's stand-off, or a bound on it from above.
2. **A definite sign is one of two claims.**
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

The branch first merges PR 7619's text into PR 7634's, so the bullet reads whole; that merge is the union of the two texts you approved. The new text is the last commit: the tail of the lever bullet, the consumed-extent bullet from "Its lever is" to its end, and the page's one `Open` item. PR 7926's sentence in the same bullet is unaffected and is merged when either lands.

After a yes: a definite sign over an extent becomes a type minted only from a known point or from a datum less a swing, and a far-distance lever a type only a Zero door accepts; then the Zero read as stand-off for plane pairs; then the curved edge's definite sign. Evidence, the rounds and the sites of the same class: `work/oneround/log.md`, entries of 2026-11-30 from 23:12Z, and the row `work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`.

## The designers, each on the final state
