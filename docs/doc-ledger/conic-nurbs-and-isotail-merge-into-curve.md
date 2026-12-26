# CONIC, NURBS and ISOTAIL merge into CURVE, and PLANAR into CPAIR — 2026-12-26

The five programs of `kernel/geom/curves` held few rows each that a sitting would dispatch, and Ev suggested uniting them (in chat, 2026-12-26). Two are left:

- **CURVE** (`work/curve/`): what one curve is. It takes CONIC (a conic's position is read from the point it stores), NURBS (the spline, net and fit doors) and ISOTAIL (the certificate of a spline edge).
- **CPAIR** (`work/cpair/`): how two curves meet. It takes PLANAR (two curves in one plane, read by one instance of the curve-pair table), whose ground was already CPAIR's files.

Every live row moved by `git mv` with its id and body unchanged, and so did each closed row that a live row or the code still names. The other closed rows were deleted with their directories. Citations outside logs and ledgers point at the new places. CONIC's exit criteria are carried in `work/curve/plan.md`; the other three set none, so no exit walk is owed. NURBS's `ab_band` (9300-9399) closes with it.

Recover the programs, plans, logs and closed rows at `e4f10a161b3fd29275609c8b0e6d868250a0b940`:

    git show e4f10a161b3fd29275609c8b0e6d868250a0b940:work/conic/<FILE>
    git show e4f10a161b3fd29275609c8b0e6d868250a0b940:work/nurbs/<FILE>
    git show e4f10a161b3fd29275609c8b0e6d868250a0b940:work/isotail/<FILE>
    git show e4f10a161b3fd29275609c8b0e6d868250a0b940:work/planar/<FILE>
