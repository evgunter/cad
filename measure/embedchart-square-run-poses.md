# EMBEDCHART square-run-poses: measure (MEASUREMENT ONLY, never merges)

Tree: `embedchart/square-run-t-measure` (census door `TMP_GATE`, ask labels)
+ main + `embedchart/square-run-poses`. Switches on one binary:
`TMP_SRP_OFF` = main's corner_extreme placement (exact zero) and main's
graph gradient norm (**before**); `TMP_SRP_CE_OFF`, `TMP_SRP_GN_OFF` one
each; default = **after**. Dev profile, opt-level 1, the sweep `all`
binary, `--test-threads=1`. Tour walk: release, `embed_walk`.

| | before | after |
|---|---|---|
| census door, fat bar (265 asks, as built) | 191 / 74 | 191 / 74, every ask identical |
| census door, tie bar (10 asks, as built) | 7 / 3 | 7 / 3, every ask identical |
| posed census (90: tie bar, fat torus B5, B5′; six ops; five poses; f64) | 37 / 53 | 42 / 48 |
| tour walk | 82 / 85 | 82 / 85, every WALK line identical |

Posed census, moved (all Refused Departure → Embedded):
- fat torus B5′ `T ∖ P`, turned and mirrored;
- tie bar `T ∪ P`, `P ∪ T`, `T ∖ P`, turned. CE alone moves them (GN off
  still embeds; CE off refuses). Their 6186 newly placed stops each read
  `step` straddling zero, both of O's ends within `vc`, the face normal
  ±1. As built the same asks refuse: O's end reads a few ulps past `vc`.

The new placement never refuses a stop the old one placed (`SRP_NEWSTOP`
on the tie bar: 0 of 6186 `new=false`). Per-ask files in
`measure/square-run-poses/`.

## Re-measure at 3eaca84ef (gradient norm met with the per-component one, clamped, refused where uncertified)

Posed census (90): identical to the first after-run, 42 / 48. Census door:
fat bar 191 / 74, tie bar 7 / 3, every ask identical to before. Body rows
(`the_fat_rings…`, the lens, the pierced ring; both scalars, five poses):
pass. Tour walk (release): 82 / 85, every WALK line identical to before.
