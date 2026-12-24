---
id: a-datum-readers-reach-counts-the-datums-origin-twice
kind: issue
title: A placement, mirror, split or measure reading a datum levers its turn over the reader's reach about the space origin plus the datum's origin, then arm_of adds the datum's own pose distances again
status: closed
opened: 2026-11-30
closed: 2026-12-01
priority: P2
cost: E
branch: formwords/datum-reader-reach
---


PR 7922, open point 3. A copy's fold, a mirror, a split and a measure hand a
datum's chart their reach about their space's origin, and `Pending::carries`
adds the distance from that origin to the datum's (`crates/editor-core/src/mate/value.rs`).
`DatumChart::decided` then forms its arm through `arm_of`, which adds the
datum's mate poses' own distances from the origin and its slides. The datum's
origin is therefore counted about twice. That overstates the arm by up to about
2·|origin|, so it refuses at least wherever the reader placed directly
would. A profile drawn on a datum frame measures its reach about the frame's
origin instead, and agrees with the same profile on the face's chart
(`datum_carriage::a_boss_on_a_flush_datum_agrees_with_the_same_boss_on_the_faces_chart`).
The fix is to hand each reader's reach measured about the datum's origin, as
the profile's is. It is conservative as it stands: no wrong answer, a
refusal band up to about twice as wide as it should be.

**Correction (7922 delta review).** "Conservative, no wrong answer" is false
as stated. Over-stating the arm is conservative only on the conditioning side
of the band (2·arm/R). On the pole side (Kε/arm), a larger arm *narrows* the
refusal band, and at witness tolerance that side dominates for arms under
about 0.16 m. A small copy, mirror, split or measure near the space's origin,
reading a datum whose origin is far, can therefore land where the same reader
placed directly would refuse. Profiles are not affected (their reach is
measured about the frame's origin). Raised to P2. The fix is to measure
`about` from the datum's origin for every reader, as profiles do.

**Closed (formwords/datum-reader-reach).** Every reader now hands
`Pending::carries` a reach measured about the datum's origin, which it
asks for by that origin (`mate/value.rs`): a copy's fold its reach about
where its motion puts its origin plus that origin's distance from the
datum's, and the read lines' (`eval/wire.rs` `fold_with`); a split, a
mirror and a measure their bodies' reach about the datum's origin
(`copy_reach` with its point) and their poses' distance from it
(`mate::solve::distance_from`); a profile its reach about its frame's origin carried to
the datum's, as before. `DatumChart::decided`'s `arm_of` then adds the
datum's own poses once, as a placement's fold adds its own.

The correction names only half the regime. For a split, a mirror or a
measure, a reader near the space's origin reading a far datum really is
about the datum's distance from the datum's origin, so the old sum
overstated its reach only by the reader's own size. Those readers were
overcounted when they stood near the datum: their reach about the
space's origin already held the datum's distance, the carriage added it
again, and `arm_of` a third time. A copy handed its whole fold arm
(`r + Σ|slides| + |on| + |to|`) rather than a reach, so it was
overcounted in both regimes. A copy mated on the datum's `x` near the
space's origin, slid back about the datum's distance `h`, also carried
about `2h` too many. On the pole side such a reader landed where the
same reader placed directly refuses.

Rows (all in `datum_carriage`; each red on main or under the mutation
that understates its term, green at `ε` 1e-6, 1e-9 and 1e-12):
`a_cube_on_a_datums_frame_agrees_with_the_same_cube_on_the_face` (parity
against the cube placed on the face) and
`a_mirror_split_draft_and_measure_near_a_datums_origin_are_levered_about_it`
drive the overstated reach on the pole side;
`a_cube_on_a_datums_far_slid_frame_is_levered_where_it_stands` and
`a_mirror_split_and_measure_far_from_a_datums_origin_are_levered_where_they_stand`
drive an understated one on the conditioning side.
