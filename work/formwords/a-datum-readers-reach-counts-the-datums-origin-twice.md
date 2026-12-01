---
id: a-datum-readers-reach-counts-the-datums-origin-twice
kind: issue
title: A placement, mirror, split or measure reading a datum levers its turn over the reader's reach about the space origin plus the datum's origin, then arm_of adds the datum's own pose distances again
status: open
opened: 2026-11-30
priority: P2
cost: E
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
