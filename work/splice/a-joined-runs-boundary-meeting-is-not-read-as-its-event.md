---
id: a-joined-runs-boundary-meeting-is-not-read-as-its-event
kind: issue
title: a joined run the face's boundary cuts between a root on the face and its end refuses: the boundary meeting's on-edge event is not read
status: closed
opened: 2026-12-21
closed: 2026-12-25
priority: P1
cost: M
branch: splice/joined-run-boundary
---


Found by the `one-owner-of-an-end` lane (2026-12-21), making a joined root its end's in the face reading.

## What

`topo::boolean::face_reading::joined_on_face` reads an end's meeting by its run (`OnSpan::Joined`) through the face's trim, and the root is the end's (C5's end rule): it never makes a meeting at the root. Where the stretch reading finds a boundary meeting of the face on the run between a root the face holds and the end, and the end off the face (`stretch_reading::Toward::Across`), the event is that boundary meeting's: the span passes over the face's edge within the band of its carrier. The face reading has no way to place that meeting as an on-edge event (the pieces of `RunRead` carry sides, not the pass's `BoundaryMeeting`s, and a split needs a stored place through the storing door), so it refuses as unbuilt (`RUN_PAST_THE_BOUNDARY`): the plane lane's typed frontier (`CurvedPierceUnsupported`), the curved lane's `Unsettled`, the spline lane's `SplineCrossingUnsettled`.

Before, such a root was split at its own place (`JoinedRead::Inside`), which manufactured a meeting `cross` gave to the end.

## Reach (measured on the lane's branch)

Each witness below is pinned to the typed refusal this row owes, and moves when the boundary meeting is read as its event:

- Unit rows, in `topo::boolean::reduce::end_rule_rows`:
  - `a_joined_run_the_faces_boundary_reaches_refuses_typed`: a line over a sphere cap's rim (the curved lane, `Unsettled`).
  - `a_joined_run_a_plane_faces_edge_cuts_near_its_far_end_refuses_typed`: a line over a brick's top edge (`Unsettled`).
  - `the_spline_count_reads_a_joined_end_through_the_trim`: a cubic over the same edge, started `18K·ε` outside it (`SplineCrossingUnsettled`).
  - `a_joined_ends_searched_root_reads_at_a_dual_as_its_base_build`: the same cubic at `Dual64`, which refuses as its base build does.
- Bodies: the tilted needle of `topo::a_corner_reads_only_its_own_sectors::an_unglued_pair_parallel_at_the_arm_refuses_on_the_arms_tilt`, tilt `(0.6, −0.8)`, span `(30°, 60°)`: its three `A`-first cells (`A ∪ B`, `A ∩ B`, `A ∖ B`) at every θ the row reads. `A`'s far long edge ends in band of `B`'s top off the face and stays in band past `B`'s `60°` edge into it. Each refuses `CurvedPierceUnsupported { operand: A }` (`assert_the_far_edges_run_refused`). On main they answer the corner's crossing refusal, as the `B`-first cells still do.
- A block's edge ending at a cone's wall, at ε 1e-9: `B ∖ A` of the frustum `A` (1 m in radius at the bottom, 1 m tall, its wall leaning in by the angle below) and the block `B` (0.3 × 0.3 × 0.4 m). `B`'s 0.4 m edge comes down the wall in the ruling's plane at the sine below, ends half a zero band outside (+) or inside (−) the wall, and ends as far past the bottom rim as it runs from its crossing of the cone, so the rim lies between the two. `B` is turned about that edge by 0.4 rad and the quarter turns below. The six, all right on main before a cone's runs were read (their volumes match an integration by chords), where the crossing was split at its own place:

  | wall | sine | end | quarter turns |
  |---|---|---|---|
  | 0.2 rad | 1e-3 | +0.5ε | 1 |
  | 0.2 rad | 1e-3 | −0.5ε | 3 |
  | 0.7 rad | 1e-2 | +0.5ε | 1 |
  | 0.7 rad | 1e-2 | −0.5ε | 3 |
  | 0.7 rad | 1e-3 | +0.5ε | 1 |
  | 0.7 rad | 1e-3 | −0.5ε | 3 |

  On a cylinder (the wall leaning by nothing) the same poses refuse the same way, as they did there already. The two at 0.7 rad and a sine of 1e-2 are lost at ε 1e-6 and 1e-12 as well; main refused the others there. The first of those two is pinned by `sweep`'s `a_block_edge_ending_at_a_cones_wall_beside_its_rim::a_rim_between_the_crossing_and_the_edges_end_refuses_typed`.

  **What the six say is wrong about the place.** They refuse as `CurvedPierceUnsupported { trim: None }`, whose message says that the edge touches or crosses the curved face "away from that face's edges". The event is at one of those edges, the bottom rim, `0.5ε` over the sine from the block edge's end (some 50ε at a sine of 1e-2). Its recourse, to move the geometry, does work. The same pose at a cylinder says the same.

## The mirror case, silent

The same unread event stands in the other orientation and does not refuse. A root in a piece the stretch reading reads `Out` (off the face), with the end on the face and a boundary meeting between them on the run, reads `Toward::Off` (`stretch_reading::RunRead::toward_end` folds `Out`, `End`, `Clear` and a root past the run into it). The joined end is then the end vertex's, and the boundary meeting between, where the span passes over the face's edge within the band of its carrier, is not read as an event either. This is silent, as it was on main, where the same root read off the face was also the end vertex's. Pinned by `topo::boolean::reduce::end_rule_rows::a_joined_ends_searched_root_past_the_trim_is_the_end_vertexs`: the cubic started inside the face's edge, its zero `2K·ε` past the edge, reads `NoInterior` at `f64` and `Dual64`. Whatever this row decides for `Across` decides this case too: if the boundary meeting is an on-edge event of the span, that row moves with it.

## Where

- `crates/topo/src/boolean/face_reading.rs`: `walk_joined`, `RUN_PAST_THE_BOUNDARY`.
- `crates/topo/src/boolean/stretch_reading.rs`: `RunRead::toward_end`, the pass's meetings the walk cuts by.

## What to decide

Whether the boundary meeting between the root and the end can be handed back from the stretch reading with its member and place, and read as an on-edge event of the span (split there, `OnEdge` of that member), so the piece from it to the root reads the face again with an end on its boundary; or whether the boundary's own sweep (that edge against the other operand's faces) already owns it, in which case the end's meeting may be the end vertex's here.

- 2026-12-23 — P1, from P2: measured poses refuse, and
  `crates/geom-brep/README.md` C5 states the gap beside its rule.

## Ruled (Ev, PR 10433, 2026-12-24: "sounds good!")

Where the span meets a member of the face's boundary on the run between a joined root and its end, apart from the end, it meets that member there and is split there, whichever side of the boundary the root falls on; each piece's end owns what its own run joins. C5's crossing-side clause in `crates/geom-brep/README.md` now says so. The build owns the face reading's joined path (`walk_joined`, `RunRead::toward_end`, `RUN_PAST_THE_BOUNDARY`), reading the boundary pass's meetings with their member and place as `on_the_trim` does for an inside crossing; the designers' notes on the silent siblings (a boundary meeting past the root, away from the end; a root inside a boundary meeting's own window) are in the SPLICE log's 2026-12-24 entry, and the build covers them under the same rule.

## Spec (2026-12-24)

Build the rule as ruled above. **Tier: dual, letter M**: the reading is under every boolean, and one of its two orientations is silent today.

- **Done when** both orientations answer one meeting with the boundary member at its own point, each on the plane, curved and spline lanes, and the two silent siblings follow the same rule: a boundary meeting on the root's on-surface stretch past the root, away from the end; and a root inside a boundary meeting's own window. Each has a row.
- Every witness under *Reach* moves to its event, or its row says what stops it now. A body that builds is held to a volume that an independent computation gives.
- `RUN_PAST_THE_BOUNDARY` goes, or is left with a stated case. A root read on the face with a piece off it and no boundary meeting between contradicts the boundary pass: decide whether that is a fault or a refusal, by `[loud-failure]`, and say why.
- C5's *Not yet* entry goes with it.

## Built (2026-12-24, branch `splice/joined-run-boundary`, PR 10816)

- **One path.** A joined run is read by the reading that an inside crossing's stretch is (`face_reading::on_the_trim`), from the end and not from the root (`on_the_run`, `Stored::at_end`), as far as the root. So both orientations, a root inside a boundary meeting's own window and a run of several roots are one case, and no searched root is stored.
- **`RUN_PAST_THE_BOUNDARY` is gone**, and with it the reading that could contradict the boundary pass: nothing reads a joined run's side of the trim any more, so there is no contradiction left to call a fault or a refusal.
- **What the split itself brings.** A bar whose ridge starts in band under a wedge's top, outside its side, and passes over that side about where its line crosses the top's plane, builds by the split and by nothing else (`planar_lane_rows::a_bar_whose_ridge_passes_a_wedges_corner_in_band_builds`): three operations of the 5,000 on such bars at ε 1e-9 in `analysis/splice/joined-run-battery/`. The other gains over main there, and all of them on the rim and seam poses, come from the old walk's refusal going, since the boundary edge's own reading of the other body brings the event where the face across it stands at an angle.
- **A record of the piece in the face is confirmed over that piece.** The merge stage joins a split edge's two pieces again, and the census asked a straight edge recorded in a face to have both its ends on the plane. It now reads the run of the edge that the plane holds (`census::on_plane`, `run_in_plane_face`). Without that, unions that main builds refuse as `ResultInvalid`. An edge that goes on from the plane into the face's material, over the face, crosses it, and a record of it is stale as before (`dives_in`). The edge is read there only as far as the place where it is decided off the plane: the face's boundary cuts it no farther, so a cell that reached on would say nothing of where the edge went in.
- **Left for the next unit: a boundary meeting past the root**, away from the end. Ev has ruled it (PR 10825): the span is split there too, and the piece back to the end lies in the surface. The split can land only with that pose and the readers of its record, so main's answer (nothing) stands here, and C5's *Not yet* list names the gap. Branch `splice/past-the-root` holds the build that splits there.

## Closed (2026-12-25)

Built by `splice/joined-run-boundary` (PR 10816), as *Built* says. Main's
`CrossWhy::End` has its counterpart here: a joined run refused because its end
stands in the band's gap of a side is refused in that end's vertex's words
(`TrimWhy::End`). A side curved by more than the band, that a run's end is on
and the pair's pass leaves open, still refuses: `Beside::parts` shows a run
leaving a straight side alone. One operation that main builds refuses now, a block's edge
over a cone's own seam at its root, whose short piece only the next unit's rule
reads
(`a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface`);
the pose is in `analysis/splice/joined-run-battery/README.md`.
