---
id: the-tour-die-corpus-is-not-yet-regenerated-for-the-sensed-mate
kind: issue
title: The tour die corpus was moved to the sensed mate by hand and is not yet regenerated
status: closed
opened: 2026-12-06
priority: P2
cost: E
closed: 2026-12-26
---


`crates/editor-core/tests/corpus/tour/die_composed_tour.pncad` is
written by `demos/tour`'s `die-corpus` command and checked byte-for-byte
by nightly ("the tour die corpus is regenerable byte-for-byte",
`.github/workflows/nightly.yml:411`). PR 8566 (a mate holds its sense)
moved a plane, axis or direction mate's `orient` under
`sensed: {sense, orient}` and changed the mint preimage of every
`Place` that holds one. It moved the checked-in file to that shape by
hand, so the file loads and the tests reading it pass, but whether it is
byte-for-byte what `die-corpus` now writes is unchecked: that nightly
step may go red until the file is regenerated.

PR 8566 could not regenerate it: main's `demos/tour` did not compile
(the teapot `ProfileVertexRef` move, fixed by PR 8578) while it was
open, and its lanes run no local cargo.

The fix: run `cd demos/tour && cargo run --release -- die-corpus
../../crates/editor-core/tests/corpus/tour/die_composed_tour.pncad` on
main and commit the result, checking that any diff is the mate shape
and the ids it moves, and nothing else; an empty diff closes this row.

Closed 2026-12-26: `die-corpus`, run from a release build of main at
`f314db0f3da`, writes the checked-in file byte for byte.
