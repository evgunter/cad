---
id: surface-pair-sections-are-classified-by-tables-beside-route
kind: issue
title: Surface-pair sections are classified by five tables beside intersect::route, which only replace_face consults
status: open
opened: 2026-10-14
priority: P1
cost: H
---

Found by the pair-table audit (`fuse/every-pair-question-has-one-total-table`, #5078). The rule it tests is D3's "One reading per question" (`docs/DESIGN.md`, D3): every decision about carriers is a reading (of one carrier against a point, of a carrier pair's pose, or of a pair outcome that takes the pose); each reading is one exhaustive match with one method per arm and no fallback, and every consumer reads it. C5 (`crates/geom-brep/README.md`) is that rule's instance for surface and curve pairs.

## What

`intersect::route` (`crates/geom-brep/src/intersect.rs:189`) is the one exhaustive
`(SurfaceKind, SurfaceKind)` table C5 names. In the tree, only `replace_face`
consults it (`crates/topo/src/replace_face.rs`, ~l.2130, 2574, 2924). Five other places answer
"what is the section of these two carriers" with their own tables, and each ends in a wildcard:

- `section_cert::classify` (`crates/topo/src/boolean/section_cert.rs:629`):
  - torus and cone sub-tables plus cylinder, sphere and Nurbs×plane arms, with its own predicates;
  - `_ => Section::Intractable`;
  - it serves pairs `route` marks unimplemented (cone×cone, cone×sphere, cone×torus,
    sphere×torus, torus×torus, cylinder×torus).
- `join::kind_arm` (`crates/topo/src/boolean/join.rs:273`) and `pair_section_frame_at` (`:2813`), with `frame_extent` beside them:
  - a second kind table;
  - `_ => KindArm::None`, which `bool_connect` (`:957`) reads as "try the face-pair arm, else the edge-plane lane" (a runtime fallback);
  - a cylinder pair with skew axes drops through at runtime.
- `offset_derive::section_closed` (`crates/topo/src/offset_derive.rs:518`):
  - plane×{plane by its own `plane_plane`, cylinder, cone, sphere, torus} and cone×cylinder;
  - `_ => Unsupported`.
- `chord_join::section_case` (`crates/topo/src/chord_join.rs:1275`): plane×{cylinder, cone, sphere, torus}, `_` refused typed.
  Its narrowing is documented.
- `offset_axial`'s meridian `Profile` solve: `crates/topo/src/offset_axial.rs` header says
  "It does not route through the C5 table". It re-solves coaxial pairs, and calls `plane_torus_section` by name as a wildcard arm (~l.2117).

Parallel cylinders of unequal radius showed the cost: `route_pose` refused them, while
`join` (`parallel_radical_plane`), `section_cert::cylinder_cylinder` and `locus::cylinders_locus` each served them.
Since SECTARMS's PRs 6139 and 6151, `route_pose` and the section certificate both read the pair's
pose on the section value (`geom_brep::pair_section::cylinders`); `join` and `locus` still read their own.

## Owed

Re-aimed to D3 "One reading per question". The section is a pair *outcome*. One outcome reading owns it: it takes the pair's pose reading (`route_pose`'s classification, decided once) as input and decides no pose of its own. `route` is that reading's kind-level dispatch (kinds to arm, then the arm's method), not a table beside it, so which pairs the reading serves is derived from what it does.

- Each of the five consumers reads the outcome reading. One that serves fewer pairs (`chord_join::section_case`'s declared narrowing, `section_closed`, the `offset_axial` profile solve) matches on the reading's answer and refuses the rest typed. It never matches on kinds to choose its own method; a consumer that asks at kind level before it holds the operands asks `route`.
- `join`'s `KindArm::None` read as "try the face-pair arm, else the edge-plane lane", and the skew-cylinder drop-through, are fallbacks D3 forbids.
- A pair a consumer can section and the reading cannot (cone×cone, cone×sphere, cone×torus, sphere×torus, torus×torus, cylinder×torus; parallel cylinders of unequal radius) is an arm owed to the reading, with its pose owed to the pose reading, rather than a lane kept beside it.

Line numbers are as of main, 2026-10-14.

## 2026-11-02: a cited site retired (SECTARMS stage 3)

Branch `sectarms/cylinder-join-reads-value` retires `topo::boolean::join`'s
`cylinder_pair_axes`, `cylinder_pair_frame`, `crossing_cylinder_reading`
and `parallel_radical_plane`. The join now reads two cylinders on the
section value (`join::cylinder_read`), and the parallel lane takes its
plane from `geom_brep::CylinderCylinderPose::rulings_plane`. The hit
above that cites one of those sites no longer exists. The rest of the
row stands as filed.

## 2026-11-02: the rulings plane retired too (SECTARMS stage 3b-i)

Branch `sectarms/cylinder-carried-closed-form` retires the parallel
lane's plane: `geom_brep::CylinderCylinderPose::rulings_plane` and
`topo::boolean::join`'s `GermLane::Rulings`, `rulings_are_straight` and
`rulings_normal` are gone. A parallel cylinder pair now rides its
carried rulings (`chord_join::carried_chord_spec`'s closed-form arm).
The note above that names the rulings plane no longer points at live
code. The rest of the row stands as filed.

## Band and names (2026-12-24, tracker clean-up)

Read on 2026-12-24: `kind_arm`, `section_case`, `section_cert::classify` and `route` remain; `section_closed` is gone. Banded P1 as several implementations of one decision (`work/README.md`, Priority).

## Re-read against main (2026-12-25)

Report: `pair-pose-and-section.md` on `analysis/honeone/re-read-1225`. Where it differs, the sections above are history.

- **Built:** `geom_brep::pair_section` is the outcome reading, total over the kinds but for spindles and two cones through one apex (`sectcone/three-cone-poses-have-no-section`). The operation's table, the join's carried germs, `offset_derive::section_closed` (which still exists) and most of `section_cert::classify_known` read it. The join's "try, else" lane and the skew-cylinder drop-through are gone.
- **Left, and the row's substance: plane × cone.** One pose is read by about ten doors at their own reaches: the value over the operation's region, the certificate over the overlap's ball, the join over the cone face, the chord from its base vertex, `offset_derive` over the edge, and `sectors` and `replace_face::pair_over_its_span`, which this row did not list. They disagree on a plane nearly parallel to a generator, or in band of the apex: the join can order germs on a line pair where the held section says hyperbola (`join::held_off_the_value` says so).
- **Left, smaller:** the certificate's own cone × sphere, `Elsewhere` cone × cone and coaxial cone × torus count; `chord_join`'s plane × sphere and plane × cylinder; `offset_axial`'s two mints by name.
- `route` and `pair_section`'s `arm` are two kind tables (`sect/the-c5-kind-dispatch-is-spelled-twice`).
- **The design question** is the extent's, shared with `carrier-coincidence-is-decided-by-seven-readings`. The build then waits on PRs 10418 and 10890.

## 2026-12-26: the design question is answered (PR 10986)

Ev approved `[one-way.region]` (how a pair's section is chosen, once in an operation, over where the pair's faces can meet, and held) and C5's lane choice (in the band, where only the formula is in question, the exact curve). PR 10890 is merged.

SECTCONE's PR 11236 builds plane × cone over the pair's own region inside the Boolean, retires the join's second reading, and files rows for the chord, the sectors, the guard and the other arms. Those rows hold that much of this one. What is left here once it lands: `offset_derive` and `replace_face::pair_over_its_span` outside the Boolean, the lane choice in band (it needs PR 10418's open conic), and the smaller sites listed above. Re-cut this row then.

## 2026-12-28: its blockers are merged

PRs 10418 and 11236 are on main. The row is to be re-cut against them before a lane builds it.
