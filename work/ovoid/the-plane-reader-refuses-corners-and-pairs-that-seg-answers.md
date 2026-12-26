---
id: the-plane-reader-refuses-corners-and-pairs-that-seg-answers
kind: issue
title: The plane reader refuses corners and clear pairs that seg answers
status: open
opened: 2026-12-26
priority: P1
cost: H
---

Found by the seg differential (`crates/profile/tests/common/plane_differential.rs`,
`Difference::InstanceRefuses`), `seg` being `profile::seg`'s pair reader. The reach
fuzz, seed 1, ε 1e-9, `f64`. The predicate is the one that the reader left in its band.

| source | pairs | the reader refuses, `seg` answers | of those, `seg` finds nothing | `seg` finds one contact |
|---|---|---|---|---|
| `draw` | 37,673 | 2,787 | 140 | 1,123 |
| `rivals` | 29,366 | 720 | 1 | 382 |
| `joint` | 19,096 | 4,368 | 0 | 1,724 |

- **"Nothing" is a clear pair**: a profile of it validates today and would refuse. 133 of
  the 141 are left at `geom::CarrierRead::Gap` or `Clear`: the whole carriers are in the
  band of each other, and the segments may be nowhere near there.
- **At `joint` the one contact is the shared corner**, which the pair pass excuses. So 9%
  of the corners drawn there would refuse. 1,310 are left at `geom::CarrierRead::Gap`,
  413 at `geom_brep::MeetRead::Stretch` and 1 at `PairGap`.
- Where `seg` finds more, the profile refuses either way, for a different reason.

The draws are made to be near the band, so the shares are no measure of real sketches.
Whether each corner is sound was not judged: some are slivers
([`a-meeting-does-not-say-how-far-its-stretch-runs`](a-meeting-does-not-say-how-far-its-stretch-runs.md)).

P1: `profile-validation-reads-its-pairs-through-the-plane-instance` deletes `seg`'s
reader, and these profiles would stop validating with it.

**Owed:** a carrier reading left in the band is read again from the two segments, as
`seg` does, before the pair refuses.

**Closes when** the reader answers the clear pairs, and each corner that it still refuses
is one that ought to be, by a judge that is neither reader.
