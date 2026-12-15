---
id: two-volume-pads-pass-their-ceilings-at-the-default-eps
kind: issue
title: Two volume quadrature pads pass their ceilings at the default eps: cert5_offgrid_knot_rational's blade-6 and blade-10, and a_vertex_on_a_grazing_plane's split at phi 0.9 psi 30 degrees
status: open
opened: 2026-12-02
priority: P1
cost: M
---


Filed by GREEN (lane `green-p1-batch-a`) from two GREEN rows, whose tests
it now holds red at main's readings:
`work/green/main-red-cert5-offgrid-rational-volume-pads-over-their-ceiling`
and
`work/green/main-red-the-grazing-plane-splits-quadrature-pad-passes-its-ceiling-at-psi-30`.

## Measured

Both are slow-set rows, red at the default ε (1e-9) only; the nightly's
1e-6 row passes both (run 46817639255, 2026-12-02). The cert5 rows return
before the ceiling below the default ε.

- `crates/sweep/tests/cert5_offgrid_knot_rational.rs` (`row`'s PAD
  CEILING assertion, `4·QUAD_TARGET_LEN_FACTOR·ε`), on a clean main
  `985009a7b7`:
  - `six_stations_with_offgrid_knots_certify`: `PAD CEILING blade-6
    (deg 2): volume pad 0.000009738189284661896 vs 0.000004096`
  - `a_cubic_skin_with_six_offgrid_knots_certifies`: `PAD CEILING
    blade-10 (deg 3): volume pad 0.000004426449727201744 vs 0.000004096`
- `crates/sweep/tests/a_vertex_on_a_grazing_plane.rs`
  `the_split_reads_a_grazing_vertex_against_its_section`, on main
  `c3953a7e76`'s sources: `φ 0.9 ψ 30° on the plane: the quadrature's pads
  6.229681727698555e-7 + 5.014931258114549e-6 pass 4.000000000000001e-6`
  (the side below carries it; the split builds both sides).

## Cause

Not bisected: main's default-ε nightly row has not finished inside its
budget since before these pads moved, so no nightly brackets them, and
the stretch between the cert5 file's last edit (`b20f9e6e11`, 2026-11-25)
and the first sighting holds about eighty first-parent merges. Filed on
QUAD as the owner of the volume quadrature's pad
(`crates/geom-brep/src/props/quad/`); QUAD's own merges in the window
(PRs 7873, 7881, 7884, 7951) are the first suspects, and if it is
another program's change, move the row there. The last pad move of this
shape was QUAD's
(`work/quad/main-red-the-quotient-statement-widens-two-rational-wall-volume-pads-past-their-pins`).

## Held by

`test_utils::pinned_red::row` at ε = 1e-9 around each of the three tests,
pinned to the text above; at other ε they run as written. The pins go red
when the pads come back under their ceilings.

## Done when

The commit that widened the pads is found. Either the wider enclosure is
the right reading, and the ceilings are re-measured with the reason, or
the enclosure is fixed. Either way the three pins come out.

## At 1e-12 (GREEN's probe run 47094980035)

The grazing split passes its ceiling at 1e-12 as well, at a shallower pose:
`φ 0.9 ψ atan 0.1 on the plane: the quadrature's pads 6.08871786322851e-10 +
4.8795113135232295e-9 pass 4e-9`. The pin holds it at 1e-12 too. At 1e-6
the same test is red on something else: `φ 0.9 ψ 3° δ +0.900ε: refused: 2
section ends found no partner` (probe run 47089951975). That looks like
GREEN's open
`main-red-three-sweep-slow-rows-no-open-row-holds-at-7e8131eb` (item 1, the
boolean's ψ 3° straddle), and it is not held here.

## Under the arc-held section (PR 9159, 2026-12-14)

With the cylinder's tilted section held on its arc, the grazing split's pads
shrink. Each half's volume was read against its exact closed form, at 50
digits:
- At the default ε, ψ 30° reads `1.0643e-6 + 1.0643e-6` (it was
  `6.23e-7 + 5.01e-6`), atan 0.1 reads `9.38e-7`, and 3° reads `6.53e-7`. All
  clear the `4e-6` ceiling, and each half is within `0.5%` of its pad of the
  exact volume.
- At 1e-12, atan 0.1 clears (`1.82e-9`), and ψ 3° on the plane passes:
  `7.9307e-11 + 5.0786e-9 pass 4e-9`. Each half is within `0.12%` of its pad.

So on that branch this item holds the grazing split at 1e-12 alone, at ψ 3°.
At the default ε the row stops first on GREEN's ψ 3° straddle, which it now
pins there.
