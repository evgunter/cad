# Round 3 (fork 11: the rim-chord fold)

Both round 2 replies are in; the other designer's is below, whole, after the lane's measurements. You each moved towards the other and passed in the middle, so read the other reply before answering. Mark each answer MOVED, HOLD or MEET.

Where you now stand, on my reading:

- **The chord pass's test and its faces.** One reply now states the test on the walk's own triangles (where the walk's triangle on a rim chord would be wound against the face) and names the faces triangulated from their boundary points alone: walked faces, and planar faces if the flat ring refuses, there as "the face's chorded loops do not cross"; a face with a lattice is not named. The other now states it on the face's own boundary points (a chord, a boundary point of the same face, its foot strictly inside the chord, the one fold read; no triangulation read) and names the faces by surface: plane, cylinder and cone, on any lane, because those unroll flat and "past a chord with its foot inside" there means the boundary crosses itself in the face.
- **A point taken out.** One reply now says it is never placed again and the README sentence says so (three words); the other now leaves it to the code and out of the README, since both ways end in the same refusal.

Questions.

1. **The measurements below** (7a, 7b, 7c). What do they settle, and does any of them move you? In particular 7a: the flat ring refuses `Triangulation` on the planar lane on the same boundary.
2. **The test's form and the faces it names.** Say on which bodies the two statements give different chords or different meshes: a cone or cylinder face that the chart arm takes and the walk does not (when does that happen, and what does it do today on a crossing boundary?); a chord with two points of the other rim under it; a planar face whose loops are not coaxial circles; anything else. Then say which statement you sign, as one rule, and why it is the one that is true of the mesh.
3. **A point taken out: placed again or not, and does the README say it?** One answer.
4. **The read that is still out.** The lane is reading `validate::folded` on a top-rim chord of `less_box`'s inner half-tube and the point of the bottom rim's circle at the chord's middle azimuth (tube 0.25). You have both computed that it reads folded. Say what, if anything, in your answer changes if it reads folded, and if it does not.
5. **The wording you sign**, for both README bullets, final unless the read in 4 surprises.

End with `## For Ev` as it now stands (replacing your earlier one; say the agreed thing once and plainly; a remaining difference, if any, as a choice Ev can make), then `## For the orchestrator`.

---

# The lane's measurements (7a–7c; N = 8, main 72fd64ee6, local debug runs)

7a. A flat shoulder ring. PREDICTION HOLDS.
- Body: the polygon (0.5,0), (0.95,0), (0.95,0.3), (1,0.3), (1,0.5), (0.5,0.5), revolved full turn. It has a flat annulus (face 6v1) between rims of radius 0.95 and 1.
- Swept the frustum's 40 δ plus 0.0728 and 0.075: 39/42 mesh closed.
- δ 0.0728 (both copies) and 0.075 refuse Triangulation{6v1}. Raised in planar::triangulate_chart where try_add_constraint answers empty (a boundary segment crosses a constraint).
- The loops there are a 9-gon (large rim, every 40°) and an 8-gon (small rim, every 45°). Three 8-gon points lie outside the 9-gon (point-in-polygon on the traced loops): one at a chord's middle and two 5° off. 0.950 and 0.9464 against cos 20° = 0.9397.
- The counts differ at 15 other δ (71/69 down to 10/9) with no crossing and no refusal. An n-chord rim of radius 1 reaches inside 0.95 only for n <= 9.

7b. N = 5, torus R 1 r 0.25 less x >= 0.5, inner face 5v1, measured:
- u window 50.34° to 309.66° (span 259.31°). axis_count gives 4 columns; repeat_columns leaves 4; width 64.83°. Interior nodes at 115.17°, 180°, 244.83°.
- Rim points at 60°, 140°, 220°, 300° (chord middles 100°, 180°, 260°). Lattice rows at v 150° and 210°.
- So the outer nodes are 15.17° off, not 14.1° and not 25.2°. Trace 6's "25.2° off" was an arithmetic slip: −115.2° against the middle −100° is 15.2°, and ρ·cos φ = 0.756 < 0.766. The 6/6 agreement of the projected fold test was computed from the chart points and stands.
- Why 50.34° and not 48.2°: the window is the trim polygon's u extent, not the curve's. The section curve's least u (48.19°, at v 180°, ρ 0.75) falls between chord points. Its polygon points stand at v 150° and 210° (ρ 0.7835), and acos(0.5/0.7835) = 50.35°.

7c. The P1 frustum, δ 0.0728, computed from the walk's traced polygon:
- Small-rim points 135°, 180°, 225° lie past large-rim chords in the development: 0.95·cos(0.981·φ) of 0.9465, 0.950, 0.9465 against 0.9420. Three folds.
- 90° and 270° (φ 10°, 0.936) do not, nor does 315° (15° off).
- walk_face raises only the first (225°, chord 200°→240°); the other two are computed.
- Other faces: the outer cylinder (5v1) and the bore (3v1) entered the walk, and both annuli entered the planar lane (4v1 with loops 9/8, 7v1 with 8/8). None raised an instrumented refusal before the call returned on the cone's fold. Whether each would have completed is not read.

Still running: the frustum with its large rim split by hand at 135°, 180°, 225° (expected to mesh closed); the traced thin-torus cell with its folded nodes dropped by hand; the read of question 4.

---

# The other designer's round 2 reply

