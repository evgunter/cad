---
id: two-overlapping-jaws-are-proved-apart-but-for-the-bound-on-pairs
kind: issue
title: Two sheets that cross along a run are proved apart where an edge's slope is off, and only the bound on pairs hides it
status: closed
opened: 2026-12-28
closed: 2026-12-29
priority: P1
cost: M
refs: [11499, 11070]
pr: 11499
branch: censusread/spline-face-direction
---

PR 11499's lane found this first
(`a_slope_off_where_two_sheets_meet_does_not_part_them`). PR 11070 alone does not
change it.

**With `census::run_sheets::MOST_PAIRS` at 16,384 instead of 4,096, tier 3′
passes a body that overlaps itself**, at ε = 1e-6 on main 405b44efc9d. At 4,096
main refuses it, so main gives no wrong answer known today. Do not raise the bound, or
tighten how a spline is enclosed, before the proof is right.

## The flaw

Two edges run together beside a spline face. Their wedges of material are read at
three points of the run, and `keep_apart` (`crates/topo/src/census/run_sheets.rs`)
then proves that no sheet of the one meets a sheet of the other between them. It
takes a face's sheet as the direction `n × c′`: the face's normal `n` crossed with
the edge's own carrier's slope `c′`. It shows two sheets apart where the cross
product of these two directions holds no zero.

Let the edges run along `τ`, and let the two faces' sheets pass through each other
at a point of the run. There `n₁ = ±n₂ = n`, and the sheets are one, `n × τ`. Say
that one carrier's slope is `τ + δ·s`, `s` being that sheet. A carrier is certified
within ε of its two faces and nothing is certified of its slope, so `δ` can be
about `ε/h` over a stretch `h`. Its sheet is then `n × τ + δ·(n × s)`, which stands
off the other by `δ` along the edge. So the two directions are never parallel, and the
sheets that cross are proved apart. The two readings on either side of the overlap
are right, and so is the one between: nothing reads the overlap.

A wobble smaller than ε is enough. Nothing here needs a steep end slope.

## The body

`probes/embedgate-run-proof/overlap_row.rs`, a test to mount in `census.rs`. One
solid of one shell, a C whose jaws rest on each other along a bowed keel, as a union
made and recorded it. Then both jaws' walls are spline faces, and one bulges
through the other by up to 13 ε over a stretch that holds neither the
keel's middle nor its ends. Its keel lies within ε of the other and ripples once. The
walls are moved by the test door that lifts a re-charting's refusals, and the edges'
images are stated ones: the proof reads no fitted image, and refuses there. No
operation is known to make such a body. Whether an import can was not checked.

| | bound 4,096 | bound 16,384 |
|---|---|---|
| ε = 1e-6 | refused | **passes** |
| ε = 1e-9 | refused | refused |
| ε = 1.37e-12 | refused | not run |

What refuses it at 4,096 is `CoincidentWedgesOverlapUndecided`, for
`CurvedUnread::SheetsNotShownApart`, and nothing else. With the keel plain
it is refused at either bound. A plain keel under another such body was still
refused after 6,000,000 pairs.

## How many pairs it takes

Counted by `probes/embedgate-run-proof/pairs.rs`, which does the proof's own
arithmetic. It agreed to the pair with main on the three rippled bodies that both
were run on: 1,502,005, 1,466,131 and 14,918.

- **ε hardly matters**: 2.3 million at 1e-9 and 1.1 to 1.7 million at 1e-6 to 1e-4,
  on one shape.
- **Nor does the run's length** at one ε: 1.1 to 1.8 million, from 1 mm to 1.4 m.
- **The wobble does, a little**: 5.0 million at 0.1 ε and 1.3 million at 0.95 ε.
- **The shape does.** What costs is the wobble against the angle between the walls. In
  a narrow pocket on a short keel the two are of one size, and the count falls to
  thousands.

**The least found is 14,918**, 3.6 times the bound. Four searches from different
starts (`search.py`) ended between 14,918 and 15,172. With one or both ends of the
keel let off what the end touches need, the count falls to between 3,800 and
11,200. The one of those run on main was refused for its ends. This is a search over one family of bodies and no proof:
another family may come under the bound, and that one would be a P0.

## Done when

- `keep_apart` asks nothing of a carrier's slope (PR 11499).
- `overlap_row.rs` is a row of `topo`, and is green with the bound at 16,384.

## How it closed

`census::run_sheets` crosses no normal with a slope. It asks how the one face's
normal turns to the other's about an axis that is held near the run
(`crates/topo/src/link/README.md`, "The sheets of a run"). A fitted spline's slope
serves as one only over a stretch of at least 16 ε along which it stays within
7.2° of one direction, since its place then says where it goes. A turn counts only
where it has one sign about every axis that near.

**The first answer here was wrong.** It read the turn about the line that the
edge's two faces share, `m₁ × m₂`. Where an edge's two faces pass through one plane,
that line swings round. If the other solid's sheet crosses at the same place, the turn
and the line change sign together, and the crossing is missed. PR 11499's review built such
bodies: overlapping by 1,500 to 4,500 ε, they were proved apart in 9,077 to
11,935 pairs, and only the bound on pairs refused them.

Rows, each asked of the proof past its bound:

- `census::overlap_row`, the body above, with 16,384 pairs. It passes where two
  sheets, each a normal crossed with its edge's slope, are parted by any component of
  their product. Main has read the component along the run since this was filed, and
  that refuses it too.
- `census::swung_axis_rows`, the review's bodies, with 65,536 pairs. They pass
  where the turn is read about `m₁ × m₂`.
