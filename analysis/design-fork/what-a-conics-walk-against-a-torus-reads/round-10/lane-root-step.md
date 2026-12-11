# The lane's measurement: the root step's forms

Received 23:16Z on 2026-12-11 from the conic-distance-walk lane. These are the
lane's figures (its claims). Probe `74c05f8fc` → `74c0d2f45`; rows under
`analysis/oneround/conic-distance-walk/round8/` on the probe branch
(`v2_<mode>.tsv`, `v3_<mode>.tsv`, `v{2,3}_base.tsv`, `an.py`). Every figure is by
root position against the exact oracle; main is `7e37b47ce`.

**Base state S0** for every mode: the agreed state with the 16 point values and
their transform read in double-double on both doors, and the root slack still
charged.

## Battery v2 (2,982 rows; main answers 1,856, all placed)

| mode | answered | main answers, now refused | main refuses, now answered | roots > ε off | roots > Kε off | the 277 | the 180 | of the 127, answered | of the six, answered | battery s | median µs per row |
|---|---|---|---|---|---|---|---|---|---|---|---|
| S0 (charge kept) | 1,919 | 6 | 69 | 0 | 0 | all refused | all refused | 127 | 0 | 0.14 | 27 |
| pose (as built) | 1,821 | 127 | 92 | 0 | 0 | all refused | all refused | 0 | 6 | 0.14 | 27 |
| D | 2,722 | 0 | 866 | 77 | 117 | 181 placed, 85 off, 11 refused | 161 placed, 19 off | 127 | 6 | 1.09 | 398 |
| L | 1,891 | 102 | 137 | 0 | 0 | all refused | all refused | 28 | 6 | 0.13 | 26 |
| I1 | 1,843 | 94 | 81 | 0 | 0 | all refused | all refused | 77 | 0 | 0.16 | 37 |
| pose + I2 | 1,912 | 50 | 106 | 0 | 0 | all refused | all refused | 77 | 6 | 0.16 | 33 |
| L + I2 | 1,965 | 51 | 160 | 0 | 0 | 276 refused, 1 placed | 179 refused, 1 placed | 79 | 6 | 0.15 | 29 |

Decided to different: 0 in every mode (no row answered on both sides changes
its count; every root of every mode but D is placed).

## Battery v3 (3,426 rows): answered (main answers now refused / main refuses now answered)

S0 2,201 (6 / 110); pose 2,116 (127 / 146); D 3,138 with 129 roots more than Kε
off; L 2,197 (102 / 202); I1 2,120 (98 / 121); pose + I2 2,208 (50 / 161);
L + I2 2,271 (51 / 225). Every root of every mode but D is placed.

## The forms as built

- **D, the reading re-posed at the root.** The walk's side and bisection read δ
  in double-double (centre − anchor, a·û, b·v̂, the angle's sine and cosine
  reduced by π/8 with a 12-term series, every step), rounded once; no slack, no
  pose. **Unsound as measured:** 117 rows hold a root more than Kε off
  (Villarceau-like on R 80 / r 20, R 400 / r 0.5, R 600 / r 300, R 4 / r 1,
  R 100 / r 0.01; winding on R 300 / r 299.99 and R 80 / r 20). One body: torus
  R 600, r 300 at the origin; a Villarceau-like circle with centre (0, 300, 0),
  normal (0.5, 0, 0.8660), radius 600 − 1e-5, ε 1e-8: D places −2.61799389111
  against the oracle's −2.61799389057 (5e-10 rad, about 3e-7 m, about 30 Kε).
  **A caveat the lane could not separate:** the oracle reads the conic on its
  stored frame's polar factor, D on the stored û and v̂ = n̂ × û; on a crossing
  of sine about 1e-6 a frame difference of u moves the root by about u·R/sine,
  the size of these misses. So D's misses are either D's or the reading's; a
  matched oracle is owed before D is judged. D's per-call read costs 398 µs at
  the median (every side read in double-double).
- **L, the pose with a local lever.** Value and jet read
  q = (c − o) + a·û cos θ + b·v̂ sin θ (the centre read through the centre door),
  with lever L = |c − o| + the larger radius + R. **Sound: no root beyond ε.**
  Refuses 102 of main's answers, all as a tangency: along the tube on
  R 100 / r 0.01, R 400 / r 0.5, R 4 / r 1, R 1 / r 0.25, R 600 / r 300;
  Villarceau-like on R 100 / r 99.9 and R 100 / r 0.01; one wall circle of
  radius 5 at ε 1e-9 by the quadric meter.
- **I1, the `Interval` read at every root.** δ at `Interval` (the same stored
  data) at the root ± ε/2 of arc; placed when both enclosures are definite and
  of opposite signs, else a tangency. The lane bracketed ± ε/2 and not the `f64`
  bracket's two adjacent scalars: there δ moves by δ′ times one ulp and both
  enclosures straddle zero almost always. **Sound (none off).** Refuses 94 of
  main's answers, the six among them.
- **pose + I2, L + I2.** The pose's undecided arm goes to I1. **Sound. L + I2 is
  the best sound state measured:** 1,965 answered, 51 of main's answers refused
  (R 100 / r 99.9 Villarceau-like 32, at all three ε; R 1 / r 0.25 along the
  tube 6, at 1e-12; R 600 / r 300 along 6, at 1e-9; R 4 / r 1 along 4, at 1e-9;
  R 100 / r 0.01 Villarceau-like 2, at 1e-9; the wall circle 1; near placement
  34, far 17). What refuses what is left across the battery: tangency (the pose
  and I1 both undecided) 775, touch 91, the sphere and wall root slack 93, pose
  in band 46, the first-harmonic meter 12.
- **Cost.** The `Interval` read at roots only adds 2 to 10 µs per row (I1 37,
  pose + I2 33, L + I2 29, against S0's 27 at the median).
- **The walk at `Interval` as it stands** was not tried as a second walk: I1
  reads only δ at `Interval` through a separate evaluation of the stored data,
  since `ConicDistance` at `Interval` would need the carrier mapped to
  `Interval` and the walk's `f64` bracket carried over.

## The four questions

1. **The 30 of the 127 that main answers "no crossing".** The pose is read only
   at roots (sign changes on a monotone piece), never at an extremum. The 30 are
   misses of the ARC: each carrier crosses twice round the turn, both crossings
   off the arc; the pose refused those roots, and its refusal's window was the
   whole monotone piece, which reaches the arc. With the window set to the root
   ± Kε of arc, all 30 come back as misses and nothing else moves (pose: 1,821 →
   1,851 answered, still none off).
2. **A correction.** There are not 11 that main misplaces: all 127 are answered
   by main and every one is placed within ε (97 with crossings, 30 misses of the
   arc). Of main's 1,856 answers on v2, no root is more than ε off.
3. **The six lost gains.** A ceiling from the cofactor's middle value plus its
   rate's bound times the half-width does not bring them back, and nothing moves
   anywhere: the rate's bound is itself a far-corner bound.
4. **Shapes (R / r).** t1 1 / 0.25; t4 4 / 1; thin 100 / 0.01; t20 80 / 20;
   t300 600 / 300; fat 1 / 0.9; closed100 100 / 99.9; closed300 300 / 299.99;
   thin300 400 / 0.5; closed495 495 / 494.99; closed10 10 / 9.9999; spheres and
   walls of radius 0.5, 5 and 100; "far" moves the surface to (−150, 80, 40).

## Double-double in the tree

`geom_brep::ssi::compensated` (production; double-word arithmetic with an
a-priori error bound carried per value, so it reads a bound and is not usable as
is under the rule); `geom_brep::curve_face::conic_oracle::exact::Dd` (test
support only, no trigonometry: the probe adds sine and cosine); `profile::dd`
(another crate). A landing unit would add a bound-free double-double with sine
and cosine, in `geom_core` beside `Real`, or promote the oracle's `Dd`.
