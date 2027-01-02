---
id: a-tap-that-stops-too-soon-or-too-deep-is-not-caught
kind: issue
title: Nothing says that a tapped hole is as deep as its thread was asked to be
status: closed
opened: 2027-01-02
priority: P2
cost: M
closed: 2027-01-02
pr: 12491
---

`pncad::thread` asserts that a shank's thread is as long as it was asked to
be: the die leaves a flat face where it stops, and its distance to the
shank's end is read. A tap through a hole leaves none, and the call cannot
know whether the hole is blind. So a tap that is moved along its axis and
still crosses the face that the hole opens in passes every assertion,
however deep it goes.

In a blind hole the tap's far end is a face of the cut body, and the same
distance would read it. What is missing is a way to say which of the two was
meant, or a reading of the height that a face spans, which would serve both.

`a_tap_off_its_place_fails_by_its_corners_or_its_far_end` (`crates/pncad/tests/all.rs`)
holds it: the far end is read off the tap where it was placed, which serves both.
