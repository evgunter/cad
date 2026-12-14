# Addendum 1 (2026-12-14T20:19Z): the implementer answers two questions the orchestrator asked

Asked: (1) what exactly was compared when it reported "no change"; (2) the r 0.05 computation with its numbers, and whether the same inequality holds at r 0.1. Its reply, verbatim:

(lattice-node-out) Ruling (a) taken. Answers for the designers:

1. WHAT WAS COMPARED. Per chart-lane face meshing, logged by the scratch probe: test name, face key, surface kind, fold rounds, removal rounds, correction rounds, nodes taken out, outcome (ok or the error). On the ci set I diffed the sorted logs of three runs (off, signed, W). On the pole map I compared each cell's outcome: meshes + check_mesh + assert_meshed_geometry, or the refusal. I did NOT log triangle counts or digests per face.
 - ci set, signed rule: no face takes a removal round (measured: removals=0 on all 612 face meshings). So no place is barred, and the correction's side choice is the same (same order, max_by's tie order kept). Inferred from that: every ci mesh is identical byte for byte. Measured: `cargo nextest run --profile ci -p mesh` passes 423/423 under the signed rule, with every digest and count pin in it. No re-bless.
 - ci set, W: also no removal on any face, so the same holds.
 - pole map: removal runs (30 of 96 sphere-face meshings), so those meshes DO change. Outcomes and geometry checks are the same as main, cell for cell. Counts and digests there were not compared, and the map row pins none.

2. THE r 0.05 CHECK (row's torus, R 1, N = 8). w is read from the traced rim points of the inner face's rim chord at the middle azimuth. The other chords on that rim are about the same width:
 - r 0.1 (c 0.56): rim points −155.189° and −204.811°, so w = 49.622°. R·cos(w/2) = 0.9077 > 1 − r = 0.900. The inequality does NOT hold. The chord's line passes outside the inner equator, so a point on the equator (ρ 0.9, v 180°) is on the face's side of every rim chord at any azimuth. The middle row can carry the rim triangles, which is how W meshes it.
 - r 0.05 (c 0.58): rim points −154.910° and −205.090°, so w = 50.180°. R·cos(w/2) = 0.9056 < 1 − r = 0.950. The inequality holds. Every face point within acos(0.9056/0.95) = 17.58° of the chord's middle azimuth has ρ·cos φ ≥ 0.95·cos φ > 0.9056: it is past the chord's line, so a triangle on that chord with its third corner there folds. Measured under W: all 15 lattice nodes go in 3 rounds, and the triangulation of boundary points alone folds too (e.g. B9 (−205.09°, 270°), B6 (−154.91°, 90°), B10 (−154.91°, 270°), across the tube).
 - Threshold (computed): with w ≈ 50°, the chord's middle leaves the tube when 1 − r > cos 25° ≈ 0.906, that is r < ≈ 0.094 at N = 8.

Probe kept alive in the container (diff at /tmp/claude-0/s/898065150899/scratchpad/lane-scratch-full.diff). Carrying on with the rows.
