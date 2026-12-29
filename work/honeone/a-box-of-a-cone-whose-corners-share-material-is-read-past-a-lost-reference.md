---
id: a-box-of-a-cone-whose-corners-share-material-is-read-past-a-lost-reference
kind: issue
title: A box of a cone whose corners share more than the band can answer past a lost reference, over a member that reads another class
status: open
opened: 2026-12-29
priority: P2
cost: M
---

**Two boxes of 18,500 would have certified falsely**: the box answers with
nothing open, its witness agrees, and another member of it reads another class.
In 50 more a member reads another class and the witness does not agree with the
box, so those leaves part. Drawn on main at `15acb48aec`, 2026-12-29, over cones
of two corners that share material from 3 ε to half a metre deep: 87,757 boxes
answered, at ε 1e-9, 1e-6 and 1.37e-12, each against 25 members at `f64`. No
member refused. Drawn cones, not bodies.

**The cause, by reading.** `Cone::reads_with` tries one reference after another.
Over a box a reference can be lost on no margin
(`link::Unsettled::Unplaced`, `Slack`), and that leaves nothing on the record.
The next one answers. A member reads the lost one first, and where the corners
share material the two read different classes. That every reference of a cone
reads one class is the premise of
`work/honeone/a-cones-parity-reference-is-off-its-sectors-plane-by-the-tie.md`,
and corners that share more than the band allows break it.

With corners that stand apart, or share less than the band, no such box was
found, though only one in twenty of the clean boxes there was read against its
members.

**P1 if a body that passes the check at rest shows one.** Solids of a `⊔` may
share material by any depth, so a cone gathered of several vertices is where to
look. PR 10855's lane is on this for `vtxfac::cone_classes`, by asking whether
two references read one class.

The draw is `link/reference_draw.rs` on the branch
`attempts/a-reference-in-band-draw`, family 2.
