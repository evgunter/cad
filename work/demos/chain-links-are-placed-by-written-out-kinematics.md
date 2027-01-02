---
id: chain-links-are-placed-by-written-out-kinematics
kind: unit
title: The chain and the turntable place their parts by written-out sines, where a placement on a read axis may do
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-26
pr: 11609
branch: demos/chain-kinematics
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `demos/tour/src/chain.rs` stands link k at sums of `L·cos` and `L·sin`, under a header saying that nothing transcribes that sum, and `demos/tour/src/assembly.rs` (`swung`, `on_the_turntable`) does the pivot's trigonometry by hand.

Try, in this order: a mate to the parent link's pin with its spin; `Coord::SpinAbout` an axis read off a body; the stand in a space of its own whose origin is the pivot, placed by one spin. If one works, the scenes use it, and `work/doctail/a-placement-cannot-turn-about-a-point-or-an-axis.md` says so. If none does, that row gets the evidence and the scenes' headers say what is really written.

## Read 2026-12-26 (nothing run)

The false text is in `demos/tour/src/chain.rs`'s module header: it says link `k` is a copy placed against link `k-1`'s copy, its start cap mated to the parent's, slid and spun by `joint_k`. The code places every link in the world (`crate::world::in_world_by`) with `link_values`: a spin by `joint_1 + … + joint_k` and two slides that are the cosine and sine sums. The comment "The joints" beside it is correct. So the header is wrong whichever trial succeeds, also where it says that link `k`'s placement reads link `k-1`'s.
`Coord::SpinAbout` needs an axis read off a body in the target's space (`pattern::RingAxis::About` says so, and builds it with no mate). `chain` (`crates/editor-core/src/mate/value.rs`) turns about that line's foot when `on_lines` is set, which is the "turn about a point" that `swung` writes out in `assembly.rs`.

## Closed

Both scenes lost their trigonometry, by different forms.

- **The chain** (`demos/tour/src/chain.rs`) mates each link's joint to its
  parent's far end, point on point, and spins it by its heading,
  `joint_1 + … + joint_k`. No link sums lengths or takes a sine. The
  heading is a sum because values chart on the world's axes.
  The pins are hinged and spun the same way.
- **The bench** (`demos/tour/src/assembly.rs`) is built square in a space of
  its own. One copy of it stands in the world, spun by `swing` about the `z`
  of a datum at the pivot (`Coord::SpinAbout`).

What each form gave on the four-link chain, at default ε. All that build
stand on the closed form to 2e-17 m at `f64`, so what tells them apart is
the certified lane, over ±0.03 rad at every joint:

| form | the tip pin's half-width, along × across, in mm |
|---|---|
| the old sums | 0.16 × 3.59 |
| point mate to the parent's far end, spun by the heading. **Used** | 0.16 × 3.59 |
| frame mate, the link's own joint frame turned back by `joint_k` | 1.08 × 3.74 |
| axis mate to the parent's pin, spun by the heading | 2.37 × 11.01 |
| frame mate, the parent's far end turned by `joint_k` | link 4 refuses (`work/encl/a-frame-spun-about-its-own-axis-moves-its-origin-over-a-box.md`) |
| `Coord::SpinAbout` the pin, beside a frame mate | refused at the door: the mate already fixes the turn |

Those widths are over the whole box, and they do not tell all of it. With
the used form for the links and the pins on frame mates, the pins' widths are
the same and the drive over the study loses leaves: 19 for 21 at three links,
and none for 2 at four. The tip's measured distance is what is wider
(`work/encl/a-body-turned-by-a-frame-mate-is-measured-wider-than-one-spun-to-its-heading.md`).
With the pins spun by the headings the drive keeps its pinned leaves at every
link count. The other forms were tried with the pins on frame mates alone.

`SpinAbout` in a second placement, of a link first laid straight on, is
taken by the door. It needs two placements per link, and the one trial read
the wrong frame of the parent from the third link on and was not corrected.

The old sums and the old trigonometry are now the checks:
`every_link_and_pin_stands_where_the_closed_form_puts_it`
(`demos/tour/tests/chain.rs`) and `placed_as_composed` in `assembly.rs`.
