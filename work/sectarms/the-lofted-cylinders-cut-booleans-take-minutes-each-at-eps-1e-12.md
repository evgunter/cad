---
id: the-lofted-cylinders-cut-booleans-take-minutes-each-at-eps-1e-12
kind: issue
title: At eps 1e-12 one boolean of the lofted cylinder against a part across its wall, or of the loft prism against a slab, takes six to ninety minutes
status: open
opened: 2026-12-15
priority: P2
cost: M
---


At ε 1e-12 the two spline censuses' dearest cases cost minutes to an
hour and a half per op, where main's whole subtract census at 1e-12 takes
745 s. The time is a performance defect: a user who asks for one of
these booleans at a fine ε waits as long. The census rows run these cases
one op per row at 1e-12, in the slow set, so only the nightly runs them
(`crates/sweep/tests/spline_subtract_intersect_census.rs`
`DEAR_AT_1E_12`, `crates/sweep/tests/spline_spiric_operands.rs`
`DEAR_AT_1E_12`, `crates/sweep/tests/common/op_census.rs` `at_1e_12`).
Even one op per row, several of the measured ops below run past the
nightly's 30-minute per-test cap (`.config/nextest-nightly.toml`) on
this box. A hosted runner is faster, but whether they fit there is not
yet known.

## Per op, at ε 1e-12

Measured on PR 7537's branch (2026-12-15), libraries at opt-level 2 and
the sweep test crate at 0, on a shared four-core box at load 11 to 27.
Each figure is build + check (the check measures the result to the
resolution). "Refused" means the op refuses typed, as its pin says.

- **lofted cylinder / slab through the wall** (spiric census), one op
  per process:
  - O∩B: 3586 + 567 s
  - B∩O: 1781 + 215 s
  - B∪O: 2300 + 2642 s
  - O∖B: 2658 + 2525 s
  - B∖O: 2035 + 139 s
  - O∪B: not measured
- **lofted cylinder × a brick across the wall** (subtract census):
  - O∩B: 1206 + 356 s
  - O∪B: past 1500 s, measured after an O∩B prefix of about 1500 s,
    killed at 3000 s
  - the other ops: not measured one by one; the four-part rows each
    passed 2400 s
- **lofted cylinder × a cylinder rod across the wall**: the four-part
  rows each passed 2400 s; O∩B on its own is past 12 min and still
  running at filing
- **lofted cylinder × a slab through every wall**: O∩B's build alone
  took 2621 s; its check was still running when the process was stopped
- **loft prism × a slab through every wall** (subtract census), builds
  only; each check takes seconds:
  - O∪B: 400 s, refused
  - B∪O: 387 s, refused
  - O∩B: 347 s
  - B∩O: 500 s
  - O∖B: 418 s, refused
  - B∖O: 436 s
- **loft prism / slab through the walls** (spiric census):
  - O∪B: 314 s, refused
  - B∪O: 399 s, refused
  - O∩B: 398 s
  - B∩O: 353 s
  - O∖B: 494 s, refused
  - B∖O: 427 s
- **lofted cylinder × a lofted cylinder across the wall** (subtract
  census): all six refuse, but only after 601, 944, 1812, 368, 239 and
  138 s (O∪B, B∪O, O∩B, B∩O, O∖B, B∖O)

- **wavy loft × a brick across the wall** (subtract census): O∪B
  refuses after 1010 s. This case is not yet in `DEAR_AT_1E_12`. The
  1e-12 walk of the subtract light row was stopped here, so the cases
  after it (the rest of the wavy loft's and the saddle's) are not
  measured at 1e-12.

Every other case measured takes seconds per op at 1e-12, so it stays
in the light rows.

## Where the time goes

Read from gdb stack samples taken every 60 s:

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
