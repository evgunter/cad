---
id: a-banded-second-seam-edge-reads-the-shared-band-at-a-new-site
kind: issue
title: Confirm that the banded second seam edge (injective.rs Banded, side_on with distance) is the SELF_INTERSECTION_ON_SHARED concession DESIGN.md already ratifies, at a new site, and not a design fork
status: open
opened: 2026-12-10
priority: P3
---


Filed by EMBEDWALK for PR 8769 (EMBED is out of usage; the question
was open in that PR's body).

`crates/topo/src/injective.rs` `planes_through` offers the plane
through the first of two shared line edges whose direction
enclosures meet (`line_alike`), and lists the second edge `Banded`.
`sign_on` then reads a side on that edge (`Zero::Side`) or a corner
point at its end (`Zero::Point`) zero where `ψ`'s value over it, over
`|∇ψ|` (`side_on` with `distance`), is decided `Zero` at the band
(`SELF_INTERSECTION_ON_SHARED`), as the carrier arm reads a zero side.
A side that may run past its edges (`Zero::Past`, `Zero::Corner`) is
not read there.

The question: is this the band concession `docs/DESIGN.md` already
ratifies (the certified pair of cells, ~1052-1080: "a distance,
decided within ε where the proof concedes it beside what the cells
share"; the lower orders "zero on what is shared only to within the
stored data … bounded as one distance and decided within ε"), at a new
site, or a design fork? The PR 8769 review (Fable 5.2) reads it as
already ratified. The concession is relative to the carrier arm's: the
second edge may lie up to `zero` off the plane on either face's side,
so the faces may meet unread within up to `2·zero` over the sum of the
sines they leave the plane at, against the carrier arm's `zero`. The
module doc of `injective.rs` states this.

Pinned by `presentation_rows::a_banded_side_or_corner_is_signed_only_within_the_band`.
Closing this row needs EMBED's (or Ev's, if it is a fork) reading only.
