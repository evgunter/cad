---
id: a-covers-record-turns-on-which-means-decide-it
kind: issue
title: A contact cover's record turns on whether its one decision is reached, and on which of a touch's factors decides first
status: open
opened: 2026-12-24
priority: P3
---

`decide_cover` (`crates/geom-brep/src/contact.rs`) records a cover's pieces as
one decision, of their least crossing margin or their greatest touch, so no
comparison of values picks a piece (PR 10642). Two choices of what to record
are still made by what is decided at the run's own parameters:

- `take_all` records the first piece's decision where the one decision of all
  of them is not reached (a cone's arm that differs from piece to piece, a
  touch its ruling's factor decides).
- `take` records a touch by the first of its factors that decides it.

Two builds at different parameters can come out differently at either, and
then record different margins, which a `revalue` row reads as a laundering or
as a different decision. The verdict is not in question: each piece's own is
decided first. The first piece's margin is also not the tightest of the
cover's.

**No row is seen to take the fallback.** A print there stayed silent over the
17 slow `revalue` rows at the default ε; 1e-6 and the least ε were not run
with it. The choice of a touch's factor was not counted. The fallback's own
test is `contact::tests::a_touch_by_its_rulings_arm_is_on_the_log`.

**A direction.** Record the factors' decisions by one rule for the whole
cover, or have a record say which means decided it, so that a difference of
means is not read as a difference of margins.
