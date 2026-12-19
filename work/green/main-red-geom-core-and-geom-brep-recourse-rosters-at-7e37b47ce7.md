---
id: main-red-geom-core-and-geom-brep-recourse-rosters-at-7e37b47ce7
kind: issue
title: main is red (slow set): geom-core's roster lists sign_within at sym.rs, and geom-brep's misses WALL_FRAME
status: closed
closed: 2026-12-11
opened: 2026-12-11
---

Found by `oneround/spline-drift` running the recourse rosters locally; it
touches neither file. Red on main `7e37b47ce7` (debug build, default ε):

    cargo nextest run --profile ci --ignore-default-filter -p geom-core -p geom-brep \
      -E 'test(/recourse_roster::/)'

- `geom-core`'s `recourse_roster::every_decided_name_is_read_and_every_site_is_listed`
  (`crates/geom-core/tests/recourse_roster.rs`, the `INDIRECT` list):
  `an indirect site not listed: sym/scalar.rs: sign_within: band` and
  `a listed indirect site the census no longer finds: sym.rs: sign_within: band`.
  `sign_within` is now read in `sym/scalar.rs` (`f6648eebc0`'s subject:
  "the moved Decide impl's doc links resolve from scalar.rs"); the roster
  line is still spelled at `sym.rs`. Not bisected.
- `geom-brep`'s `recourse_roster::every_decided_name_is_read`
  (`crates/geom-brep/tests/recourse_roster.rs`, `CARRIERS`):
  `a site names the const WALL_FRAME, not declared a carrier:
  curve_face/carrier_distance.rs: WALL_FRAME`. `carrier_distance.rs`'s
  `const WALL_FRAME: &str = "curve_face_wall_frame"` is handed to a funnel
  and has no `NameCarrier::Const("WALL_FRAME")`.

Each is one roster line: re-spell the `sym.rs` entry as `sym/scalar.rs`,
and declare `WALL_FRAME` a carrier.

## Fixed (2026-12-11, PR 9012)

Both lines, in the PR that found them, since it edits both rosters and
its gate runs them: the `INDIRECT` entry re-spelled
`sym/scalar.rs: sign_within: band`, and `WALL_FRAME` declared a carrier.
Both rows pass at that head.


- 2026-12-18 — main fixed both lines itself before PR 9012 merged; PR 9012's edits merged into main's.
