---
id: a-quotients-rounding-reach-is-asked-by-hand-in-two-places-and-not-at-all-in-three
kind: issue
title: What rounding does to a quotient by a small turn is asked by hand in two places, and not asked in three
status: open
opened: 2027-01-02
priority: P3
cost: M
---


A quotient by the sine of a small turn moves what it places by rounding over
that sine. `crates/geom-core/README.md` ("Float rounding") says where that is
asked. Read on 2027-01-02, the askers each write it by hand:

- `geom-core`'s `RigidMotion::least_turn_minted`: `reach · chord < 2·arm`, the
  arm its caller's, both ends read, in band a refusal of its own
  (`LeastTurn::Conditioning`);
- `profile`'s `sugar::arc_fillet_trims`, for a fillet near a half turn:
  `reach · chord − 2·arm`, the arm the session box's, anything but positive
  drops the candidate (`Gate::FilletHalfTurn`).

And these form such a quotient and ask nothing about rounding:

- `profile`'s `run_to_coordinate`, a leg until a height
  (`a-long-flat-outlines-corner-stands-past-the-headroom-at-the-least-eps` says
  what that costs);
- `editor-core`'s `trace::ray_to`, a leg onto a traced face, through
  `kernel::ray_crossings_to`;
- `profile`'s `resolve_taken`, where two straight sides of a fillet meet. By
  inspection: no outline was drawn that it misplaces.

**What closes it**: one door that is given the sine, the arm and the reach, read
by the two that ask, and a word at each of the other three on why it does not.
