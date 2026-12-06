# EMBEDCHART corner-extreme-stop: measure (MEASUREMENT ONLY, never merges)

Tree: `origin/embedchart/curve-ulp-past-v-measure` (census door
`TMP_GATE`, per-site stamps, `graph_run:past-v` / `graph_run:advance`
split) + `origin/main` + `embedchart/corner-extreme-stop`. Switches on
one binary: `TMP_CES_OFF` reads main's rule (the exact reading, no strip
check) = **before**; default = **after**; `TMP_CES` prints each stop
decision (`clear` = (d), `reading` = the exact reading, `extreme` =
(a)-(c)); `TMP_G3` is designer A's square-to-both `t` ported from
`embedchart/design-square-run-A`. Profile: dev,
`CARGO_PROFILE_DEV_OPT_LEVEL=1`, the `sweep` `all` binary, `--exact
--nocapture --test-threads=1`. Per-ask verdicts in
`measure/corner-extreme-stop/*.v`, the after-run's last refusal per ask
in `*.pairs`.

## Tie bar (`germ_plane_torus_frame::a_nearest_tie_in_band_on_a_bar_across_the_hole_escalates_by_name`, 10 asks)

| | Embedded | Refused | past-v | advance | unsigned |
|---|---|---|---|---|---|
| before | 7 | 3 | 2 | 0 | 1 |
| after | 7 | 3 | 0 | 0 | 3 |
| after + G3 | 10 | 0 | 0 | 0 | 0 |

Before → after: every ask's verdict identical. The two past-v asks
(1v9/3v1, 7v3/8v3; the cell 7e-16 past V's reading) are stopped by the
corner-extreme rule and leave past-V for `graph_of:unsigned`, the
square-run row's exit. Stop decisions after: 1257 exact reading,
588 by the extreme alone (plane), 24 by the extreme alone (torus), and
26 where the exact reading held but (d) failed (an edge of the widened
`R` reaches the strip): the cost of (d) on PR 8348's rule, no verdict.

G3's 3 asks: 1v9/3v1, 7v3/8v3, 3v1/6v3 (all `graph_of:unsigned` after).

## Fat corner bar (`germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`, 265 asks)

| | Embedded | Refused | past-v | advance |
|---|---|---|---|---|
| before | 185 | 80 | 0 | 24 |
| after | 185 | 80 | 0 | 24 |
| after + G3 | 191 | 74 | 0 | 12 |

Before → after: every ask's verdict and every refusal's site
identical. Stop decisions after: 41806 exact reading, 12140 by the
extreme alone (plane), 242 (torus); 2320 torus decisions fail (a) (a
curved other edge, the generalization out of this unit), none fails
(d) at the exact reading.

G3's 6 asks (ask index in the door's order, the refusing pair, all
`graph_run:advance` after, torus `Of` by the wedge reading against a
plane `Of`): 44, 56 (3v1/5v3); 96, 108, 148, 160 (2v1/4v3).

## Tour walk (release)

Main `2bae561a9` against the fix head: 82 of 85 hold on both, every `WALK` line identical.
