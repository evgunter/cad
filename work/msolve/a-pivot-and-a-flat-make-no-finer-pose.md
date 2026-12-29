---
id: a-pivot-and-a-flat-make-no-finer-pose
kind: issue
title: A pivot mate and a pair of flat faces make no one mate, so a keyed shaft cannot be levelled by picks
status: closed
opened: 2026-12-25
closed: 2026-12-29
priority: P2
cost: M
---


## What

**As a user meets it.** A bolt with a flat on its head goes in a hole by a
pivot mate: rim on rim, and the turn is left. Beside the hole the plate has a
ledge. The next step is to click the bolt's flat and the ledge, to set them
level, as a side was set level with a side a moment before. That pair is
refused: the panel says that the turn is left, and to remove the pair and set
`spin` by its number. The document is as it was. So the person has to work
out an angle that the two faces already say, and it does not follow when the
ledge is turned.

**Why.** `cut_of` (`crates/editor-core/src/pose.rs`) has four cuts, and a
pivot cut by a plane is none of them. `Doc.finer_mate` answers `None`. DESIGN
`[variables.poses]` lists the four as today's means, so a fifth is Ev's to
agree.

## The design

DESIGN `[variables.poses]` has the rule (PR 12232).

- **Three rows in the table of finer poses.** A pivot with a direction across
  its axis is a frame: its origin the pivot's point, its `z` the axis, its `x`
  the part of the direction square to the axis. An axis with a direction
  across it is a flag: its line the axis, its plane the one through the axis
  that faces that part of the direction. A flag cut by an axis that is not
  parallel to its line is a frame, with its origin at the point of the line
  nearest that axis.
- **The second pose is a `Direction`**, reached by a role: a plane's normal, or
  the way an edge runs. A direction has a sense, so the document says which of
  the two opposite turns is meant, and an opposed pair is a flip of the
  target's direction. The pair is read back as a direction pair
  (`mate::said_apart`), so it claims no distance.
- **A face that leans to the axis is read for its part across it.** A draft
  that is added later does not unplace the copy. A direction that runs along
  the axis, or that the tolerance cannot tell from one, refuses.
- **`Doc.finer_mate` writes a mate only where it holds both that it is given**,
  as today. Its refusal for a difference between the parts carries the amount
  and the mate it would have written, so that a script stops and its author can
  take that mate in one line. Senses that contradict each other just refuse.
- **The placement editor takes that mate and lands it**, and the row says what
  is not held ("3° apart", "2 mm apart"), as it does today where a later edit
  parts the shapes. It never weakens the first pair unasked: where only the
  other order makes one mate, it asks by one press. Whether the editor lands
  or asks first is its own to change; the reasons for each are in PR 12232.
- **Which way a new pair opens beside an axis**: take each face's distance from
  the axis, signed along its outward normal. Like signs open level and unlike
  signs opposed, so that a D-shaped shaft fits its hub however it was drawn.
  Where a face runs through the axis, or an edge was picked, the nearer turn.
  Today's rule for a second pair of faces (`level_is_inside`) does not serve
  here: brought level, the two flats of a D-shaped shaft and its hub lie on
  opposite sides of the axis, share no area, and so would stay level.

## Done when

- The bolt levels to the ledge by picks, follows it when it is turned, and its
  row says the gap; a D-shaped shaft on an axis keeps its slide; a flag and an
  axis make a frame.
- `finer_mate` and Python have the three rows, and `ASSEMBLY.md` and the
  viewer's README say what they do.

## What it became

All of it. `crates/editor-core/ASSEMBLY.md` and `crates/viewer/README.md`
have it in the present tense. What the design left open:

- **How near the axis a direction may run**: past the band, the copy's arm
  over the sine of the angle is held to the run's rounding reach at the
  placement (`MateRead::TurnAcross`, `LeverRefusal::AlongItsAxis`), by the
  rule of `crates/geom-core/README.md`, "Float rounding".
- **The editor lands** a pair that cannot be held in full, of any kinds that
  make one mate, and does not ask first. It asks where the first pair would be
  held for less (`hold mate 2 first`).
- **Beside an axis with no point**, a pair of faces is read for the way it
  looks where it is nearer to square to the axis than along it.

Left: `a-second-hole-does-not-end-the-turn-of-a-pivot`,
`a-face-held-first-cannot-take-the-direction-of-an-axis-that-runs-along-it`,
`an-edge-on-one-part-and-a-flat-face-on-the-other-make-no-pair` and
`add-a-mate-opens-its-row-with-the-kinds-out-of-sight`, the last two found by
driving the panel.
