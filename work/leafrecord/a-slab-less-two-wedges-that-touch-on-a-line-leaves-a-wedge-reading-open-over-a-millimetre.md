---
id: a-slab-less-two-wedges-that-touch-on-a-line-leaves-a-wedge-reading-open-over-a-millimetre
kind: issue
title: A slab less two wedges that touch on a line in its top leaves LinkRead::Wedge open over a millimetre
status: open
opened: 2026-12-28
priority: P2
cost: M
---


Found beside PR 11973 (2026-12-28), ε 1e-9.

The slab is a prism over `x` in [-1, 5], `y` in [-0.5, 1], 6 high. The wedges are C, (2, 1), (1.5, 1.5), (1.5, 0.5), and
F, (2, 1), (2.5, 0.5), (2.5, 1), both over `z` in [1, 2] + `s`, and each is subtracted in turn. It is the document of
`a_crest_keeps_its_names_and_its_record_as_the_wedges_grow`, a row of `crates/editor-core/tests/`.

With PR 11973 nothing of the germs' order is left open. Over `s = 0 ± 1e-6` it closes, with the whole records of its
members. Over `± 1e-3` it leaves `topo::LinkRead::Wedge` open 16 times and nothing else. **Not traced**: which corner
asks it, and whether some member's reading is in the band there or the box alone is too wide.

`boxfinish/a-slab-less-two-wedges-that-touch-along-a-line-in-its-top-refuses-line-wedges` is of the same document, and
of a refusal, not of a reading left open.

## Done when

The document closes over `s = 0 ± 1e-3` with its members' whole records, or the row names the member at which the
reading is in the band.
