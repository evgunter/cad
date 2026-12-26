# Probes of the review of PR 11213

`./run.sh 45ccbe4a7 q0 k4` builds the probe and holds every volume to an exact
one. Needs `mpmath`. `STEP=n` reads every nth rotation of the face list, `RES`
asks for a resolution in metres, `IV=1` builds at the interval scalar.

- `zz_pads.rs`: a test target of `sweep`: a prism over a polygon joined with or
  cut by tori whose axes run along it; the scene format is at its top.
- `orac.py`: the exact volume, in 30 digits: circle and polygon, integrated over
  the tube. `genp.py <seed> <n> <out>`: random scenes, `q1` to `q6`. `q0` are the
  PR's shapes; `k4` loses its resolution at `EPS=2e-12`, rotations 4 to 7.
- `cmpp.py <scenes> <main's out|-> <head's out>`: brackets, pads and stops.
- `faults.patch`, against `45ccbe4a7`: `FAULT=1` to `6`, and `SHOW=1` prints the
  terms of a region's carry.

For `609b582a9` and later (`zz_pads.rs` passes the band to `region_carries_of`,
so older heads and main need that argument taken out):

- `w2`: tori near the distance at which a region is cut, astride both edges of an
  end cap, and walls on three planes; `w1` is the same centred on the faces, whose
  edges are circles, so little of it is cut.
- `DUMP=<dir>` writes a body's stored planes and corners, and `stored.py <scenes>
  <name> <dir>` compares the prism on the stored planes with the meant one.
- `PARTS=<dir>` writes, for each rotation, the closed part and the ends of the
  quadrature part. `IV=1` now takes posed scenes too.

The numbers at `2ef9fa201` come from both builds' outputs in one directory, named
`<set>.pad.<h|b>p.<eps>[.tag].out` for the head and main, the scenes beside them as
`<set>.pad.txt`, with `D=<that directory>`:

- `rounds.py <eps[.tag]> <sets>`: wider and narrower pads, and which of them have
  an equal area pad, that is, stopped at the same round.
- `cls.py <set> <eps[.tag]>`: which volumes lie outside their pad, by build.
- `spread.py <eps> <sets>`: how far a pad turns on the order of the faces.
- `parts.py`: the closed and the quadrature part, from `PARTS` directories `PH`, `PB`.
