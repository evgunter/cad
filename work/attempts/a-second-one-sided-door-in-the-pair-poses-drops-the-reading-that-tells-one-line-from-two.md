---
id: a-second-one-sided-door-in-the-pair-poses-drops-the-reading-that-tells-one-line-from-two
kind: issue
title: Two segments end to end drop the undecided reading that tells one line from two
status: closed
opened: 2026-12-25
closed: 2026-12-29
priority: P1
---

Two segments that meet end to end (`crates/geom-brep/src/curve_pair/pose.rs`,
`Laid::stand`, the `end_to_end` arm) are asked whether they are one line over
both whole spans. Shown, `Meetings::shared` is `Some`. Not shown, the arm
answers a crossing or no pose, and `shared` is `None`. Over a box that straddles,
nothing on the record says so.

**Who has it:** the lane of PR 10980, in the second of the PRs that replace it.
Ask it before touching that arm.

Drawn at `meet` on main of 25 December, 12,000 pairs, `Interval` against `f64`,
ε 1e-9: of the 1,961 boxes with their middle's answer and record, 33 hold a
member with the other answer. The meeting at the end is the same in all of them.

## It reaches no body that was found

- **By reading.** `topo/src/boolean/overlap.rs:816, 824, 841` read it as
  `one_curve`, only of an edge that a piece's middle lies on, and not on a
  vertex of it. Two edges end to end share no more than the band, so such a
  middle is within ε of the edge's end, and is read as its vertex. The others
  ask `shares_a_run`, which wants a meeting inside both spans, and there is none.
- **By a draw** (`attempts/one-sided-audit-draws`, `27e40dbdcc`): two blocks, corner to
  corner or side by side, one edge leaning by about ε, at `Sym<Interval>`.

| Asked | Aimed at the turn: boxes, and what they do | At random: certifying boxes | A member otherwise, or refusing |
|---|---|---|---|
| `region_meeting` of the tops | 12, all answer | 82 of 200 | 0 |
| union | 24, all refuse, each with an escalation | 28 of 160 | 0 |
| cut | 24, all refuse, each with an escalation | 28 of 160 | 0 |

**The limits.** A body was compared by whether it builds and by its counts of
solids, shells, faces, edges and vertices, and not by its geometry, and
`validate_geometric` was not run on the results. The random draw of
`region_meeting` was stopped at 200 of its 400.

**Another reading refuses the aimed booleans, and it is not known which.** A
change that lifts it, or takes it off the record, would expose this one.

**Done when** the arm keeps a reading that straddles.

**Done (2026-12-29)**: `Laid::one_line_left_open` leaves the reading beside an
answer of `Stand::Ends` where neither line's reading says that no member is one
line. `answer_rows::whether_two_lines_end_to_end_are_one_is_left_open_over_a_box`
holds it.

## The rest of the row, done

The arm was one caller of `first_road`, a one-sided door of the pair poses' own,
which kept a yes and dropped anything else.

- **`first_road` is gone.** Its callers ask `k_stats::one_sided`, each with its
  `why`, or `k_stats::step` where what is asked is more than one margin. A test
  that answers stays on the record as before: that is the route, and
  `a-pose-that-asks-whether-the-found-meetings-are-all-leaves-which-road-answered-on-the-record`
  has it.
- **`in_zero`** (`TouchZero`) was a fault, and its undecided reading now stays. A
  member shown to touch offers no second root and its box offers one, so the box
  can list one more place in `took_in`, or a second meeting left undecided.
  `roots_owed_rows` holds it.
- **`EndOff`** is left as it was. A member whose end stands past the escalation
  off its line is refused inside a box that answers. But the box cannot say so:
  at `Interval` a segment's end and its line's come apart by the box's width, so
  with the reading kept every segment boxed wider than the band is undecided
  (`profile`'s `an_ellipse_arcs_pair_leaves_one_answer` goes red). Such an end is
  one that its holder stored wrongly.
- **`found_run`, `owed`'s `across`, `rootless`**: nothing found. The first two have
  their argument at the site, and `rootless` rests on its draw.
- **`beside`'s overlap** was put right before that, by `run_left_open`
  (`e9380c7145b`, `8adb2a5313a`).
- **Two readings were given a reason that the review of PR 12178 found wrong**, and
  still part members from their box: whether two spans that stand apart are one
  curve
  (`a-box-says-that-two-spans-apart-are-not-one-curve-where-a-member-says-they-are`),
  and `FoundOne`
  (`a-box-takes-the-crossing-into-a-stretch-where-a-member-has-shown-that-the-found-meeting-is-all`).

### What `in_zero` did

Drawn at `meet`, 80,000 pairs that pass each other by about ε, `Interval`
against `f64`. The boxes that answer with nothing undecided, and in brackets
those of them that have their middle's answer and record and hold a member with
another answer:

| Pair | ε 1e-9 | 1e-6 | 1.37e-12 |
|---|---|---|---|
| a line and an arc, given in one plane | 6,732 (220) | 7,605 (487) | 6,042 (7) |
| two arcs, given in one plane | 10,609 (295) | 11,248 (239) | 9,419 (8) |
| a line and an arc in space | 4,996 (0) | 4,801 (0) | 5,237 (0) |
| two arcs in space | 5,977 (1) | 6,034 (1) | 5,981 (1) |

In one plane the difference is a place in `took_in`. In space it is a second
meeting left undecided, seen on arcs of 40 ε alone. After the change: none, of
38,338, 39,678 and 40,831 boxes of 120,000.

**It reached no body and no profile that was drawn** (`attempts/touch-draws`,
`dc4db592ec`, on the code before the change), at `Sym<Interval>`:

- a block and a drum, two drums, and a drum inside another, touching to 0.6, 0.98
  and 1.02 ε at ε 1e-9, flush and offset, a union and a cut: 289 boxes. 285
  refuse, and the 4 that build leave a reading undecided, so none certifies. The
  block and drum pairs were cut off at 25 minutes, after 24 and 25 of their 60.
- a profile with a corner whose leg passes its own arc by about ε, 7,000 boxes at
  each of the three ε: 4,360, 4,532 and 3,352 certify as valid, and none holds a
  member that is refused. Of the boxes drawn, 47, 63 and 27 hold members of both
  kinds, and those leave something undecided.
