# Design question: what the lever beside a shared edge is measured from

You are a designer. Read `docs/prompts/designer.md` IN FULL before
anything else; it binds you, and it says what your report is. This file
states the problem. The options are yours to find.

## Terms

- ε is the tolerance (1e-9 m at the default); *the band* is ε to K·ε
  (K = 10). A reading in the band is refused as ambiguous.
- *The embedding question* (`topo::clearance::embedded`) asks whether a
  finished body's surface meets itself. Beside an edge two faces share
  it cannot ask for distance between them (they meet there). The
  ratified clause (`[topology.tiers]`, `docs/DESIGN.md`) has it ask
  instead that "each part of either face's boundary that does not meet
  what they share (an edge with no vertex on it, a vertex off it) is
  more than the band from the other face", and read that "through the
  angle between the two faces … levered … how far the narrower face
  runs out from what they share to where it first ends, at the nearest
  such part or at its own far side, whichever is nearer. That run times
  the angle's sine … passes by more than the band."
- *A stranger*: a part of a face's boundary that does not meet the
  shared edge. *The near run*: the distance from "what they share" to
  the face's nearest stranger. *The far run*: to the face's own far
  side.
- *The carrier*: the 3-D curve a shared edge lies on (a line, a circle,
  an ellipse, a spline …), which continues past the edge's two ends.
  *The span*: the part of the carrier between the edge's ends, the edge
  itself.
- *The lever's inequality*, as the orchestrator reads it (a hypothesis;
  check it): two surfaces crossing along a curve C at angle θ; a point
  of one surface at distance r from C is about r·sin θ from the other
  SURFACE (exactly, for two planes). C is the whole curve the surfaces
  meet along. The faces are parts of those surfaces, and the edge is
  part of C.

## What exists

- Ev's ruling of 2026-12-05 (PR 8367, merged; the `[topology.tiers]`
  sentences from "The run is a fact of the two faces and what they
  share" on): the question measures the run itself, as an enclosure
  refined until each margin it enters resolves; tier 3 keeps no run.
- Main still reads the FAR run, kept by tier 3
  (`geom_brep::extent`: `Locus::of`, `locus_span`, `BoundaryStations`).
  It measures from the shared edge's WHOLE CARRIER: a line and a circle
  whole, an ellipse or a spiric oval over the whole curve.
- The unit in flight (`origin/embed/near-run`, draft PR 8408; row
  `work/embed/the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs.md`)
  builds the near run as the ruling says: `NearRun::of(from, strangers)`
  in `crates/geom-brep/src/extent.rs` on that branch, with
  `RunFrom::Span(carrier, span)` today. It measures from the edge's
  SPAN.
- The row that names the disagreement (on `origin/embed/spline-locus`):
  `work/embed/the-near-run-reads-from-the-shared-edges-own-span-where-the-far-run-reads-its-whole-carrier.md`.
- A second unit waits behind near-run: the far side through the same
  reader, tier 3's kept runs removed
  (`work/embed/a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision.md`).
- Also in flight and adjacent: `origin/embed/wedge-clears` (draft PR
  8359), building Ev's ruling on PR 7994 that between faces that meet a
  distance only ever clears and never convicts.

## What was measured

A measurement lane read the near run three ways at every shared edge,
changing only what it is measured FROM: (a) the span; (b) the whole
carrier; (c) the carrier restricted to the stretch the OTHER face
extends along (lines and circles only, sampled). These are what was
measured, not a list of answers. Its three reports are beside this
file, verbatim: `design-near-locus/M1-census.md`, `M1-addendum.md`
(corrects M1's rounded-cylinder paragraph), `M2-tongue.md`. Branch
`origin/embed/near-locus-probe`. All at ε 1e-9. In short:

1. **From the whole carrier, bodies main certifies would refuse.** On
   the tour, 817 of 3362 face-edge pairs in 31 bodies (all 31
   `Embedded` on main and on the unit's branch) read a lever in the
   band from the whole carrier; in the sweep suite, 1805 rows in 44
   passing tests. In every one the stranger truly is within the band of
   the carrier's continuation: a face's own edge collinear with or
   crossing the shared line past the edge's end (a fin's root on a
   base, a pip, a slot), or arcs of one circle. The other face is not
   there.
2. **From the span, the lever over-reads.** A constructed body ("the
   tongue", M2 case 4): faces A and B share a segment S; past S's end
   the carrier runs on inside A; B is a thin wedge over A at
   sin θ = 5e-7 whose far edge T stands 5e-9 (half a band) over A's
   interior, 1e-2 from the carrier and 0.5 from S's span. Read from the
   span, the lever is 0.5 × 5e-7 = 25 bands and passes; from the
   carrier, 0.5 band; the true distance from T to face A is 0.5 band.
   So the span reading certifies a part that is inside the band of the
   other face, at the reader. No tongue was certified as a whole body
   or as the pair A, B: the walk refuses on its depth or pair budget,
   or other faces of the fixture land in the band. The escape is shown
   at the reader and not at a verdict.
3. **The restricted reading (c)** is in the band on 21 tour pairs (five
   bodies main certifies) and 245 sweep rows, and passes the other 796
   flagged tour pairs. It was not measured for ellipses, spiric ovals
   or splines.
4. Not reached: bodies with a NURBS face; curved carriers in the
   constructed escape; ε other than 1e-9.

## What needs deciding

What the lever beside a shared edge is a statement about, and so what
the run is measured from and to, such that a part of one face inside
the band of the other is never certified (the tongue) and a body whose
faces are nowhere near each other away from what they share is not
refused (the 31 tour bodies). And whether the near side, the far side
and tier 3's kept facts should read one thing. The clause's words are
"what they share"; the code reads them two ways, and the measurements
say neither way is right as it stands.

## Where to look

- `docs/DESIGN.md`: `[topology.tiers]` (quoted above; read the whole
  clause), `[tolerance.epsilon]` (an angle is levered at the reach of
  the geometry it governs), `[tolerance.measure]`, `[topology.census]`.
  Provenance: `git log --all -S'<short phrase>' -- docs/DESIGN.md`;
  PRs 7456, 7994 and 8367 carry Ev's own words on the lever.
- `crates/topo/README.md`, `crates/geom-brep/README.md` (design pages).
- On `origin/embed/near-run`: `crates/geom-brep/src/extent.rs`
  (`RunFrom`, `RunPart`, `NearRun`, `Locus`, `locus_span`,
  `BoundaryStations`), `crates/topo/src/injective.rs` (`departure`,
  `parts`, `extent_of`, `Facts::of`, `LeverAt`),
  `crates/topo/src/clearance.rs` (the walk; what a certified cell
  discharges).
- On `origin/embed/near-locus-probe`:
  `crates/topo/src/near_locus_probe.rs`,
  `crates/topo/src/near_run_bodies/rows.rs` (`the_tongue_is_measured`).
- `work/embed/log.md` on `origin/embed/tracker`: the entries of
  2026-12-06 from "near-run's three traces" on.

## Mechanics

- Work read-only against the branches above. If you want a tree, make
  your own worktree outside `/tmp` and outside `/home/user/cad`
  (`git -C /home/user/cad worktree add --detach /root/design-<your
  label>-locus origin/embed/near-locus-probe`), with your own
  `CARGO_TARGET_DIR` outside it. A cold build of `topo` is 16 to 20
  minutes: build only if a measurement would decide between answers,
  and say what you ran. Do not push, commit to any shared branch, or
  message any other session.
- Scratch files go under `/root/design-<your label>-locus-scratch/`,
  never the session scratchpad.
- Your report is your final message, in the two sections
  `docs/prompts/designer.md` names, ≤150 lines. Do not name yourself or
  a model.
