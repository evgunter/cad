# EMBEDCHART endpoint-census-repin: measure (MEASUREMENT ONLY, never merges)

Tree: PR 8539's head `1a0f9850a` merged with `origin/embedchart/corner-extreme-stop-measure`
(census door `TMP_GATE`, `TMP_CES`). `TMP_REPIN_OFF` drops this PR's four asks
(`off_strip`'s, `places_line`'s, `corner_extreme`'s held value, `plane_reading` back to
main's `from_bounds` rebuild) = **before**; default = **after**. Profile: dev,
`CARGO_PROFILE_DEV_OPT_LEVEL=1`, the `sweep` `all` binary, `--exact --nocapture
--test-threads=1`. Per-ask TMPGATE lines (receipt included, `ms=` stripped) in
`measure/endpoint-census-repin/*.v`.

| witness | asks | before Embedded / Refused | after Embedded / Refused | per-ask diff |
|---|---|---|---|---|
| tie bar (`germ_plane_torus_frame::a_nearest_tie_in_band_on_a_bar_across_the_hole_escalates_by_name`) | 10 | 7 / 3 | 7 / 3 | none (verdicts and receipts identical) |
| fat corner bar (`germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`) | 265 | 185 / 80 | 185 / 80 | none (verdicts and receipts identical) |

Timings: tie 13 s per run, fat bar 8 m 19 s per run (dev opt-level 1).
No ask moves Embedded → Refused: on these witnesses every reading the new asks see certifies.
