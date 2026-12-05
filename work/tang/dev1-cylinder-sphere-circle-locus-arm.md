---
id: dev1-cylinder-sphere-circle-locus-arm
kind: issue
title: A coaxial kiss along a circle refuses at every op; the locus the section reading decides is a line or a circle, and the material-sector rule reads both
status: closed
closed: 2026-12-01
opened: 2026-08-23
refs: [971, 967]
priority: P1
cost: H
---

## From GitHub issue 974

Opened 2026-08-23; 0 comments.

(m9-3 lane)

The M9-3 follow-up STOP-reported in PR #971: the cylinder×sphere G1 cap rim (a sphere-capped tube — the other faithful in-scope analog of the lily tube chain) needs the DEV-1 closed-form witness lane widened by a coaxial cylinder×sphere CIRCLE arm:

- `TangentLocus` gains a `Circle { center, axis, radius }` variant (rest.rs); `tangent_locus` gains the coaxial cyl×sphere arm (decisions: center-to-axis perpendicular offset, radius gap — both metre margins under the existing `tangent_locus_*` row family; non-coaxial point tangency stays `Unsupported`, a point is not a locus the C3 record supports).
- Consumers: `verify_tangent_declaration`'s witness build (a `Curve3::Circle` carrier — the circle-carrier jet certificate lane already covers cyl×sphere, built for the M5 PR-12 fillet trimlines), `tangent_lump`/`record_germ_dir` (locus tangent at the site point: `axis × (p − center)`), and the m9_2_census_door pattern matches (a second variant makes `let TangentLocus::Line {..}` refutable).
- This revises the ratified DEV-1 set (M9-1 PR-2) and PR-A's door text (#967) — a design revision to discuss, not a lane's own call.

**BLOCKING PRECONDITION (M9-3 fix-pass adjudication, M1):** the reduce rung's covered endpoint posture consumes a *separation invariant* of the witness lane — every configuration `tangent_locus` mints a locus for has each carrier wholly in ONE closed residual half-space of the other, so an on-carrier edge under declared cover never crosses the partner surface (its residual is one-signed). The convexity of a line's residual bounds its MAXIMUM at an endpoint, not its minimum, so the `(Zero, Positive)` endpoint branch is sound only through this invariant (reduce.rs, the declared-cover rung; the contract sentence lives on `tangent_locus`). The coaxial cyl×sphere pair's residuals are one-signed in OPPOSITE orientations per direction (the cylinder lies outside the sphere, the sphere inside the cylinder), so the circle arm must restate its own residual-sign story — which covered incidences are admissible on which side — before it may land.

## Home

`crates/topo/src/boolean/rest.rs` and `carrier_eq.rs` are in S-MATE's `paths:` territory, and Rest reach is its charter.

## 2026-10-02 — re-scoped (TANG, after the DEV-1 designer pair)

The BLOCKING PRECONDITION above is stale: the coaxial cylinder×sphere
separation invariant is measured and satisfied
(`crates/topo/tests/verbs_cylsph_tangent_residuals.rs`). The row's
motivating fixture is in the wrong class. A sphere-capped tube's rim is
a wedge-π seam with aligned normals, not a `Tangent` contact (C1, C4),
so a circle witness gives it nothing; its path is
`a-declared-rest-mate-does-not-license-its-rim-against-the-partner-wall`
and `pi-seam-between-two-operands-has-no-declaration`. The two
designers agreed on this disposition:

- A circle locus serves the coaxial KISS only: a ball in an
  equal-radius bore (wedge 2π), or a rod ending in an equal-radius
  spherical hollow (wedge 0). Its consumer mints the cusp edge, which is
  unbuilt for the LINE locus too (`declared-cusps-second-order-wedge-arm`
  item 3), so it banks with that arm, as MATE-7 Q2 banks the
  torus×torus witness.
- When it builds, it builds in general form. `TangentLocus` wraps a
  `Curve3` (Line | Circle) with `tangent_at(p)`: coaxial surfaces of
  revolution touch where their meridian profiles touch, swept about the
  axis, and the line arms are the same construction swept by
  translation. The certified side each carrier lies on is DATA on the
  verified declaration (see
  `covered-circle-rung-reads-a-negative-endpoint-as-a-crossing`). The
  material-wedge routing runs first, on the locus, for every shape. The
  arms read the section classifiers' tangency variants
  (`tangent-locus-re-meters-the-section-classifiers-tangency`).
- The DEV-1 set's provenance is an orchestrator's acceptance of an
  implementer deviation (M9-1 PR-2, `docs/MODEL-AB-LOG.md`), so
  widening it later reverses nothing Ev ruled.

## 2026-10-19 — a second consumer: the face–face record of a touch-only kiss (CONTACTHOLD)

This row is parked because "its consumer mints the cusp edge". Since then C7 (`crates/topo/README.md`) says two operands touching only along a tangent line get no junction, the touch being a record (face–face where the line runs through an interior). If that reading carries to a circle — a torus on a plate, a ball in a bore of its own radius — a touch-only coaxial kiss would consume the circle locus as a face–face record, with no cusp edge; nested (overlapping) cases under ∖ and ∩ would still owe the wedge-0 junction. Extending C7 from lines to circles is a change to ratified text, so it is a question for whoever un-parks this row, not a decision recorded here. CONTACTHOLD's `a-rim-locus-tangency-through-two-faces-interiors-mints-no-face-face-row` is parked behind this row and carries the probe poses.

## Unparked (2026-11-29)

The blocker named here, `declared-cusps-second-order-wedge-arm`, no
longer gates this row. Its re-read against main found that the
line-locus cusp edge this row was banked behind builds: a wedge-2π rim
unions with no declaration
(`m9_3_zip::kissing_rounds_rim_unions_and_carries_the_tangent_intersection`),
and C7 records the wedge-0 junction along a line locus as built
through the ON-edge lane. What remains of that row's boolean half is
the material-crescent line form
(`a-material-crescent-tangent-line-builds-two-coincident-cusp-edges`)
and the vertex-free kiss
(`a-cylinder-through-a-hole-tangent-along-a-ruling-with-no-vertex-there-refuses-curved-pierce`),
neither of which is a circle-locus arm. The circle loci are this row's
own work, and the question the 2026-10-19 note raises (whether C7's
touch-only reading carries from lines to circles) is still open for
whoever picks it up.

## 2026-11-30 — weighed by three designers; the text change waits on Ev

Three designers weighed the row; their reports are in the `[ev]` PR (`tang/ev-circle-kiss`). They agree:

- **Measured on main.** Every coaxial-kiss pose refuses at every op, in both orders: a ball in an equal bore, a ball inside an equal rod, a rod with a ball centred on its end, a ball resting on a torus, a torus on a plate, a torus sunk in a slab. They refuse at the crossing layer (`CurvedPierceUnsupported`, or `CurvedPierceEscalated` on `ArcCylinderRoots` / `ArcTorusRoots`, margins about 2e-9 at the default ε), or as `CurvedBooleanUnsupported { Torus }`.
- **A circle is the same construction as a line.** Coaxial surfaces touch where their meridian profiles touch, swept about the axis. Each op's result is read off the material sectors in the normal plane, the rule tier 3 states for lines (PR 5395). The text change, "tangent line" → "tangent locus" in C7 and tier 3, is the `[ev]` question.
- **The row's 2026-10-02 shape is superseded.** "The certified side as data on the verified declaration" has no home after D10; consumers read the sides. The locus comes from the pair's section reading: `coaxial_tangent_circle` already builds the circle for cylinder×sphere, sphere×torus, cylinder×torus and plane×torus from the classifier's pose rows, which name the tangency `Unminted(NoCarrier::Tangent)`. Only step-import calls it today.
- **Prerequisite.** A full-turn face's seam meridian or ruling always crosses the kiss circle, touching the partner at a double root that lands in band. So the crossing layer's reading of an edge that touches on a glued locus (`a-cylinder-through-a-hole-tangent-along-a-ruling-with-no-vertex-there-refuses-curved-pierce`, widened to any locus) gates every circle pose.
- **Out of scope.** A ball on a torus's spine (touching along a meridian) is not coaxial. It is the pipe-joint family and stays deferred.

`design: true` stays until Ev answers.

## Decided by Ev (PR 7882, 2026-11-30)

Ev approved the generalized text: C7 and tier 3 state the material-sector rule for any tangent locus, read per piece (a stretch where κ_rel keeps one definite sign). A neutral point is a node of the section and a vertex of the result. Every curve the section reading does not certify refuses typed where it is met. Ev's ruling: "in the text, no need to build anything but the circle now". This row builds the coaxial circle, in this order:
1. the crossing layer's reading of an edge touching on a glued locus (`a-cylinder-through-a-hole-tangent-along-a-ruling-with-no-vertex-there-refuses-curved-pierce`, widened to any locus);
2. the section's tangent component carrying its curve;
3. the glue door gluing every such component;
4. one sector reading per piece.

## 2026-11-30 — step 1 landed on its branch; unparked

`tang/glued-locus-touch` closes `a-cylinder-through-a-hole-tangent-along-a-ruling-with-no-vertex-there-refuses-curved-pierce`: the crossing layer reads a covered edge's touch off the glue's locus, a `Curve3` (`GluedPairs::tangent_locus`, `reduce.rs` `touch_on_glued_locus`), with a closed carrier's whole period as its window. Step 2's circle reaches it by having the glue answer `tangent_locus` with the circle. The reading needs the locus to be every point where the two carriers meet (the cover's one-sided certificate alone allows other touch curves), which a coaxial pair whose profiles touch once holds.

## Closed (2026-12-01)

Steps 2–4 for the coaxial circle (`tang/circle-locus-arm`):

- **The section's tangent component carries its curve.** The coaxial
  cylinder × sphere, sphere × torus and cylinder × torus arms list their
  `Zero` tangency as `ClassCarrier::Tangent(circle)`;
  `geom_brep::coaxial_tangent` returns the circle with the margins that
  decided it, plane × torus through its cap gap.
- **The glue door glues every such pair.** Where no line derives and no
  rim both faces end on exists, `verify_distinct` reads the coaxial
  circle, certifies the touch along its whole turn on the tangency
  table, and glues `Tangent`; `GluedPairs::tangent_locus` answers the
  circle, the cover reads it both ways, the tangent lump descends along
  it, the at-rest reader confirms a face–face record along it, and the
  no-crossings pass answers the pair. The glue door (`glue::decided_glue`)
  does not glue the circle in two cases. One is an edge of either operand
  within reach of the circle (the larger of the sweep's pad and the
  second-order strip `2√(2ρm) + m`, PR 7987's review 3) that is neither a rim riding it
  nor between faces the circle does not cut (on the glued carrier, or
  ending on the circle): an edge of a face cutting the glued face's trim
  across the circle leaves a touch record ending on it, which the census
  escalates (PR 7987's review 2). The other is a
  torus face with an edge of the other operand that is not a circle
  within reach of its core: GERM's line × torus door misses within the
  band, and the crossing layer faults on an ellipse there.
- **The sector reading.** Each op leaves what the material sectors
  give, through the readers the line already had: a touch's union is the
  two solids carrying the face–face records along the circle bounded by
  the seams' edge records; a nested pair's outer less inner refuses at
  the finish on its material crescent; a rod with the ball on its end
  leaves its seam or knife rim. κ_rel is constant along a coaxial circle,
  so it is one piece; no neutral point arises.

All six poses answer every op in both orders, at rest and turned, at ε
default, 1e-6 and 1e-12, at their closed forms
(`crates/sweep/tests/a_coaxial_kiss_along_a_circle.rs`), with the strip
beside the circle and a hair off it pinned.

What stays refused, each typed and on its own row:

- the material crescent's two cusp edges along the circle:
  `a-material-crescent-tangent-line-builds-two-coincident-cusp-edges`
  (evidence added);
- a torus whose own parallel edge lies on the touch circle:
  `a-torus-parallel-edge-on-a-coaxial-touch-circle-refuses-its-parting`;
- a torus in a bore of its outer radius (cylinder × torus):
  `a-rim-locus-tangency-through-two-faces-interiors-mints-no-face-face-row`
  (re-opened on that pose);
- a ball whose pole vertices lie on the circle:
  `a-ball-with-its-poles-on-a-coaxial-touch-circle-refuses`;
- a coaxial tangency whose faces do not meet, in an n-ary fold:
  `a-circle-tangency-whose-faces-do-not-meet-is-not-handed-to-an-n-ary-fold-step`;
- a coaxial cylinder and torus, held by the guard:
  `the-line-torus-guard-refuses-buildable-coaxial-cylinder-torus-poses`;
- an elliptic edge beside a glued torus circle faulted on the branch,
  and is fixed in the same PR (the guard at the glue door), closed on
  `an-elliptic-edge-beside-a-glued-torus-circle-refuses-as-a-classification-invariant`;
- a rod starting from a capsule's joint:
  `a-rod-reaching-past-a-capsules-joint-has-no-circle-cover` (narrowed);
- a circle whose torus face has a straight edge within reach is not
  glued until GERM's `the-line-torus-door-misses-silently-within-the-band`
  lands (evidence added).
