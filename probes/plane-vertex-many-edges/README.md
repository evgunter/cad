# Plane faces at a vertex with three or more line edges

Measurement only, on `embedgate/merge-main` `eb80d42a8`. `prototype-and-trace.patch` applies there with `git apply`. It holds the census's refusal trace, extended to print each cell's edges, uses, angles and loop visits, and three switches read from the environment:

- `PROTO` holding `S`: an unshared slit is dropped from a plane cell; a shared one cuts the face in two.
- `PROTO` holding `V`: every loop's walk is kept, a cut rim in pieces, and `sectors` reads any number of visits.
- `PROTO` holding `T`: a name standing for two edges of one face gives no class, as a slit does.
- `PDEPTH=<n>`: the at-rest gate's `max_cell_depth`.

`CAD_GATE_LOG=<file>` logs the refusals. The switches are prototypes: none is reviewed, and no must-refuse row was run with them.
