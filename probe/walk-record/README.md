# Review probes for PR 11011 (never merged)

Copy `Cargo.toml.in` to a directory outside the checkout as `Cargo.toml`, `@` replaced by the
checkout to read, the two `.rs` files under `src/bin/`, and the workspace's `Cargo.lock` beside it.

- `depart`: `departure` of a circle that touches a wall at its own end, over a box of tilts or of
  wall radii, against its members.
- `draws <mode> <count> <first> [dump]`: `box` and `sym` (the `Interval` and `Sym<Interval>` box
  against its members, `cross` and `departure`), `pairs` (two conics), `f64` (answers dumped, to
  compare two checkouts), `seam` (`departure` over a whole turn that starts at a root, against the
  sign of the distance just inside the end). `ALL=1` prints every instance to stderr.
- `trial-fix.patch`: the window a departure steps over rests, to show what the wrong sides turn on.

`curve_face/review_walk_record_rows.rs` holds the one row, red at `b97e3235a5`.
