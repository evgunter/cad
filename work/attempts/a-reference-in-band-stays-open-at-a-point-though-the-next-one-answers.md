---
id: a-reference-in-band-stays-open-at-a-point-though-the-next-one-answers
kind: issue
title: A reference read in band at a point stays open on the record though the next one answers, so nothing that holds the pose can certify
status: open
opened: 2026-12-26
priority: P1
cost: M
---

**A document that certified stopped certifying at PR 10991** (merge `7fea6952022`), driven on
that merge and on its parent `ae439362674`, one leaf, ε 1e-9:

| half-width of the box | parent | merge |
|---|---|---|
| 1e-9 | certified | refused, `SliverTerminal` on `topo::LinkRead::Wedge` |
| 1e-6 | certified | the same |

The refusal is final: the box is not split, since no narrower one decides the reading.

**The document.** A rod of radius 1 about `y`, from `y = -1` to `4.2e-5`. Less all over `y = 0`
for the turn 0 to 0.9, less all over `y = -0.2` for 0 to 0.3 and for `2.3 − 2π` to 0. A bell stands
on it over the turn 0 to 0.7: the outline `(0, 0)`, `(1, 0)`, an arc of radius 0.5 (bulge `−tan(π/8)`)
to `(1.5, 0.5)`, `(1.5, h)`, `(0, h)`. The box is `h = 2`, the top of the bell, which is nowhere near
the reading. It is `editor-core`'s `a_half_ball_on_a_rod_certifies_interval.rs` with these outlines.

**The reading.** At a corner that the two solids share, `Cone::reads_with`
(`crates/topo/src/link.rs`) asks where a flank's direction lies (from `recl::resolve_edge_edge`). It
draws an arc to one reference after another until one reads. The first is refused in band,
`LinkRead::Wedge` at 2.36e-9, and the next one answers. The ladder climbs under `Answering::First`,
so the refused one stays live on the record. The body is right: by itself at `f64` the pose builds in
all six operations at the closed-form volumes
(`a_corner_in_band_far_off_leaves_the_walls_side_read` in
`crates/sweep/tests/a_body_on_a_rods_cap_glues_as_its_rim_reads.rs`). The reading is in band at the
witness itself, so nothing that holds this pose can certify at any width.

PR 10991 changed how far out a reference's side of another sheet is read. How that brings this
reading into the band was not traced.

**PR 10855 keeps it.** That sweep row, as it then stood, was run on that PR's head (`0ae95557436`) at `f64`, and the
same reading is open there; the document was not. Its row
`a_reference_in_band_is_left_beside_the_answer` holds that the record has "the answer and the one
escalation, so a box that read so would split". Its argument, at `Cone::reads_tied`:

> **What was left undecided ahead of the answer stands beside it**: a reference refused in band leaves
> its escalation, and no leaf certifies on the question. One lost on no margin leaves nothing. Over a
> box, the reference that answered after it is decided for every value the box stands for, so each of
> them has it to answer by, whichever it reads first, and none refuses but by its own rounding at the
> box's end.

The same doc says that every reference of a cone at one vertex reads one class. If so, the refused
reference could only have given the answer that the next one gave, which is what `Answering::Any`
is for (`crates/geom-core/src/ladder.rs`): its reading would be superseded. **The question** is
whether that premise is good enough for it here. A cone of several vertices does not have it.

**Done when** the document certifies in one leaf at 1e-6, or the reason that it must not is written
at the reader.

## Tried in PR 12218, and stopped

The branch is `attempts/a-reference-in-band` at `e11c46ebc1`, with the code, the rows and the draws named here.

**The rule.** The premise that every reference of a cone reads one class is false where corners share
material, so the branch does without it. A refused reference leaves nothing beside the answer where no
member of the box could answer by it: every reading that it left open is in band throughout the box,
and none was lost on no margin. Every member is then refused it too, and goes on to the same later
references. A second rule goes with it: one ray that decides a point out of a wedge is enough, so the
other ray's open reading goes.

**The document certifies by it**, in one leaf at ±1e-9 and ±1e-6, at ε 1e-9 and 1e-6. At 1.37e-12 no
reading of a cone is left open.

**Why it stopped: a reading in band throughout the box says so of a member only where it is the
member's own.** Four ways it is not were found, one after another. Each lets a box go past a reference
that a member answers by, and the two can read different classes. The first three have a cure on the
branch, and a row that is red without it (`link/passed_over_rows.rs`, `geom-core`'s `k_stats`):

| | what differs at a member | pose | cure |
|---|---|---|---|
| 1 | the refusal names one ray of a wedge, and the other ray only straddles the band | `a_reference_that_a_wedges_other_ray_may_settle_stays_open` | the reference's whole run is judged |
| 2 | a length known from two sides is read at both, and a refusal at the lower was handed on without the upper; or a slack takes back a decided lower end, which leaves nothing | `a_reference_that_some_members_have_off_a_face_stays_open`; the slack at the `geom-core` door only | `k_stats::at_both_ends` |
| 3 | a parity arc's stretch ends at a length that a wedge gives to some members alone (`Sector::runs_along`) | `a_length_that_some_members_have_settles_nothing_for_the_rest` | `ArcEnd::for_all` |
| 4 | a wedge's first reference is drawn from a divider's run, which only some members have | none: by reading | none. `a-dividers-run-over-a-box-is-one-that-only-some-members-have` |

**The document with each cure of 3**, at ε 1e-9, `main` merged in:

| cure of 3 | the document | clean boxes of 1,500 drawn at pose 2 | parted from their witness |
|---|---|---|---|
| none | certifies | 773 | 1 |
| every length known from two sides stays open | refused, `SliverTerminal` on `LinkRead::InSector` | 292 | 0 |
| only a length that some members alone have | certifies | 768 | 0 |

The rule of `main` had 109 clean there. None of the boxes of the three was wrong, and none held a
member that refused.

**What a next attempt needs** is that each length and each place that a reading rests on is enclosed
for every member, or says that it is not. The makers of a length known from two sides that reach a
cone's reading:

- an edge's reach (`edge_reach_bounds`), and what widens it or takes the least or the greatest of
  several: a member has the same bounds by the same formulas, inside the box's;
- `Spread::within`, in `Sector::runs_along`: not, where a wedge holds the direction for some values
  alone (3);
- `LeverBounds::first_exit`, in `star::run::face_run`: not, where some values' ray meets an edge of the
  face and others' does not (4).
