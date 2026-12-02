# EMBEDCHART trace: `curved-presentation-reads-plane-and-cylinder-images-only`

Lane `embedchart-trace-curved-presentation`, branch
`embedchart/trace-curved-presentation`. Tree: `origin/main` `2099cdeda`
merged with `origin/embedchart/remeasure-main-b` (the census door
`TMP_GATE`, the departure note, the unread corner's edges), plus two
`MEASUREMENT ONLY` commits of this lane:

- **the trace** (`TMPGEO`, always on with `TMP_GATE`): at every both-stuck
  exit, the two cells in space (ball reaches, the distance between the
  cells' centre points, the cosine between the faces' normals there, the
  shared vertices' points); a spiric carrier's identity (offset, plane
  normal, span) at an unread corner; at `leaves_graph`'s reflex return,
  the corner's two edges and their images.
- **the probe reading** (`TMP_CVP`, off unless set): a throwaway curved
  presentation for the images this row lists, to see what turns. It adds
  `ChartCurve::Carrier`, enclosed by the 3-D carrier's own interval
  evaluators over each parameter piece (`Curve3::eval`, `Curve3::deriv`
  at an `Interval` parameter): on a plane, `(C(t) − o)·e` for a spiric or
  spline carrier (admitted wherever `plane_conic` is: `present_curved`,
  `Reading::PlaneLine`, `vertex_corner`); on a cylinder, cone or sphere,
  a spline carrier through the chart's inverse (azimuth relative to the
  sheet the stored image's ends place, its rate `(x·y′ − y·x′)/ρ²`; height,
  slant `h/cos α`, latitude `atan2(h, ρ)` and their rates). `Form::Probe`
  reads no value along the image (`Curved::psi` is `None`), so the
  carrier arm never signs it; the planes and the graph sign it by
  membership. No join (`wind` is `None`). Not reviewed, not sound by
  argument: a probe.

Build: dev profile, `CARGO_PROFILE_DEV_OPT_LEVEL=1`; runs one test per
process, `--exact --nocapture --test-threads=1`, the test binary run
directly.

Per-test summaries: `embedchart-trace-curved-presentation/*.summ` (each
refused ask attributed its last `TMPREFUSE`; the corner's edges as
`carrier/image/shared`), the cells' geometry `*.geo`, times `runs.txt`.
All asks f64.

## Which witnesses are EMBEDCONE's

EMBEDCONE's `a-cones-section-arc-is-presented-as-a-curve-by-no-reading`
is a section ELLIPSE's focal image (`ChartCurve::Focal`) presented as a
curve. Its witnesses among this row's are the cone halves: the 24 cone/cone
census tests (the row's 2026-11-21 section; not re-run here),
`mesh split_rulings::a_run_on_a_cone_face_cut_by_an_oblique_plane_meshes`
(cone at the unread corner, a shared `Ellipse`/`focal` arc and a ruling),
and the plane/cone trio (`a_ring_on_a_cone_face…` holds on main;
`ringed_curved_faces…`'s cone pair no longer refuses). **The two cone
cavities are NOT that row's**: their cone image is a hyperbola,
`carrier=Nurbs pcurve=Projected`, which no focal form reads (nothing mints
a hyperbola as `FocalSection`), and they turn under this lane's spline
probe below. They are this row's spline class.

## The shapes

Exits are `beside_curve`'s unread corner (`@5119` on the probe builds,
`@5134` with `TMP_CVS`), `unread` (`@1939`), `leaves_graph`'s reflex return
(`@6602`/`@6609`/`@6624`), `leaves_line`'s reflex-at-the-vertex
(`@7264`/`@7271`/`@7286`); line numbers move between builds.

### N — a spline section: `Nurbs` carrier, `Projected` image on a cone, cylinder or sphere, a plane bounded by it

Witnesses: `sf2b_r2_probes::r2_a_conical_wedge_hollows…` (12 E, 4 R),
`shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows` (2 E, 3 R),
`mesh lift_probes::the_spline_section_bodies_read_lifts_that_close`
(spline group's named row; see below).

1. **Exit.** Every refusal of the two cavities: `departure`'s both-stuck
   return at depth 0, plane cap `6v1` × cone `9v1` across the hyperbola
   `17v1` (`Nurbs`, span `[0, 1]`), both vertices `11v1`, `12v1` near. The
   plane's two corners are `Line` + `Nurbs` (shared), the cone's `Circle`
   (a rim, `iso`) + `Nurbs` (shared): `beside_curve`'s unread corner on
   both. The row's cause: no curved presentation reads a `Nurbs` carrier
   on a plane (`plane_conic` takes conics) or a `Projected` image on a
   cone (`clearance::curve_of` builds no `ChartCurve` for it).
2. **The face there.** The cap is a plane `x = const` near the cone's
   axis; the cut is a hyperbola running from rim to rim. At depth 0 the
   cells are the whole faces (balls 0.06/0.12 m on the wedge, 1.1/2.1 m on
   the frustum); the cone cell spans the whole turn of `u`. The faces meet
   transversally along the hyperbola (normals at the cells' centre points
   `cos 0.84`–`0.97`, the cone's half-angle shows in it); apart elsewhere.
3. **What certifies it (probe).** With `TMP_CVP`, both faces presented by
   the carrier's own interval image and the cap's corners read by
   `Reading::PlaneLine`, the cone's by `Reading::Curve` through the rim:
   **the pair certifies, by the graph separator** (`graph_of`: it already
   reads any carrier, `carrier.eval`/`deriv` at intervals, and signs the
   two `Zero::Curve`s by membership; the probe gives no value along the
   image, so the carrier arm cannot be what signed it). Both tests then
   refuse elsewhere: a distance-walk `Budget(Depth)` at depth 40 between
   the outer cone `1v1` and the cavity cone `9v1` (EMBEDWALK's; not
   traced). So the reading is: per parameter piece (`PIECES` = 64 of the
   span), a sound enclosure of the chart image and a sound **signed**
   enclosure of its derivative, shrinking with the piece; nothing else.
   `geom_brep` has the first (`Pcurve::chart_box`, its `Projected` arm
   restriction-tight) and only an unsigned speed bound for the second
   (`Pcurve::speed_bound`), which cannot decide a piece monotone.

### S — a plane face bounded by a spiric (`Spiric` carrier, no chart image on the plane)

Witnesses: every plane/torus test. Plane side of the 6 reflex tests
(`germ_plane_torus_frame::a_nearest_tie…` 7 E/3 R,
`germ_torus_doors::a_chord_across_the_hole…` 2/1,
`mesh lift_probes::a_ring_sits…` 59/3, `lift_probes::every_loop_of_a_door_built…`
101/3, `reach_probes::a_torus_wall_holding_a_spiric_ring…` 19/12,
`reach_probes::a_ring_stored_a_period_away…` 76/21), of
`reach_probes::ringed_curved_faces…` (81/24: 12 of its refusals), and of
the two `germ_plane_torus_spiric` tests (donuts 67/42, fat corner bar
25/240), where plane × plane pairs refuse on it too.

1. **Exit.** The plane `Structural` at the unread corner `Line` + `Spiric`
   (the spiric shared with the torus, or, plane × plane, the line shared
   and each face's own spiric arc ending at the line's vertex), or at
   `unread` (`@1939`, the spiric alone in the cell). It is the row's cause
   **on the plane's side only**: in every one of these pairs the partner
   is stuck too (shape T below), and the probe shows the plane's side is
   not what the verdict waits on.
2. **The face there.** Plane × torus: the plane cuts the torus
   transversally along the spiric (normals `cos −0.10` / `−0.18` at the
   cells' centre points, balls 0.2–0.5 m, depth 7–20). Plane × plane (the
   fat bar's end square and side, the donut's box faces): two
   perpendicular planes (`cos 0.000`), meeting along a shared line or at
   two shared corners alone (`edges []`, both corners on the torus); each
   face's corner is a line and its own spiric arc.
3. **What certifies it.** The plane's chart image of the spiric,
   `p0 + pm·f(t) + pa·sin t` with `f = √((R + r·cos t)² − d²)` (exactly
   `geom_brep`'s `SpiricImage::Cap`, which `clearance::curve_of` drops and
   which `chart_curve`'s plane arm, reading conics through `plane_conic`,
   never derives), with its derivative `pm·f′ + pa·cos t`,
   `f′ = −r·ρ·sin t / f` (`f > 0` in the two-oval regime, so no
   division by zero). Admitted where `plane_conic` is today:
   `present_curved`, `Reading::PlaneLine` (`present_plane_corner` maps it
   into the line's frame, an affine map of its three coefficients) and
   `vertex_corner`. **Probe:** with it, every plane side in these tests is
   presented (`Of(Curve)`, `Pair(Point,Point)`) and every plane × plane
   pair on a line edge stops refusing (fat bar: the 44 asks at `Line` +
   `Spiric` plane × plane leave). The plane × plane pairs sharing two
   corners and no edge (fat bar, 24 asks) read only with stuck-typing's
   per-vertex ask too (`TMP_CVS`, below). **No witness turns**: each
   pair now runs to the depth-40 budget with the torus still stuck. A value
   along the image (the row's `Trig::psi` requirement) is not needed by any
   pair measured: a torus has no `implicit_of`, so the plane's carrier is
   the only carrier separator and signs the TORUS's presentation, and a
   plane × plane pair is signed across the line.

### T — the torus's corner, not its image (off this row)

The torus side of every plane/torus pair. Two kinds, both `wall` images
(read), meeting another edge at a vertex of the shared cell:
- **reflex wall/parallel** (`leaves_graph`'s `Leaves::Reflex` when the
  wall is read through the vertex, `leaves_line`'s negative rise at the
  vertex when the parallel is): the 6 reflex tests, the donuts (18 of 42),
  `ringed_curved_faces…` (12 of 24). The wall arc meets a parallel of the
  torus (`Circle`, `iso-v`) at an angle over π on the face's side.
  `present_curved` runs on along a straight edge at such a corner
  (`RunOn`); `present_wall` does not.
- **two wall arcs of different spirics** (the fat bar's end-square plane
  `z = ±0.396` against its side `x = ±0.1`; the donut's `z = −1.2`
  against `x = ±1`): `reading`'s `Wall` arm wants the other edge straight
  and parallel. A genuine corner of two curves on a torus.

These are EMBEDCHART's torus corner rows
(`departure-reads-no-curved-corner-off-its-shared-edge`'s
spiric-continued and torus corners), not an image this row lists.

### C — one spiric continued through a vertex, on the plane and the torus

The fat bar's last 24 asks and the donuts' 18 both-stuck asks under the
full probe: a plane corner of two `Spiric` arcs of ONE oval (one plane,
spelled `(n, d)` and `(−n, −d)`, adjacent spans meeting at `t = ±π` or
`±π/2`, where a torus edge splits the oval), and on the torus the same
two arcs as `wall` images. A tangent continuation, as `Reading::Conic`
reads for a conic; `continues` → `one_conic` takes circles and ellipses
only. It needs S's plane image too.

### N, the spline group's named row (`mesh lift_probes::the_spline_section_bodies_read_lifts_that_close`)

The ball (`r = 0.3`) centred on the cylinder's wall (`r = 0.5`), ∩ and ∪:
the section is a closed quartic, stored as `Nurbs`, `Projected` on both
charts. Baseline 4 E, 2 R, both at the both-stuck return, depth 0:
- ∪: cylinder `4v1` × sphere `8v5` across the section as ONE closed edge
  `13v1` (one vertex `6v1`), both faces `Structural` at `unread` (the
  shared curve alone): the image kind, and a closed one, so it also wants
  the join (`ChartCurve::wind`, a closed image continued through its
  vertex), which the probe does not give;
- ∩: cylinder `3v1` × sphere `5v3` across the arc `11v1` (`7v1` → `8v1`):
  the cylinder's corners are its seam line (`iso`) and the arc; the
  sphere's are the arc and `14v1`, the section's next arc (adjacent spans
  `[−1.026, −0.526]`, `[−0.526, −0.026]`): one curve continued through a
  vertex, as C is for a spiric.

### The title's other images: no body reaches them

- **A Villarceau circle** (`FocalSection` on a torus): pinned unread at
  unit level only (`injective::focal_rows::a_focal_image_is_presented_as_a_curve_on_no_chart`,
  passes). A plane × torus bitangent section is routed to the general
  rung and marched (`geom-brep` `intersect.rs`, the section's step 4), so
  a Boolean's Villarceau edge arrives as shape N on a torus, not as a
  focal row; no witness of this row holds one.
- **A harmonic image on a sphere or torus that is no coordinate line**:
  none is minted. The harmonic table returns no form where both angular
  channels move (`pcurve_cache.rs`, `_ => None`, "the sphere's general
  circles, the torus Villarceau class"); those are `Projected` and
  `FocalSection`. A sphere's off-axis circle is read in a pose
  (`present_posed`, PR 7113).
- **`Fitted`/`General`**: no witness here holds one (analytic charts get
  `Projected`).

What stops the first two if one appears is not an enclosure (`Harmonic`
and `Focal` have `on`/`rate` on any chart) but `Form::of` demanding a
`Trig` for a value along the image, which a sphere or torus image is not.

## Classes, counts, what turns

| class | what is missing | where it belongs | witnesses (refusals it holds) | turns alone? |
|---|---|---|---|---|
| N spline | a curved presentation of a `Nurbs`/`Projected` image (cone, cylinder, sphere) and of a `Nurbs` on a plane; for a closed one, its join; for two arcs of one section, `continues` | this row; one reading for every kind (below) | the 2 cavities (7 R), the spline row (2 R) | cavities: the departure pair certifies (graph separator); next exit a distance-walk budget (EMBEDWALK). Spline row: see its section |
| S spiric on a plane | the plane's image of a spiric (cap form) | this row, but in a PLANE face's readings (`present_plane_corner`, `vertex_corner`: EMBEDCORNER's fence) | plane side of all 9 plane/torus tests | no: every pair then waits on T |
| T torus corner | reflex wall/parallel; two wall arcs of different spirics | `departure-reads-no-curved-corner-off-its-shared-edge` (EMBEDCHART torus corners) | 6 reflex tests (all their R), donuts 24 of 42, fat bar 216 of 240, `ringed…` 12 of 24 | — |
| C spiric continued | `continues` for a spiric (one oval through a vertex), on plane and torus | the same corner row | donuts 18, fat bar 24 | — |

Counts are of asks (refused `TMPGATE`s) under the full probe
(`TMP_CVP` + `TMP_CVS`) on the two `germ_plane_torus_spiric` tests; on
main without either, the same asks refuse at depth 0 or at the reflex
corner as `base.summ` shows. No witness of the S/T/C group turns with S
alone; S is necessary for all of them (a plane × torus pair needs the
torus presented for the plane's carrier to sign it, and a plane ×
plane pair on the spiric's corner needs S).

## Does this depend on stuck-typing (PR 7974)?

Its diff to `present_curved` types the `Structural` (an edge, the
vertices, the meet of the two axes' loci) and `departure` refuses at the
both-stuck return only where the two faces' stuck loci meet, splitting
otherwise; `beside_curve` asks each corner by the pair near its vertex
alone. It does not touch `Form::of`, `chart_curve`, `reads_curve`,
`plane_conic` or `clearance::curve_of`: **the reading each class needs is
the same on both trees** (the stuck-b re-measure's exits are main's, at
the same sites). One sub-shape depends on it: the fat bar's plane ×
plane pairs that share two corners and no edge (24 asks) are read by S
only when the corner is asked per vertex, which main's `vertex_corner`
(exactly one shared vertex) refuses at depth 0. Probed: `TMP_CVS`
imitates stuck-typing's ask; with S and it, those pairs are presented
(`Pair(Point,Point)`); with either alone, not.

## One reading or one per kind

`present_curved`'s three steps, `leaves_line`, `present_plane_corner` and
`present_vertex_corner` read a chart curve through `ChartCurve::on`,
`rate`, `at` and `wind` only, over `PIECES` = 64 fixed pieces of the
edge's span. A value along the face's image (`Curved::psi`) is read only
by the carrier arm (`sign_on` with no `On`); the planes and the graph
read a `Zero::Curve` by membership, and `graph_of` already builds its
separator from any carrier. So **one reading covers N and S**: a sound
enclosure of the image and a sound signed enclosure of its derivative
over a parameter piece, tight enough at a 64th of the span to decide
the column monotone. The probe built it once for both (the carrier's
interval `eval`/`deriv`, affine on a plane, through the chart's inverse
on a cylinder, cone or sphere) and both presented. What is per kind:
- **the join** of a closed edge (`wind`: whole turns per period), for
  the spline ring (and a closed spiric oval on a plane);
- **a continuation** through a vertex onto the same curve's next arc
  (`continues`), C and the sphere's two section arcs;
- **a value along the image**, only if a pair needs the carrier arm; none
  measured does (Form::Probe gave none and the cavities certified).

The plane and cylinder harmonic readings give, beyond the enclosure: a
closed form tight at any width (`harmonic_span_box`), the join's `wind`,
a `Trig` for `ψ` along the image, and on a conic its own plane
(`planes_through`'s `whole`). Of these only the enclosure and, for closed
edges, the join are needed by the witnesses.

## Design question

**Which curve a curved presentation encloses, and where that enclosure
lives.** The probe enclosed the 3-D carrier pushed through the chart's
inverse (as `plane_conic` does for a conic). The face's boundary in the
chart that the rest of the certificate reads (`Boundary::extent`, the
sheets, the lift's joints) is the stored row. For every kind witnessed
the two agree to rounding (`Projected` is the chart's inverse of the
carrier, "exact, not a fit"; `SpiricImage::Cap` is the carrier's affine
image), so no witness separates them. For `Fitted`/`General` they differ
by the row's fit, and a presentation from the carrier would put the
curve where the extent is not, by up to the row's envelope: a new ε
concession or a reading of the row. And the row's derivative has no
signed enclosure in `geom_brep` (only `speed_bound`'s magnitude), so
reading the row means a new `geom_brep` API, while reading the carrier
re-derives in `injective.rs` what `geom_brep` knows, which PCERT's
`a-chart-images-rate-and-enclosure-are-each-spelled-twice…` (P1) already
counts against. No ratified clause was found in the way; the coupling is
that row and EMBEDCORNER's fence (S's corner readings are a plane face's).

Under the probe (`TMP_CVP`), the spline row's first four asks hold as on
main; the fifth (∪, the one that refuses at depth 0 on main) **did not
finish in 1,500 s** at opt 1 (killed by the run's timeout; main's whole
test takes 437 s). The depth-0 refusal is gone, and in its place a walk
that neither certifies nor refuses in that time. **Inconclusive.** The
likeliest reading is that the closed ring's join (no `wind` in the
probe) and the sphere's two-arc corner (no `continues`) leave a cell at
the vertex `Local` at every depth, so the pair splits until the pair
budget. Not traced further.

## Branch

Probes: `MEASUREMENT ONLY` commits `2d4d26f954` (the trace), `8dd0b96946`
(the probe reading), `62c1804992` (its line arm), and the `TMP_CVS` commit
after it. Never to be merged.
