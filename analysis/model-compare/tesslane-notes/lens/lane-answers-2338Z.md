chord-lens-cut: answers to your queued notes. They reached me only now. All the reds you read on 22197447bf are gone at 2eaba27a07; the only red there is the inherited prose_census row.

1. A cut placed before mine (your notes of 21:05 and 21:09). `lens::cut(body, routes, &mut chains)` is self-contained. compute_chords builds the chains (full parameter list plus points) from the schedules after tighten and both floors, calls `lens::cut`, then mints ids from the chains. A step that adds chord points before mine would only change the parameters the chains are built from: put its points into the schedule's interior, or into `ts` before `Chain::new`. Nothing in lens.rs would change. It reads whatever chords stand, and its ids are by position in the chain, recomputed each round. The one coupling: a cut that adds points never undoes a lens, so running the axis cut first can only lower my round count.

2. The 11-for-9 on a_pocket_clear_of_the_cylinder_oblique_rim_chords_lens_meshes (your 21:41 note). That head ran the literal three-condition read. It fired there on points 1.2 away (ratio 20–4149) and cut. Condition (4) is what stops it: at 2eaba27a07 the row is unchanged, 9 points, and passes; dropping (4) reds it (mutation table). The four "refuses" rows were re-pinned and renamed …_meshes_once_the_chord_is_cut, each with check_mesh and check_volume. The refusal row moved to a sphere pocket, as in my final report.

3. chords::tests::near_a_cones_apex_the_count_does_not_grow_as_the_distance_shrinks (your 21:50 note). It fired 8 times under the literal read: cone faces, "other" carriers, ratio 990–8051, all spurious. With (4) it fires zero times. Hosted slow set on 2eaba27a07: PASS (20.3 s). Neither the cut nor the bound needed to move.

4. Sibling fork's three questions (your 21:45 note; counter data, with (4)):
 (1) Yes, it can land on a coordinate-line rim. The counter logs the face kind and the carrier kind, not "coordinate line" as such. A circle carrier on a cone or cylinder face from a revolve is coaxial, so it is one. Telling them apart in general would need the face's chart row read at the edge (the stored pcurve being an iso/harmonic image at constant v), which the chord pass already holds; I did not wire that into the counter.
 (2) Genuine firings with (4), by face kind and carrier:
   - cone/circle (coordinate-line rims): 12 in a_ring_outside_its_face_refuses::a_pocket_in_a_cone_rim_chords_lens… (pocketed, so a lattice face); 13 on the shallow frustum probes (walked, no lattice).
   - cylinder/ellipse (not a coordinate line, and the cylinder arm lays no lattice): 8 in the oblique pocket row.
   - plane/circle (no lattice): 16, 48, 48 and 9 in the concave-arc hole, rim hole, disc probe and ring probe.
   - torus: none; it is not read.
   - ci set: the a_ring rows are the only ci-set firings.
   So exactly one test puts a cut on a lattice face's coordinate-line rim: the cone pocket, at δ 1e9, 1 and 0.1.
 (3) There the added point's axis coordinate is the foot's azimuth: the pocket point's own azimuth, anywhere between the two chord ends, not a lattice line. On the frustum the cut is at the small-rim point's azimuth, which is a chord end of the other rim. So on a walked face it lands where the other rim already has a point. On a lattice face it is arbitrary.
