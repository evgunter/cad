**A frame and a plug that touches its walls, united and then cut out of a plate, come out as a part again.** With two touches or more, flush with the plate's top or right through it, the cut refused (`PinchCornerCrossed`), which reads to a user as a broken result.

Take a square frame with a square plug in its hole, whose corners reach the hole's sides. The plate's top is left as five faces: one round about the frame, and a triangle in each corner of the hole. Main already divides such a face where a contact on record says that its boundary meets itself (`boolean/cut_apart.rs`, PR 12180). In a cut, the two corners at the touch are already one vertex. So no contact is left to name the point, and the face was not divided there.

## The change

`cut_apart` now also looks where two corners of a planar face stand on one point. It asks the same question there as at a recorded point: does the boundary cut the face apart?

- **Two vertices on one point** are joined, as before.
- **One vertex that both corners are at** is parted into two, one for each side of the material, and the face comes apart between them. Material that held together there alone becomes two shells.
- **Where the question stays open**, the face is left alone. The gate reads the same two corners next, and refuses by its own name.

**Nothing that built before can change.** A face that is divided here is one that the gate refused.

## What was measured

Against a build of main at `ad2dfcd2392`:

| | main | here |
|---|---|---|
| 95 drawn lumps with 2 to 4 touches, cut out flush and through | 0 of 190 | 190 of 190 |
| a second cut across each of those | | 190 of 190 |
| 505 other drawn lumps, and the other seven ways to unite or cut all 600 | | the same answer as main in each |
| 300 drawn lids with round pegs, 300 lumps with prongs that meet at one point | | the same answer as main in each |

Each volume is the sum of the sections' areas times the height, within 1e-7, and each result is valid on its own records.

**The names hold as well**, flush and through, at 0 to 4 touches, and for the lump cut out as a closed void.

## Tests

- `sweep`, `a_lump_whose_parts_touch_is_cut_out_whole`: nine lumps on a plate, flush in it and through it, square and turned, with volumes, regions and a second cut; prongs that meet at one point of an edge; a plate's holes and a ridge among the regions; and a plug that slides along its walls over a range, on the plate and cut out of it, verdict for verdict against three values.
- `editor-core`, `a_floor_a_plug_divides_names_each_region`: each region's name, on the plate in all six orders and cut out of it in both.

A plate that the cut leaves in pieces which met only at such corners comes out as one solid for each: the through cuts hold the count, one to five.

## Tracker

- Closed: `a-face-between-a-hole-and-a-plug-that-touches-its-sides-is-refused-for-a-ring-that-meets-its-outline`. Its two unions build since PR 12180, and its two cuts build here.
- `a-corner-of-a-divided-face-refuses-where-a-solid-meets-it` gets the 13 operations that refuse at a divided corner and built before, each with its bodies, and the 11 that were gained. A round peg against a wall meets it too.
- `a-face-in-anothers-notch-is-not-shown-clear-of-it` goes to P1: a frame and a round peg joined by their touch alone refuse for it on a plate.
- `a-polygon-of-curved-segments-with-every-site-on-a-run-is-placed-by-nothing` gets a round peg in a square hole.

This takes the place of PR 11960, whose step main's own now does.

## Checks

- Local: the new `sweep` rows at 1e-9, 1e-6 and 1.37e-12, and the rows of `a_boolean_where_a_face_touches_itself` at 1e-9; the workspace check, clippy with all targets on `topo`, `sweep` and `editor-core`, and `work.py lint`.
- Hosted: the fast tests of nine crates at the three tolerances, and the `editor-core` rows, are queued.
- The slow sets were not run whole.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWUUT2ArBPwEbJ4dDZ8
