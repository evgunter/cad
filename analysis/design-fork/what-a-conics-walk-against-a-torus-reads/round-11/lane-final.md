# The lane's final run: windows, the sphere and wall doors, the double-double read re-judged

Received 23:29Z and 23:31Z on 2026-12-11 from the conic-distance-walk lane, in two
messages. These are the lane's figures (its claims). Probes `4d5b75f80` and
`c3c286fec`; rows under `analysis/oneround/conic-distance-walk/round8/` on the probe
branch (`v{2,3}_final.tsv` = the landing state; `edge_W1.tsv`, `edge_W2.tsv`,
`edge_piece.tsv`; `dmiss.txt`, `dstored.txt`; `v{2,3}_LD.tsv`). Every figure is by
root position. Batteries: v2 = 2,982 rows (main answers 1,856, all placed); v3 =
3,426 rows.

## 1. The double-double read ("D"), re-judged on a matched frame

On the named body (torus R 600 / r 300, circle centre (0, 300, 0), normal
(0.5, 0, 0.8660), radius 600 − 1e-5, ε 1e-8) a 50-digit crossing on the stored û and
the exact n̂ × û is −2.617993890571610014. That is the ORACLE's root (7.7e-15 m off
it), not D's as first probed (3.2e-7 m off).

The cause was in the probe, not in the idea: the probe's double-double read took
a·û and b·v̂ as `f64` products and v̂ as the `f64` `v_ref`. Read exactly (a·û and
b·(n̂ × û) in double-double), D matches the 50-digit root on that body, and on v2
its rows beyond Kε drop from 117 to 44. Those 44 rows (102 row-roots, counting the
ones past ε), re-judged against a matched 50-digit oracle on the stored û and
n̂ × û: all 102 within ε. So against a matched oracle D places every root. The
polar-factor oracle differs from the stored frame by about u, which moves a
crossing of sine 1e-7 by tens of Kε.

D answers 2,722 on v2 (main answers refused 0; main refuses answered 866) and 3,138
on v3. Cost: every side read in double-double, 1.4 s per battery, 398 µs median per
row. One double-double δ read is 3.6 µs in the probe (most of it the probe's
parsing), so a root's bracket alone (about 60 bisection reads) is about 0.2 ms per
root as probed, far less with a native double-double.

## 2. Windows on L + I2

W1 = an unplaced root refuses within root ± Kε. W2 = the narrowest bracket whose
ends read definite, opposite signs at `Interval`, doubling out from ε/2.

On the batteries the two give the SAME answers: v2 1,999 answered, main answers
refused 18, main refuses answered 161, 0 roots beyond ε (v3: 2,305 / 18 / 226 / 0).

Edge rows (Villarceau-like circles on R 1 / r 0.25, R 100 / r 0.01, R 100 / r 99.9,
R 300 / r 299.99; the arc's start set at each true crossing ± 1e-5 m, ± 1e-6 m,
± Kε; 864 rows):

| window | right | refused | a true crossing missed |
|---|---|---|---|
| W1 (root ± Kε) | | | **34 rows** |
| W2 (Interval bracket) | 210 | 576 | 0 |
| the whole piece | 77 | 709 | 0 |

W1's miss, one body: torus R 100 / r 99.9, Villarceau-like, s = −1e-6, ε 1e-9, the
arc starting Kε before the crossing at θ 3.186317629521: W1 answers 0 meetings, the
oracle has 1. W2 neither misses nor invents a crossing on any row.

In all three windows, 78 rows answer one meeting MORE than the oracle counts
strictly inside: the crossing lies 1e-5 m or less before the arc's start, so the arc
begins within the band of the surface and the end rule reads a meeting there. It is
the same in every window, so not a window effect.

The lane's reading: W1 is unsound. W2 is sound because the true root lies between
two points where δ's `Interval` enclosure is definite and of opposite signs, on a
piece the walk proved monotone. For the no-crossing-bracketed refusal (I1's) it is
the same bracket, and where no such bracket is found inside the piece the window is
the piece.

## 3. The sphere and wall doors with the same root step

With L + I2 + W2 in place of their charge: the sphere door (216 rows per battery)
main answers refused 0, main refuses answered 7, 0 beyond ε; the wall door (216) 0,
31, 0 (the same on v3).

STILL CHARGED after this run: the sphere and wall FIRST-HARMONIC arm (the pose's
`sphere_first` and `harmonic_constant_as` on the harmonics' noise, its root slack
`conic_quadric_first_root_slack`, 12 refusals), and the cone's ladder door (not in
this unit). Every torus door and the sphere and wall walk arm hold no charge.

## 4. Two checks asked for

(i) Does the double-double need a sine or cosine? Partly no: the 16 angles are
multiples of π/8, so five constants (0, 1, cos π/8, sin π/8, √2/2) with add and
multiply give the point. F read as G(G + 4Rρ) also needs ρ = √(x² + y²), a square
root (the double-double has one); in the expanded polynomial form add and multiply
alone suffice.

(ii) Does the lever come from the conic's stored point? Yes: with the centre read
off the stored point (C(0) − a·û) in the local read and the lever, no verdict moves
on v2 or v3; 33 / 38 rows differ only in the last digits of their roots, all within
ε.

## 5. THE LANDING STATE as built: L + I2 + W2, every torus and sphere/wall walk door uncharged

| battery | answered | main answers now refused | main refuses now answered | decided → different | roots beyond ε | battery time |
|---|---|---|---|---|---|---|
| v2 | 2,032 | 17 | 193 | 0 | 0 | 0.26 s (main 0.13) |
| v3 | 2,338 | 17 | 258 | 0 | 0 | |

The 17 (identical on v2 and v3; all near placement; all refused as a tangency; main
answered each with placed roots):
- R 4 / r 1, along the tube (tilt 1e-6), ε 1e-9, s = −1e-6, −1e-7, +1e-7, +1e-6:
  main 2 crossings each.
- R 100 / r 0.01, Villarceau-like, ε 1e-9, s = −1e-5: main 1 crossing.
- R 600 / r 300, along the tube (tilt 2e-4), ε 1e-9, s = ±1e-5, ±1e-6, ±1e-7:
  main 2 crossings each.
- R 1 / r 0.25, along the tube (tilt 2e-4), ε 1e-12, s = ±1e-5, ±1e-6, ±1e-7: main
  2 crossings each.

(The earlier figure of 51 for L + I2 fell to 17: the 32 on the nearly closed ring
R 100 / r 99.9 and the wall row are no longer in the list.)

## 6. "LD": the local-lever pose with its undecided arm read in double-double

LD = the local-lever pose (point read about the centre, lever |c − o| + radius + R);
its undecided arm reads δ in double-double (exact a·û and b·(n̂ × û), sine and
cosine reduced by π/8) at the root ± ε/2 of arc, and places the root when both
rounded values decide definite and opposite "as an enclosure's sign"; refusal window
root ± Kε (W1). The sphere and wall doors here are still on main's charged slack.

| battery | answered | main answers now refused | main refuses now answered | decided → different | roots beyond ε |
|---|---|---|---|---|---|
| v2 | 2,138 | 1 | 283 | 0 | 0 |
| v3 | 2,453 | 1 | 357 | 0 | 0 |

- The one main answer refused (both batteries): wall r 5, circle, ε 1e-9, far. It is
  the charged quadric slack, not the torus step.
- Roots beyond ε: 0 judged against the polar-factor oracle, so every root is within
  ε of that oracle too and no matched re-judging was needed.
- All 17 rows the `Interval`-read landing state refuses are answered by LD and
  placed.
- Median per row: 30 µs (v2), 32 (v3); L + I2 + W1 29 / 30; main 20 / 21 on this
  machine run.
- Caveat, the lane's: W1 is the window the edge rows showed unsound (34 missed
  crossings). LD under W1 inherits that unless its window is W2-shaped (a bracket by
  double-double reads of definite opposite sign), which is not yet run.

## 7. Asked of the lane at 23:33Z, not yet answered

LD under a sound window in two forms (the bracket's ends read at `Interval`; the
bracket's ends read in double-double), each with the sphere and wall walk arms
swapped in, on v2, v3 and the edge rows; and what in LD's arm accounts for the
double-double read's own rounding (an argument or enclosure that the sign read at
root ± ε/2 is the true δ's sign, or taken as exact).
