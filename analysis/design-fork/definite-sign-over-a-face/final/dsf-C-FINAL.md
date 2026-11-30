## For Ev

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
