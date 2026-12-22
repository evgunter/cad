---
id: a-point-inside-a-span-is-reported-at-a-parameter-outside-it
kind: issue
title: A point inside a span is reported at a parameter outside it
status: open
opened: 2026-12-22
priority: P2
cost: E
---

Found by BOXFINISH on PR 9750, from draws aimed at a spline's crossing of
itself.

`Span::read` (`crates/geom-brep/src/curve_pair/span.rs`) takes the place from
the point's foot over the span, and the parameter it reports from
`Foot::on_carrier` (`crates/geom/src/curves/on_carrier.rs`). Where the gap at
that foot is not decided zero, `on_carrier` walks the whole carrier and may
answer `On` at another foot (`restart`). The two then name different points of
the carrier: the place says inside the span, and the parameter is one the span
does not hold.

**The case.** The cubic with control points `(0,0) (3,2) (-2,2) (1,0)` crosses
itself at `e, l = 1/2 -+ sqrt(0.1875)`. The span `(0, e + 1e-9)` against a copy's
`(l - 3e-9, 1)`, at the band `(1e-9, 1e-8)`:

    points: [on_a: End(Stop), on_b: On { t: 0.06698729910778067 }]

The second span is `(0.93301..., 1)`. The first's end lies `6e-9` or so from it,
in the band's gap, and exactly on the carrier at `e + 1e-9`, which the second
span does not reach. Either the span's own foot answers, and the reading is
undecided, or the point is off the span; it is not on it at `0.067`.

**How often.** Over 6,000 draws with their ends on or within `1e-4` of the
crossing, 32 of the 289 settled pairs of spans that share no parameters
and meet there name such a parameter. A run of one spline is read beside its
parts by the same reader, and there every such hit is inside a refusal (147
draws' hits, none settled).

**What reads it.** A consumer that cuts an edge at `on_b`'s parameter cuts it
outside its own span.

**A fix.** `On` at a foot inside the span reports that foot, or is undecided;
an `On` the carrier gives elsewhere says nothing of the span. The fuzz row
`two_spans_of_one_net_are_read_as_the_grid_finds_them` skips such answers, and
its skip goes with the fix.
