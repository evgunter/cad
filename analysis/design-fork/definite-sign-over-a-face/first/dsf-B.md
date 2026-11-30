# What a definite sign over a face holds

## For Ev

**Recommendation (likely).** A Zero over an extent and a definite sign over it are not the
same claim read at two lengths. A Zero is universal: the two are within the band at *every*
point of the extent. A definite sign is existential: they part by more than the band at
*some* point of it. So a definite sign is read at a point known to lie on the extent, a
witness, as the departure there; never as the tilt times a far distance from the datum's
point. Concretely:

1. **Text.** The lever bullet and the consumed-extent bullet say that a lever, read from below,
   is a lower bound on the departure only as the witness's distance from the *line the tilt
   turns about*. The far distance from the datum's point is the Zero's lever from above and
   nothing else. (Exact sentences below.)
2. **Mints.** The split's `face_alignment` decides `Oblique` only from a point of the face whose
   departure from the plane is past the band. The face-pair door decides `PairVerdict::Apart`
   only from a point of one face read past the band from the other's carrier. That is what
   `torus_pair_witnessed` already does for tori, made the rule for every kind. The ladder read
   over the ball then decides One or nothing: past the band there, unwitnessed, it is a
   straddle and refuses as one.
3. **Type.** A definite sign over an extent carries its witness. One type (`Parted`, say)
   holds the point and its margin, and is minted only from a point drawn from the extent's
   known points (a face's boundary vertices, `face_witnesses`). `FaceAlignment::Oblique` and
   `PairVerdict::Apart` hold it. A definite sign levered from a far distance then has no mint.
4. **Separable, also recommended:** for a planar face against a plane, read the Zero as the
   departure over the face's boundary covers instead of tilt × ball radius. The departure of
   one plane from another is affine on the face, so its greatest value lies on the boundary,
   and for line edges at the vertices. Then the two bounds meet and the probes' bodies answer.
   Without this part, the false signs become honest straddle refusals.

**Premise check (sure).** The brief is right, and the defect is narrower and also wider than it
states.
- *Narrower:* tilt about a line A through `o` moves a point `p` by `sin θ · dist(p, A)`. For
  a direction out of `o` (an edge leaving a vertex), A is perpendicular to the plane of the
  two directions, so `dist(p, A) = |p − o|`. So PR 7634's turn sentence, read on two
  directions' extents, is sound from below. The bullet fails only where the extent has
  breadth along A: a face, a ball.
- *Wider:* the same is true of data that are not tilts. Two spheres whose centres are
  definitely apart can still agree to within the band over a small cap whose points see the
  offset nearly edge-on. The same holds for a cylinder axis tilted about a point, over a face
  strip lying in the tilt's quiet azimuth. A definite sign of a carrier's datum is not a
  definite sign over an extent. The lever framing hides this because it puts one length
  where the truth is a function of the point. The witness reading covers every kind with
  one rule, so the "datum fixed by a carrier's form" question needs no separate answer.
- The census is not the point: any reader that turns a definite sign of a datum into a claim
  over a 2-D extent has this flaw, and the type in (3) finds them by not compiling.

**Ratified text in play.** "A verdict that claims a definite sign reads the extent from below"
and "the least over all points is not owed" came in with PR 7141, which Ev approved as
recommended ("sounds great!"). The text was agent-written, and the ambiguity sits in "reads the
extent": an extent's far distance read from below is not a lower bound on the departure. PR
7634's sentences were let through with a stated doubt. PR 7619 (approved: "a definite sign of a
datum that turns about a known line is levered from that line") already holds the right
principle for a *known* line. What it lacks is the case where the line is the reading's own: a
face against a plane meet along a line that only the two normals fix. PR 7926's monotonicity
clause ("a definite sign [stands] over any extent that holds the one it was read over") is
already the existential reading, and survives unchanged.

**The sentences (on this tree; to be merged onto PR 7619's text where that lands first).**
- Lever bullet. Replace "a verdict that claims a definite sign reads the extent from below,
  one that acts on its Zero reads it from above, and one that acts on every sign reads both
  and acts only where they agree." with:
  "a Zero says the two are within the band at every point of the extent, and reads its lever
  from above; a definite sign says they part at some point of it, and is read at a point known
  to lie on the extent, levered at that point's distance from the line the tilt turns about.
  A verdict that acts on every sign reads both and acts only where they agree."
- Consumed-extent bullet. Replace "Its lever is the extent's far distance from that point; the
  least over all points is not owed." with:
  "A tilt moves each point of the extent by the tilt times the point's distance from the line
  it turns about, which is never more than its distance from any point of that line. So the
  extent's far distance from that point is a Zero's lever, and the least over all points is
  not owed. A definite sign is read at a point of the extent as that point's own departure, a
  residual and so the margin; where the line is known before the reading (a dihedral along a
  line edge), this is the tilt levered at the point's distance from it."
- Same bullet, the record clause: "may hold that extent's lever, read from below and from
  above" becomes "may hold that extent's lever from above, and a definite sign it holds
  carries the point it was read at".

**The answers as final states.**
- **A. The witness (recommended).** A definite sign is a point and a margin. It is sound by
  construction for every carrier kind and every extent shape: a witness on the face proves the
  face parts there, whatever the axis. It needs no axis, so nothing divides by a small sine.
  It is consistent with the split's per-vertex classifications, because it reads the same
  points, so a sector cannot be read Clear while every point of its face reads On; that is
  the `ConsecutiveOnSectors` contradiction in the probe. What it leaves possible: false
  *refusals* where the greatest departure lies between witnesses (a curved boundary's middle).
  These are straddles, loud, and not false signs. For a curved face read against its tangent
  plane at `o`, the witness is the point's foot on that tangent plane, read against the split
  plane, not the point itself, because the face departs from its own tangent plane by
  curvature (likely). Reversible: the type can later admit a computed extremum as a witness.
- **B. The turn's own line.** Fix A = the meet of the two planes through `o`, and read the
  lever from below as the farthest known point's distance from A. For a plane pair this is
  numerically the same as A, since `sin θ · dist(p, A)` is p's residual, but it first needs
  the axis, which is the reading's own direction (`n₁ × n₂`, ill-posed as the sine goes to
  zero). It also has no form for non-tilt data (centres, apexes). Keep it only as PR 7619's
  sugar where the line is known in advance.
- **C. Whole-face readings decide Zero only.** A not-Zero is in band, never a definite sign. It
  is smallest, but every oblique face refuses, and the boolean loses the `Apart` that PR 7926
  routes to the distinct-carrier lane. Rejected.

**Worked example.** The hinged slab from the probe: the face is 100 along the hinge and 1
deep, `o` is mid-hinge, and the tilt is `sin θ = 0.5ε` about the hinge.
- Today: lever 50 from below, so the face reads `25ε` past the band, `Oblique`, and the split
  refuses `ConsecutiveOnSectors`.
- Under A: the witnesses are the four corners, with departures 0 and 0.5ε, so no definite
  sign. The ball/far-distance Zero reads 25ε, so the outcome is a straddle refusal, loud and
  not false.
- With part 4: the departure over the boundary is 0.5ε, a Zero, `Parallel`, and the split
  answers "below, whole", as at θ = 0.
- The boolean strip and tool are the same: today `Apart(25ε)`; under A, straddle; with
  part 4, `One`.

**Confidence.** That a far distance is not a lower bound on a turn's departure over a face:
sure. That the witness is the right reading of a definite sign over any extent: likely.
Part 4 (boundary departure for planar pairs): likely. That the tangent-plane foot is the
right witness for a curved face's local turn: unsure. That no false definite sign reaches
a builder rather than a refusal: unsure (not checked beyond the two mints and
`faces_continue`).

## For the orchestrator

- **Built on:** reading `parallel_face.rs`, `rules.rs` (the rule (a) loop, `Oblique` → `Clear`),
  `carrier_pair/verdict.rs`, `carrier_pair.rs` (`torus_pair_witnessed`, `face_witnesses`),
  `carrier_eq.rs` (`pair_door_reading`, `coincident_over_extent`), the review's M-2 and "three
  sentences", the committed probe outputs, PR 7619's and PR 7926's diffs to
  `crates/geom-core/README.md`, and fork-log rows 290 and 7634. No build, no probe run, and
  PR 7942 not read beyond its stat.
- **The precedent:** `torus_pair_witnessed` already reads a torus `Apart` only from boundary
  witnesses against the other carrier. The recommendation generalises an existing mechanism; it
  is not a new idea.
- **Assumed, not checked:**
  - that rule (a)'s consumers use `Oblique` only as "the face is not a wall in the plane"
    (existential). Its `Clear(sine)` then feeds the sector cross-check, and I did not trace
    every reader of `WallReading::Clear`'s margin;
  - that `FaceReach`'s "below" (`edge_reach_bounds(..).below`) is a lower bound on the
    farthest point's distance from the vertex: it is, and that is exactly the wrong quantity.
- **Other readers:**
  - `merge_faces::faces_continue` reads `oriented_plane_eq` over a pair ball, so its
    `Distinct` is levered past the arm the same way. For two adjacent faces the turn's line is
    their shared edge's line, the known-line case of PR 7619. A false `Distinct` there keeps an
    edge that could merge: a valid, unmerged body, neither a refusal nor a wrong body (likely).
  - `chart_region.rs` and `geom-brep/src/enters.rs` call `normal_alignment` too; not read.
    `one_record_across`, the census's and editor-core's readers, and the link's fan: not read.
- **The third probe** (slab 100 deep, true departure 50ε): a different defect, as filed. The
  face's definite sign is true there, and the witness reading keeps it. The wrong reading is the
  bound's `On`: a Zero read at the corner's arm and used against a face-wide verdict in one rule.
  That shares a root with M-1 ("which extent is a sign used over"), not with M-2. One
  observation for that row: within one reading the two signs can be used over different
  extents (a curved wall's `Oblique` is used at the corner, its graze along the contact), and
  the README states one extent per verdict.
- **Errors in the brief:** none of substance. The statement that the bullet is "false for a
  definite sign" should be narrowed to 2-D extents, or any extent with breadth along the turn's
  line; on a direction's extent it holds.
- **M-2's boolean C2 table** ("from above: the verdict is the Zero") is wrong as written,
  because the same reading mints `Apart`. Under A that row splits into Zero (from above) and
  `Apart` (witnessed).
