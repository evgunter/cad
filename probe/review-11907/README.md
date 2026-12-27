# The review of PR 11907: its probe

`hunt.rs` is the `main.rs` of a crate outside the workspace, with path
dependencies on `geom-core`, `topo` and `sweep`, each with `test-support`.
It draws two bodies from a seed and runs the six Booleans of them.

- `hunt f64 LO HI [OP]`: outcome, cells, volume and record size of each.
- `hunt mc LO HI`: the volume beside a count of points by the shapes' formulas.
- `hunt box LO HI`: one Boolean a seed over a box, against five members.
  `CERT`, `OPEN`, `PARTED`, or `FALSECERT` (the record is the nominal's and
  not a member's).
- `hunt show SEED SEED+1 [OP]`: the scene too.

Environment: `J` threads; `TIGHT` a touch whose end moves about the band;
`BOXY` quarter walls only; `RINR` the rod in a rod with turned seams, and
`FLUSH` with it, the rod's end flush with the thicker one's; `SLOT` a rod that
comes down into a U's slot. A refusal at `RINR=1 FLUSH=1`, seed 34, is one
pair of walls that `stand_along` leaves unread.

The rows are `review_11907_*` in `census/one_carrier.rs` and
`boolean/window_question_rows.rs`.
