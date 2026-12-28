---
id: a-torus-class-is-bounded-over-both-whole-tori-not-the-moving-faces-region
kind: issue
title: A torus class is bounded over both whole tori, not over the moving face's region: a face under 2 eps off is refused at 2e-8
status: open
opened: 2026-12-11
priority: P2
cost: M
---

Found by ONEROUND on 2026-12-05 (PR 8330, since retired) and measured on `origin/main` at `c87e3da600` on 2026-12-11.

## The defect

`[topo.one-record.token]` bounds the description reading of two tori by "the bound that holds at every point of both, whatever their axes" (`geom_brep::carrier_eq::displacement_over`, through `one_record::worst_cell`). It is a bound over both whole surfaces, not over the region the moving face covers. A candidate record is ruled out definitely on points the moving face never reaches, so a class that holds over the face refuses `ClassUnheld` as definite, and its lever (tighten eps, or move the geometry) does not name what is wrong.

## The body

- **The candidate:** a tube of the donut profile (R = 2, r = 0.5) about the sketch y axis, revolved a quarter turn.
- **The moving face's body:** the same profile revolved 0.1 rad and turned 10 eps rad about the world x axis.
- A point of the ring at angle phi moves 10 eps * R * sin(phi): under 2 eps over the moving face, 20 eps at the quarter turn.
- **Main's class reading** of the short tube's torus face against the candidate's record (`one_record::mint_across`, the candidate listed first): `ClassUnheld { cell: Face(..), reading: Definite(2.0e-8) }`, for both torus faces of the short tube.
- The probe is on `oneround/one-record-on-main-probes`.

Pinned by `a_torus_class_is_read_over_both_tori::a_short_torus_face_within_eps_is_refused_past_the_band` (sweep), through the test door `topo::test_support::class_reading` (minimal, added for it). The pin names this row and goes red when the reading changes. Its moving face is revolved 0.03 rad, so that the face is under ε off and every measured cell of it holds: at 0.1 rad a measured cell stands about 2 eps off, in band, and is named before the bound.

**The bound is not an answer that the face is off.** Past the band it reads undecided (`ClassReading::Bounded`, whose margin runs from zero to `2.0e-8`), and the text says that the face is not shown to stand on the record. The class still refuses, on the same bound.

## Fix

Bound two tori over the ball holding the moving face, as the cylinder and cone arms read at the face's reach. Then the pin's body reads Zero over the face, and the pin moves.

## Read 2026-12-26 (nothing run)

Still so, and the ball is already at the door: `displacement_over`
(`crates/geom-brep/src/carrier_eq.rs`) takes `reach: ExtentBall<T>` and
passes it to every other arm through `reading`; the torus arm alone drops it
and returns `TorusDisplacement::of(..).upper`. So the caller's signature
need not change. The missing piece is a bound of two tori over a ball,
beside `TorusDisplacement`.
