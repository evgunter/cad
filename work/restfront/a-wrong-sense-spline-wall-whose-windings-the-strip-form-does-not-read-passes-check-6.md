---
id: a-wrong-sense-spline-wall-whose-windings-the-strip-form-does-not-read-passes-check-6
kind: issue
title: A spline cup's side, where its one loop winds the wall round to a collapsed side, is not read, so check 6 refuses the cup
status: open
opened: 2026-12-21
priority: P3
cost: M
---


Filed by RESTFRONT's `restfront/spline-closed-channel` (PR 9729), from
its review: the residue of the closed-channel class of
`a-wrong-sense-spline-wall-whose-loops-wind-a-closed-channel-passes-check-6`.

## What

Check 6 reads a spline face whose loops wind a closed channel by the
strip form (`topo::spline_trim::chart_side`, `AreaForm::Strip`), but
only where `spline_trim::strip_channel` admits it: the loops' windings
sum to zero, all along one channel, on a chart open across that
channel. Everything else it answers `ChartSideUnread::Chain(NoClosedLift)`,
and the face is exempt (`ValidationError::CurvedSenseInverted`'s list),
so a wrong-sense wall of these kinds passes check 6:

- **A chart closed in both channels** (a net closed in `u` and in `v`, a
  spline torus), its loops winding one of them. Each loop's lift
  starts on its own sheet of the other channel, so the loops' levels do
  not say which of the two bands between them the face is: a band
  between levels `0.9` and `1.1` lifts to `0.9` and `0.1`. Reading it
  needs each winding loop moved into one cover first, as the trim moves
  a ring (`Trim::ring_shift`); the analytic torus pairs its essential
  cycles for the same reason (`topo::one_region`'s `torus_readings`).
  The table row `spline_trim::area_rows::the_strip_form_reads_loops_winding_one_channel_of_a_chart_open_across_it`
  pins the exemption.
- **Windings that do not sum to zero**: a face with one loop winding a
  closed channel and nothing to balance it, for example a spline cup
  whose other side collapses to a point (a pole), or loops winding both
  channels. The strip form needs the collapsed side as a run of its
  own (its level, the advance the loop's winding leaves), which the
  chain does not hold. The cup is also `NoLever`'s ground (BOXFINISH's
  `a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it`):
  `strip_channel` answers first.
- The twin sheet is not this row's: `TrimChart::chain_wound` refuses a
  winding through it, but only the sphere chart has the involution, so
  no spline chart reaches it.

No fixture of either kind was built or flipped. Check 7 likely refuses
each today: a ringed face at the spline lane's ring guard, as the
closed-channel tube is (QUAD's `a-ringed-spline-face-has-no-volume-lane`),
and a one-loop cup at the rectangle lane's refusal of a winding loop
(`topo::props::quad_lane`'s `trim_rectangle`). Neither is measured.

## The two kinds, told apart (2026-12-24)

The strip form is gone: a face whose loops wind one channel of a chart open
across it is read at a point between them (`topo::spline_trim::side`). The
two kinds above now have a name each:

- **Loops that wind one channel of a chart closed in both, their windings
  summing to zero**, read `ChartSideUnread::Unencoded`. They bound two bands
  of the chart, and the traversal describes the one under one sense and the
  other under the other. So it encodes no side, as a sphere's lune does not,
  and there is nothing for check 6 to hold the bit against.
- **Windings that do not sum to zero**, or that wind both channels, read
  `Chain(NoClosedLift)` still. Such loops bound nothing on the chart, unless
  a collapsed side closes them (the spline cup). This is what is left of
  this row. `side_rows`' `the_windings_that_are_read` pins both.

## Refused, and no longer passed (2026-12-25)

Check 6 refuses a face whose windings do not sum to zero
(`ValidationError::SplineSideUnread`, `SplineSideWhy::Chain(NoClosedLift)`),
so no wrong-sense wall of that kind passes it. Loops that encode no side
still pass, there being nothing to hold the bit against.

**What is left is the sound cup**: a tube drawn to a point, whose one rim
winds the wall. Its side is not read under either bit. Two are built in
`a_seamless_spline_tube_reads_its_sense`:

- with nothing at the point, it is refused for that as well, a chart
  singularity that no vertex stands at (`ChartSingularityNotAVertex`);
- **with a wrap edge up to the point, so that a vertex stands there, it is
  refused for its side alone** (built by PR 10970's review). `topo::geometric`
  passed it, and refuses it since. `validate_geometric` refused it before, at
  check 7 (`VolumeUncomputable`), so no finished body is lost. What asks
  `geometric` is construction state: `draft.rs`, `shell.rs`'s cavity and
  `clearance.rs`.

Reading the collapsed side as the run that closes the chain is what ends it.
P3 still fits: no operation is known to build such a cup, and check 7 has to
learn its volume before one could finish.

## The sound cup rests (2026-12-26, SPLINEWALL)

A joint at a net's pole now holds the face's turn about it
(`work/splinewall/a-closed-collapsed-side-has-no-turn-or-side-reading.md`), so
the cup's one loop, up the wrap edge, about the point and back, closes on the
chart. The cup with a vertex at its point finishes at its closed-form volume,
and its flip is refused (`CurvedSideUnread`, `Unlifted`). The cup with no
vertex there is still refused for the singularity. That is the last case this
row names; closing it is RESTFRONT's.
