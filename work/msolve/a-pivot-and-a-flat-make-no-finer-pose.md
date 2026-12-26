---
id: a-pivot-and-a-flat-make-no-finer-pose
kind: issue
title: A pivot mate and a pair of flat faces make no one mate, so a keyed shaft cannot be levelled by picks
status: open
opened: 2026-12-25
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

## What the cut would mean

These are proposals for the question, and nothing here is decided.

- **The pivot is held whole**, axis and point. The plane is read for the turn
  alone: how far it stands from the axis is not read, as a cut's second pose
  is never read for what the first fixes. The result is a frame: its origin
  the pivot's point, its `z` the pivot's axis.
- **Which of the two turns.** A plane along an axis fixes the turn up to half
  a circle. The plane's outward normal tells the two apart: the frame's `x`
  along it, so that two flats set level look the same way, and two opposed
  look at each other, by a flip of that plane inside the cut, as a flag reads
  its second plane's side.
- **Whether both mates hold.** The one mate holds the pair of faces only
  where they stand as far from the axis on both parts. Where they do not, the
  flats come parallel and not flush. `finer_mate` writes a mate only where it
  holds both, so it would refuse such a pair and the panel would say so. A
  flat of another depth is ordinary, so whether to read the pair as a
  direction there is part of the question.
- **A plane that does not run along the axis.** One square to it says nothing
  of the turn, and refuses. One that leans has a direction across the axis
  that would give a turn, but no pivot could bring two such planes flush
  unless both lean alike. The simplest rule is that the cut refuses unless
  the plane runs along the axis, decided at the tolerance, as the other cuts
  refuse what does not cross. The other choice is to read the leaning plane's
  normal across the axis, as a flag keeps its first plane and comes to the
  second's line when their angle differs.

An axis mate beside a flag is refused for the same reason, and is not part of
this: what is left there is a slide.

A frame through an axis and a point off it (`PoseDef::Through`) ends the turn
today, but only where each part has such a corner at one height and one
distance.

## Done when

- Ev has agreed the cut or not. If so, a pivot and a flat along its axis make
  a frame, `finer_mate` writes it, and the clause's list has it. If not, the
  refusal stands as it is and this row closes.
