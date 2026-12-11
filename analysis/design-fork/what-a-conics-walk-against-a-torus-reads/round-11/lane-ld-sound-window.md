# The lane's run of "LD" under sound windows

Received 23:34Z on 2026-12-11 from the conic-distance-walk lane (the run section 7 of
`lane-final.md` asked for). These are the lane's figures (its claims). Probe
`758d1dfd8`; rows `round8/v{2,3}_LDW2{i,d}.tsv`, `edge_LDW2{i,d}.tsv` on the probe
branch.

Both forms: the local-lever pose; its undecided arm reads δ in double-double (exact
a·û and b·(n̂ × û); sine and cosine by reduction by π/8 plus a series) at the root
± ε/2 of arc; the sphere and wall walk arms on the same step, so no charged slack on
any torus, sphere-walk or wall-walk door. The first-harmonic arm and the cone are
still charged, as before.

| form | battery | answered | main answers now refused | main refuses now answered | decided → different | roots beyond ε | µs per row (main 20 / 21) |
|---|---|---|---|---|---|---|---|
| LD-W2i (window ends read at `Interval`) | v2 | 2,171 | 0 | 315 | 0 | 0 | 37 |
| LD-W2i | v3 | 2,486 | 0 | 389 | 0 | 0 | 38 |
| LD-W2d (window ends read in double-double) | v2 | 2,171 | 0 | 315 | 0 | 0 | 38.5 |
| LD-W2d | v3 | 2,486 | 0 | 389 | 0 | 0 | 37 |

Positions are judged against the polar-factor oracle and all lie within ε, so the
matched oracle was not needed on the batteries.

Edge rows (864):

| form | right | refused | one meeting more than the oracle counts strictly inside | a crossing missed |
|---|---|---|---|---|
| LD-W2i | 229 | 517 | 118 | 0 under either oracle |
| LD-W2d | 251 | 493 | 118 | 2 under the polar-factor oracle; 0 under the matched oracle |

- The 118: the crossing lies 1e-5 m or less before the arc's start, so the arc starts
  within the band of the surface and the end rule reads a meeting there. 78 of these
  appear in every earlier window; more here because LD answers more rows.
- LD-W2d's 2: torus R 100 / r 0.01, Villarceau-like, s = −1e-5 and s = +1e-6, ε
  1e-12, the arc starting Kε (1e-11 m) before the polar-factor crossing. Against the
  matched oracle (50 digits, on the stored û and n̂ × û) both crossings lie 2.1e-11 m
  earlier, that is BEFORE the arc's start: both answers are right by the matched
  oracle and misses by the polar-factor one.

What "definite" means for a double-double end in W2d, and in LD's arm: the
double-double value is rounded once to `f64`, and that single number's sign is
decided as an enclosure's sign (nonzero is definite). It is compared against zero
only, with no width.

What accounts for the double-double read's own rounding: nothing in the arm; it is
taken as exact. The only argument the lane can state: the read's error is a few u²
(u = 2⁻⁵³) of the magnitudes it combines (|c − o|, the radii, R; at most about
1e-29 m inside the box), against |δ| at the root ± ε/2 of about sin ψ·ε/2, so its
sign is the true δ's wherever sin ψ ≳ 1e-28/ε (sin ψ ≳ 1e-16 at ε 1e-12). That is an
estimate, not an enclosure: the probe's double-double square root is one Newton step
from the `f64` root, its error is not bounded in the code, and the stored data are
taken as exact.

An enclosure of the same read (an `Interval` with double-double endpoints) would need
outward-rounded double-double add, multiply, square root, sine and cosine, none of
which exists in the tree: more than an hour's work, so not run.
