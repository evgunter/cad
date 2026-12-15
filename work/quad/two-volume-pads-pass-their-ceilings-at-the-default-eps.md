---
id: two-volume-pads-pass-their-ceilings-at-the-default-eps
kind: issue
title: Two volume quadrature pads pass their ceilings at the default eps: cert5_offgrid_knot_rational's blade-6 and blade-10, and a_vertex_on_a_grazing_plane's split at phi 0.9 psi 30 degrees
status: closed
opened: 2026-12-02
priority: P1
cost: M
closed: 2026-12-15
branch: quad/pad-ceilings
pr: 9333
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

## Closed

These tests were out of contract; the kernel has no defect here. Every
pad is honest, and the kernel keeps every promise the rows' question
bought.

**What the rows asked.** Each reads its volume at `pinned_resolution`,
`1024·ε` of mean boundary displacement over the measured surface as a
whole (`[tolerance.measure]`). A met reading promises a volume half-width
of at most `len·A/2` (`topo`'s `whole_width_len`). The rows held that pad
under a fixed ceiling: cert5 at `4·QUAD_TARGET_LEN_FACTOR·ε`, which its
own comment called "a measured pad with headroom, not a bound the rule
guarantees", and the grazing split at `4000·ε`, "measured (PR 5334)".
Neither ceiling is in DESIGN.md or in a design README:
`git log --all -S'QUAD_TARGET_LEN_FACTOR'` over `docs/DESIGN.md` and the
README pages finds nothing. And `docs/K-REPORT.md` says no number door
reads the factor any more. So each row asked for less than the
resolution promises. A blade's area is 25.57, so the promise is
1.31e-5 against a 4.10e-6 ceiling. The grazing ψ 3° lower half has
area 12.54, so at 1e-12 the promise is 6.4e-9 against 4e-9.

**Bisected.** I built `93f574113e` (PR 7884, widest first) and its first
parent and ran the three rows at the default ε. On the parent all three
pass: both blades read a pad of 1.107e-6, because each face met the
resolution on its own. On 7884 all three fail with the filed numbers to
the last digit: blade-6 `9.738189284661896e-6`, blade-10
`4.426449727201744e-6`, and the split `6.229681727698555e-7 +
5.014931258114549e-6`. This is the slab rows' mechanism
(`a-plate-rod-slab-unions-volume-reads-1-3e-7-off-its-closed-form-since-widest-first`).
Since 7884 the resolution is read over the whole surface, so the planar
faces' zero width pays for a wider quadrature face. The 1.1e-6 of
before was surplus, not a promise.

**Honest.** On origin/main `78dbf2472c`, at the default ε, each body
was read at resolutions from `1024·ε` down to `ε`:
- **cert5**, against the extrusion oracle (an analytic cylinder wall
  with pad 0). Blade-6 misses by -4.32e-7 against a pad of 9.74e-6 at
  `1024·ε`, and by -4.2e-10 against 9.5e-9 at `ε`. Blade-10 misses by
  -1.96e-7 against 4.43e-6, and by -1.9e-10 against 4.3e-9. The miss
  is about 4.4% of the pad at every rung, and every reading is Met
  with its pad inside `len·A/2`.
- **The grazing split** at φ 0.9 on the plane, each half against its
  closed form. With `t = tan ψ` and `θ₀ = acos(1 − t)`, the side cut
  off is `(θ₀ − sin θ₀ cos θ₀) − (θ₀ − sin θ₀ cos θ₀ − ⅔ sin³θ₀)/t`.
  At ψ 30°, atan 0.1 and 3°, every half and every rung has
  `|miss| ≤ 0.005·pad`. At ψ 3° and `ε` the lower half misses by
  -5.7e-12 against a pad of 5.08e-9, which is the pad pinned at 1e-12.

**The fix (tests only).**
- `cert5_offgrid_knot_rational`'s `row` now asks the window as the
  comparison: `Settle::Contains` of the oracle within
  `4·QUAD_TARGET_LEN_FACTOR·ε`, settled true at the default ε and
  looser. A straddle floor would leave that claim undecided. Both pins
  are unwrapped.
- `a_vertex_on_a_grazing_plane`'s split reads each half through
  `pinned_volume`, which panics unless the reading is met. That bounds
  the pad the volume checks take as slack by the resolution's promise.
  `pad_ceiling` is gone. The 1e-12 pin came out. At 1e-12 the row now
  stops on the same ψ 3° `+0.9ε` straddle it stops on at 1e-9 and 1e-6
  (`work/green/main-red-three-sweep-slow-rows-no-open-row-holds-at-7e8131eb`),
  so that pin now holds 1e-12 too.

**Filed.**
- The pad-ceiling shape across the suite is added to
  `suite-rows-compare-a-resolution-sized-volume-against-a-fixed-window`.
- `a-cut-cylinder-walls-volume-pad-converges-an-order-slower-than-its-error`
  (P3): the grazing halves' pads are 200 to 1000 times their error.
