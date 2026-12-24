---
id: design-says-more-than-the-band-where-the-kernel-reads-at-least
kind: issue
title: DESIGN says a clear distance is more than the band, and also at least the band, where the kernel's comparison reads a distance at K·ε as clear
status: open
opened: 2026-12-22
priority: P3
cost: C
design: true
---

## Finding

From the review of PR 9814 (its MINOR 3). `docs/DESIGN.md` says where a
distance is clear of the band in two ways, and the kernel reads one.

**DESIGN, "more than":**
- `[verdicts]`: "A length up to ε reads as zero, one between ε and K·ε is
  indeterminate, and one above K·ε is definite."
- `[verdicts]`: "margins within K·ε escalate".
- `[topology.tiers]`: "Pieces of a solid's boundary that do not meet (no
  shared edge, vertex or recorded contact) are more than K·ε apart."
- `[topology.tiers]`: "Each part of either face's boundary that does not
  meet what they share (an edge with no vertex on it, a vertex off it) is
  more than the band from the other face."

**DESIGN, "at least":**
- `[verdicts]`: "At K ≤ 2, two pieces decided at least K·ε apart can both
  lie within ε of one point".

**The code, "at least".** A distance of exactly `K·ε` is definite:
- `crates/geom-core/src/predicate.rs`, `sign_within` at `f64`:
  `magnitude >= band.escalate`;
- `crates/geom-core/src/interval.rs`, at `Interval`:
  `lo >= band.escalate()`.

**Where it shows.** The thin slab of
`crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs` as built at
`h = 1`: its caps, and a long wall's far edge and a cap, stand the band
apart to the bit. The kernel reads the slab `Embedded` and the test pins
it. Read strictly, `[topology.tiers]` refuses it.

It is one point of measure zero, and nothing is unsound at it. What is
owed is one spelling: DESIGN's sentences made to say "at least", or the
comparison made strict. The first is Ev's.

## Merged from `the-bands-edge-reads-more-than-k-eps-in-one-clause-and-at-least-in-another` (2026-12-24, tracker clean-up)

A second place where the edge shows: the tight rim's witness stands at exactly K·ε. The `f64` door reads it as definite, and every certified enclosure of it straddles. Two designers (2026-12-13) would say the principle once: *a reading that cannot be told from the band's edge refuses as in band*.
