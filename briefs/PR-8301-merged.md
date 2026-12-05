# PR 8301 (the thin lemon's band) is merged — 09:49Z 2026-12-05, main `4dfc86c898e`

For the lanes in `crates/mesh/src/curved.rs` and `walk.rs`:

- `walk::loop_polygon` now returns `walk::LoopPolygon { points, wrap_strip }`
  (it returned `Vec<UvPoint>`). Its callers are `curved::tessellate_curved`,
  one curved test and one walk test.
- `curved::grid_counts` takes one more argument, `wrap_strip: bool`, and its
  spindle arm floors `nv` at 2 for the wrap strip (`curved::meridian_rows`).
  The cylinder, cone and torus arms `debug_assert!(!wrap_strip)`; the sphere
  arm asserts the floor has nothing to do. The KNOWN SIBLING CLASS paragraph
  of its doc is rewritten.
- Nothing pinned moved. Where the floor fires a full lemon's band is 7 points
  off its boundary and 16 triangles
  (`sweep` `the_football_revolves::a_thin_lemon_meshes_closed_wound_and_within_delta`).

When you next merge `origin/main`, expect to resolve these by keeping both
sides: main's extra argument and return type, and your own change. If your
branch changes how the spindle arm sizes its rows (PR 7615's sizing at δ), the
floor still applies after it, and the row above must stay green: re-run the
football file.
