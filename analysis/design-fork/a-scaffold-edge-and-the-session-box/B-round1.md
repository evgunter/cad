## For Ev

**Recommendation (likely).** Retire the placeholder circle. Its replacement now differs by site. **Joints** are the edge `fuse` and the full revolve make between two vertices only so that a kill can merge them. A joint becomes a carrier-less edge whose mint asks the band whether its two points are one point, and whose kill moves the dead vertex onto the survivor, re-certifying every edge that ends there whenever the two points differ by even one bit. A join of two vertices at exactly the same bits is not a different thing: it is the same join with nothing to move. **The blend** states the real trim circle it already holds when it mints the edge. **The chord sugar** at a one-vertex site (and so the STEP importer's 437 self-loops) mints a carrier-less self-loop, which is refused at rest until it is described. The box clause is unchanged, and no in-box body newly refuses.

**What moved me.** In my first report, the joint asked that the two points be the same bits (one point key or equal coordinates) and refused otherwise. The other report said the same. The measurement refutes that: 192 of 53,232 `fuse` joints are not bitwise equal, most about one ULP apart and some up to 0.99999 ε. Today they build, and they build correctly. An exact ask would turn those valid Booleans and splits into refusals: a new refusing class of exactly the kind PR 7140's condition is about. I withdraw it.

**What a within-band join is.** The tolerance contract (`geom-core` README, "Float rounding") reads two points within ε as "the same point". So two vertices the band reads as one point are one point of the model, held twice because a pipeline computed it twice. Joining them means asserting that sameness and then holding the point once. That has three parts:
- *The mint asks* the same-point verdict on the two vertex points directly. Zero joins them. Definitely apart refuses: the operation claimed a coincidence that is not there, which is the kernel's defect. In the band, it escalates, as every verdict does. Today the circle's two endpoint pins put this question indirectly, against an invented `c(0)`, and admit roughly the same set (measured: 0.1–0.9 ε certify, 1.1–5 ε escalate, 20 ε refuses).
- *The kill owes* every edge ending at the dead vertex a new certificate at the survivor's point: its carrier was certified ending ≤ ε from the old point, and that is no longer the point it ends at. This is what `kev_describing` does today, but it keys the re-certification on the wrong fact: whether the killed edge has a carrier (`kev_merge_moves`: `Certified` → yes, `NullScaffold` → no). The right fact is whether the two points differ. The merge then moves nothing exactly when the points are the same bits, whatever the edge holds. (sure, by reading the measured kill paths)
- *The edge itself* needs no carrier. It has no length, and nothing about it is decided except the sameness above.

So a bitwise join is the degenerate case of the same join, not a second concept. A second concept would bring back what we are removing: two descriptions of one act, selected by a stored type rather than by the data. (likely)

**The measurement strengthens the case for retiring the circle.** The circle is not only refused at the box. It is decided on:
- Ten times, the mint certified chart images of the circle onto the placeholder's own halves, and the kill then decided each killed half's turn through the circle.
- About a thousand times, the site-row walk failed on the circle and **dropped the rows of every real half on that face's walked loops**.

Under the final state no row is minted on a carrier-less half (the null-edge posture), so neither happens. (sure that it happens today, per the measurement; likely that the null posture covers both)

**By site.**
- *`fuse`* (the Boolean's zips and partings, the split's pinch cones): the carrier-less joint as above. Its points can differ, as measured, so the re-certification on the kill matters here.
- *Full revolve* (three sites): the same joint. Its points were bitwise equal in every measured run, so its kill moves nothing. That is derived from the points; it does not hold because the revolve says so. It should use `fuse` and stop spelling `mekr`/`mef` + `kev` by hand.
- *Blend* (`mef_trim`'s one-foot arm, `lone_host_trim`): the real closed trim circle is in hand at the mint and is thrown away for the circle. Mint it with that circle instead, as the two-foot arm beside it mints its arc, so the edge never stands with geometry it does not have.
- *The chord sugar* (`Construct::mef_chord`/`mekr_chord`) at one vertex, and through it `step-import`'s phase A: a carrier-less self-loop. `set_edge_curve` gives it its first description later (phase C does this). If it is left undescribed, tier 2 refuses it at rest by name. Today the user gets a unit circle along the world x-axis, which a split cuts at `p + 2x̂`, and which does not follow the body under a rigid move.

**Taken from the other report.**
- Its correction that `euler.rs`'s `mev` sites are tests only.
- That the chord sugar lays geometry along the world axes, so a result is not carried by an isometry of its input.
- Its options D and E, and their rejection: leaving the refusal and reporting the class, or pulling the ask out of certification.
- Joints behind one `fuse` door, using null forms of `mef`/`mekr` rather than a new vertex-merge primitive.

**Rejected from it.** Its joint asks exact equality "as structure, not through the band". The measurement refutes this (above), and its own note anticipated it ("would need its own answer"). My answer is that the within-band join is the same act as the bitwise one.

**Texts.**
- The scaffolding convention on `self_loop_circle_at`: retire it.
- The "bitwise coincident" claims in `zip.rs`, `fuse.rs` and `certify.rs`: they are false, and they become "one point by the band, re-certified at the kill where the points differ".
- `null.rs` (F9): widen it to every edge with no locus, with the side record optional, and state that a killed null edge moves the dead vertex whenever the points differ.
- The box clause (PR 7140): unchanged.

**Confidence.**
- Recommendation: likely.
- The within-band join being one act with the bitwise one: likely.
- That no valid body newly refuses under the band ask: likely. The circle's pins measure from `c(0)`, not between the two points, so the admitted sets match within a factor of about 2 in ε, not exactly.

## For the orchestrator

- **Premise changes taken.** Measurement items 1 to 5 all bear. Item 1 reverses the exact ask in both first reports. Items 2 and 4 show that the kill's "does it move" key and the site rows are both reading the circle. Item 5 splits the "curve arrives later" sites into one that holds its curve (the blend) and ones that do not (the sugar, step-import).
- **To check before cutting.**
  - That the within-band ask on the two points admits every joint the pin admits today. The pin reads `|c(0) − a|` and `|c(τ) − b|` separately, so a pair up to about 2 ε apart can pass. Log `|a − b|` against the band verdict over the same sets. Any joint the new ask escalates is a class to report under PR 7140.
  - That `arc_of_circle` (or a sibling) certifies a whole-turn arc with start equal to end, so the blend can state its circle at the mint.
  - That the step importer has the curve at phase A. If it does, state the curve there rather than through the sugar.
  - That `kev`'s re-basing path (`certify_rebased_run`) runs on a carrier-less killed edge once "moves" is keyed on the points. The `RebasedNullEdge` gate concerns one end of a null edge moving, and is a different question.
- **Upstream, not required.** The ULP-apart pairs show a producer computing one crossing point twice. Computing it once would make most joints bitwise equal. That is worth filing, but the joint's meaning does not depend on it, and the fixtures at 0.3–0.99999 ε exercise the band on purpose.
- **Off the question** (from the measurement, not re-checked): `a_flush_union_at_the_session_boxs_wall_holds` fails at 1e-12. It belongs on the slate of the program that owns `topo/src/boolean`.
- **Sequencing.** As the other report says, PR 7272 cannot go green without either this unit or an honest interim. The interim that tells no lie is the row pinned to its refusal, with the class reported to Ev. An exemption in `run_checks` is not honest.
