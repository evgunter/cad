# MEASUREMENT ONLY: the census door for PR 8433

EMBED's census door: `TMP_GATE` asks the embedding question of every
solid at `validate` and prints one `TMPGATE` line per ask. It is applied
as `tmp-gate-probe.patch`, ported from `2e4b624cad` on
`embedcorner/closed-curve-vertex-alone-measure`. The patch's base is
main `f6f1dd25ae6df8977a4cbdf9e478ea8f789b8689`. It applies unchanged
to the fix's head `4fc335b74f23f01844930eacffcde38eb0d4e2c5`.

The tests are the 90 in `census-tests.txt` (the same list), from
`sweep::all`. Every run is the dev profile with
`CARGO_PROFILE_DEV_OPT_LEVEL=1` and `CARGO_PROFILE_TEST_OPT_LEVEL=1`,
`TMP_GATE=1`, and a private target directory.

| file | tree |
|---|---|
| `census-main.txt` | main `f6f1dd25ae` + the probe |
| `census-fix.txt` | the fix `4fc335b74f` + the probe (later commits are fmt and `work/` only) |
| `census-main-nocut.txt` | main + the probe, with `clearance`'s `split_by` taking the midpoint in place of `cut_at` (`census-nocut.sh`'s `sed`) |

`census.sh` ran main and then the fix; `census-nocut.sh` ran the
cut-off arm. Both carry the paths they ran with.

To tally, run `python3 arms-diff.py <before> <after>`:

- `census-main.txt` against `census-fix.txt`: `cmp` reads them
  byte-identical, at 3159 asks (2885 Embedded, 97 Crosses, 105 edge,
  70 vertex, 2 budget).
- `census-main-nocut.txt` against `census-main.txt` gives what the cut
  moved: 8 asks `Refused(Edge) → Embedded` in
  `parallel_cylinder_join::a_tipped_rod_whose_origin_is_stored_far_joins_along_its_rulings`,
  and 8 `Embedded → Refused(Edge)`, 2 of them in
  `a_ruling_through_a_box_corner_edge::a_wall_through_a_box_edge_builds_every_op_but_the_ring`
  and 6 in
  `parallel_cylinder_join::a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew`.
  `Crosses` is byte-identical.
