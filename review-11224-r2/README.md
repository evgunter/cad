# Probes for the second review of PR 11224 (not for main)

Built against main 590ae90d2c and the frozen head 004f7ce526, each in its
own checkout. The path dependencies in both `Cargo.toml` name those checkouts.

- `pose/`: random and named Booleans, their volumes at three resolutions,
  and `ref`, a line quadrature of the two solids that reads no section.
- `mini/`: the section alone (cells spent, tube radius, spans per branch).
- `plant.patch`: the planted faults, picked by `FAULT=<n>`.
- `results/`: `compare-*` from `cmp.py`, `sections-*` and `tube-ratio.txt`
  from `mini`, `faults-integration.txt` (fault, row, outcome).

The loss: `CAD_TOLERANCE_EPS=1e-9 JIT=0.3 pose spin 30 45 1 U` builds on main
and refuses `CellBudget` here. On sections alone:
`CAD_TOLERANCE_EPS=1e-9 mini ct 24 1 near`.
Wall-clock ratios in `compare-*` were taken on a loaded machine.

The slim-torus loss: `CAD_TOLERANCE_EPS=1e-6 pose 60 U` (also at 1e-7, 3e-7,
3e-6 and 1e-8) builds on main and refuses `Winds(Unseparated)` here; the class is
`pose fam <4|5|6> 3 3 <first> <n> U`, in `results/slim-torus-1e-6.txt`.
