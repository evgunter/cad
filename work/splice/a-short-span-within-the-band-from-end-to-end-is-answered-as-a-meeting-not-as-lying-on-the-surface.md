---
id: a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface
kind: issue
title: a short span within the zero band of the surface from end to end, both ends decided on, is answered as one end's or an inside meeting, not as lying on the surface
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: splice/span-lies
---


Filed by SPLICE's gap-end lane, 2026-12-23, from the review of PR 9793 (`splice/gap-end-escalates`).

## The finding

Take a unit circle crossing a sphere of radius 2 at slope 1e-2, ε 1e-12, its parameters measured from the crossing. `cross` answers:

- span `(0, 3e-11)`: `[End(Start)]`. The stop stands 0.30ε off, 3Kε along from the crossing.
- span `(−3e-11, 3e-11)`: `[Inside]`. Both ends stand 0.30ε off.

Each span lies within the zero band of the sphere from end to end. C5's end rule reads it so: a root joined to both ends by runs on the surface belongs to neither end, and stands where its chords put it. So the kernel's answers are the ratified rule's (PR 9733; PR 9793 makes `cross::owed_ends` and `conic_oracle::settled_outside` state that one rule). On main they are the same answers.

What the rule does not settle is whether such a span is a meeting at all. A span on the surface from end to end is what `Pose::Lies` says of a whole carrier. A short span within the band throughout is answered instead as one crossing, placed at an end or inside. A reader that walks the span sees one point where the surface holds a whole stretch.

## The question

When a span stands within the zero band from end to end, both ends decided on, should `cross` answer it as lying on the surface (a coincident stretch, the band's to call), as a meeting the rule places, or as a refusal? This is the end rule's ground (C5), so it is a design question for Ev, not a lane's choice. It is not the gap-end unit's: that unit owes an end in the gap, and both ends here are decided on.

## What would close it

A ruling on the shape of the answer, then `pose` or `cross` building it, with the two spans above as its rows.

## Two more spans of the same shape (2026-12-24)

The near-tangent-line lane's rows are this question on a line hugging a wall (`curve_face::line_run_rows::a_crossing_that_hugs_the_wall_to_both_ends_is_placed_by_its_chord`; the evidence is in `an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out`, "Evidence from the near-tangent-line lane"). Both ends are decided on and both runs from the crossing are on the wall:

- a line 11 ε inside a unit wall at a slope of 1e-4 to its axis, the span from just before the crossing to 0.9 ε off: `[Inside]`;
- a line 1 mm inside it at a slope of 0.2, the span from 3 ε before the crossing to 0.9 ε off: refused on `curve_pair_span_end_side`, the root's place by its chord lying in the band's gap.

Each is an answer or a typed refusal under C5 as ratified, so neither is silent. Whichever shape the ruling gives a span within the band from end to end, it gives these two as well.

## Weighed (2026-12-24)

P1, from P2: it is no longer rare. The build of `a-joined-runs-boundary-meeting-is-not-read-as-its-event` meets it wherever a boundary meeting stands past the root on the stretch that an end is on the surface by. Two designers weighed it and agree: the span lies in the surface.

**Ruled: yes** (Ev, PR 10825, 2026-12-24: "sounds good!"). The rule is C5's in `crates/geom-brep/README.md`, and what is owed is the build.

- **The answer exists for two pairs.** `Pose::Lies` is said of a span, not of a whole carrier as *The finding* has it: line × plane and circle × torus answer it for such spans at any angle. The other arms let a fact about the whole carrier exclude it.
- **Measured at ε 1e-9** (120 spans, a line and a circle on five kinds of surface, all certified within ε by `geom_brep::within_band`): the other pairs answer a crossing inside, an end's meeting or a refusal, by slope and by where the root stands. A circle on a cone with its root just past the span answers no meeting and no refusal, which is silent.
- **A prototype** (one question at the head of `pose`: both ends on, then `within_band`, then `Lies`) on the seam battery's 1,536 operations at ε 1e-9: right 236 → 326, wrong 0 → 0. 132 go from refused to right, 42 from right to refused, in readers of the new record: 15 `StaleContactDeclaration`, 20 `CarryRefused`, 7 `SlitRead::PassAfterLeaving`. The rim battery's 1,280 don't change.
- **The build** lands the pose and those readers together, with no right result lost. Where the certificate that the span is on the surface does not finish, or reads in the gap, the roots are read as today. It checks that every reader of `Pose::Lies` means the span (`splitting::classify`, `ring_path`, `census::point`, `boolean::{trace, slit, factored_crossing}`, `offset_derive`), and whether `within_band` and `carrier_distance::run_reading` certify one claim twice.
- **It starts after `a-joined-runs-boundary-meeting-is-not-read-as-its-event` lands** (PR 10816), which stops an end's stretch at its root until this is built. The code that reads past the root is on `splice/past-the-root`, with the batteries. At that head `the_corners_offer_executes` (red at 9e-12) and `an_unglued_pair_parallel_at_the_arm...` (red at 1e-9) fail where main passes, so this unit holds both.
- **The prototype and its logs** are on `analysis/design-fork/splice-short-span`. It is a probe and not the code to land.
- **Rows that pin today's answer and move:** `a_crossing_that_hugs_the_wall_to_both_ends_is_placed_by_its_chord`, `a_touch_beside_an_end_on_the_surface_is_the_ends`.
- **A touch is owed too** (the review of PR 10816, demonstrated). A circle within ε of a plane until past its touch, whose near arc crosses the face's boundary, answers no meeting (`reduce.rs`, `TouchOnFace(None) if planar`): 528 poses of its fuzz. It is main's own.
- **Past the root at `Interval`**, a boundary member that the pass leaves unread has to be read there, and widening the run is not enough (the same review, its first finding).

## Spec (2026-12-25)

**Letter M, dual** (sequential, by `memories/orchestration-model.md`): it changes what `pose` answers to every reader of a span, and a reader that takes a stretch for a point gives a wrong body without a refusal. Stacked on PR 10816, whose code is settled but for one reading in the census.

*What the build answers* is *Weighed*, above. It is done when:

- a span that is on the surface from end to end reads `Pose::Lies` on every pair whose certificate finishes, at the three ε;
- the readers of the new record build what the prototype turned from right to refused (15 `StaleContactDeclaration`, 20 `CarryRefused`, 7 `SlitRead::PassAfterLeaving`), and no operation that main builds is lost, on the seam and rim batteries and the bars;
- the seam operation that PR 10816 lost builds again;
- what exists only to stop an end's stretch at its root is gone (`past_the_run`, `to_the_root`, `RUN_HALVINGS`, and the second reading), and the two rows named above that go red past the root hold;
- the touch that is owed (`TouchOnFace(None) if planar`) is answered or refused, and not passed as no meeting.
