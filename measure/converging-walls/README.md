# converging-walls: the census door before and after (MEASUREMENT ONLY)

Never merged. The harness is this branch's `MEASUREMENT ONLY` commits on
`origin/embedcorner/reach-preamble` at `bc0b84677f`: the census door
(`TMP_GATE`) at `AtRestBody::validate`, `departure`'s exit note, and the
walls `beside_curve`'s last arm saw (`WALLS_X` / `WALLS_Y`: each wall's key,
carrier and span, `curved`, `iso`, `shared`, its ends; `*` an end in the
cell, `S` a shared vertex; `lv` the cell's local vertices).

- `before.*`: the harness alone, the eleven sweep tests in `tests.txt`,
  release, `TMP_GATE=1 all --exact --nocapture --test-threads=4`.
- `after1.*`: the same with the unit's three readings merged
  (`8adcbda654`; no production change on the unit's branch after it but
  `wall_paths` reading `Frame::v_ref` and the fix pass's refactors).
- `mesh-before.*` / `mesh-after.*`: `mesh winding_rows::a_band_narrower_than_its_clearance_meshes_within_its_certificate`.
- `*.summ`: gate verdicts per test, then each refusal's site, depth,
  departure's exit and both presentations (`W`: the last arm's walls
  printed). `*.walls`: each refusal's walls, counted.
- `walk-before.txt` / `walk-after.txt`: `demos/tour` `embed_walk` on
  `bc0b84677f` and on the unit's `0fcc758d51`.

The count: 54 `WALLS` records with `lv=[]` and two walls in `before.log`
(brick 8, window cut 8, seam corner 2, bore rim 20, wall stored far 8,
parallel cylinders 2, sweep overrun 6). In `after1.log` only the seam
corner's 2 remain, and those are printed before `beside_wall` reads the
cell: it is presented there, and the pair refuses unparted (both walls
shared; row `two-shared-walls-converging-are-presented-on-one-and-never-parted`).
