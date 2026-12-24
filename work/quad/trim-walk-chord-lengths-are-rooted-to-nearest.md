---
id: trim-walk-chord-lengths-are-rooted-to-nearest
kind: issue
title: The trim walk's chord lengths are f64 roots to nearest, read as a pad, a refusal threshold and a direction
status: open
opened: 2026-10-01
priority: P3
cost: M
---


## The finding

Found by `linalg/certification-gains-a-sqrt-door`'s sweep for roots
taken on bracket endpoints. That branch retired `props/quad/trimmed.rs`'s
`sqrt_enclosure` and `norm_lo` into `Certification::sqrt`. Four more
roots in the same file are `f64` Euclidean lengths of differences of
chord endpoints. Each is computed to nearest throughout: the
differences, the squares, the sum and the root.

- `lune_area`: `len`, the chord direction the block is projected on.
  If `len` is short of the true length, `(du, dv)` is longer than unit,
  and `along · across` overstates the area. That is the safe side. If
  `len` is long, the area is understated. The pad is this area times
  `ImagePiece::lune_winding`, up to half its control legs, so an understated box is
  understated that many times over; the relative error is the same few
  ulps.
- `ImagePiece::lune_winding` (which replaced `piece_monotone`): `len`,
  the same direction. Only the sign of each leg's advance along
  `(du, dv)` is read, and any direction the chord advances along serves
  the winding argument, so this site is not affected.
- The closing check in the trim-walk assembly (`TRIM_OPEN_WALK`):
  `d = √(gu² + gv²)`, refused when `d > slack + slack`. A `d` rounded
  below the true gap can pass a gap that is over the threshold by an
  ulp.
- The same assembly's `vertex_pad += chord_len * c.slack`: a pad, which
  is an upper bound. `chord_len`, the product and the sum all round to
  nearest.

Each error is a few ulps relative to a chord length. None of them
moves a classification on today's corpus as far as the sweep could
see. The question for the owner is which of these are structure, where
any direction is sound, and which are bounds. The bounds want the
interval spelling: `(Interval::point(b.0) - Interval::point(a.0)).sqr()
+ …`, then `.sqrt()`, read with `.mag()` for a pad and `.lo()` for a
floor.

## Re-homed from FLUX to FLUXTAIL (2026-10-10)

(FLUX orchestrator) FLUX measured 125.5 budget points against 30 and was cut on its priority seam: FLUX kept the curved closed-form arms. FLUXTAIL collects the curved arms' numeric honesty rows: rim levels, chord lengths, span folds and bounds that cancel, drop a refusal or depend on the frame, under FLUX's closed forms. The id and the body above are unchanged; the move may have set `priority`, `cost` or `status` in the header.

Moved from SPANFOLD to QUAD on 2026-11-20, by `git mv`, when SPANFOLD merged into QUAD: SPANFOLD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one QUAD carries.
