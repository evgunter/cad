# Form A: how far a torus pair is from tangent

A probe, not a change to land. `GAP_MODE=wp` (or mode 3) selects the
form in `crates/geom-brep/src/pair_section/gap.rs` (`cell_wp`, `pull`);
unset is today's sweep, `raw` today's without its charges, `iv` today's
at `Interval` on exact points.

- `crates/geom-brep/tests/zz_probe.rs`: pose families 0-9 (`make`), run
  by the test `probe` (`KIND`, `SEED`, `N`; `FAM`, `EPS`, `WP=1`,
  `PAR=1` narrow it); `hard` the three known poses; `near` 1200 poses
  about one that broke an earlier version; `scalars`, `probe_scalar`.
  Run each alone (`--exact`): the mode is one global.
- `run.sh SEED N`: copy these scripts to `/tmp/selection-form-A`, build
  the test target, and run from the repo root. `ref.py` is the
  180-digit reference (needs `python-flint`); `agg.py`, `zs.py`
  tabulate; `cond.py`, `amp.py` move the inputs and re-solve.
