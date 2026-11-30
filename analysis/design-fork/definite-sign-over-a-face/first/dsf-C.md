# What a definite sign over a face holds

## For Ev

**Recommendation (likely).** A verdict over an extent is a claim about one function on it, the
*departure*: at each point of the extent, how far apart the two things the verdict compares stand
(the face and the plane, or the two faces' carriers). A Zero says the departure is inside the band
at **every** point; a definite sign says it is past the band at **some** point. So the two are read
differently, not just from opposite sides of one number:

- a **Zero** is read from above, over the extent's cover;
- a **definite sign** is read at a *witness*: a point known to lie on the extent, at which the
  departure itself (a point's distance from a carrier) is decided past the band. It carries that
  point.

The lever (a tilt times an arm) stays as one way of bounding the departure. Its arm is a distance
from the **line the tilt turns about**, not from a point. Where that line is not known before the
verdict, a definite sign is not levered at all. The case is the turn between two normals read at
one point, whose line is their cross product's direction and is ill-posed exactly at the pose
being decided. There the definite sign is witnessed. The tree already does this in one place:
`torus_pair_witnessed` mints a torus pair's `Apart` only where a boundary point of one face stands
past the band from the other's carrier. The recommendation makes that the rule for every definite
sign over a two-dimensional extent.

The answer has two halves. Take the first for soundness and the second for the bodies the review
refused:
- **A1 (sound, needed):** definite signs over a face are witnessed. With only this half the
  probes' false `Oblique` and `Apart` become straddle refusals in band. That is honest, but still
  a refusal of bodies with answers (sure: at k = 0.5 the from-above lever reads 50ε and the
  witness reads 0.5ε).
- **A2 (tight, makes them answer):** where the departure is a closed-form point-to-carrier
  distance, a Zero is read as that departure over the extent's cover rather than as a sine times
  a far distance. For a plane carrier against a planar face this is affine and has its maximum on
  the boundary. The hinged slab (k = ±0.05 and ±0.5) and the strip with its tool then read Zero
  at ≤ 0.5ε and answer (likely; not run). Today both refuse a face that is within 0.05ε of the
  plane everywhere, in band at 5ε. That looseness is the same aspect ratio on the Zero side.

**Premise check.**
1. The problem is correct that the defect is real and lies in the definite direction (sure). The
   arithmetic: a tilt θ about line A through o moves p by sinθ·dist(p, A) ≤ sinθ·|p − o|. The far
   distance from o bounds the arm from above only.
2. The defect is narrower than "a definite sign over an extent". For the turn between two
   **directions out of o** (sector bounds, rays), the turn's line is d₁×d₂. Each ray is square to
   it, so a point s along the ray is exactly s from the line. There the far distance from o is the
   arm from both sides, and the "two directions out of one point … each read from below and from
   above" sentence is sound (sure). The defect is the turn of a **normal**. Its line lies in the
   governed surface, so the extent runs along it. So the class is "a normal's turn over a
   two-dimensional extent", whatever its carrier.
3. "Read the extent from below" was never false. What was false is the claim that the extent's
   far distance from the datum's point is the lever. The lever bullet's side rule survives; the
   consumed-extent bullet's definition of the lever does not.
4. Approved PR 7619 already says "a definite sign of a datum that turns about a known line is
   levered from that line". The open case is the unknown line. 7619 leaves it on the far distance
   from the point, which is this defect. Approved PR 7926's "a definite sign stands over any
   extent that holds the one it was read over" is the existential reading this rests on. A
   witness makes that clause true by construction, because a point of the extent is a point of
   every larger one.
5. Curved faces (likely). Rule (a) reads a curved face's tangent normal at o. Its definite sign
   there is a claim about the tangent plane along the contact, not about the face. M-1 already
   ruled that a graze is used along its ruling. The witness rule gives the right extent in both
   cases: the plane face's points, or the ruling's points. A point's distance from the split plane
   is closed form for every carrier, so the split never needs the lever form for a definite sign.
6. A false definite sign does reach a consumer that builds (likely). Under 7926 a pair that a
   definite reading rules out goes to the distinct-carrier lane, so a false `Apart` routes two
   coincident faces to be intersected as two carriers. Today it only refuses.

**Ratified text I would change** (`crates/geom-core/README.md`, "Float rounding"). The quoted
sentences are 7634's, which you passed: "we'll see if the reviewers find any issues". Rebase the
wording onto whichever of 7619 and 7926 lands first.

Lever bullet. Replace "A lever is never shorter than the region its verdict governs … acts only
where they agree." with:

> A verdict over an extent is a claim about its departure there: how far apart the two things it
> compares stand at each point of the extent. A Zero says the departure is inside the band at
> every point and is read from above, over the extent's cover. A definite sign says it is past the
> band at some point and is read from below, at a point known to lie on the extent, its witness. A
> verdict acted on at every sign reads both and acts only where they agree. A tilt moves a point by
> the tilt times the point's distance from the line it turns about, so a lever is a distance from
> that line: a point of the line reads it from above, and only the line itself reads it from below.
> A direction turned out of a point is square to its turn's line, so its reach from that point is
> its lever from both sides. A normal is not: the region it governs runs along its turn's line.
> Where that line is not known before the verdict, as for the turn between two normals, a definite
> sign is not levered; it is the departure read at its witness, a point's distance from a carrier.

Consumed-extent bullet. Replace "Its lever is the extent's far distance from that point; the
least over all points is not owed." with:

> Its far distance from that point reads its lever from above, and the least over all points is
> not owed; a definite sign is read from below as the lever bullet says.

In the record sentence, change "may hold that extent's lever, read from below and from above" to
"may hold that extent's lever from above and the witness of each definite sign".

**Each answer as a final state.**
- **A (A1+A2, recommended).** A definite sign over an extent is a typed record that carries its
  witness point. It is minted only from a point the extent's `Reach` holds as inside, so a lever
  read from a point cannot mint one (structural, and it fits the one-mint discipline of
  `ParallelFace` and `SameCarrier`). The face–plane verdict, rule (a)'s `Oblique` and the plane
  ladder's tilt rung `Apart` become departures at witnesses. Zeros over planar extents read
  departure over the cover. The sine × arm form remains for direction turns and for carriers with
  no closed-form point distance (splines). It also remains where the turn's line is known: a line
  edge's dihedral (7619). Pros: the ∀/∃ asymmetry is in the types; one reading of where a face
  stands against a plane replaces two (the turn at o and the boundary classes), which is what
  disagreed in `ConsecutiveOnSectors`; a precedent already in the tree. Cons: two forms of reading
  where today there is one; the witness for curved boundaries is only as good as the points
  sampled, which is sound but can be loose. Reversible: the lever form can come back behind the
  same mint.
- **B: lever a definite sign at the least width through o.** This is the least, over lines through
  o, of the extent's far distance from that line. It is axis-free and sound, with no witness. Cons:
  loose for every face that is long in some direction; the probes refuse in band; the Zero side is
  untouched; a third length to name and gate. I lean against it.
- **C: lever from the computed turn line** (n₁×n₂ through o). It equals A on a tangent plane, but it
  builds an intermediate that is ill-posed at the decided pose and then relies on the product being
  well-conditioned. `[simple.conditioned]` asks for the re-posing, which is A. Reject.
- **A1 alone.** Sound, smaller, keeps every Zero as it is; leaves the bodies refused, now in band.
  It is a defensible stopping point if you want soundness first and tightness filed apart.

**Worked example (the review's strip).** The face is 100 × 1. The plane is hinged on its long side
through the vertex o and turned 0.5ε per unit of depth. Departure at p is 0.5ε·depth(p), at most
0.5ε. Today `Oblique` is read at 0.5ε × 100 = 50ε, a false definite. Under A1 the witnesses (the
four corners) read at most 0.5ε, so no definite; from above it is 50ε, so a straddle refusal.
Under A2 the cover's departure is 0.5ε plus rounding, so Zero, and the face goes with its
material: "below, whole", as at k = 0.

**Confidence.** The geometry (premise 1, 2): sure. The ∃/∀ reading and the witness rule: likely.
A2 making the probes answer: likely, not run. The curved-face claim (premise 5): likely. The
distinct-carrier route (premise 6): likely, read from 7926's text, not traced.

## For the orchestrator

- Nothing built or run. The claims about the probes rest on the committed outputs
  (`review-mutants/head-probes-1e-9.txt` lines 89–114) and on arithmetic.
- The third probe (a slab 100 deep, 50ε true departure, `ConsecutiveOnSectors`) is a different
  defect. Its `Oblique` is true, and A keeps it (the witness at the far corner reads 50ε). The
  refusal comes from rule (b)'s bound classes read On at the corner's arm beside a face read clear.
  It is the same family: one fact read twice over two extents. A does not fix it.
- `plane_eq::plane_ladder`'s offset rung decides `Apart` on the offset read at the ball's centre,
  which is a point of neither face. After a Zero tilt rung it can be off by up to a band. This is
  probably a smaller instance of the same class; worth a row. Not traced.
- Census not done. `Margin::levered` sites with a far-distance arm that mint a definite sign were
  not checked in editor-core (`coincide/replay.rs`, `mate/*`, `eval/measure.rs`), in
  `merge_faces::faces_continue`, `one_record_across`, the link's fan, or geom-brep's
  `carrier_pose.rs` and `enters.rs`. The discriminant is "the turn of a normal (or another
  direction whose line lies in the governed region), definite sign, arm read from a point".
- `face_witnesses` (`boolean/carrier_pair.rs`) takes only edge start points. That suffices for
  line-bounded planar faces; a face with curved boundary edges needs interior points of its edges.
- The proposed text must be rebased onto 7619 and 7926, both in flight. The sentences quoted are
  this worktree's (7634's); provenance via `git log -S`: `b4d1fd3cb7` and `f2a9024a45`
  (the `[ev]` PRs), and 7619's `baf9df0720`.
- I assumed rule (a)'s `Oblique` has no consumer beyond "rule (a) is silent". `rules.rs` shows only
  that, and `WallReading::Clear` at the apex.
