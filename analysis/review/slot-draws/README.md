# Slots and rounded outlines about the size that fits: review draws (PR 12207)

Copy this directory to `analysis/review/` of a checkout of `a5c412239e2c`, apply
`switch.patch` there, and from this directory:

    COUNT=60 cargo run      # scenes from FROM on; SAY=1 prints the clear requests that refuse

Each scene is a slot, a curved slot, a slot with one flat end, a tapered slot or a
polygon with rounded corners, as a foot, a mouth, a plate's top or a pocket's
floor, blended whole or along whole tangent chains. The size is a share, 0.3 to
1.3, of the one that `room` in `src/zz_slots.rs` says fits. Each request runs with
the PR's reading off (`main`) and on (`here`), and each body is held to its
volume, both validators and points about the bands. `NEW=1` leaves out a strip's
width and `NEW=2` what it takes past its edge's end. `MESH=1` meshes the newly built
bodies at two chords and checks them; `DUMP=1` prints a scene's outline, block and size. `CAD_TOLERANCE_EPS` sets the
tolerance.

`cargo run ends` sweeps the overlap of the two round ends of a curved slot, from
-1e-3 to 3e-2.

`cargo run feet` and `cargo run ladder` are those of `../boss-foot-draws`.
