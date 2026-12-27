---
id: a-rings-gap-is-read-twice-by-the-glue-door-and-the-section-door
kind: issue
title: A ring's gap to another ring or a cone is read twice, by the glue door and by the section door
status: open
opened: 2026-12-27
priority: P2
cost: M
---


The glue door asks a pair of rings, or a ring and a cone, on two axes whether
they are tangent at all (`geom_brep::tangent_curve`, from
`topo::boolean::verify_distinct`). The answer is the critical gap of the pair's
pose. The section door then decides the same pose again, to read the pair's
section, and nothing carries the first reading to it.

**Counted**, on unions at `Sym<Interval>` over ±1e-6, the least of 20 runs, on
an idle box, against main 9a91e0df63:

| Pair | main | with the question |
|---|---|---|
| two rings linked (the union refuses) | 98 ms | 110 ms |
| two rings side by side | 380 ms | 395 ms |
| a ring in another's hole | 400 ms | 419 ms |
| a ring and a cone across it (refuses) | 486 ms | 517 ms |

**An undecided gap costs far more**: two like rings near one circle of the tube,
over ±1e-6 and ±1e-3, run the sweep out of cells, 0.57 to 1.0 s a pair at each
of the two doors, where the axes alone read in 0.1 ms.

The unions of the table read alike over ±1e-3. A ball or a rod is asked its radius first, and pays nothing
measurable (389 and 386 ms).

**What it would take**: `section_table::SectionTable` holds a pair's section
alone. It would hold the pair's decided pose with the record of its readings, so
that the door which comes first writes it, and the other reads it and replays
the record. The record matters: a drive compares it with the witness's, so a pose
served without it would part the two.

**Done when** a pose is decided once for each pair in a union, and the record of
the union is the same whichever door asked first.
