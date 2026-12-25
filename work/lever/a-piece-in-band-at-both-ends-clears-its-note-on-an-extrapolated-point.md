---
id: a-piece-in-band-at-both-ends-clears-its-note-on-an-extrapolated-point
kind: issue
title: rest::crosses clears a piece's in-band note on the extrapolated meet of two ends that are both in band
status: open
opened: 2026-12-11
priority: P2
cost: M
refs: [8333, 8972]
---


Found by the fix pass of the link's departure unit (PR 8333, the ruling on item 7). `link::rest::crosses` reads a piece `c0`–`c1` against another link's face: where the ends' sides are not decided apart it still draws the line through the two ends' offsets to the plane (`on_plane` on `2417cd6b9a`; `Picture::meet_to_clear` now) and clears its in-band note where that point is decidedly outside the face. What the clearing claims is that wherever the piece can meet the plane at all, it meets it outside the face. Where one end is decided that holds: the point lies within the in-band end's offset of it. Where **both** ends are in band the quotient `o₀/(o₀ − o₁)` divides two in-band offsets, the point can land anywhere on the line, and the claim is not covered.

A body at the reader, pinned as the base's reading (`link::rest::crosses_rows::a_piece_in_band_at_both_ends_clears_its_note_as_the_base_does`): the face is the quarter `x, y > 0` of `z = 0`, the piece runs from `(0.5, 0.5)` to `(0.4, 0.5)` at `1.3e-9` and `1.1e-9` above it (band `(1e-9, 1.5e-9)`), both ends over the face. The line meets the plane at `t = 6.5`, `(−0.15, 0.5, 0)`, outside the quarter, so the note is cleared and the piece is read as missing a face it lies within the band of. Both pictures read it so; the base does too (its `crosses` is the same code on points).

Wanted: decide what `crosses` claims where both ends are in band (keep the note, or clear it only on a placement every point within the band of the piece shares), with the row turned to that, and measure what it moves. Not changed in PR 8333, whose aim is to refuse nothing the base decided.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).

## Merged from `the-crossing-note-clears-on-a-stretch-that-misses-the-face` (2026-12-24)

**The form to measure and, if it holds, build** (PR 8972's re-weighing,
`analysis/design-fork/what-a-drawn-direction-is-levered-at`): clear the
note only where the whole stretch of the piece on which the plane can be
met decidedly misses the face. The stretch is the one `Cone::crossing`
builds, from the in-band end to `between(end, other, w/(w + |o_other|))`
with `w` the width the side refused at, tested by `Sector::misses`. No
extrapolated direction is made, and `Dir::meet` refuses everywhere.

PR 8333 keeps the base's reading through one named clearing door (ruled
2026-12-11), because refusing the point outright moved 43 of 3,812
battery bodies and two suite rows from Rest to refused. **Owed:** run
the form over those 43 bodies and two rows. Any it does not hold was
decided by the base on noise; it is listed with both ends' offsets and
reported to Ev before the change lands (Ev's condition on PR 7140).
