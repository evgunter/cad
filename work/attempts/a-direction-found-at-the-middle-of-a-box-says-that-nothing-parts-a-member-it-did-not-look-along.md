---
id: a-direction-found-at-the-middle-of-a-box-says-that-nothing-parts-a-member-it-did-not-look-along
kind: issue
title: A direction found at the middle of a box says that nothing parts two faces, where a member's own might
status: open
opened: 2026-12-28
priority: P3
cost: M
---


`separating::parted_between` (`crates/topo/src/separating.rs`) reads two faces along one
direction, found by an iteration on the middles of what the lane reads, and asked last,
where no direction fixed to the pair parts it. A gap along it is decided for every member of
the box, so a yes holds for all of them.

A no does not. Where the gap along that one direction is decided short at every member, the
attempt ends `AttemptEnd::Unread`, and `any_parts` records `SeparatingRead::Apart` as
`Negative`. A member far enough from the middle, read alone, finds a direction of its own,
which may part it, and then its record says `Positive`. It takes a box whose middle touches
or overlaps and one of whose members stands clear, along a way that no face of the pair looks.

Found by reading, and not met: no drive has shown it. No false certificate comes of it by
reading either. A pair not shown apart is read on or refused, by every caller of
`faces_stand_apart` and `faces_apart`.

`AttemptEnd::Unsettled` over a box is no cure as it stands: `any_parts` hands it on as a
reading that was refused, so a leaf that holds two copies that touch would never certify. What
would do is an upper bound, held in the lane's scalar, on the gap along any direction: two
points, one of each face, that no member moves farther apart than the band.
