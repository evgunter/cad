# The one-shared run's probe

Measurement only: nothing here is wired into a cargo target, and none of
it is a sound reading as it stands.

- `probe.patch`, against main `5b766bc820`: with `OSR_LOG=<file>` every
  distinct solid a test finishes is asked `clearance::embedded` and logged,
  with the stuck corners and the refusing pair's last cells.
  - `OSR_LIFT=1` lets `reading_in`'s one-shared arm read a run through an
    undecided lean, and widens the cell to a curved next edge's own end.
  - `OSR_ANYLEAN=1` drops the lean too.
  - `OSR_FACES=2v1,4v3` asks one pair of faces alone.
  - `OSR_SEP=1` traces the graph separators in cells under 1e-4.
- `run.sh <tag> <test>` runs one test of `sweep`'s `all` binary under it.

Build the crates `geom-core`, `geom`, `geom-brep` and `topo` at opt-level
1 or 2: a solid takes minutes.
