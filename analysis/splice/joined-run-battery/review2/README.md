# The second review's probes for the carry (PR 11174 at `38a672ecf`)

Not built by the workspace. Both go in `crates/topo/src/boolean/` as modules of
`reduce.rs`; `CAD_TOLERANCE_EPS` is the `ε`.

- `rv8_chain`: the stepped plate and its members in every order (every
  `RV_EVERY`th of the five-member scene's), sheared to the sines in `RV_SINES`.
  With `RV_SIDE` the walls lean along the seam too, by so much for each unit
  across it: the touching edge crosses the side at any angle, `20` is 3 degrees.
  Lost at `38a672ecf`, right at `e3f2b0808`: `RV_SIDE=20`, `near`, orders
  `[3, 1, 2, 0]` and `[1, 3, 2, 0]`; and `RV_SIDE=-3` at sines 0.05 and 0.1.
- `rv9_random`: random ordinary scenes in every order. With `RV_THEN` each result
  goes through one more operation with each of seven blocks (made for
  `RV_SEED=1 RV_ONLY=2 RV_N=110`). Its volume owed stops at x = 3.5, short of a
  few ramps that reach 3.6.

`an_edge_that_ends_on_a_faces_corner_leaves_no_record_that_it_lies_there` in
`planar_lane_rows.rs` on this branch is red at `38a672ecf` and green at
`e3f2b0808`, at ε 1e-6, 1e-9 and 1.37e-12.

- `rv10_side_gone`: a ridge that rests on a brick and leaves over its side, then a
  second brick flush with the first, which takes the side away.

## `rv11_far`: a side beside an edge that leaves the plane

A module of `census.rs`. It needs `rv7_cubics4` in `boolean` (`state_as_cubics_of`
of `rv3_bars.rs` with 4), and asks `RecordConfirm::edge_face_meets` of an edge with
its foot in a face of 1 m, on a side, at a corner or outside, at any slope. The
faces have straight sides, the same stated as cubics, or round ones.

At `34ab0096d`, ε 1e-9, 69 of 5,429 poses with an exact foot and a sine of 0.01 or
more are unread that `e3f2b0808` calls stale, all with cubic sides, all with the
foot **on** the side, the edge climbing along it. Some of them (`RV_SEED=1`, by
number):

| pose | foot | angle to the side, degrees | sine | length | starts beneath by |
|---|---|---|---|---|---|
| 10321 | (1.0000, 0.2444) | 0.0000 | 0.0106 | 0.05 | 0.00 |
| 11356 | (0.3121, 0.0000) | 0.0000 | 0.0107 | 1.75 | 0.00 |
| 2246 | (1.0000, 0.9743) | 0.0000 | -0.0119 | 0.24 | 0.07 |
| 2986 | (1.0000, 0.1506) | 0.0000 | 0.0125 | 1.40 | 0.00 |
| 1411 | (1.0000, 0.0000) | 0.0000 | -0.0128 | 0.62 | 0.00 |
| 3886 | (1.0000, 0.3139) | 0.0000 | 0.0134 | 0.27 | 0.08 |
| 761 | (1.0000, 0.2088) | 0.0000 | 0.0134 | 1.08 | 0.00 |
| 5806 | (0.4939, 0.0000) | 0.0000 | 0.0176 | 1.53 | 0.00 |
| 11956 | (1.0000, 0.8196) | 0.0000 | 0.0177 | 0.17 | 0.00 |
| 6871 | (0.7493, 0.0000) | 0.0000 | 0.0187 | 0.20 | 0.06 |
| 3176 | (1.0000, 0.7334) | 0.0000 | 0.0219 | 0.13 | 0.00 |
| 9546 | (0.0000, 0.0000) | 0.0000 | -0.0243 | 0.33 | 0.10 |
| 5416 | (1.0000, 0.2297) | 0.0000 | -0.0257 | 0.84 | 0.00 |
| 5561 | (0.6829, 0.0000) | 0.0000 | 0.0257 | 0.62 | 0.00 |
| 4531 | (1.0000, 0.2115) | 0.0000 | -0.0105 | 0.16 | 0.05 |
| 3531 | (0.0000, 0.0000) | 0.0000 | 0.0110 | 0.11 | 0.00 |
| 3096 | (1.0000, 0.9360) | 0.0229 | -0.0113 | 0.63 | 0.19 |
| 10686 | (1.0000, 0.0000) | 0.3111 | 0.0114 | 0.09 | 0.00 |
| 7086 | (1.0000, 0.6590) | 0.0000 | 0.0115 | 1.61 | 0.00 |
| 726 | (0.0000, 0.0000) | 0.1473 | 0.0115 | 0.58 | 0.00 |
| 8771 | (0.8435, 0.0000) | 0.0155 | -0.0115 | 0.56 | 0.17 |
| 6891 | (1.0000, 0.0000) | 0.0002 | 0.0122 | 0.15 | 0.00 |
| 11881 | (1.0000, 0.8114) | 1.2372 | 0.0213 | 0.07 | 0.00 |
| 10781 | (0.4137, 0.0000) | 2.7735 | 0.0227 | 0.09 | 0.00 |
| 4081 | (1.0000, 0.0861) | 1.0547 | 0.0446 | 0.77 | 0.23 |

## `rv12_post`, and the slotted and round scenes of `rv9_random`

- `rv12_post` (a module of `reduce.rs`): posts and ridges whose edge stands 2 to
  12ε inside or outside a slab's side, upright and steep, in every order of four
  members, then six more operations. `RV_NAME` asks one family.
- `rv9_random` with `RV_SLOT=slot`, `notch` or `both` cuts the base's top, and lays
  a ridge across the cuts. `RV_DRUM=seamless` puts a drum in the base's place:
  the boolean refuses most of those scenes itself.

## `rv13_box`: a record's edge over a box, against its members

A module of `census.rs`, for `581d2df46`. `rv13_box` asks `on_plane` and
`rests_in_planar_face`, and `on_plane_at_both` alone, over boxes of heights and
at the members of each. It counts boxes that answer with nothing on the record
while a member goes another way (`PARTS-SILENT`: none), and boxes whose first
escalation is a terminal sliver where a member answers (332). `rv13_upright`
prints what an edge well inside a face leaves: at a sine of 0.21 or more, `SpanGap`
as a terminal sliver beside the answer "stale".

Three mends together leave none of the 332, and nothing silent:

- `rests_in_planar_face`: a `longest` that is in band throughout answers without
  `rests()`, since every member says the same; one shown not positive still rests.
- the same: a `longest` that is undecided and not in band throughout goes on the
  record before the cuts are read, since some member is short and answers there.
- `on_plane_at_both`: both ends that are not shown off go into one `Wanting`, in
  place of `rests()?` on the first.
