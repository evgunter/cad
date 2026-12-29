---
id: two-band-rows-came-red-with-the-made-cells-blend
kind: issue
title: Two rows of what a band adds came red at ε 1e-6 with PR 11151: a leaning piece escalates, a wall a hair off reads Clear
status: closed
opened: 2026-12-28
priority: P2
closed: 2026-12-29
---

Two rows of `sweep::all what_a_band_adds_is_read_whole` are red at ε 1e-6 on
the merge that added them, **BYPIECE's PR 11151** (`9143c6a0ed1`,
`bypiece/made-cells-blend`), run alone (GREEN, lane A, round 13), and on main
`8f146354bcb`. So neither has been green on main at 1e-6; the 12-27 nightly
was their first.

- `a_leaning_piece_beside_a_fill_is_said_as_its_points_say`: "the two meet:
  Escalated(.. PierceCurvature .., margin 1.719e-6 ..)", where the row reads
  the overlap from the points.
- `a_wall_a_hair_off_a_strip_overlaps_nothing`: at round false, −1 × 1e-6,
  `Clear` where `Overlap` is pinned.

At the default ε and the least both pass. GREEN pins both at that stop
(`work/green/main-red-seventeen-nightly-rows-no-row-holds-at-654cfd53fa.md`).

**Done when** each row holds at 1e-6, or what it pins there is re-stated with
the reason, and the pins come out.

**Band.** P2: rows of the suite at one ε; the second's wrong side would be a
silent overlap, so it is worth the look before it is re-pinned.

## Settled (2026-12-29)

Both are the rows' own, and no overlap went unsaid.

- **The hair-off wall was in by the zero width.** Its gaps were fixed
  numbers, `1e-6` and `3e-8` among them, so at ε 1e-6 the slab rests on the
  strip and `Clear` is right. The gaps are multiples of ε now, one within it,
  and at each the row holds the blend to what the filled L and the slab say
  when they are assembled.
- **The leaning piece's stop was in its oracle**, the Boolean that measures
  what the piece shares with the filled host and with the bare one. Where that
  escalates, a lattice of the fill's box 64 a side decides: the piece has to
  hold a point of the fill for certain.

The suite passes at the default ε, 1e-6 and 1.37e-12, and the pins are out.
