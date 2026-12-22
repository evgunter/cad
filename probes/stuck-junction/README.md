# Probes of the stuck junction (`embed/stuck-junction-trace`)

The instrument behind the measurements of 2026-12-22 in
`work/embed/two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens.md`.
Nothing here is wired into a cargo target.

- `probe.patch`: logs and scratch switches in `crates/topo/src/injective.rs`,
  against main `cf43dad81f`. Apply it in a scratch worktree only.
- `Cargo.toml.txt`, `main.rs`: a detached crate that builds the three
  unions and asks `topo::clearance::embedded` of each solid. `TREE` is
  the patched worktree. Arguments: `spline`, `ballabout`, `aboutball`.
- `stuckj_check.py`: the tangents and curvatures against the sphere's
  and the torus's implicits, from a `STUCKJ_GEOM` log.
- `stuckj_reach.py`: how far each edge runs in each chart, traced along
  the exact section, from the same logs.
- `stuckj_locus.py`: the presented states of the cells holding a vertex,
  from a `STUCKJ_TRACE` log.

Environment switches: `STUCKJ_GEOM` and `STUCKJ_TRACE` log;
`STUCKJ_FACES=5v7,6v1` asks over those faces alone; `STUCKJ_SPLIT`
splits where a pair stuck together has no lens; `STUCKJ_RUN` and
`STUCKJ_RUNREAD` lift the scope of the run through a both-shared and a
one-shared straight angle. The last three change verdicts and are not
sound readings.
