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

(sweep results below)
