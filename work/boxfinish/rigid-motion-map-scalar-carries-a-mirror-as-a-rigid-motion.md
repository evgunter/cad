---
id: rigid-motion-map-scalar-carries-a-mirror-as-a-rigid-motion
kind: issue
title: RigidMotion::map_scalar carries each axis through any closure, so a point inversion or a NaN frame is typed as a rigid motion
status: closed
opened: 2026-11-28
priority: P2
cost: M
closed: 2026-12-13
---


Found by PR 7723's review (`boxfinish/review-gather-carries-r1` at
`eeae92770b`, `review_gather_carries_r1.rs`'s
`a_point_inversion_typed_as_a_rigid_motion_reaches_the_gather`), and
confirmed by the gather-carries fix pass.

`geom_core::RigidMotion::map_scalar` (`crates/geom-core/src/linalg/rigid_motion.rs`)
is public and, between two scalars of one witness kind, carries the
origin and each of the three axes `u`, `v`, `w` through the caller's
closure (`UnitVec3::by_construction(d.get().map(&f))`), with no check
that the image is a rotation. So
`RigidMotion::<f64>::identity().map_scalar(|x| -x)` is the point
inversion, an improper map (determinant -1), typed as a rigid motion;
and `map_scalar(|x| x * f64::NAN)` is a frame of NaNs. Every door that
takes a `RigidMotion` as "an isometry by type" (`FinishedBody::moved`,
`topo::Assembled::graft_finished`, the `⊔`) accepts them.

Which reviewer was right: the one who read the type as closed to a
mirror (private fields, `w` a cross product at the mints) read the
mints correctly; `map_scalar` is not a mint and carries `w` as given,
so the type is not closed. Measured: the gather carries the inversion's
image finished (it is finite, so the session box passes), where the
derived finish of the same aggregate refuses `PoisonedSurfaceDatum` on
every moved face (measured at `4206b45f39`). The NaN frame no longer
reaches a finished body: on main since the box-region rework the session
box refuses a moved image whose points are no finite number (row
`a_move_refuses_an_image_whose_reach_is_not_a_number`, PR 7723). The
inversion still does.

What would close it: `map_scalar` between scalars of one kind restricted
to the conversions its doc names (a lift that keeps each value), or
returning the image only through a mint that reads it as a rotation.
Its callers are the lane conversions; whether any needs an arbitrary
closure is not measured. (gather-carries lane)

- 2026-12-06: measured on `boxfinish/gather-carries` after its third fix
  pass. A `⊔` gate that carries its arrivals' verdicts
  (`Assembled::graft_finished`) was handed `map_scalar(|x| -x)` of the
  identity as an arrival's motion. Before the fix the graft carried: the
  gate finished the inverted image with the arrival's tier-3 facts
  unswapped, where a finish of the same image refuses
  `PoisonedSurfaceDatum` (each moved plane's normal and u-reference). So
  the carry turned a refusal into a wrong record. Fixed there: the carry
  reads the motion's handedness off its frame's brackets
  (`(u × v) · w`, clearly positive; `finish::reads_proper`), and where it
  does not read proper the carry ends and the gate derives, refusing as
  main does. Row:
  `a_gather_carries_its_finished_members_verdicts::a_gather_through_an_inversion_derives_and_refuses_its_image`.
  This row's root (`map_scalar` not closed to a mirror) is unchanged.
  (gather-carries lane)
- 2026-12-12: the guard and what it costs. The `⊔` gate's carry exists
  beside this door only because of it: an arrival grafted at a
  `RigidMotion` that `map_scalar` made improper (a point inversion, or a
  box of them) would otherwise be carried with its ties' sides unswapped.
  The guard (`finish::reads_proper`, PR 7723) certifies the sign of the
  frame's `(u × v) · w`: its enclosure's low end above zero, so no member
  of the box is a reflection, whatever its scale. A frame `map_scalar`
  scaled uniformly passes it (the sign is all it reads).
  - It costs a minted box of rotations whose enclosure reaches zero: that
    arrival is not carried, and the gate derives it. Measured at plain
    `Interval` (and identical at `Sym<Interval>`):
    - a z-turn of ±0.6 rad reads `[0.299, 1.549]` and carries;
    - a turn over `[0.2, 1.0]` rad reads `[0.186, 2.402]` and carries;
    - a ±0.8 rad turn reads `[-0.038, 1.974]` and does not;
    - four joints of ±0.3 rad about two axes read `[-0.579, 2.772]` and
      do not.
  - Counted over the suites with a temporary counter in `Assembled::keep`
    (every arrival with a verdict grafted at a motion):
    - `topo` and `editor-core` whole: 2,697 guard reads, 2 ended, both the
      improper frames of PR 7723's own rows (the inversion and the box of
      reflections). No minted carry is lost there.
    - `sweep` whole (its slow set included, rows capped at 300 s): no
      guard read; no row there grafts a finished arrival at a motion.
    - `demos/tour`'s suite, 68 of its 115 rows (stopped in the teapot rows
      after 70 minutes; the whole-tour row at the default ε among those
      that ran): 196 guard reads, all at `f64` and `Sym<f64>`, none ended.
      None at a box lane: the tour's chain is of sweeps, whose leaves are
      not carried while the box-scalar switch lives.
    - By lane, over everything above: `f64` 2,671 reads (1 ended, the
      inversion row), `Interval` 72 (1 ended, the box-of-reflections row),
      `Sym<f64>` 32, `Sym<Interval>` 110; no minted carry lost.
  - It goes when this door cannot mirror. Main has a sealed lift
    (`geom_core::lift::Lift`: `Embed`, `Certified`, `Bracket`; a closure
    is no lift, by a `compile_fail` doctest), but `RigidMotion::map_scalar`
    still takes a closure. `RigidMotion` crossing scalars by a sealed lift
    alone would close it: each lift keeps each entry's value (a point
    embedded, or a value's own enclosure), so a proper frame's image
    encloses that frame, no lift negates or scales one, and the guard
    could be deleted with the type then holding the fact. Its callers
    that need anything but a lift are not measured.
  (gather-carries lane)
- 2026-12-13: closed by `boxfinish/two-doors` (PR 9104). `RigidMotion::map_scalar` is gone. A motion now crosses between scalars only by its record map's walk, which is sealed: the projection, which reads a dual's value channel, and the inclusion, which encloses an `f64` frame's polar factor at `Interval`. Neither negates or scales an entry, so no shipped door types a mirror or a NaN frame as a `RigidMotion`. The walk's body is `geom_core`-private (`walk_by`). Its other caller is `squared_as_stated`, which reads a frame minted at `f64` into the scalar (owed to `f64-data-left-lifted-when-the-built-at-t-unit-closed`).
  - The guard goes with the door: `finish::reads_proper` and the `⊔` carry's handedness condition are deleted.
  - The guard's rows: `a_gather_through_an_inversion_derives_and_refuses_its_image` and `a_gather_through_a_box_of_reflections_is_not_carried` are deleted. Each built its improper frame by negating every entry through the door, which a shipped build no longer has. A test build's `RigidMotion::fixture_at` can still build one, so a row could still make one, but it would be testing a frame no door makes.
  - `a_gather_under_a_wide_box_of_turns_still_carries` now also carries the ±0.8 rad turn and the four joints of ±0.3 rad, the two the guard used to lose. The guard's cost recorded above is gone.
- 2026-12-19: a correction to the closing note, found by PR 9104's review of `48c54bb062`.
  - "No shipped door types a mirror or a NaN frame as a `RigidMotion`" was false as written. The mirror half held. The NaN half did not: the named reads (`geom_core::scalar_map::Reads`) were then implemented for every record with a map. So `lower_ends`, `bracket_middles`, `point_values` and `certified_points` of a frame or direction at `Interval` walked it across witness kinds into `f64`. That fails a debug assertion and answers a frame of NaNs in a release build (`unit_vec.rs`'s and `rigid_motion.rs`'s walks). `certified_points_whole` even answered `Some` of it.
  - `finish::reads_proper`'s not-a-number half was deleted on the strength of that sentence.
  - The PR's fix pass closes it by type.
    - The reads are opt-in per record, and the `f64` shadows also ask for `HoldsNoDirection`, which no record holding a direction or a frame has. A shadow read of one does not compile (`compile_fail` pins in `geom_core::scalar_map` and `geom`'s `scalar_lift`).
    - The one read such a record has into `f64` is `lower_ends_at_a_point` / `certified_points_at_a_point`. It answers `None` at an enclosure, so the walk's poison arm has no shipped caller.
  - A NaN frame minted from NaN numbers is still a `RigidMotion`, as it was before the guard. The session box refuses a moved image whose points are no finite number (above, PR 7723), so it does not reach a finished body.
