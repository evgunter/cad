---
id: a-box-of-a-cone-whose-corners-share-material-is-read-past-a-lost-reference
kind: issue
title: A box of a cone whose corners share more than the band can answer past a lost reference, over a member that reads another class
status: open
opened: 2026-12-29
priority: P2
cost: M
---

**On main at `15acb48aec` (2026-12-29), before PR 12205, 2 boxes of 18,500 would
have certified falsely**: the box answers with nothing open, its witness agrees,
and another member of it reads another class. Drawn over cones of two corners
that share material from 3 ε to half a metre deep, at ε 1e-9, 1e-6 and 1.37e-12,
each box against 25 members at `f64`. No member refused. Drawn cones, not bodies.

**The cause.** `Cone::reads_with` tries one reference after another. A reference
whose place on an arc has no extent over the box, and has one at a member
(`link::Unsettled::Spread`), was lost with nothing on the record, and the next
one answered. A member reads the lost one first, and where the corners share
material the two read different classes. That every reference of a cone reads one
class is the premise of
`work/honeone/a-cones-parity-reference-is-off-its-sectors-plane-by-the-tie.md`,
and corners that share more than the band allows break it.

**PR 12205 names such a loss (`link::REFERENCES_PASSED`), and the leaf is split.**
The other refusals on no margin (`Unplaced`, `Slack`) are decided for every
member, by argument. *Not yet*: a draw as large as the first, on that code. The
smaller ones on `attempts/a-reference-in-band` find none, and would seldom have met
this at the old rate. One that finds none closes this row.

With corners that stand apart, or share less than the band, no such box was
found, though only one in twenty of the clean boxes there was read against its
members.

**P1 if a body that passes the check at rest shows one.** Solids of a `⊔` may
share material by any depth, so a cone gathered of several vertices is where to
look. PR 10855's lane is on this for `vtxfac::cone_classes`, by asking whether
two references read one class.

The draw is `link/reference_draw.rs` on the branch
`attempts/a-reference-in-band-draw`, family 2.
