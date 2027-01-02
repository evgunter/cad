# What PR 11224 made refuse: two bodies, and the merge that did it

Both refuse at `2db5e2c2fe7`, the merge of PR 11224, and read at its first parent,
`0395ab8a0e8`. The findings are in two rows:

- the volume: `work/quad/a-ring-undecided-at-a-windows-last-round-refuses-a-sign-walk.md`
- the meeting: `work/ssi/a-loops-vertex-beside-a-fitted-knot-leaves-a-sliver-that-refuses-the-import.md`

| File | What it is |
|---|---|
| `ball-10cm-bored-half-a-micron-off-centre.step` | refuses at ε 1e-9, the meeting |
| `ball-100m-bored-2mm-off-centre.step` | refuses at ε 1e-6, the meeting; reads at 1e-5 and 1e-9 |
| `bored.rs` | builds bored balls: an output directory, then `ball radius,rod radius,offset,tilt` each |
| `draws-near-the-pole.txt` | the 300 bodies of the volume's table, in that form |
| `trace.patch` | on main `15b92f8b5bd`: `SIDE_TRACE`, `STRAY_TRACE` print what the two readers saw, and `R0_BUDGET` lets round 0 refine (a probe, no cure) |

`bored.rs` needs `sweep` with `test-support`, `topo` with `test-support` and
`sweep-testing`, `geom-core` with `test-support`, and `step-export`. ε is
`CAD_TOLERANCE_EPS`.
