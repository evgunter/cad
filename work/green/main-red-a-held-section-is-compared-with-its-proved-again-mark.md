---
id: main-red-a-held-section-is-compared-with-its-proved-again-mark
kind: issue
title: Main red: a test-build Boolean panics "a held value differs from the one derived again" on a section whose certificate the pin has proved again
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11105
priority: P1
cost: E
---

`topo::kept_reading::Kept::get` compares a held section with the one derived
again by their `Debug` text. The text holds a locus certificate's
`proved_again` (`crates/geom-brep/src/locus_certificate.rs:108`), the test
build's mark that the pin has proved it once: `OnceLock(())` on the held one,
`OnceLock(<uninit>)` on the fresh one. On the pose below that is the first
difference between the two texts, and their lengths differ by exactly its 6
characters, so no value differs. A production build has neither the mark nor
the comparison.

Reproduced on main `7f737785e`, default ε: the square loft of degree 3
through half-widths 0.7, 1.2, 1.17 and 1.0 at z = -1, -1/3, 1/3 and 1, less
the block above y = 1.17. It panics in `SectionTable::listed`
(`crates/topo/src/boolean/section_table.rs:367`). The same subtraction passes
on PR 10717's first parent.

By reading, not bisected: the mark came with `df89c1ca7` (it is on PR 10717's
first parent already), and this comparison with `beb1a32e1` (PR 10503).

**Owed.** The mark is left out of the certificate's `Debug`, and a row runs
this pose.

## Closed (PR 11105, 2026-12-25)

The mark's text is the same set and unset, held by
`a_certificates_text_does_not_hold_the_pins_mark`. The pose above builds; it
has no row of its own.

The slow rows that met the same panic are on
`main-red-a-held-value-differs-from-the-one-derived-again-in-three-slow-rows`,
which says which of them this mends.
