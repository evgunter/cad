# Review of PR 12180 at `da352345638` and `fd10b72753b`, against `b2d7edfe558`

- `zn.rs` goes to `crates/editor-core/tests/`, with a `[[test]]` entry (`name =
  "zn"`, `path = "tests/zn.rs"`, `harness = false`). It builds documents from
  `PROBE_FILE` and prints each body, its mesh, how many faces the mesh leaves in
  more than one piece (`apart`), and each name. `PROBE_SAVE=1` saves and loads
  each document as well; `PROBE_KERNEL=1` folds each union in the kernel and
  lists the vertices with their edges, a seam marked `s`.
- `gen.py posts|many|holes|near|cuts|more|merge|seams|seamrod|edit|row|curved`: the scenes.
- `read.py <build> <set>.. [-v] [-x]`: orders that refuse, or give other shapes or
  names. `odd.py`: whether such an order is as on main. Both read `o-<build>-<set>-*.txt`.
- `least_lost.txt`: a wall, a round post and a plate in two parts. Main names it and
  the PR refuses.
