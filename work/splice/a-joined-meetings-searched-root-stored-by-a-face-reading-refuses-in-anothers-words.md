---
id: a-joined-meetings-searched-root-stored-by-a-face-reading-refuses-in-anothers-words
kind: issue
title: a joined meeting's searched root, read inside a face, is stored and refused in another refusal's words
status: closed
opened: 2026-12-17
closed: 2026-12-25
priority: P3
cost: E
pr: 10816
---


Filed by SPLICE lane I, 2026-12-17, from PR 9508's first reviewer (R1) in the delta review.

## The finding

`topo`'s face reading reads a span end's joined meeting (`OnSpan::Joined`) against the face's trim over its run (`crates/topo/src/boolean/face_reading.rs`, `joined_on_face`). Where the run's walk reads the trim crossing the run, the meeting is the root's at its own place inside the face: `Ok(Ok(false)) => Ok(JoinedRead::Inside(*place))` (face_reading.rs:794). It then goes through the `OnSpan::Inside` arms (face_reading.rs:276, then :315 / :328), which store the meeting's place with the storing door (`store(&m.place)`, `certify::admit_stored`).

The meeting's place is that of a root the end rule joined:
- **`Held::Located`** (PR 9508): a conic's root whose place its slack meter refused. `admit_stored` has no arm for it, so the store answers `StoreRefusal::Desync`, whose words are "a crossing's proposal stored against another span or surface" (`curve_face/store.rs`). That is not the cause: the root was never placed to the band, so there is no place to store.
- **`Held::Bisected`** (before PR 9508): a joined conic root's bracket. The store reads its sign change again, and a refusal there is worded as the stored check's, not as "a joined root read inside the face".

Either way the answer refuses, which is sound. But the face reading's refusal names a cause other than its own: an end's meeting whose run the trim crosses, its root's place unread to the band.

## What would close it

The face reading refuses a joined root it reads inside the face in its own words before it reaches the store (a `FaceCrossings` refusal naming the joined end and the run). Or the store gains an arm for `Held::Located` that says what it is.

## 2026-12-24: no joined root is stored (branch `splice/joined-run-boundary`)

`joined_on_face` and `JoinedRead` are gone, and the face reading stores no joined root: it reads the run from the end (`face_reading::on_the_run`), and splits only where that meets the face's boundary, at the boundary pass's parameter. So `Held::Located` no longer reaches the storing door from here.
