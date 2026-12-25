# Review probe of PR 11002 (never merged)

`cargo run -p geom-brep --example walk_answers_probe -- <mode>`; copy the
example into a checkout of main's `c499183292` to compare.

- `witness`: a shallow crossing whose span's middle lies within the zero.
- `two`: one crossing read on three stops of one span.
- `named`: ends named (`Span::joined`) off the carriers' own.
- `cost`: time by outcome, and against the number of meetings.
- `box`: pairs over a box against nine members (`PROBE_SHAPE`, `PROBE_SYM`,
  `PROBE_SECS`, `PROBE_TO`).
- no mode: drawn pairs, one line a reading, to `PROBE_OUT` (`PROBE_FROM`,
  `PROBE_TO`, `PROBE_CHECK`, `PROBE_Z`). `compare.py` reads `head.N.txt` and
  `base.N.txt` in the current folder.
