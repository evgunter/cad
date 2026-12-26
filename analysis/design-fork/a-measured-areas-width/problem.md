# The problem: a measured area has no width asked of it

Row: `work/quad/a-measured-area-has-no-width-asked-of-it.md` (P1). Related rows,
all in `work/quad/`: `a-met-resolution-can-rest-on-an-area-whose-lever-is-unmet`,
`the-area-pass-never-refines-beside-a-converged-volume`,
`trimmed-area-climb-does-not-refine-the-cells-that-carry-the-width`,
`purchasable-area-tightness-valve` (deferred, with its ratification).

`topo::mass_properties` takes a purpose and a budget (DESIGN `[tolerance.measure]`).
A resolution there asks for a width of the volume. The area comes back beside it
with whatever width the lanes gave it (`area_pad`), and the stop reason says
nothing of that. On an ordinary spline wall the area is about 1.5% wide; on walls
with steep weights it has been seen a hundred thousand times wider than the area
itself, under `Stop::Met`. The patch lanes read a face's area once a call, by a
rule that no later round narrows (`AreaRounds::Held`).

**What needs deciding**: what a caller of the measurement door asks for, and is
told, about the area it gets back.

Where to look: `docs/DESIGN.md` `[tolerance.measure]`; `crates/topo/src/props.rs`
(the door, its purposes, `Stop`, the area's other readers in the kernel);
`crates/geom-brep/src/props/quad/{run,area,patch,trimmed}.rs`; the consumers of
the area in `crates/`, `demos/`, the viewer and the Python binding.
