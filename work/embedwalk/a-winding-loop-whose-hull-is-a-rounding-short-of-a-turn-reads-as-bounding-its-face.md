---
id: a-winding-loop-whose-hull-is-a-rounding-short-of-a-turn-reads-as-bounding-its-face
kind: issue
title: face_extent tells a loop that winds by its hull spanning a turn, so a winding loop whose hull is stored a rounding short of one is read as bounding its face
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## Finding

Read off the code by `embedgate/torus-extent`, with no body known to reach
it. It is on main before that branch, which does not change it.

`injective::face_extent` takes the outer loop's hull as the face's bound on
every axis unless `wraps` says it spans a whole turn of a periodic one. A loop
that winds spans one by definition, and `whole_turn` allows for an end stored
as the other end a turn on. A row whose two ends are computed apart need not
be stored so: a projected section round a cylinder may end an ulp short of a
turn from where it starts. Its hull then does not wrap, and a seamless band's
outer loop, one rim, is read as holding the whole band: a cell on the band
past that rim is `Sheets::Missed`, so the pair is certified there unread.

`Boundary::closes` holds the winding as an integer and is asked only after the
wrap.

## What a fix needs

Ask the winding first. It cannot simply stand in for the wrap: whether a loop
that winds through a pole or an apex, its run there in no row, may have a hull
under a turn that does bound its face is to be settled first. Build the short
row before the fix, to see whether any producer stores one.
