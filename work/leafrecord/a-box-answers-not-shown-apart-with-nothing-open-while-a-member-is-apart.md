---
id: a-box-answers-not-shown-apart-with-nothing-open-while-a-member-is-apart
kind: issue
title: A box of a face pair answers not shown apart with nothing left open, while a member of it is shown apart
status: open
opened: 2026-12-27
priority: P2
cost: E
---

Found by the review of PR 11902, not made by it: main does the same. At plain `Interval`, a
face pair's reading (`census::face_pair::faces_stand_apart`) answers "not shown apart" over a box
and leaves nothing open, while a member of the box is shown apart. In 37 member reads of
about 3,300 box pairs, and in 16 of them other members agreed with the box. It was not met
at `Sym`, in about 1,500 box pairs.

One of them: seed 4000054 of the review's hunt, a plane against a sphere, a box 1e-5 wide
(`probe/11902-review/hunt` on branch `review/a-face-pair-by-any-one-test`, 595d3a593c).

The likely cause, by reading and not by a run: `cover::constraint` drops an undecided
`NearestFoot` placement as superseded, so the box reads a looser floor under the pair than its
member does and nothing says so. A pair not shown apart is read on, so it costs a certificate
at most where that reading finds the pair clear too. What is not known is whether a reader takes
the answer for "they are not apart".

Done when the cause is run down, and the box either leaves the placement open or is shown to
lose nothing by dropping it.
