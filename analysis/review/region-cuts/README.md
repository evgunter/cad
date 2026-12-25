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
