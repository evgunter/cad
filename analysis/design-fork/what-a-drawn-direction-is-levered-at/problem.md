# What a direction drawn inside a sector is levered at

You are a designer under `docs/prompts/designer.md` (read it in full
first; it is in the tree below). This is the statement of a problem, not
of its answers: the options are yours to find.

## What needs deciding

PR 8333 (unit `the-links-cone-takes-the-departure-record`, in review)
gives the link a second picture, a cone of DIRECTIONS: a `Dir` is a unit
direction and an arm (`geom_brep::LeverBounds`, a length known from
below and from above), and every decision is an arm times a quantity of
unit vectors, read at both bounds of the arm and acted on only where
they agree. A bound ray's arm is its edge's reach from the vertex.

A direction that is not a bound has no extent of its own: a ray of one
face placed in another face's wedge, a cut of a wedge by a plane, a
piece's end, a wedge's middle, a parity arc's reference, a whole nappe's
centre. And a sector's plane, as an operand, carries no arm at all (it
is a bare normal).

**What extent does a decision on such a direction read, in each use, and
what does the code hold so that the answer is by construction rather
than by a rule each reader applies?** With it: what a decision between a
direction and a sector's plane reads.

## Why it is a question now

The build answers "the lesser of the arms of what it was drawn between",
everywhere (`Dir::drawn` in `crates/topo/src/link.rs`; `Dir`'s `cut`,
`between`, `mid`, `references` in `crates/topo/src/link/picture.rs`).
Note `cut`: it returns the cutting ray's own unit with the arm
`min(self, a, b)`, so a ray placed in a wedge is from then on read at
that wedge's shortest bound, against every other plane.

Two independent reviews of the frozen head `09db691351` found the same
class of valid bodies that the merge base `2417cd6b9a` decides and the
head refuses (Ev's standing condition, PR 7140: such a class is reported
to Ev before the unit lands).

- **The body.** `tier3_tests::half_disc(0.8, h, ..)` (a post of height
  `h` on a half disc), a parallelepiped's corner tied at the post's
  corner vertex, one box edge 0.3 long along the bottom arc's tangent
  and lifted off the wall by a tilt `d` (its tip stands `0.3·d` off; the
  wall bends away under it), the other two box edges pointing away. A
  valid rest. Witness band: zero 1e-9, escalate 1e-8, f64.

  | post height `h` | base decides `Rest` from lift | head decides `Rest` from lift |
  |---|---|---|
  | 1 | 1.7e-8 | 1.7e-8 |
  | 1e-1 | 1.7e-8 | 3.0e-8 |
  | 1e-2 | 1.7e-8 | 3.0e-7 |
  | 1e-3 | 1.7e-8 | 3.0e-6 |
  | 1e-4 | 1.7e-8 | 3.0e-5 |

  The window is `escalate · 0.3 / h`: the box edge's tilt is being read
  at the arm `h`, the post's short edge, not at the edge's own 0.3. At
  `h = 1e-4` an edge 17 µm off the wall at its tip is `Unread(InBand)`.
  60 of 450 bodies of that sweep, 59 of 15,552 of a wider one, and 14
  readings of 3,800 in the other reviewer's battery rested (one crossed)
  on the base and refuse on the head.
- **A second table** (the other review; its body `Corner#135`, an edge
  0.3 long lifted off a plane of the seat beside an edge about 0.04
  long, the short edge scaled):

  | lift | short x1 | short x3 | short x10 | base |
  |---|---|---|---|---|
  | 3e-8 | InBand | InBand | InBand | Rest |
  | 1e-7 | InBand | Rest | Rest | Rest |
  | 3e-7 | Rest | Rest | Rest | Rest |

  Its author: the row at 3e-8 still refusing at ten times the short
  length says a second lesser arm is in play that it did not identify.
- **The other side of the same coin** (a reader probe, the head only): a
  sector whose two rays have arm 1, and a direction inside it tilted
  1e-11 off its plane. With the direction's arm 1e3 its side of the
  sector's plane reads `Positive` and the cone's material `Out`; with
  arm 1 it reads `Zero`; its place in the sector is read at the lesser
  arm (`Inside`) both times. `Dir::side` reads at the probe's own arm,
  since the plane has none.
- **The nappe's centre.** `rest::WholeNappe::centre` draws the axis
  direction with the rulings' arm `l`; nothing of the nappe stands `l`
  along its axis (its cap is at `l·cos α`), and the turn, lead and
  clearance readings inside `material_round` scale by `1/cos α`,
  unbounded as the cone flattens. Neither reviewer could build a body it
  decides wrongly; the base read at depth `l·cos α`.

The mechanism above is from the code and the tables; the lane is tracing
the one refusing decision (reader, operands, each arm, the base's
reading) and the trace will be handed to every designer when it is in.

## What stands behind the build's answer

- The approved text, `crates/geom-core/README.md`, "Float rounding",
  the consumed extent (PR 7634; Ev, 2026-11-24: "it can go ahead and
  we'll see if the reviewers find any issues", not sure it is fully
  sound): "A verdict on the turn between two directions out of one
  point, each with its own extent, when used over the part where both
  run, is levered at the lesser of the two extents' far distances from
  that point, each read from below and from above. A verdict used over
  more or less reads the extent it is used over. A direction drawn
  between them has no extent of its own, and a verdict on it reads the
  extent it is used over: that same part, or the face the direction lies
  in." And beside it: "a verdict that claims a definite sign reads the
  extent from below, one that acts on its Zero reads it from above, and
  one that acts on every sign reads both and acts only where they
  agree."
- The orchestrator's ruling of 2026-12-05 11:52Z and 12:01Z
  (`work/oneround/log.md`, those entries): the earlier design let a
  reader form a point out of two rays each at its own length, which
  reading all-below and all-above does not bound (rays `u0·l0`,
  `u1·l1`, both lengths in [1, 3], `u0·n = 0.3`, `u1·n = −0.2`: the
  midpoint reads +0.05 all-below, +0.15 all-above, and −0.15 at
  `l0 = 1, l1 = 3`). Two designers settled: unit directions and no
  points; a drawn direction takes the arm of what it was drawn between;
  each decision at the lesser of its two operands' arms. Rejected then:
  one least arm for the whole cone, because "it reads every Zero at the
  shortest edge at the vertex". The class above is that cost come back
  sector by sector.

## Where to look

- The tree at the frozen head, read-only:
  `/root/.local/share/cad-work/oneround-forks/arm/tree` (do not build or
  run; do not fetch). `crates/topo/src/link.rs` (`Dir`, `Dir::drawn`,
  `Dir::side` / `turn` / `ahead`, `Link::pieces`,
  `rest::sectors_material`, `rest::WholeNappe`, `metric`),
  `crates/topo/src/link/picture.rs` (the `Picture` trait and its two
  impls: what the point picture does at each of these places is the
  base's behaviour), `crates/topo/src/census.rs` (`tangent_sectors`,
  the feed), `crates/topo/src/cover.rs` (`face_reach_below`).
- The unit's row and its sibling:
  `work/oneround/the-links-cone-takes-the-departure-record.md`,
  `work/oneround/the-booleans-cones-take-the-direction-picture.md` (the
  Boolean's cones take this picture next; its bound-side readings are
  taken at each bound's own reach).
- The reviewers' rows and probes:
  `/root/.local/share/cad-work/oneround-lrr/review/PR-8333/rows/`
  (`liftable_rows.md` row R1 is the first body; `class.rs` the second;
  `probe.rs` `p1` the reader probe). Read nothing else under
  `/root/.local/share/cad-work/`.

## What an answer has to cover

- For each use of a direction that is not a bound (name them from the
  code), the extent its decisions read, and why that extent is a bound
  from below where a definite sign is claimed and from above where a
  Zero is acted on. The 11:52Z counterexample must stay answered.
- The two bodies above and the reader probe, worked: what each decides
  under your answer, and which bodies your answer makes newly refuse or
  newly decide against the base and against the head.
- What the type holds: whether a `Dir` with one arm can mean what your
  answer needs, per `docs/prompts/designer.md` section 3 on signatures.
- Whether the approved sentence stands as it is, and if you would change
  it, the sentence before and after.
- The nappe's centre, and whether it is the same question.
- What the Boolean's cones (the next unit) inherit.

Write your report to the path your dispatch names, in the two sections
`docs/prompts/designer.md` asks for, at most 150 lines.
