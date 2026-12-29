# Holes beside a blended foot, mouth or plate's top: review draws (PR 12249)

Copy this directory to `analysis/review/` of a checkout of `55534add5fa7`, apply
`switch.patch` there, and from this directory:

    COUNT=60 cargo run      # scenes from FROM on; SAY=1 prints the clear requests that refuse

A scene is a boss's foot or a pocket's mouth with one to three holes, blind holes or
second bosses, each at a drawn gap (3e-5 to 0.3 clear, or 1e-3 to 0.1 inside) from what
the blend takes by my own reading. `TOP=1` draws holes in a plate's top, `PART=1` asks
for some of the outline's tangent chains. Each request runs with the PR's ring reading
off (`main`) and on (`here`). A body is held to its volume and to both validators, and
with `MESH=1` to its mesh. `CAD_TOLERANCE_EPS` sets the tolerance.

- `cargo run hair`: round holes at exact gaps of 1e-7 to 1e-4 either way.
- `cargo run corner`, `cargo run wide`: holes beside a corner whose foot and upright
  edge are asked for together, where the blend reaches past both strips.
- `cargo run outline`: where that corner's outline runs, with no hole.
