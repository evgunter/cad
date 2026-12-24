---
id: the-vertex-pair-sector-pass-reads-a-bounds-side-on-the-band-beside-its-tie
kind: issue
title: pair_codes reads each bound's side of the other vertex's sector face on the band alone, about a partner its tie off the point
status: open
opened: 2026-11-02
priority: P3
cost: E
---

Found by `the-cone-sites-read-every-bounds-side-through-bound-read`'s sweep (§5: a side read on the band alone where the reading is about a point a tie off), the sibling of `vtxfac-partner-side-reads-a-partners-bounds-on-the-band-beside-its-tie` outside a cone.

`sectors::pair_codes` (the vertex-pair sector pass, `pair_search`, and recl's edge-sector germ, `resolve_edge_sector`'s `pair_codes(&a_sectors[a], &b_sectors[b], band)`) reads each sector's bounds against the other vertex's sector face through `sector_code` → `datum_code`, which is `bound_read` on `Reading::plain(band)`. Each bound departs from its own vertex, and the other vertex's face passes through that vertex's point, which stands off it by up to the pair's tie (within the zero band). As with `partner_side`, a bound decided off the face at first order past `K·zero` is not exposed; the exposure is a **descended** bound, tied at first order, whose parting is decided past `K·zero` on its own while the first-order residue and the offset beside it go uncounted.

Owed: read the pair's codes on `link::metric::Reading::tied` over the pair's offset (as `partner_side` now does, `vtxfac::tests::a_partners_descended_bound_is_read_over_its_offset`), or show the offset cannot reach a decided code; with its outcome diff, since these codes key Table I's records (the edge-sector site's own `flank_read` stays on the band, item 2 of `the-line-cone-reads-a-flanks-side-beside-the-one-bound-side-reading`'s `## Decided`, so a change here is a design question about whether the pair pass's codes are a cone site's).

Moved from ONEREAD to HONEONE on 2026-11-20, by `git mv`, when ONEREAD merged into HONEONE: ONEREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEONE carries.

- 2026-12-20 (SPLICE, `splice/drum-pins`, read on main `12dd46912b`) —
  **The premise above is stale since PR 8579.** `sectors::pair_codes`
  reads each bound through `bound_code` → `side_read` (a bound's
  departure where it has one, else `charged_read` against a carried
  face), no longer `sector_code` → `datum_code`. `datum_code`'s one
  non-test reader is `sector_code` in `fan::face_side_code`'s
  `StarFace::Tangent` arm, and `face_side_code`'s one caller is
  `side_read`'s `StarFace::Apex` arm, which never reaches it. What this
  row owes should be re-read against `side_read`; whether `datum_code`,
  `sector_code` and that arm still earn their place outside the tests
  is open.

- 2026-12-22 (from `a-gathered-cones-tie-is-charged-per-pair-and-a-reach-re-read-at-another-apex-widens`): the reading to use is `link::metric::Reading::apart` over the distance between the two vertices, once, as `partner_side` does; `tied` charges twice it and stands for the touch analysis alone. That distance is at most the band's `zero`, so no first-order side decided past `K·zero` turns over with nothing charged; the descended bound stays the exposure.

## Kept open (2026-12-24, tracker clean-up)

Only the question in the 2026-12-20 and 2026-12-22 notes is left: whether `side_read` in the pair pass should read at `link::metric::Reading::apart` over the vertices' distance, and whether `datum_code` and the `StarFace::Tangent` arm have a reader outside the tests.
