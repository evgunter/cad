---
id: a-search-that-answers-can-drop-what-it-read-past-undecided
kind: issue
title: Wanting::reading holds what an answering reading left undecided, and nothing makes its caller keep it
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P3
cost: M
---

`k_stats::Wanting::reading` takes everything that `work` leaves undecided off
the record and hands it back beside the answer. Its `must_use` speaks of
refusals alone, so a caller that goes on from an answer drops what the answer
read past, and nothing says so. Where the answer holds only if the dropped
reading would have gone one way, a box certifies over a member that refuses.

**Met in PR 11328**, by its review: `WedgeWalk::carry` dropped, beside a cell
size that carried its span, whether a closed wall's seam was reached. A box
about the seam certified, and a member past it refuses. That site is cured
there, and held by `a_box_about_a_walls_seam_answers_as_every_member`.

## The callers, read once

By reading, on main at `0e17ef1ab4`. "Beside an answer" is where what is held
is dropped though `work` answered. None is run against members yet.

**To settle first**: dropped beside an answer, and the reason given speaks of
the refusal, or of nothing.

| site | what is dropped |
|---|---|
| `curve_face/pose.rs:662` | what `spiric_convention` left open, `TwoOvals` included |
| `curve_face/spline_face.rs:674` | what `stopped_foot::foot` left open beside a foot |
| `half_angle.rs:1009` | what the first walk left open beside its answer; the walk says that it leaves nothing then |
| `topo/src/census.rs:9905` | what `faces_apart` left open beside "apart" |
| `profile/src/seg.rs:2487` (`Screen`) | what a screen left open beside "clear" |

**Dropped with an argument at the site**, to be checked against members:
`curve_face/composite/walk.rs:1552` and `:2116` (an open halving keeps the
longer part), `half_angle.rs:1081`, `:1212`, `:1556` and `:1574` (`ROUTE`, a
proof over each piece), `pair_section/spline_implicit/faces/open.rs:56` (a point
that shows nothing), `profile/src/seg.rs:2697` and `topo/src/validate.rs:12196`,
`:12543`, `:12563`, `:12631`, `:13062`, `:13090`, `:13224`, `:13281`, `:13331`,
`:13389` and `:13409` (one definite reading answers whatever another reads).

**Nothing to do**: `k_stats.rs`'s `ask_of_several`, `offset_derive.rs:1031`,
`seg.rs:2504` and `edge_wedge.rs`'s two, which keep it beside an answer too;
`pair_section/spline_implicit/sweep.rs:300`, which keeps it beside each reason
and drops it where there is none.

Not read: the callers that PRs 11234 and 11310 bring.

## What to do

For each site, whether a member may answer otherwise or refuse where the box
answers with something dropped, by a draw of boxes against members where reading
does not settle it.

If a second site needs what it drops, the door should carry it: an answer hands
back what was held, and dropping that takes a reason, as
`k_stats::OneSided::prunes` does.

## Read 2026-12-26 (nothing run)

On four of the five sites "to settle first":

- `profile/src/seg.rs`, `Screen`: `Screen::before` answers "no contacts" on
  `clear` and drops `unshown`. The three `Screen::of` closures read here (the
  line pair's `apart` both ways, line and arc, arc and arc) are each an `||` of
  proofs, so one proof that holds gives "clear", and what is dropped is an
  earlier alternative that did not. Likely sound: a member that decides the
  earlier one otherwise still has the later proof. The reason at the site speaks
  of "not shown clear" alone, so it is the text that lacks this case.
- `half_angle.rs`, `certified_subdivision_touching`: on `Ok(walk)` from
  `walk(false)` it returns `walk.held()` and never looks at `open`. `held`'s doc
  says that the walk refused nothing it answers, which speaks of refusals and
  not of `open`. No check there that `open` is empty, so the claim that the walk
  leaves nothing is not enforced at this site.
- `curve_face/pose.rs`, the spiric's prune: `spiric_convention` is
  `geom::spiric_regime`, whose two decisions (off the axis, two ovals) are each
  taken with `?`. So `Ok(TwoOvals)` likely has nothing undecided beside it, and
  what is dropped there is the refusal's.
- `census.rs`, `stand_clear` over `faces_apart`: `faces_parted`
  (`census/face_pair.rs`) tries one proof of "apart" after another, so what is
  open beside `true` is likely an earlier proof that did not hold, as for
  `Screen`. Read as far as its first proof and not through the depth gap's.

## Closed (2026-12-26): no second site needs it

PR 11328's was the only site found where a member refuses for what was dropped,
so the door stays as it is. What each site to settle first came to:

- **`curve_face/pose.rs:662`**: `geom::spiric_regime` answers only where each of
  its readings decided, so nothing is held beside an answer. By reading.
- **`curve_face/spline_face.rs:674`**: a foot is one by its distance alone, or by
  every residual along the chart. Each is enough, whatever the other reads. By
  reading.
- **`half_angle.rs:1009`**: the walk leaves nothing beside an answer, as it says.
  By reading.
- **`profile/src/seg.rs:2487`**: each of a screen's tests shows the pair clear
  alone. By reading.
- **`census.rs:9905`, `faces_apart`**: each of its proofs is enough alone, and a
  cover is narrowed only on a decided reading. A spline's cover is its net's or
  its boundary's hull and never asks whether the chart closes, which is what
  PR 11328's site had dropped. A print beside "apart" never fired over the fast
  rows of `topo` (6,984) and `sweep` (3,236). Boxes against members:
  `a_cap_shown_apart_from_a_block_over_a_box_is_apart_at_every_member`, in
  `census/stand_clear_rows.rs`.

The sites that drop with an argument were read, and the arguments hold as
written. They were not drawn against members.

**The two PRs**: 11310 keeps one reading wherever its wall is not shown through
and a smaller box may settle one, and what it drops beside "through" is behind a
definite overlap. 11234 adds no `Wanting`. Both by reading, on 2026-12-26.
