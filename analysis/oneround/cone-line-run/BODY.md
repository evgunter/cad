A straight edge that touches a cone at a slant, and ends a few millimetres past the touch while still within the tolerance ε of the cone, now has that touch counted as its end's meeting with the cone. Until now the touch was read as lying inside the edge, and the end got no meeting and no refusal.

The kernel gives a meeting to an edge's end when the edge's *run* from the meeting to that end, the stretch of the edge's own line between the two, stays within ε of the surface. PR 10260 reads a line's run on a plane, a cylinder and a sphere from a closed form. A cone had no such reading, so the kernel fell back on the straight distance between meeting and end, which is long for a shallow touch. This PR gives the cone its closed form.

**It moves Booleans, nearly all of them from a refusal to an answer.** The bodies are a frustum (1 m in radius, 1 m tall, its wall leaning in by 0.2 or 0.7 rad) and a block of 0.3 × 0.3 × 0.4 m, one of whose edges ends half an ε from the wall, near a rim. Of 5,376 operations at ε 1e-9, main answers 48 and this PR 750. Every answer's volume matches an integration by chords that uses no kernel code, to 2.6e-8 m³.

**Six right answers are lost, beside the 708 gained.** All six are the block less the frustum, with the bottom rim lying between the edge's end and the place where its line crosses the cone. The edge ends half an ε off the wall, half a nanometre at the default ε, and the crossing is at most half a micrometre from it: nobody draws that. The kernel should split the edge at the rim there (`[C5]`, as Ev ruled on PR 10433), and that is not built on any surface, so it refuses: a cylinder in the same poses refuses on main too. It is an open row of SPLICE's (`work/splice/a-joined-runs-boundary-meeting-is-not-read-as-its-event`), which now lists the six, and says that the refusal's words put the event away from the face's edges when it is at one. On main the cone missed that refusal only because its end was given no meeting.

## What the first text of this change lost, and what brought it back

The first text gave the cone its run and nothing else, and 18 of those 5,376 operations that main answers were refused. An end that has a meeting by its run is read against the face's boundary along the run (`topo::boolean::face_reading::joined_on_face`). That reading needs two things of a surface: the nearest point on it to a given point, and its *reach*, how far from it nearest points stay unique. It had neither on a cone, so every such end refused. Two readings in geom-brep supply them. With them 12 of the 18 answer again, and 708 that main refuses answer too:

- **`carrier_distance::foot`** gives a cone's nearest point, from the elevation that the kernel already uses as its distance.
- **`carrier_distance::reach_over`** gives the reach over one run. A cone's reach shrinks to nothing at its apex, so no one number serves the whole surface. Over a run it is bounded below by the run's middle less its half length. Where the run may come to the apex that is no positive length, and the reading holds back as before.

The nearest point may be on the *far nappe*, the half of the cone that the face does not lie on. That needs no step of its own: the far nappe is on the same cone surface, and the face's own region already places a point there as out. A row pins it.

## An end in the band's gap, and an end at the apex

The band reads a distance under ε as on and over 10ε as off; between is its *gap*. By `[C5]` as PR 9793 put it on main, an end in the gap owns no meeting, and an edge's end on a surface that no meeting holds is refused (`cross.rs`, `owed_ends`). A cone now answers to both, since a line's end on it can be read.

- **A run to an end in the gap joins neither way**, on every kind of line. The cone's reading needed no change for it: each of its returns already passed the end's open reading on.
- **An end at the apex needed one.** Where a line passes through the apex the kernel reports the apex itself and no meeting, so the end pass took an edge that ends there for one owed a meeting. Merged as the two stood, that refused 247 of the 383 operations that main answers on the apex bodies below. The end pass now lets the reported apex hold an end that a run on the cone joins to it.

No body was found that main builds and the gap rule refuses on a cone: over 12,240 operations with ends 2ε and 5ε off the wall, and on lines through the apex up to 5,000ε past it, main and this PR answer the same 196.

Below the Boolean, the reading that finds an edge's meetings with a face's surface (`cross`) moves more. Of the review's 30,000 edges beside cones at ε 1e-9, 1,035 that main answers are refused, 530 that main refuses are answered, and 576 answers change. Of the 1,035, 1,032 have an end in the gap, and the other three an end within ε that main gave no meeting and no refusal.

## What changed in the run reading

- **A cone is one more surface in the one list** (`ConvexLine`, arm `ConeLine`). On one nappe the signed distance from the cone is convex along a line. So over a run it is greatest at an end and least at one point, in closed form.
- **A run across the apex is split** where the line crosses the plane through the apex square to the axis. The crossing is read, and each side of it. Nothing is refused for standing at the apex.
- **Which of the two readings is taken is a choice, not a decision** (`EndRunRead::Apex`, ledger row F64 in `docs/predicate-dimension-audit.md`). Both are sound wherever they are used, so the choice never turns on against off. It can turn an answer into a refusal, and F64 says how.
- **The least distance along the whole line is read from the run's end**, by how far the line falls from there. Read as a quotient by the line's rate across the axis, it rounded by up to 1.6e-9 m on a needle cone, and a dip outside ε was read as on. Read from the end it rounds by at most 2.1e-13 m where it is asked, against 8.9e-14 m for the ends themselves. At ε 1e-12 some of that rounding shows still: of the review's 1,607,593 dips near a ruling, 63 read on, the deepest 1.74ε, and most of them over 500 m from the apex.
- **One reading of a convex distance** (`Stretch`) serves the cylinder, the sphere and the cone. It takes the place of the cylinder's own case for a line parallel to its axis.

## Who reads a joined end, and what each does on a cone

| Reader | On a cone |
|---|---|
| `boolean/face_reading.rs`, `joined_on_face` | reads the run against the boundary, by the two new readings |
| `boolean/face_reading.rs`, the crossing at an apex | reads the run through `run_on`, which now answers for a line from the apex |
| `boolean/trace.rs` | takes the piece's end; its nappe is told off afterwards, as it was |
| `census/point.rs` | places the touch at its own parameter, whatever the surface |
| `splitting/classify.rs`, `ring_path.rs`, `containment.rs` | ask it of planes alone |
| `solid_contain.rs` | asks it of spline faces alone |

Nothing in sweep reads one. `ends_agree`, which checks an end's meeting against its vertex, now reads a cone too, and no caller hands it one: each of the three passes a plane. The row for it stays.

## What it moves elsewhere

- **An edge that ends at an apex, or passes it by up to 30 ε:** nothing. Over 6,048 operations with a block's edge there, main and this PR answer the same 991, 383 and 339 at ε 1e-6, 1e-9 and 1e-12.
- **At ε 1e-6 and 1e-12, the rim bodies:** over 8,064 operations, the 5,376 above and the same blocks at a cylinder, main answers 1,293 and 970 and this PR 1,651 and 1,260. Two of the six are lost at each. The volumes match the integration at 1e-12; at 1e-6 the volume reading is too coarse to check.
- **A line on a cylinder at `Interval`, near parallel to the axis:** by the review's count, 4,124 of 463,320 readings go from refused to on, and no `f64` reading moves. Every one checked is right.
- **A line on a sphere:** nothing.
- **Which refusal a refused Boolean gives:** of 2,663 operations of the review's that both trees refuse at ε 1e-9, 304 refuse differently. 100 that named a tolerance now say that the crossing is not supported, 8 go the other way, 56 pass from one named tolerance to another, and 140 move to or from the refusal for an open conic section.

## What it leaves

- **A circle's, an ellipse's or a spline's run on a cone** is still unread: `work/oneround/a-conics-run-on-a-cone-is-read-by-its-chord-alone`, now listed under the end rule in `crates/geom-brep/README.md`.
- **A line on the cone's own axis** takes 0/0 for its slope and refuses with no margin to name. It is within ε of the cone only beside a needle's apex: `work/oneround/a-line-on-a-cones-own-axis-reads-its-slope-as-zero-over-zero`.
- **A window off a face on a cone** (`carrier_touch`) still localizes nothing. Only a run was given a reach.

## Tests

- `curve_face::cone_run_rows` (new, 17 rows): touches beside an end, ends in the gap, ends at the apex, dips, needles, runs through and beside the apex, lines parallel to the axis, level with the apex's plane and as steep as the cone, the same at `Interval`, and the reach over a run.
- `face_reading_rows::a_crossing_joined_to_the_spans_end_reads_alike_on_every_carrier` takes the place of `a_meeting_at_the_spans_end_is_not_the_crossings`, which pinned a cone reading unlike the rest. The same edge now reads alike on a plane, a cylinder and a cone, at four places about the boundary.
- `sweep`'s `a_block_edge_ending_at_a_cones_wall_beside_its_rim` (new, 3 rows): the four operations against their volumes at every ε; one pose that the first text lost, which builds at ε 1e-9 alone and refuses at the other two, as it does on main; and one of the six refusals.
- **Three rows were re-aimed, since what they held is no longer so.** `a_line_touching_a_cone_is_not_read_as_staying_on_it` holds the same of a circle now. `a_run_is_on_the_surface_only_where_its_whole_length_is_in_band` holds that a cone's own rim is not read, where it held that no line is. `a_run_parallel_to_the_axis_reads_its_one_distance` encloses its direction to 0.1 rad: to a milliradian, the tangent now decides what the drift left open.

**Mutants**, 29 planted, each run at ε 1e-9 and at 1e-12 (the last four at 1.37e-12) against the unit's rows, and each red:

- *The run* (12): the crossing or either side of it unread; the climb taken the wrong way; the run always split; the least distance unread, read by the old quotient, or falling with the wrong sign; a level line read by its crossing, by its bounds alone, or with either bound unread. Red in `cone_run_rows`.
- *The slopes* (2): a cylinder's or a cone's negated.
- *The reach and the foot* (7): no reach on a cone; the reach at the run's middle alone, by a quotient, or without the band's escalation taken off; no foot in any of the three readers in topo. The four in topo are red in `face_reading_rows` and `end_rule_rows`.
- *An end in the gap* (6): dropped at each of the four returns, read as off, or the middle quoted in its place. Dropped for a level line it changes no answer at `f64`, and 220 of 87,422 over boxes, by the review's count. `a_level_run_whose_end_is_not_read_on_joins_neither_way` is one of those.
- *The apex* (2): holding no end, and holding every end. Both red in `an_end_at_the_apex_is_held_by_the_poses_apex`.

## What ran

- **On the head, `195a1c4aa0`:** the unit's rows and those beside them in geom-brep, topo and sweep at ε 1e-6, 1e-9 and 1.37e-12 (178 each); the fast sets of geom-brep and topo (10,144 pass); clippy with every target and feature on geom-brep, topo and sweep; the gates; `check-gate-features.py --members`; `work.py lint`.
- **On `189d8edae9`, the head before its last merge of main:** the last four mutants. The other 25 ran on `a66dada900`, the reviewed head.
- **On `f4aafaf11b`, which differs from the reviewed head by one function's parameter list:** the fast sets of sweep (with geom-brep and topo, 12,775 pass) and editor-core (3,488), the doc gate, and the rim and apex bodies at the three ε beside main at `3f11449ae9`. The bodies were not run again after main was merged.
- **The slow sets of geom-brep, topo and sweep, on `a66dada900` at the default ε:** 15,989 of 15,990 done, 26 red, none of them this PR's. 25 fail on main at `3f11449ae9` with the same message. The 26th, `germ_tilted_rod::other_spins_and_steeper_tilts_refuse_at_their_germs`, was not run on main. It reads five `loop guard Torus × Cylinder` refusals, as `work/green/main-red-five-sweep-slow-rows-no-open-row-holds-at-b196687e2b` found on main, now carried by GREEN's open `the-tilted-rods-other-spins-row-runs-past-two-hours-at-1e-12-locally`. `the_fin_crown_winds_as_a_solid::every_poked_crowns_crossing_faces_are_never_read_embedded` had not ended.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01EdpJs4rQs38RtdfaieDGSP
