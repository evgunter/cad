---
id: the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs
kind: unit
title: the embedding question asks each boundary part its distance to the other face, and a face with none its farthest point's (re-aimed by PR 8452 from the lever at the narrower face's run)
status: closed
closed: 2026-12-20
opened: 2026-11-30
priority: P1
cost: H
branch: embed/near-run
pr: 8408
---

## Re-aimed by Ev's ruling on PR 8452 (2026-12-06)

Ev, on PR 8452: yes to both decisions ("1. sure, i think this makes
sense"; "2. ok cool, that makes sense too then"). `[topology.tiers]`
no longer reads the two requirements through a lever. Each part of a
face's boundary that does not meet what the two faces share is asked
its least distance to the other face as trimmed, read on the part's
own pieces (from below over the face's surface less what is decided
outside its trim, from above by points decided on the face), clearing
past the band and refusing by name inside it; a face with no such part
is asked the distance of its point farthest from what they share; and
no length gates a cell's certificate. The text of the 2026-11-30
ruling below is superseded where it levers.

**This unit now builds the two asks, before the walk**, on the same
branch and PR (`embed/near-run`, PR 8408): brief
`briefs/brief-part-distance.md` on `embed/w3-briefs` at `5350a799f8`.
From what the branch had built it keeps the finding of the parts
(`Keyed`), the bracket search and its budget, and the typed refusal;
the near run as a lever (`PairRun`, `RunFrom::Span` gating
`first_order`) comes out. Main's gate (tier 3's kept far run) stays on
this unit's head; removing it is
`no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`.

**Review tier: dual, letter H.** A new reading that both clears and
refuses on the verdict path, whose soundness is not believed by
reading it.

## Ruling

Ev on PR 7673 (2026-11-30): "looks good!", on the text restated from
its rules after Ev's question of 25 Nov ("can it state the rules and
considerations that necessitate this design"). The text is
`docs/DESIGN.md` `[topology.tiers]`:

> Beside what two faces share they are within the band of each other
> whatever their angle ([topology.census]), and so are the edges that
> meet there, so there the question cannot ask for distance between
> what meets. It asks what it asks of pieces that do not meet: each
> part of either face's boundary that does not meet what they share
> (an edge with no vertex on it, a vertex off it) is more than the band
> from the other face, and neither face lies wholly within the band of
> the other. It reads both through the angle between the two faces
> (across an edge, the wedge or what is left of the turn, whichever is
> less; that it is an angle at all is the edge's class, tier 3's),
> levered as every angle is at the reach of the geometry it governs
> ([tolerance.epsilon]): how far the narrower face runs out from what
> they share to where it first ends, at the nearest such part or at its
> own far side, whichever is nearer. That run times the angle's sine,
> taken as one from a right angle on (no point of a face is farther
> from the other face than from what they share), passes by more than
> the band. The run is a fact of the face that tier 3 keeps, never a
> cell of the question's own subdivision, which shrinks as the walk
> cuts; and a certified cell is discharged whole, so the pair that
> holds it answers for every such part in it.

Two designers agreed on it after four rounds and two checks of the
restatement (fork-log row 7673; PR 7673's body holds the rules, the
considerations, the worked cases and each designer's final section).

## What is built today, and what the text changes

PR 7666 (`embed/verdict-read`) builds the sentence this replaces: tier
3 keeps, per face and shared edge (and per vertex shared alone), the
FARTHEST the face's boundary stands from the shared locus's whole
carrier; the question takes the lesser of the two faces' runs and
multiplies it by the two faces' sines off the separator, SUMMED
(`Tier3Facts` in `rest_facts.rs`, the runs kept in `validate.rs`,
`Locus::distance_below` in `geom-brep/src/extent.rs`, `Facts::of`,
`extent_of`, `parts` and `departure` in `injective.rs`).

1. **The lever.** The run is the lesser of two lengths: the least
   distance from the shared cell's own span to each part of the face's
   boundary that does not meet it (a boundary edge sharing no vertex
   with it, a vertex not on it), and the face's own far side (what is
   built today), which is also what a face with no such part reads (an
   end cap on its rim, a half-disc, a lune, a lens). "Meets" is by key,
   never by distance.
2. **The rate.** The sine of the angle between the two faces (across
   an edge: the wedge or what is left of the turn, whichever is less),
   taken as one from a right angle on, in place of the two rates
   summed. For plane faces it composes from the two faces' angles off
   the separator (sin(α+β), one where α+β is a right angle or more) and
   reads the same under the carrier and under the bisecting plane.
3. **Tier 3 keeps the same slots**; the recipe behind the number
   changes. The question still decides no class.

## Spec

- **Read from below.** A least distance is bounded from the unsafe side
  by stations: three stations of a stranger edge bound its least
  distance from ABOVE. Each stranger edge's whole cover is read, and
  where a term cannot be bounded from below it under-reads; it is never
  skipped. The far-side term stays as built (`BoundaryStations`,
  `injective::spanned` with `geom_brep::centre_line`).
- **The cap is explicit**: lever = min(near, far). A stranger vertex
  past the shared edge's end can stand farther from the edge's span
  than the face's far side (the sector sliver: about 10.05 m against
  9.6 m).
- **A vertex shared alone** takes the same recipe from the vertex. The
  ratified text is true there and defines no angle "between the faces"
  at a lone vertex: say in the design note what the built vertex arm
  reads as its angle, and stop if it needs a choice.
- **The Sym scalar.** PR 7666's fix pass measured that a crossing count
  run in tier 3 at the body's scalar freezes at Sym and breaks another
  program's coverage floor
  (`mass_props_are_thread_count_invariant…`). Whatever tier 3 reads for
  the near run must not `decide` per station at the body's scalar; say
  in the design note how it reads a lower bound at each scalar.
- **Cases the unit pins, each as it reads under the text** (ε = 1e-9,
  K = 10): the flat strip 1e-7 wide at a sine of 5e-5 refuses; the same
  strip with a vertex a metre off the edge's line REFUSES (certified
  today); a strip 0.6·K·ε wide at 2.6 rad and one 0.8·K·ε wide at a
  right angle REFUSE under every separator (certified today); a strip
  1.5·K·ε wide at 2.6 rad is certified; a face 2·K·ε wide at 2.8 rad is
  certified; the nine-contact body's sector sliver stays `Embedded`; an
  end cap, a half-disc, a D-shaped face and a tangent seam read as
  today; a lens inside the band between two shared edges refuses; an
  L-shaped face and a hole beside the edge read the arm's width and the
  distance to the rim.
- **Finished bodies**: `origin/embed/run-probe`
  (`crates/topo/src/run_probe_embed.rs`) builds four closed solids with
  a far boundary inside the band of the neighbour, and their controls,
  by Euler ops. Under the text the pair holding the shared edge refuses
  each; the controls hold. Take them in as body rows.
- **Newly refused valid bodies.** Nothing has measured whether an
  ordinary valid body is newly refused (a short chamfer beside a
  moderate wedge, a fillet's end, a hexagon-like face near the band, a
  notched shallow wedge). Before the unit is reported: the whole suite
  at three ε, topo's and sweep's slow sets and the tour walk against
  the base, every verdict that moves listed. A valid body that moves
  from holding to refusing stops the unit: it goes to the orchestrator,
  who takes it to Ev.
- **Re-pins and words**: `the_pairs_sines_are_summed_and_each_side_is_its_enclosures_sign`,
  `an_eared_strip_in_band_reads_its_ears_run`,
  `a_wide_wedge_reads_its_chord_under_the_plane_arm`,
  `a_flat_strip_inside_the_band_of_its_plate_refuses`'s doc ("the right
  verdict at the wrong door": under the text it is the right door),
  `parts`' doc, `rest_facts.rs`'s module doc, and spec item 5 of
  `the-embedding-question-reads-tier-3s-class-and-the-pairs-extent-from-the-verdict`.
- **Rows the unit files** (or finds filed): the shallow pinch (an edge
  that meets the shared edge at its end, swings away and returns into
  the band beside it: read by nothing; needs a body); the census's
  vertex-against-face and edge-against-face passes reading, for plane
  faces within one solid, the number the question now reads for every
  kind; a refusal that carries the run and the sine (today a failed
  lever reading surfaces as `Uncertified` or `Budget` with no length);
  and the spline shared edge, on
  `work/honeone/the-wedge-reach-counts-a-faces-run-along-its-edge.md`.
  `a-pair-past-the-band-beside-a-shallow-wedge-refuses-on-its-budget`
  is this unit's to re-measure (both designers expect the 20ε sliver to
  certify).
- **Not this unit's:** tier 3's own check of an edge's class, which
  levers at the farther face's reach (RESTFRONT's rows); it keeps its
  lever.

Letter H. Tier: dual, because it changes what a certifying reading
accepts beside every shared edge of every body and the lever's lower
bound is the kind of logic that is easy to get subtly wrong.

## 2026-12-01: built on `embed/near-run`

What the Spec expected and what was measured, where they differ:

- **The near run's door** (retired 2026-12-06: the question now
  measures the run itself, `geom_brep::NearRun`, below) was
  `geom_brep::Strangers` in `extent.rs`:
  every edge in pieces, each a chord with a bulge, read differences
  first; an arc of a circle also about its whole circle. It is
  `T: SpanLocate` and cannot `decide`, and the Sym floor holds (4 of 4).
  Each stranger edge's whole cover is NOT what is read, as the Spec
  said: a cover's near distance from a line reads zero for an arc in
  its own plane and does not certify for a parallel segment at a box
  scalar (the PR body's three dropped readings).
- **Piece counts carried verdicts** (retired 2026-12-06: no fixed count
  is left; below): a line 1 as the shared edge and 16
  as a stranger, a circle's arc 8 and 16, an ellipse or spiric 32, a
  spline 64. A spline at 32 refused the tour's spring; at 16 a long
  helical sweep. Filed P1:
  `a-curved-edge-that-is-no-circle-is-read-through-its-pieces-bulge-so-a-strip-narrower-than-it-has-no-near-run`.
- **"What they share" is pair-wide** (every edge and vertex on both
  faces), not the shared edge's own two ends.
- **The slot held `Run { near, far }`** (retired 2026-12-06: tier 3
  keeps the far run alone again), not one number: the spanned
  raise is the question's, and `min(near, max(far, spanned))` is no
  function of `min(near, far)`.
- **The carrier arm past a right angle** reads `sin θ`, not one: the
  1.5·K·ε strip at 2.6 rad is certified by the plane arm alone. Filed:
  `a-pair-only-the-carrier-arm-reads-at-an-obtuse-wedge-is-read-at-its-sine`.
- **A vertex shared alone** composes the two faces' sines as across an
  edge. The text does not state that angle. Filed for Ev:
  `the-angle-between-two-faces-at-a-vertex-shared-alone-is-not-stated`.
- **The 20ε sector sliver reads `Embedded` in the one pose the row
  builds** (`the_sector_sliver_twenty_epsilon_apart_at_its_far_end_is_embedded_as_built`,
  130 splits), since `embed/verdict-read` at `a60dc87b17` was merged
  in; on the unit's first base that pose ran out of depth. The body is
  not certified in general: in other poses it is refused at the depth
  floor, which
  `the-verifier-reads-a-separation-inside-the-band-as-a-coincidence-where-the-tiers-clause-says-ambiguous`
  holds.
- **The run-probe bodies** are `crates/topo/src/near_run_bodies/`: the
  L, the notch, the taper and the notch revolved, each never
  `Embedded` in band by the pair holding the shared edge, in five
  poses at `f64` and `Interval`. Their whole-body controls that the
  base refuses stay refused (the taper in every pose, the L and the
  notch turned or mirrored: `work/embedwalk/a-plate-against-a-step-wall-runs-out-of-depth-turned-or-mirrored.md`).
- **Newly refused valid bodies: none on the head reported.** The suite
  set at ε 1e-9, 1e-6 and 1e-12 fails only the rows the base fails, by
  name; the tour walk's 87 lines are the base's. Topo's and sweep's
  slow sets were not run whole (orchestrator's ruling): the suite
  file's slow rows were.

## The asks as built (PR 8408, after its review's fix pass)

`docs/DESIGN.md` `[topology.tiers]` asks three distances beside what two
faces share. This unit builds the first and the third; **the second ("the
rest of an edge that meets what they share") is not built here**: it is
`the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`
(P1), which `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`
waits on. Main's gate, tier 3's kept far run, is unchanged on this head.

- **The parts** (`injective::near_run::Keyed::parts_beside`): what two
  faces share is every edge and vertex on both; a part is an edge with
  no vertex among them, or a vertex off them. A part with no point to
  read it at refuses (`PoisonEnclosure`).
- **The part reading** (`clearance::part_distance::distance_to_face`),
  in order:
  1. the part past the band from the other face's whole carrier (its
     carrier floor) clears;
  2. `geom_brep::NearRun` from the part to every edge and vertex of the
     other face's boundary, stepped up to `RUN_CUTS / 4` cuts; a high end
     in the band refuses by name;
  3. placement (`by_placement`) where the trim's low end is past the
     band and the carrier has a closed form and a reach (a plane's is
     unbounded): one station per run of pieces within
     `L = min(trim low, reach / 4)` of the carrier, placed by the face's
     point door;
  4. else the cells: best-first over pairs of a piece of the part and a
     cell of the other face's window, `Outside` dropped, `Undecided` kept
     (a plane face's undecided cell read as its part of the cell,
     `clearance::part_gap`), `Inside` adding a point certainly on the face
     to the high end. A pair's low end is the greatest of the box
     separation, its parent's, and the piece's floor: the carrier's signed
     forms (plane, sphere, cylinder, ring torus, a cone's two lines), its
     range at a level, its support along a plane's normal, an arc read in
     `(ρ, h)` off a cone or a torus, and the mean value along it.
  Past the band it clears; inside it it refuses `Sliver { near: Some }`;
  at `RUN_CUTS` it refuses `Budget { RunCuts }`.
- **Wholeness** (`a_point_clear_of`), for a face with no part: its
  vertices and edge middles, then stations of its own window's cells,
  climbing toward its farthest point (cells in order of their nearest
  on-face station's found distance), halved across the side longer in
  model space while wider than the band, a cell dropped once its
  station's distance from above plus its width is not past the band. A
  station the face's point door places `In` that clears is the witness;
  none found refuses `Budget { WitnessCells }` at `WITNESS_CELLS`.
- **Where**: `Engine::run` asks both of each pair of distinct faces that
  share a cell, under the injectivity question, before the pair's first
  task. Any refusal an ask gives is held and the pair walked; a crossing
  the walk proves outranks it (ruling B), and nothing the walk certifies
  lifts it.

## Closed

Landed with PR 8408 (`embed/near-run`), merged 2026-12-20 (`a2e32723fa`) after a dual review (letter H; `docs/second-reviewer-log/rows/PR-8408.md`). It builds the first and the third of `[topology.tiers]`' three distances beside what two faces share, in `topo::clearance::part_distance::ask`: a part off what they share, and neither face wholly within the other's band. They run before the walk, and their refusal is held (Ev's ruling B on PR 8452). Main's certificate gate stays in. The second distance is its own unit, `the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`, and its fork is `[ev]` PR 9619.

## 2026-12-14: the extent's rows are gone (`embed/contact-depth`, PR 8634)

The question reads no extent (PRs 8533, 8537, 8634): `extent_of`, the
test-only `parts` it fed and the question's kept runs are removed, and
with them the rows that read only them, among them
`the_pairs_sines_are_summed_and_each_side_is_its_enclosures_sign` and
`an_eared_strip_in_band_reads_its_ears_run`. The fold and the flat strip
rows are kept, ported to read no run.
