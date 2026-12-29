---
id: kernel-tests-feed-a-parameter-as-a-wide-plain-interval
kind: issue
title: Kernel-crate tests feed a parameter as a wide plain Interval, a value over a box with no expression, below any document
status: open
opened: 2026-12-06
priority: P2
cost: M
---

Found by `boxfinish/plain-box-lane`'s sweep (2026-12-06), from the reach
census (`probe/reach-census.md` on `boxfinish/reach-census` at
`365a6b5bc8`, appendix A, T4), which classified these from the matched
line and its doc comment, not by running them.

PR 7852 decided that a value over a parameter box is a `Sym<Interval>`
(ERROR-DESIGN E1, E12). `boxfinish/plain-box-lane` makes that a type at
the document's door: `AxisScalar` for `Interval` binds a span of no
width alone, so no document is evaluated over a box of width at plain
`Interval`. Below the document there is no such door:
`Interval::from_bounds` is the arithmetic's own constructor (role 1)
and a chart's box (role 3), and kernel tests build a PARAMETER with it
as a wide plain interval, a value over a box with no expression. Two
groups, by the census:

- **A family or motion box at plain `Interval`** (the census's "F"):
  `sweep`'s `a_boxed_motion_moves_a_finished_body.rs`,
  `a_sweep_keeps_the_frame_it_is_handed.rs`,
  `a_loft_computes_its_walls_in_t.rs`, `loft_profiles_door.rs`,
  `a_lofts_chart_ends_read_as_placed.rs`,
  `volume_premises_door_bodies.rs`, `volume_premises_over_a_box.rs`,
  `an_arcs_sweep_structure_is_certified_for_every_member.rs`,
  `radius_headroom_sides.rs`, `check_1_reads_no_frame_on_a_turned_disc.rs`;
  `topo`'s `the_placed_boolean_door_is_the_pair_door.rs`,
  `a_widened_rotation_moves_a_body.rs`, `src/link/oracle_rows.rs`;
  `geom-brep`'s `section_bounds.rs`, `revolved_point_anchor.rs`,
  `cert3r1_e2e.rs`, `r2_cert3_e2e.rs`,
  `a_blend_section_is_a_shared_row_of_its_bands.rs`; `profile`'s
  `a_boxed_rectangle_validates.rs` (its "plain `Interval` lane reads the
  same pairs" comparison), `recorded_directions.rs`,
  `guided_replay.rs`.
- **A straddling value fed to pin an escalate contract** (the census's
  "B", about 40 sites in `verbs`, `sweep`, `geom-brep`, `profile`,
  `topo`): a wide interval standing for "an undecidable value", whose
  contract holds at `Sym<Interval>` with an opaque value too.

**Owed**: per site, whether its subject is a family over a parameter
(then it reads at the pair, or at a point) or an enclosure's contract
(then it stays, and says it is not a parameter); and whether a
kernel-level door should make a parameter at plain `Interval` of width
unrepresentable, as the document's door now does, or whether that
would only be a mode for tests (DESIGN `[simple.checks]`). Not run by
the unit that filed this; nothing here is measured.

