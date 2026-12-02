# EMBEDCHART — design problem: presenting a chart image no reading reads

**You are a designer.** Read `docs/prompts/designer.md` in full first; it
binds you, including its report format (`## For Ev`, `## For the
orchestrator`, ≤150 lines). Then `CLAUDE.md`, `docs/DESIGN.md` (the
clauses on certification, intervals and the pcurve/chart model),
`work/embedchart/program.md`, and the row
`work/embedchart/curved-presentation-reads-plane-and-cylinder-images-only.md`
(whole body; on `origin/embedchart/orchestrator` until it merges).

## What needs deciding

The injectivity certificate (`crates/topo/src/injective.rs`) decides,
cell by cell on a face's chart, whether two faces are apart. Where a
face's boundary edge runs through a cell, the face is "presented" by
reading that edge as a curve on the face's chart: `present_curved`,
`Reading::PlaneLine`, `vertex_corner`, `leaves_line` and the separators
read a chart curve through `ChartCurve` (`on`, `rate`, `at`, `wind`).
Today a chart curve exists for a conic on a plane and for harmonic
images on a plane or cylinder (`clearance::curve_of`, `chart_curve`,
`plane_conic`). An edge whose image is anything else — a `Nurbs`
carrier's `Projected` image on a cone, cylinder or sphere, a plane
bounded by a `Nurbs` curve or by a spiric (`SpiricImage::Cap`), and in
principle `Fitted` / `General` images — gives no chart curve, the face
is `Structural` there, and pairs across such edges refuse. That is a P0
row: ordinary Booleans of a cone, ball or torus with a plane or
cylinder are refused.

A trace established what downstream readers need of such a curve and
probed one way of supplying it:
`measure/embedchart-trace-curved-presentation.md` on
`origin/embedchart/trace-curved-presentation` (read it in full; its
probe is a probe, not a proposal, and it names an open question of its
own). Decide **what a curved presentation of such an image should be
built from, what it promises, and where that knowledge lives**, so that
every image kind the kernel mints is either presented or refused for a
stated reason.

## Why it is not obvious

- The face's boundary that the rest of the certificate reads
  (`Boundary::extent`, the sheets, the lift's joints) is the stored
  pcurve row, while the existing conic reading derives its chart curve
  from the 3-D carrier. Whether those agree depends on the image kind.
- `geom_brep` already knows these images (`Pcurve::chart_box`,
  `Pcurve::speed_bound`, the `Projected` and spiric image code), and
  PCERT's row `work/pcert/a-chart-images-rate-and-enclosure-are-each-spelled-twice-in-geom-brep-and-in-the-injectivity-certificate.md`
  (P1) already counts duplicated image knowledge between `geom_brep`
  and the certificate as a defect.
- Some image kinds also need a join (a closed image's whole turns) or a
  continuation through a vertex onto the same curve's next arc; whether
  those belong to the same design is part of the question.

Where to look: `injective.rs` (`ChartCurve`, `present_curved`,
`Form::of`, `graph_of`, `Curved::psi`), `clearance.rs` (`curve_of`),
`crates/geom-brep/src/` (the pcurve image kinds, `chart_box`,
`speed_bound`, `pcurve_cache.rs`'s harmonic table), and the PCERT row.

## Mechanics

You run alone in a cloud session; read, grep and, if it helps, build
and run probes on a throwaway branch `embedchart/design-cp-<your
letter>` (your dispatch gives the letter). Dev profile at opt-level 1
for the `all` test crates (release OOMs here). Never end your turn with
a build of yours running. No Co-Authored-By trailer in commits; your
report does not name your model. Do not open a PR or comment on GitHub.
Your final message is your report.
