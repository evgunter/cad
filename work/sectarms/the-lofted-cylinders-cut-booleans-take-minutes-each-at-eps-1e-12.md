---
id: the-lofted-cylinders-cut-booleans-take-minutes-each-at-eps-1e-12
kind: issue
title: At eps 1e-12 one boolean of a spline operand against a part across its wall takes twenty seconds to over three minutes
status: open
opened: 2026-12-15
priority: P2
cost: M
---


At ε 1e-12 the two spline censuses' dearest cases cost twenty seconds
to over three minutes per op, where main's whole subtract census at 1e-12
takes 745 s. The time is a performance defect: a user who asks for one
of these booleans at a fine ε waits as long. The census rows run these
cases one op per row at 1e-12, in the slow set, so only the nightly
runs them (`crates/sweep/tests/spline_subtract_intersect_census.rs`
`DEAR_AT_1E_12`, `crates/sweep/tests/spline_spiric_operands.rs`
`DEAR_AT_1E_12`, `crates/sweep/tests/common/op_census.rs` `at_1e_12`).
Every one-op row runs well inside the nightly's 30-minute per-test cap
(`.config/nextest-nightly.toml`), and so does the subtract census's
light row of the rest at 1e-12 (196 s).

## Per op, at ε 1e-12

Measured on PR 7537's branch after its stacked cost PR (9425) merged,
at opt-level 2 (the nightly's), one row per process, on a shared
four-core box at load 2 to 4.5 (2026-12-21). Each figure is the row's
whole time: its operands, its op's build and the check that measures
the result to the resolution.

- **lofted cylinder × a slab through every wall** (subtract census):
  109–124 s per op
- **lofted cylinder / slab through the wall** (spiric census): 100–109 s
  per op
- **lofted cylinder × a cylinder rod across the wall**: 50–67 s per op
- **lofted cylinder × a brick across the wall**: 57–70 s per op
- **lofted cylinder × a lofted cylinder across the wall**: 20–29 s per op
- **loft prism × a slab through every wall** (subtract census): 24–31 s
  per op; the spiric census's loft prism / slab through the walls: 23–24 s
- **wavy loft × a slab through every wall**: 161–190 s per op
- **wavy loft × a brick across the wall**: 86–101 s per op

The two wavy loft cases joined `DEAR_AT_1E_12` on 2026-12-21. In the
subtract light row at 1e-12 they took 935 s and 467 s of its 1662 s, so
the row of the rest outran the cap some nights; without them it runs in
196 s. Every other case of the light rows takes at most 75 s at 1e-12
(the lofted cylinder × a lofted cylinder stacked on its cap; the
saddle × its tangent half-space takes 28 s; the rest under 3 s).

Before PR 9425 the same ops took six to ninety minutes each (this
item's first figures, 2026-12-15, at load 11 to 27), most of it in the
trimmed lane's first-round area pass, described below.

## Where the time went, before PR 9425

Read from gdb stack samples taken every 60 s, on 2026-12-15:

- **O∩B's build**, in its seam's certification: `zip_seam` →
  `fuse_by_joint` → `kev_describing` → `certify_rebased_run` →
  `certify_branch` → `limb_three` → `probe_tube_chart` →
  `chart_transverse_margin` → `NurbsBoxes::transverse_readings`
  (`crates/geom-brep/src/ssi/enclose.rs`). Some samples land in
  `trimmed_patch_face_rounds` inside the boolean's at-rest gate.
- **O∪B's build**, in the join: `bool_connect` →
  `chord_join::segment_curve` → `carried_chord_spec` →
  `pair_section::place` / `reads` / `witness` → `Curve3::foot_within` →
  `settle_foot` → `cover::box_in`.
- **The checks and the at-rest gate**: the trimmed quadrature lane's
  first round, in `chord_polygon_area`. This is the same shape as the
  teapot's wall 3 at 1e-12 (`demos/tour/src/teapot.rs`), which spends
  8020 s in its evaluation. In ten samples of its at-rest
  `AtRestBody::validate`, every sampled worker thread in the trimmed
  lane (27 of 27) is in `chord_polygon_area` under
  `plus_v_by_sign` → `SignCertificate::at_round_zero`.

That area pass reads 64 × 64 cells per chord
(`CHORD_AREA_CELLS`, `crates/geom-brep/src/props/quad/trimmed.rs:194`),
and a face has a chord per knot span of each `General` trim image. Three
things leave it unbounded:

- `OuterRule::round_cost_of` (`:1522`) does not price the area pass;
- a face's first round runs whatever it costs (`TRIM_IMAGE_SPANS`'s
  doc, `:521`);
- `SignCertificate::at_round_zero` asks its budget only after the round
  is spent (`crates/topo/src/props.rs:1353`).

Since PR 9425 a face whose `General` trim image holds more spans than
`TRIM_IMAGE_SPANS` refuses its measure typed (`QuadratureUnsupported`)
instead of running that round; that a round's cost does not count its
images' own knots is
`work/sectarms/a-trimmed-faces-round-cost-does-not-count-its-images-own-knots.md`.

The one image function's images (`crates/geom-brep/src/carrier_image.rs`)
take a knot wherever their miss passes a sixteenth of the band
(`IMAGE_MISS`, `:123`). So at 1e-12 they hold many more spans than at
the default ε, and every span is a chord of the area pass.
`work/sectarms/a-trimmed-face-under-fine-general-images-costs-a-minute-to-measure.md`
is the same lane's cost at the default ε.

## Done when

Each case's ops at ε 1e-12 build, or refuse typed, in at most a few
minutes, and the rows `DEAR_AT_1E_12` lists go back to the census's
per-PR rows. Or each remaining cost is measured and argued as what the
resolution requires, and this item says so.
