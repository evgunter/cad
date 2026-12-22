---
id: a-station-off-a-faces-trim-by-less-than-the-band-convicts-a-valid-plane-body-of-crossing
kind: issue
title: The verdict door reads Crosses on a valid plane body: a station 8.9e-10 off its face's trim, beside a vertex where two faces part at 6e-7 rad, is taken as on the face
status: closed
closed: 2026-12-20
opened: 2026-12-06
priority: P0
cost: H
refs: [the-verifier-reads-a-separation-inside-the-band-as-a-coincidence-where-the-tiers-clause-says-ambiguous]
---

## Finding

Measured 2026-12-06 for the EMBED program on the unmerged
`embed/near-locus-probe`, and reproduced on `origin/main` at `f2c44841aa`
with the fixture alone (a scratch copy of the polyhedron builder, nothing
of the probe's reader). Both scalars, `ε = 1e-9`, gate profile.

**A valid plane body is read `Crosses`.** The verdict door
(`clearance::embedded`) over every face:

    Crosses(Crossing { faces: (B 1v1, G 9v1),
      stations: [(-0.2549951128472192, -0.32160235263092063),
                 (-0.13484692654035, -1.9999999999999832e-8)],
      distance: 1.1448136688665837e-15 })       (f64)
    the same faces and stations, distance 2.304864616263053e-15  (Interval)

### The body ("the control tongue")

`the_tongue(5·band, 1e-2, 0.2, 1.5)` in
`crates/topo/src/near_run_bodies/rows.rs`: plane faces from Newell
planes over named corners, every edge set as its two faces' planes'
intersection (`plane_every_face`, `describe_as_intersections`). It is a
slab `[0,4]×[−1,1]×[−1,0]`. Its top `A` (`z = 0`) carries a thin wedge
under `B` (`z = t·y`, `t = 5e-6`). The wedge ends at `y = 0.01, z = 5e-8`
over `x ∈ [1.5, 4]` (B's edge `T`, from `Tb = (1.5, 0.01, 5e-8)`) and
undercuts it:

- `F` runs from `T` down to `A` along `y = 0.012`.
- `G` is the vertical triangle `S1 = (1,0,0)`, `Ga = (1.6, 0.012, 0)`,
  `Tb`, with `Tb` on the line from `S1` to `Ga`.

`B` and `G` share the edge `21v1` (`S1–Tb`) and the vertex `Tb`. Past
`Tb` they part at about 6e-7 rad: `G`'s edge `Tb–Ga` (`20v1`, shared
with `F`) falls 5e-8 over 0.1, while `B` rises along the planes' line.

### Validity, checked

- Both stations, mapped through the faces' stored planes, are on both
  planes to `5e-18` (`implicit_residual`).
- `B` and `G` meet nowhere off `21v1` and `Tb`.
- Every face is planar by construction, and each shared edge is its
  planes' intersection.
- Tier 3 passes the body.

### The stations

Both stations are the point `p = (1.5014866, 0.0100297, 5.01487e-8)`,
on `B ∩ G`'s line 1.49e-3 past `Tb`.

- `p` is inside `B`'s polygon, 2.97e-5 from `B`'s edge `T`.
- It is **not** on `G`. It lies 8.92e-10 above `G`'s edge `Tb–Ga`
  (`20v1`), outside `G`'s trim by less than the band. `G`'s own
  station is at `v = −2e-8` on its chart, off `G`'s side there.
- It is 1.49e-3 from the shared edge `21v1` and from `Tb`, so it is not
  the shared edge re-found. It is a near-contact beside the shared
  vertex: `B` and `G`, a band apart there over about 1.7 cm past `Tb`.

The deciding site is `clearance::embedded`'s witness closure. It
takes the cell pair's `lane.on_face_stations(candidate)`, best pair by
`over.separation`, and `ask.confirms(distance, band)` at
`SELF_INTERSECTION_GAP` (`self_intersection_gap`). That calls a gap of
1e-15 between a point of `B` and a station read as on `G` not strictly
positive, and so `Violated`. But the station is within the band of `G`
without being a point of `G`. The true separation of `B`'s point from
`G` is 8.9e-10, inside the band, where the contract
(`[topology.tiers]`: "A reading inside the band refuses as ambiguous,
never as Holds or Violated") asks for a refusal, if not a certificate
through the vertex's parting.

Not traced: why that cell pair is asked as non-touching, though it sits
1.5e-3 from a vertex both faces hold; and where `on_face_stations`
admits `G`'s station.

### Reproduction

`cargo test -p topo --lib the_control_tongue_is_read -- --ignored
--nocapture` on `embed/near-locus-probe`. It prints the verdict, both
stations in 3-D, each station off each plane, and each station's
distance from every edge of `B` and `G` (`tongue_crossing`). On main, copy
`the_tongue`, `polyhedron`, `topology` and `tongue_crossing` with that
row into a `#[cfg(test)]` module of `topo`. The in-band tongue and the
variants of `TONGUE_XT` / `TONGUE_Y0` on the same branch read the same
`Crosses(B, G)` at 1e-13 to 1e-15 wherever `T` is clear
(`the_tongue_is_measured`).

## Closed

The conviction is gone. Wedge-clears (PR 8359, merged 2026-12-15) made a distance between cells of faces that meet only clear, so the station 8.9e-10 off `G`'s trim no longer convicts. The body is pinned on main by `the_control_tongue_is_never_told_it_crosses` (`crates/topo/src/tongue_rows/rows.rs`), which asserts that the control tongue is never told `Crosses` or `Embedded`, and whose doc names this station as what goes red if distance reads that pair again. The refusal that remains is a known wrong one: the tongue is valid and owed `Embedded`. It is owned by EMBEDCORNER's `work/embedcorner/the-departure-levers-a-corners-edge-sine-at-the-run-across-its-shared-edge.md`.
