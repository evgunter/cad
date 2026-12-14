chord-lens-cut FINAL, head 2eaba27a07 (frozen). Hosted: every job green EXCEPT "slow set", so gate ok = failure. Its one red is pncad-py prose_census::tests::no_display_impl_renders_a_brace_shaped_payload_through_debug, flagging geom's one_foot.rs FootUnsettled. That is main's own red, filed open as work/green/main-red-the-prose-census-reads-foot-unsettled-rendering-its-why-through-debug.md. It runs here only because my diff edits pncad-py (the new error tag). Your call whether to merge on it or wait for that fix.
Green: lint, test (kernel), test (app), closure, mesh budget meter, python suite, demos (tour+wild, tour 1e-12), tools, corrupt input.

BUILT (crates/mesh/src/lens.rs, rows in lens_rows.rs). The chord pass runs cut rounds after the three floors. Each round reads every plane/cylinder/cone face (route not refused) against the same chains. For each curved chord A→B in loop order, a boundary point P (not an end by identity) stands in the lens when:
(1) validate::folded(A,B,P) holds, a tie reading as a fold;
(2) the foot by the arc's parameter, clamped, is strictly inside the arc;
(3) (P−F)·(n(F)×T(F)) is above the rounding allowance;
(4) |P−F| < the chord's sagitta.
Cuts are applied together; each chord takes the one foot nearest its parametric middle, the lesser on a tie. Budget MAX_LENS_ROUNDS = 16; past it the face refuses the new typed error TessellateError::ChordLensUncut{face, edge}. That added the variant to errors.rs's census and case, pncad-py's mesh.rs arm, and the tag "chord_lens_uncut" in tags.rs and tests.rs.

DECISIONS
- Foot: a circle's is the point's azimuth read near the chain's middle; a point on the axis has none. Any other curve's is the root of (C−P)·C′ found by bisection on a chord where it goes from − to +. Clamped: a foot at or past an end is that end exactly.
- Within rounding of an end: no separate guard. A foot that rounding moves inside an end belongs to a point on that end's normal to the arc. The fold read puts such a point on the face's side of the chord by the chord's own angle, far above rounding. I removed the end-rounding guard I first had: no row reds without it (mutation below).
- Tie between two feet: per chord per round, the foot nearest the middle, then the lesser parameter.
- Place: after tighten and both floors. A cut only adds points, so every floor still holds.
- Budget 16: each round clears the point it cuts at, since its foot becomes an end of both new chords. So the rounds are at most the most points in one chord's lens (on a plane; inferred on a cylinder or cone). The deepest pass measured is 1 round.

MEASURED (your 3a–c)
- 3a: the literal read fires in the FAST set on a body that meshes right: a_ring_outside_its_face_refuses::a_pocket_clear_of_the_cylinder_oblique_rim_chords_lens_meshes (26 pairs). The other 20 spurious tests are slow-set. So the README sentence was false as written, and is re-worded (below).
- 3b: the fold read once against n(F) only gives the genuine set less 2 (it misses the h 0.0231 frustum at both δ, which main refuses FoldedTriangle) plus 1 spurious (the 75°-ish steep oblique probe, ratio 821). Rejected; (4) kept.
- 3c: |P−F| / sagitta: genuine 0.054 (cone pocket) to 0.913 (frustum h 0.0231); spurious from 5.14 (tee probe), then 20.5 (oblique pocket rows), up to 3e9. Gap ×5.6.
- With (4): over the 30 tests that fired plus probes, the firings are exactly the genuine set. Counts: concave-arc hole 16, rim hole 48, cone pocket 12, oblique-cylinder pocket 8, frustum 13 over its δ and h, ring 9, disc 48. Zero on bodies that mesh right. sweep --profile ci (3,051 tests): 0 with the literal read already. The sweep slow set was only partly run (stopped; hours in debug); its 224 literal firings were all spurious, ratio far above 1.
- Ellipse sagitta (2): an exact one is cheap and closed form. The farthest point is where the tangent is parallel to the chord: tan t = −(b·dx)/(a·dy) in the ellipse frame, one atan2, root picked in span. Not built. Today it is 31 samples, a figure at or below the true one, so (4) is at worst stricter (documented).

WITH THE CUT LIVE (measured)
- frustum h 0.01 at δ 0.0728/0.075: 3 cuts, 1 round, check_mesh + check_volume. h 0.0231 at 0.0728: 1 cut, 1 round.
- 7a ring: 3 cuts, 1 round, clean.
- 7g disc at 1e9/1/0.1: 2 cuts (one per face's rim), 1 round, closed, no triangle covers the hole's centre.
- The 40-pt δ sweeps of frustum and ring all mesh clean (probe, not committed).
- 8771 refusal: the plane, cone and cylinder bodies in a_ring_outside_its_face_refuses now mesh closed and pass check_volume. The refusal is still reached by a SPHERE face: a ball about (1,1,1)/√3 cut by z=0.3, less a pocket in a rim chord's chart lens. It refuses at 1e9/1/0.1 and meshes at 0.01. Any non-plane/cyl/cone face reaches it the same way.

ROWS (new or edited)
- lens::tests::a_shallow_frustum_meshes_once_its_chords_are_cut
- lens::tests::a_flat_ring_whose_rims_cross_meshes_once_its_chords_are_cut
- lens::tests::a_hole_in_a_rim_chords_lens_is_open_once_the_chord_is_cut
- lens::tests::the_lens_finds_no_point_on_faces_that_mesh_right (dovetail plain, crowned ±0.1; notched pipe; plain cylinder; plate with hole; δ 1e9, 0.1, 0.03, 0.01; asserts 0 cuts, 0 rounds)
- lens::tests::the_lens_budget_refuses_typed_when_it_is_spent (budget 0 on the frustum → ChordLensUncut on the cone; 1 meshes; disc rounds−1 refuses, rounds meshes)
- lens::tests::a_point_beyond_the_arc_stands_in_no_lens
- a_ring_outside_its_face_refuses: 4 rows renamed …_meshes_once_the_chord_is_cut (they lost refuses_until_delta_rounds_the_rim / _refuses). New: a_pocket_in_a_sphere_rim_chords_lens_refuses_until_delta_rounds_the_rim. meshes_closed now also runs check_volume.
Local times alone: the two oblique-pocket rows 0.209 / 0.220 s (near the bar; the gate's fast set passed).

MUTATIONS (rows run: lens::tests + a_ring_outside…)
- pass returns before reading: 9 red (all mended rows, the budget row, and the no-fire row by its rounds read).
- budget off by one: red the_lens_budget…
- drop (4): red both oblique-cylinder pocket rows.
- drop (3): red a_point_beyond_the_arc_stands_in_no_lens.
- fold read always true: red frustum and ring rows.
- read lines, drop (3) and (4) (the traces' weaker read): 7 red, incl. the_lens_finds_no_point…
- read lines, drop (4) only: 2 red (the oblique rows); the no-fire row stays green, since on a line (1) and (3) contradict.
- add Sphere to the faces read: ALL GREEN. The 3-D read does not find the sphere pocket, so no row pins the surface set. The sphere row pins the refusal, not the cut's surface list.
- drop the end-rounding guard: all green, so it was removed (see decisions).

RE-BLESSED: no golden, digest or pin. Inferred: the cut fires only on the genuine bodies, all of which refused or meshed wrong before.

DOCS: FoldedTriangle doc and Display (dropped "a finer δ may clear it"); chords.rs module docs (new lens paragraph, and "a pure function of" now adds "of the chords of every face the edge bounds, as a set … whichever edge a round reads first"); planar.rs module bullet on nesting and the try_add_constraint comment. trimmed.rs: ONE comment in the fold cure's census ("THE WINDING CENSUS": "+ (on a cone face, no boundary point stands in a chord's lens: crate::lens)"). That is inside the fold cure, which you fenced. It is a one-line comment, no code; please flag it to the lattice-node lane.
README [mesh.sizing], re-worded sentences:
(a) The bracketed read is replaced by: principle, then "The read is in space, and today's means is four conditions (`lens`): …" with the four listed, then "The last is necessary for standing in the lens and on a plane follows from the others; on a curved face it does not, since a triangle long beside the curvature reads folded at its far corner (a point 1.19 below an oblique cylinder's rim chord, under its arc, does)."
(b) "on a measurement, held by no row: over mesh's ci set … meshes right." becomes "on a measurement: over `mesh`'s suite, slow set included, and `sweep`'s ci set, the four conditions find a point on no plane, cylinder or cone face that meshes right, and `lens::tests::the_lens_finds_no_point_on_faces_that_mesh_right` holds the bodies a weaker read fires on."
(c) The torus clause's subject: "On torus faces, counted at five pieces a turn by an earlier read of the first three conditions, points are found far across …". Needed so it does not claim my read.
Nothing else on the page changed.

ITEM 5: work/chord/main-red-the-plane-chart-frame-moves-three-slow-digest-pins.md does NOT name my bodies. It names corner_pinned_through_three and is closed. Mine, red locally on merged main without my change at eps 1e-9: d9_mesh_goldens tilted_above δ 0.1/0.01, tilted_below δ 0.1/0.01, wide_tilted_above δ 0.0393, both the digest row and its 1-vs-4-thread twin. Not filed by me.
ITEM 6 (cannot be built now): split_rulings.rs was deleted on main at 15e7532cb0, its split_edge bodies refused by the gate (JoinableVertexAtRest). So: the D-prism row (a_thin_d_prism_split_on_every_line_edge…), 7f (frustum with large rim split at 135/180/225), and 7i's hand splits (7g disc split at 22.5°, 7a ring split). No substitute is needed: the cut itself does what those splits did.

COMMANDS (local, debug, CARGO_TARGET_DIR=/home/user/chordlens-target)
- cargo nextest run --profile ci -p mesh: 429/429 (before the last two commits)
- cargo nextest run --profile ci -p mesh --features budget: 438/438
- scripts/run-gates.sh: exit 0 (74 OK). It first caught two things, now fixed: bracket-mid-by-hand (uses mid_param) and cover-kind-match (as_circle()).
- cargo clippy -p mesh --all-targets --all-features -D warnings: clean
- cargo clippy -p pncad-py --all-targets: clean; nextest pncad-py 'test(/tag/)': 32/32
- Counter mode, cuts off: whole mesh suite incl. slow set (526 tests: 523 pass; 3 fails = the d9 golden pair above, and the aggregation guard my mid-run file add tripped), the 30 firing tests ×3 spellings, sweep --profile ci 3,051/3,051.
NOT RUN: the full mesh slow set WITH the cut live (only the counter pass; with (4) it fires only on the rows I edited, so inferred unchanged), sweep's slow set (partial counter pass only), the 1e-6/1e-12 eps rows locally, demos/wild clippy (CI demos jobs green).
FILED: nothing new.
