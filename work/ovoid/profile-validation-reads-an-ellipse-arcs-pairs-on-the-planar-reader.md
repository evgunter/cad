---
id: profile-validation-reads-an-ellipse-arcs-pairs-on-the-planar-reader
kind: unit
title: Profile validation reads line x ellipse, circle x ellipse and ellipse x ellipse pairs on the planar meeting reader
status: closed
opened: 2026-11-22
closed: 2026-12-26
priority: P0
cost: H
parent: an-ovoid-cannot-be-authored
branch: ovoid/ellipse-pairs
pr: 10614
---



Unit 4 of `an-ovoid-cannot-be-authored` (Ev, PR 7289): "Profile
validation: line×ellipse, circle×ellipse and ellipse×ellipse rows". It
is **wiring, not a reader**. Ev's planar-readings ruling of the same day
(PR 7290, merged) puts every planar carrier-pair reading in one
`geom-brep` reader, a plane instance of C5's co-surface arm
(`crates/geom-brep/README.md` C5), which profile's pair pass reads
through a new `geom-brep` dependency; that build is PROFILE's
`check-9-arm-5-is-a-second-copy-of-seg-planar-edge-pair-intersector`
(its "Weighed" section gives the order). The reader's table already
routes the three ellipse pairs (`geom_brep::curve_pair`'s `Method::Closed`
rows `Arm::LineConic`, `Arm::EllipseCircle`/`CircleEllipse`,
`Arm::EllipseEllipse`, read in `curve_pair/pose.rs` by `line_conic`
and `conic_conic` → `coplanar_ellipses`). So **the ellipse pair rows
are that build's reader's, and this unit writes none of its own**: it
connects the ellipse segment to the reader once profile reads it, and
pins the rows.

## What is true when it is done

- `seg::pair_contacts`'s typed refusal for a pair with an ellipse
  (left by `a-profile-segment-is-an-ellipse-arc`) is gone; the pair
  pass hands the pair to the reader, as it hands line and arc pairs
  once the planar build's "profile onto it" step lands.
- Rejection rows: a crossing, a tangent touch, an overlap on one
  carrier, near-concentric ellipse × circle, and clear pairs, for each
  of line × ellipse, circle × ellipse, ellipse × ellipse, at every
  lane scalar; a meeting carries its kind (the reader's
  `curve_pair::Meeting` kind, from the same build).
- Containment of one loop in another reads an ellipse arc through the
  planar build's ray driver.
- The lily-shaped meridian (a disc line, a neck cone, an ellipse belly,
  a pucker cone, a lip line, the axis close) validates.

## Check first

The designers of PR 7290 did not trace `curve_pair/pose.rs`'s line ×
conic level arm or `coplanar_ellipses`. And the ovoid's designers'
"quartic, certified closed form" for the ellipse pairs is not what the
table does: `coplanar_ellipses` sends the pair to the certified
subdivision on a level of degree two in the first's angle. Read both
arms against the three planar defects PR 7290's designers measured on
`meet` (an in-band carrier clearance escalating whatever the spans; a
tangent touch returned as an interior meeting; no kind on a meeting)
and check the planar build fixed them for conic arms too. If an
ellipse arm still has one, **stop and report** on PROFILE's log: the
fix is the reader's, not a profile-side row.

## Order

Parked on `a-profile-segment-is-an-ellipse-arc` and on the planar
build. It waits on the whole `check-9-arm-5` row only because that
build is not yet cut into units; **when it is, re-park this unit on
the unit that moves profile's pair pass onto the reader** (the build
order's seventh step). This is the critical path to every multi-segment
ellipse profile, so to the spheroid's mint (question in the cut PR:
whether to wait, or read `curve_pair::meet` early with its known
defects).

## Leaves for later

- The quartic sign ladder (`crates/geom-brep/src/quartic.rs`) stays
  where it is: profile reads it through `geom-brep`, so nothing moves
  down to `geom-core`.

## Rows and ground

- Closes the ellipse half of part 1. Changes no other row.
- Crosses CPAIR and ONECOPY (`curve_pair/pose.rs`) only if a check
  fails, and then it stops.
- Review: **single (FULL)**: the rows are the substance. Difficulty
  **M**.

- 2026-12-23 — Banded P0: lily wall 4 (`the-lily-bud-is-an-ovoid-and-wall-4-is-deleted`) went P0 on request in chat and waits on this, and a blocker takes the band of what waits on it.

- 2026-12-24 — From `a-profile-segment-is-an-ellipse-arc`, for whoever builds this:
  - The refusals to replace are `PairRefusal::EllipseUnbuilt` and `RayRefusal::EllipseUnbuilt` (`crates/profile/src/seg.rs`), which `validate` turns into `ProfileError::EllipsePairUnbuilt` and `ProfileError::EllipseContainmentUnbuilt`. The pair pass runs first, so no profile reaches the second today, and its row is an in-crate one.
  - An arc between two vertices that is within ε of a full turn refuses `NearFullArc` by the gap across its diameter (`Gate::ArcDiameterClearance`). An ellipse arc is not asked that: its slow end can hold a gap that its sweep reads as open. It cannot validate until its closing segment's pair is read, so the question is this unit's: ask it in the ellipse's metric beside the closing pair.

## Taken before the other pairs move (2026-12-24)

**This unit no longer waits for profile's lines and arcs to move onto the
planar reader.** `seg` has no reader for a pair that holds an ellipse, so
nothing there needs a differential for one, and PR 7290's order (delete
`seg`'s readers only after the differential agrees) is not touched. Only
such pairs go through `geom_brep::curve_pair::InOnePlane` (PR 10462).
Lines and arcs stay on `seg` until
`the-seg-differential-agrees-with-the-plane-instance` agrees.

What this unit therefore also does:

- **It gives `profile` its `geom-brep` dependency**, and measures what
  that costs `profile`'s build and its suite. The Layering row already
  says that `profile` reads through `geom-brep`'s curve-pair reading.
- **It lowers a classified segment to `geom_brep::curve_pair::SketchSpan`**
  in one function (`crates/profile/src/meeting.rs`, `span`), for all three
  kinds, with the stored vertices verbatim. The classified segment, and not
  the table's `Segment`, because an ellipse arc flat to the band is a line
  by then. The function is private to `profile`: the differential states
  its spans itself, so that it does not take its lines and arcs through
  the code that it checks. `SketchSpan` gains its ellipse arm.
- **It says in one place which reader a pair goes to**, by its kinds, and
  the README marks the two readers *Not yet*, linked to
  `profile-validation-reads-its-pairs-through-the-plane-instance`.
- **It maps the reader's answer to profile's**, for these pairs and for
  the unit that moves the rest: a meeting's place and kind to a contact's,
  an escalation to profile's escalation, and a meeting that the reader
  could not settle to a refusal of its own that is not a verdict on the
  profile. `Undecided` is no crossing and no touch.
- **Two neighbours that share a vertex say so** (`InOnePlane::sharing`), so
  a boxed vertex is not read against itself, and a joint is excused only
  where its meeting took in nothing else (`Meetings::took_in`).
- **Containment is left out.** A loop that lies inside a loop with an
  ellipse needs the ray driver
  (`work/cpair/both-planar-ray-walks-share-one-driver-beside-the-reader.md`),
  and goes on refusing by name. No meridian here has two loops.
- `NearFullArc` for an ellipse arc is answered here (the note above).

**First check**, before building: the lily's meridian and the bud's, as
tables, through the instance pair by pair, at `f64`, `Interval` and
`Sym<Interval>`, at ε 1e-6, 1e-9 and 1e-12. If a pair of an ordinary
drawing escalates or cannot be settled, stop and report it.

Review: **dual**, and the letter becomes **H**: it is the first code to
read a profile's validity off the new door, and its mapping of refusals is
the one that every later pair takes.
