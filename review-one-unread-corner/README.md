# Review probes for PR 8404 (`embed/one-unread-corner` at d13980fcdf)

Not for merge. The frozen head plus:

- `crates/topo/src/injective.rs`: `uc_probe` (counters written to
  `$UC_PROBE_DIR/<pid>.txt`, and the mutant switch `UC_MUTANT`), main's two
  predicates copied from 322c7c3dc5 (`unread_at_main`, `unread_corner_main`)
  and compared with `unread_corners` on every call of `beside_curve` and
  `poses_of`.
- `crates/topo/src/uc_review_common.rs`: a builder of convex spherical
  polygons (caps `n.p >= d`), checked against the rows' `triangle()`.
- `crates/topo/src/uc_review_focus.rs`: ladders read through `present`
  alone; these compile on the base too (base run: `injective.rs` of
  322c7c3dc5 with the two `include!`s of common and focus).
- `crates/topo/src/uc_review_probe.rs`: the table of which chart reads each
  corner, the cell scans (the first takes about 9 minutes), the large cells.

Run: `cargo nextest run --profile ci -p topo -E 'test(uc_review)' --no-capture`.

Mutants (`UC_MUTANT=n cargo nextest run --profile ci -p topo -E 'test(/^injective::/) & !test(uc_review)'`):
1 guard restored (the posed answer emptied unless exactly one shared vertex
is in reach); 2 `any` for `all` over the charts; 3 the posed ask over the
stored chart alone; 4 `on_shared` narrowed to `near_vertices`; 5 the posed
ask over the stored chart and the poses in reach; 6 the posed ask over the
poses alone.

Logs here: `focus_head.log`, `focus_base.log`, `scan_and_table.log`,
`sweep_1e-9_counters.txt`, `mutants.log`.
