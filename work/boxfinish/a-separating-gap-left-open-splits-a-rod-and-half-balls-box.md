---
id: a-separating-gap-left-open-splits-a-rod-and-half-balls-box
kind: issue
title: One separating reading splits the box of a rod joined with a half ball, from a half-width between 1e-5 and 1e-4
status: closed
priority: P2
cost: E
opened: 2026-12-24
closed: 2026-12-25
pr: 11247
---

**Measured** at ε 1e-9 on `boxfinish/a-half-ball-on-a-rod-certifies`: a rod of
radius 1 and a half ball on its cap, joined as a document, the rod's length 2 free
within a half-width.

| half-width | |
|---|---|
| 1e-10 to 1e-5 | one leaf certifies the whole box |
| 1e-4 | one leaf leaves the union undecided; two leaves certify it |
| 1e-3 | one leaf leaves the union undecided; sixteen certify it |
| 1e-2, 1e-1 | one leaf leaves the union undecided; not driven further |

At 1e-4 and 1e-2, the two that were looked at, one question is open and no other:
`SeparatingRead::Gap` (`apart_along`, `crates/topo/src/separating.rs`), once and
twice. Its enclosure is `[-6.15e-8, 7.25e-9]` at 1e-4 and `[-1.41e-4, 9.36e-5]` at
1e-2.

**Read**: `apart_along` answers `false` for an undecided gap, "not shown apart", and
its caller goes on. So the reading is one-sided and what follows may hold either way,
which is the shape `k_stats::one_sided` is for. Not read: which two items these are,
who asks, and whether what follows holds without it. A caller that builds on "not
apart" needs the reading on the record.

ATTEMPTS' `attempts/pair-walk` (PR 10503) changes this file.

**A bell leaves the same question.** A rod of radius 1 and length 2 ± h, unioned with a 60° flare on its
rim, leaves nothing open at `f64`, nor over the box at `h` = 1e-10, 1e-8 and 1e-6. At 1e-3 it leaves
`SeparatingRead::Gap` open twice, over the box alone.

**What is open today.** Main at `a2fb4141477` or later, with
`boxfinish/which-conic-is-read-is-no-part-of-the-record` merged: the union, one leaf at `Sym<Interval>`.
The reading is `SeparatingRead::Apart` since PR 10503. Nothing is open at `f64`.

| document | `h` | who asks | the pair | what the reading behind it answers |
|---|---|---|---|---|
| bell | 1e-3 | `reduce::examine_pair` | the flare's edge from the rim, and the rod's wall | a contact, recorded |
| bell | 1e-3, 1e-4 | `ops::walk_pairs` | the rod's wall and the flare's flat face | cleared, and an event holds the pair |
| half ball | 1e-2 | `reduce::examine_pair` | an edge of the rod and the ball | a contact, recorded |
| half ball | 1e-2 | `ops::walk_pairs` | the rod's wall and the half ball's flat face | cleared, and an event holds the pair |

At 1e-6 the bell leaves nothing open.

The half ball leaves 120 more readings open at each `h`, 1e-6 too: the rays that check the result, which
`a-union-on-a-shared-rim-never-certifies-over-a-box` lists. So the table at the top, from before they
came, no longer holds: no leaf certifies.

**Why it is open.** For the wall and the plane the gap is the two pads and no more, −2.4e-8, whatever the
length is: they end on one rim. Along the plane's normal the symbolic rung decides that. Along the axis
between the two anchors, which is the same direction, it does not: that axis is a vector as long as the
rod's half-length, divided by its norm, and it reads `[0.999, 1.001]` at 1e-3. So a wide box reads the
gap within 1.5e-3 either way. No direction parts the pair, one is undecided, and the question stays open.

**What closed it: one question for the pair.** Both callers ask what the pair holds
(`k_stats::read_candidate`), and the separating test is asked in front of it (`separating::unparted`). Shown
apart, the pair is clear and is read no further. Not shown apart, it is read whole (`NotShownApart::read`), and
that reading says what the pair holds (`PairHolds`):

- **clear**: a member that was parted answers the same;
- **a point that the two share**, at every member: no member was parted;
- **neither**, or it rests on something undecided: a member that was parted would have gone on, so the
  test's own undecided reading stays, ahead of the pair's (`k_stats::read_behind`).

An edge read as lying in a face with nothing recorded, along a boundary with nothing recorded, or as a
deferred touch says neither: a vertex that a later split mints on it is read against that face
(`read_lying_in`), which may refuse, and a parted member never comes there. An end at a vertex that another
face holds is no point of this one (`CurvedEvent::FaceFree`).

The bell leaves nothing open at 1e-3. The half ball's two gaps go the same way, and the rays' readings stay.

**A quarter ball left it too** (PR 11260). A rod of radius 1 and length 2 ± 1e-3 joined with a quarter turn
of a unit ball on its cap left `SeparatingRead::Apart` open once over the box, and nothing else: an edge
against the ball's sphere, asked by `examine_pair`.
