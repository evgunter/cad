---
id: a-side-of-a-faces-loop-is-no-line-for-a-revolve
kind: issue
title: A straight side of a face's loop cannot be a revolve's line, and its corner cannot be a loft strut's end
status: open
opened: 2026-12-26
priority: P2
cost: M
---

What FACELOOP's U2
(`a-profile-on-a-face-holds-that-faces-outline-or-a-hole`) leaves out, on
its designers' advice.

A revolve can turn about a straight piece that the profile drew
(`Pose2Def::Along`, `crates/editor-core/src/pose2.rs`), and a loft's strut
can end at a drawn corner. Both name a `DrawnPiece { step, role, member }`,
which cannot say a side of a face's loop. So to revolve a face about one of
its own sides, the side's place has to be typed as numbers, which is what a
face's loop is there to avoid.

SELFREF's reads of a piece's centre, start and heading want the same change,
so make it once, with SELFREF. Whether a side is straight is known only with
the body: without one the answer is "read at evaluation", and an arc is
refused there.

The viewer says so where it is met: **Revolve…** on a profile that holds a
face's loop draws each side of that loop as no axis, with the reason
(`Candidate::OfFace`, `crates/viewer/src/axispick.rs`), and offers the lines that
steps drew and the profile's own axes. This row takes that refusal out.
