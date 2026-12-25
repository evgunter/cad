# Probes of the review of PR 11226

Python scenes against `ea5df8535`, with the built module on `PYTHONPATH` and
`crates/pncad-py/tests` for `placing` (the path in `sp.py` is this machine's).

- `sp.py`: parts, a plane that touches a circle and leans, and what is asked of each
  half: `validate`, volumes that add up, a mesh closed by identity and by position.
- `scan1.py <out> <jobs>`: 448 splits. `epsrun.py`: 96 at `$CAD_TOLERANCE_EPS`.
- `who.py`: the same touch by a split and by a block, and the names at the pinch.
- `step3.py`: the pinched half through STEP, and united with blocks away from the touch.
- `kinds.py`, `last.py`, `xc.py`: slanted, tilted, crossing, conical and slotted bores.
- `trip.py`, `step2.py`, `seam2.py`, `near2.py`: moved, mirrored and cut halves, edited
  STEP files, the seam's angle, and near misses.
