---
id: the-slides-span-is-decided-twice-by-spans-and-by-independent
kind: issue
title: A carried-axes set's span is decided by Chart::spans in the settle and by independent in the read-back: two spellings of one decision
status: closed
opened: 2026-12-09
closed: 2026-12-20
priority: P1
cost: M
branch: msolve/one-slides-span-decision
pr: 9624
---


Found by the review of PR 8876 (`msolve/the-read-back-solves-on-the-directions`).

A set of slides along carried target axes beside a plane mate is
admitted by two decisions that state one fact, that the slides' parts
in what the mate leaves span it:

- `mate::value::settle` admits a carried-axes set through
  `Chart::spans` (`crates/editor-core/src/mate/value.rs`, `fn spans`,
  near line 738). It decides the component of `n` along the unwritten
  axis, `mate_chart_slides_span`, levered over the session box, and
  skips `independent` for such a set ("Carried axes alone were admitted
  by their span above").
- `mate::value::read_back` decides the same set through `span` /
  `independent` (value.rs `fn span`, near line 896): the determinant of
  the slides' directions across `d`, `MATE_SLIDES_INDEPENDENT`, levered
  the same way.

The settle's comment says they agree "exactly where they span it". But
they are separate quantities decided at separate band edges, so at the
edge they can disagree. The gap runs one way: the read-back can answer
values for a set whose settle refuses `SlidesDoNotSpan`. A gesture can
then write values that the placement it writes them for will refuse.

**Owed:** one decision of a carried-axes set's span, read by both the
settle and the read-back. Either the settle decides `span` for every
set, or the read-back reads `Chart::spans` for a carried-axes set
through one shared door. The row should pin a copy direction at the
band edge where the two read differently today.

## Closed

The settle and the read-back now read one verdict, `Chart::span`
(`crates/editor-core/src/mate/value.rs`): the row's first shape, the
settle deciding `span` for every set. Slides that are carried axes of
one frame (`n` a target axis, or the mate leaving every translation)
are read exactly, admitted where they are distinct target axes among
those the mate leaves (`turn::slides_left_along`); every other set,
carried axes beside an oblique mate included, is decided by `span`'s
determinant (`MATE_SLIDES_INDEPENDENT`), the pivot `coordinates`
divides by. The settle decides it once, before the spin, and refuses
`SlidesDoNotSpan` (or `ReadSlidesDoNotSpan` with a read direction);
the read-back reads `None` where it is `None`. `Chart::spans` and its
decision name `mate_chart_slides_span` are gone. The first shape was
taken because the read-back's solve divides by `span`'s determinant:
admitting by the component of `n` (the second shape) would leave the
solve dividing by a quantity decided under another name, a factor
`1/(|part a|·|part b|)` away.

Pinned by `mate::value::tests::the_settle_places_carried_slides_exactly_where_the_read_back_reads_them`
(carried `x`, `y` beside a plane mate whose `n` stands `s` off the
plane, `s` stepped across the edge; on main at `s = 0.9·K·ε/E` the
settle refused `SlidesDoNotSpan` while the read-back answered values
near `5.6e9`) and
`a_carried_slide_across_an_axis_mates_line_reads_back_nothing` (on
main the read-back answered `0.0` for a carried slide across an axis
mate's line, which the settle refuses).

Sweep, for the shape "one fact decided by the settle and by the
read-back separately": every banded verdict in `mate/value.rs`
(`k_stats::decide` sites and the `span`/`independent` callers) and
each one's reader on the other side.

- `Chart::spans` (settle) against `span` (read-back), carried pair
  beside a plane mate: fixed.
- A lone carried slide beside an axis mate: the settle's exact
  aligned check against the read-back's dot product with no verdict:
  fixed (second pin).
- `MATE_READ_SLIDE_WITHIN` and `independent` for read directions
  (settle): the read-back reads `None` for every slide beside a read
  direction, so it answers nothing the settle refuses. Not this unit.
- `settle_unmated`'s `independent` (reads with no mate): the
  read-back's no-chart arm reads `None` beside any read direction and
  target axes exactly otherwise. No disagreement.
- The least turn's pole verdict: the read-back decides it over the
  session box, the settle over the bundle's arm. Already filed:
  `work/onehome/the-gesture-read-back-decides-its-least-turn-over-the-session-box.md`.

Blind spot: the pattern sees verdicts spelled in `value.rs`, not those
taken inside another module's helper. Second pass, at that gap: the
mint in `Chart::slide_direction` (`UnitVec3::new`) is one call both
sides make; `turn::aligned` is read by both through `Chart::charted`
(its arm is the onehome row above); and the gestures' pick,
`turn::slides_left_along`, drops the axis `n` runs most along, so the
pair it names has a determinant at least `1/√3` and the new verdict
admits it wherever the old one did. No further hit.

The review's folds (2026-12-20): one `Chart::carried_axes` read by the
settle and `Chart::span`, the axis check kept in the verdict alone; one
`Chart::frame_lane`; the two- and three-direction spans carry their
directions (`Span::Across2`, `Span::Across3`), so `coordinates` reads
the `Span` alone with no unreachable arm. Filed from the review:
`work/msolve/a-lone-slides-span-verdict-is-its-headings-unlevered-mint.md`
and
`work/msolve/the-settle-chooses-its-slide-path-by-heading-flags-the-span-verdict-already-decided.md`.
