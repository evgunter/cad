# Review of PR 8539 at 1a0f9850a: measurements (MEASUREMENT ONLY, never merges)

Tree: `embedchart/endpoint-census-repin-measure` @ b8e1a88b8 (the
corner-extreme-stop harness on the PR head; `TMP_REPIN_OFF` drops the
PR's four asks) plus one commit: `TMPREPINFIRE site=...` printed each
time one of the PR's asks refuses (`off_strip`, `places_line`,
`corner_extreme`'s iso filter, `plane_reading`'s `bounds`). Dev profile,
`CARGO_PROFILE_DEV_OPT_LEVEL=1`, the `sweep` `all` binary.

| run | door asks | Embedded / Refused | fires |
|---|---|---|---|
| fat corner bar, after | 265 | 185 / 80 | 0 |
| fat corner bar, before (`TMP_REPIN_OFF`) | 265 | 185 / 80 | 0 |
| tie bar, after | 10 | 7 / 3 | 0 |
| tie bar, before | 10 | 7 / 3 | 0 |
| `self_intersection_proves_injectivity::` (148 rows, incl. the cylinder collar row), after | 6857 | n/a | 0 |
| `germ_plane_torus*` (all rows), after | see report | n/a | 0 |

Per ask, before = after on both bars (solid, faces, verdict), and the
refusal sites tally identically.

Reach (tie bar, `TMP_GATE` + `TMP_CES`): 1871 `places_line` decisions
(1441 placed), 24 iso arms reached past the filter, ~1900 `strip_empty`
decisions over plane readings. None refused on a value that did not
certify.

Mutant at the PR head: `plane_reading` back to
`Interval::from_bounds((lo - o).lo(), (hi - o).hi())` and the iso
filter without `i.at.is_certified()`, both at once:
`cargo nextest run -p topo --lib -E 'test(/injective::|clearance::/)'`
509 / 509 pass. Neither fix has a row that goes red.
