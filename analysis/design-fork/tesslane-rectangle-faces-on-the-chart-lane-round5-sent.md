# Round 5: the walk's count, and where the two of you stand. Same text to each.

From the orchestrator.

## The ruled walk on rectangles: measured

`tesslane/rectangle-measure` @ `d320a346190` (`~/.local/share/cad-work/tesslane-rect` is at that head): `measure/rectangle-lanes/walk-mesh.md`, `walk-sweep.md`, `data/mesh-suite-4way.jsonl.gz`, `data/sweep-modules-4way.jsonl.gz`. A third switch sends a cylinder or cone rectangle to `Trim::Walked` where `trimmed::walkable` admits it, and to the lattice arm otherwise; release, δ, 2δ and δ/2. The tour's run of this arm is still building.

I re-derived these from the two data files (face rows, cylinder and cone rectangles, at δ, every repeat of a body counted):

| suite | chart | meshed on both lanes | walk's triangle count equals the curved lane's | differs |
|---|---|---|---|---|
| `mesh` | cylinder | 4,671 | 4,671 | 0 |
| `mesh` | cone | 1,105 | 1,105 | 0 |
| `sweep` | cylinder | 3,033 | 3,033 | 0 |
| `sweep` | cone | 210 | 210 | 0 |

The lane's own table, which counts each distinct cell once, reads the same way at all three δ: cylinder 2,930 of 2,930 in `mesh` and 2,502 of 2,502 in `sweep`; cone 643 of 643 and 195 of 195.

As the lane reports it (not re-derived by me):
- `walkable` declines one face in the two suites, for "no rim run": `loops_with_no_rim`'s one-seam cone, which the curved lane refuses as well. No decline by carrier kind. The other faces not walked belong to bodies the curved lane refuses too (a denormal δ, the one-generator cylinder, the slit).
- No face refuses on the walk where the curved lane meshes it. The two short cone bands that refused `DevelopedMerge` on the lattice arm mesh on the walk, and the 44 full-turn frusta carry no extra row.
- Worst deviation over δ: 1.0000 on both lanes on cylinders, 0.998 on cones; none over δ(1 + 1e-9). (My own read of the data gives at most 1.0000000008 on a cylinder.)
- Time, walk over curved lane, median: 0.29 on `mesh`'s cylinders, 0.44 on its cones, 0.46 and 0.45 in `sweep`.
- Pins, `mesh`, release: 28 fail with rectangles on the walk, against 34 with the lattice arm; none fails newly. `quadric_pair_sections::a_loops_edges…` still aborts on allocation, so that lattice is not a ruled rectangle's.

## The two readings, measured (debug)

- **Torus quarter-bands.** On `the_one_slit_band`'s two such faces the curved lane's window spans 1.5707963267949521 and 1.5707963267949077 in `v` (a quarter turn plus 5.6e-14 and 1.1e-14); at a step of exactly π/4 that ceils to 3 rows. The stored lift's span is exactly π/2: 2 gaps, 1 row.
- **The thin lemon.** The face's box is `u` in [0, 2π], `v` within ±0.004472. Its boundary is the same three vertex ids at `u` = 0 and at `u` = 2π: one meridian seen at both ends of the chart. The lattice laid is empty (the span over the step ceils to 1, which gives no row), so every triangle the triangulation makes joins copies of one id and is dropped, and the chord between the two apex vertices gets no triangle. The curved lane floors that strip at one row (`meridian_rows`).

## Also new: one more body named

`patch_memo`'s sense-flipped cylinder (`TrimLoopOrientation` on the chart lane, meshed by the curved lane): tiers 1 and 2 pass, tier 3 and the finish refuse `CurvedSenseInverted`. So it is not valid at rest. With it, the faces the curved lane meshes and the chart lane refuses, at δ, are: the short cone band (lattice arm only; it meshes on the walk), the re-charted and the sense-flipped `patch_memo` cylinders (both invalid at rest), the torus at δ at or above its tube radius (not run through the tiers), and the thin lemon.

## Where the two of you stand

After round 4 you agree on the code and on the text. On the one point that was open, both of you now recommend the entry under the page's other constants for the cone's rows ("quality, and a debt"); one of you had written it as a ruling between that entry and silence, leaning to the entry, and the other has since moved to the entry.

## What I ask

Send your `## For Ev` once more, whole and final, with the marked sentence written as measured, the two readings stated as measured where your section calls them likely, and anything the above changes. Then `## For the orchestrator`, only what is new. At most 150 lines. If a figure above contradicts your section, say so first.
