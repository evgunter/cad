---
id: a-box-of-spans-that-start-on-the-plane-leaves-twelve-members-open-at-one-seed
kind: issue
title: geom-brep's boxed-span row leaves 12 cases open at one fuzz seed, more than it allows
status: closed
opened: 2026-12-26
closed: 2026-12-30
---

`crates/geom-brep/src/curve_face/composite/member_rows.rs:285`
(`a_box_of_spans_that_start_on_the_plane_answers_as_every_member`) panics at
`:328`, `12 open, Tally { answered: 16, open: 12, wrong: 0, … }`, with
`CAD_FUZZ_SEED=0x25598b2cb99b38c4 CAD_FUZZ_EFFORT=1` at the default ε. The
row holds the tally to `hold(2 * cases, 1)`, which that seed's draw misses.
No answer is wrong.

Seen by READREACH's selections-arm lane at 27dc79aba0, and the same with
that lane's change switched off; seen at 20f46413c7 before it. Not shown
on main. Whether the readers should decide more of these spans, or the row
allow for a draw this open, is not looked into. The composite's readers are
under `crates/geom-brep/src/curve_face/`.

## Closed

PR 12221: how many boxes answer clean depends on the draw, so the row goes on
drawing past its nine cases until it has the count it asks for, up to four
times as many. Whether more of these spans could be decided was not looked
into. No answer was wrong.
