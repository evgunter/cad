---
id: the-axial-doors-support-decision-reads-a-covers-extent-as-exact
kind: issue
title: The axial door's meeting-line support decision reads a cover's extent as exact, and escalates where a torus window is widened by the band
status: closed
opened: 2026-12-06
closed: 2026-12-06
priority: P1
---



## Finding

Found by PR 8186's fix pass on merging main; it holds that PR red.

`crates/topo/src/offset_axial.rs` `axial_frame` builds the scope's
region as the hull of its faces' covers
(`crate::cover::face_cover(body, face, band)`,
`cover::hull_of_covers`), and the meeting-line stage decides
`"offset_axial_meeting_line_support"` on
`Margin::of(cover.support(m0 * out) - c0 * out)` at the run's band,
reading `Zero | Negative` as "this plane supports the operand". A cover
is a superset of its face, so its support is an upper bound of the
face's; the decision reads it as the face's own. The comment in
`axial_frame` says as much: "Every margin the region levers is EXACTLY
zero or far from the band on every body of revolution this workspace
builds".

A torus face's cover is its tube met with its chart window, and PR 8186
widens that window by the band's zero width where main widens it by the
envelopes its rows measured (DL5.3: a construction takes the bound the
check decides against). The window's ends move out by `π·ε/ρ` and a
box side by a few ε (5.4 ε on the R = 2, r = 0.5 wall, measured), so the
support margin of a cap plane on a body with a torus face is a few ε
above zero: inside the band's indeterminate zone, and the door refuses.

**The failing case.** `mesh` `trimmed::tests::a_cone_faces_window_reads_its_widest_edge`,
whose fixture hollows a revolved vessel with an arc in its profile
(`topo::shell`): `Face { error: Escalated { source: Indeterminate {
margin: 5.009566983460445e-9, band: (1e-9, 1e-8), predicate:
"offset_axial_meeting_line_support" } } }`. Green on main `ff12c6550c`
(probe 47682904489), red on PR 8186's head `7d402a687e` (probe
47682915299, and the CI run's `mesh budget` job). The same refusal,
on the same hollowed vessel, reds `mesh::all`
`lift_probes::the_spiric_bounded_torus_walls_outer_loop_is_a_simple_polygon`
(CI run 47683737698). The decision landed on
main in `75ebfca0fb`, after the PR's review froze, which is why the
review's runs did not meet it.

The two changes are each sound alone. Together they are a refusal of a
valid shell, never a wrong answer: a wider cover makes the support
decision indeterminate, not `Negative`.

## What would close it

One of, and it is a design choice between two units:

- The support decision reads something exact for the face (its
  boundary's vertices and its carrier's own extreme along the normal),
  not a pruning cover.
- The decision allows for the cover's slack: its margin carries the
  hull's own allowance, which the cover would have to state.
- The cover's torus window stays tight under a bound a construction may
  read. DL5.3 says the band is that bound, so this one re-opens the rule
  PR 8186 enforces.

## Closed by PR 8186 (2026-12-06)

The first option. `offset_axial::supports_scope` decides the support on
the greatest of the scope's faces' `cover::face_support_along`, an
upper bound on each face's extent along the plane's normal. The bound
is each face's boundary (its edges' carriers over their own spans,
hulled with their ends), raised to its carrier's crest (a sphere's
pole, a torus's outer extreme, a cone's apex; none on a plane or a
cylinder) unless `contain::curved_face_placement` places that crest
definitely `Out` of the face.

These prove nothing, and the plane reads as no support, so the line is
read and the door refuses typed where it crosses a wall:
- a face with no outline;
- a crest not read (a spindle, a spline, a torus along its own axis);
- a margin in the indeterminate zone.

The support is read lazily, for the pairs whose cut asks. Its
escalation stays on the log only where that pair then refuses or
escalates. The region's cover is read only as the bound from above of
the scope's reach (`ScopeRegion::reach_from`).
Pins:
- `topo` `cover::face_support_rows`: each crest arm (torus, sphere,
  cone) and a face with no outline, which reads no support.
- `offset_axial::support_rows`: on a sphere cap, the crest decides
  which planes support it; an indeterminate margin and an unread face
  each read "not proven".

PR 8525's elbow rows pin that the door does not escalate here. They do
not pin the decision: with the old cover's value and the new mapping
they stay green, because an elbow has two caps and no third plane to
read a support. A `sweep` row shelling the sectioned vessel was
dropped. On that body the cover's margin is 3.46e-8, decided
`Positive`, so the decision is reached and reads "not supporting"
under either reading, and the row tells them apart nowhere. No fixture
has three axis-parallel planes and a curved face, so the skip on a
curved scope is pinned at unit level only (filed as a dated section of
`work/shell/offset-doors-read-no-global-topology-change-beyond-the-axial-caps-meeting-line.md`).
