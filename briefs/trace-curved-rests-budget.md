# Curved rests that spend the cut budget: trace, then stop

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/curved-rests-low-end`, from `origin/main` once you have a repair to build; until then work in scratch.

## The problem

The rest ask asks an unshared edge, past where it first leaves the band beside what two faces share, to stay more than the band from the other face. It is wired on `embed/rest-ask-wired` (`9311b06f92`) and not on main. There, some valid curved bodies refuse because a rest reads `Undecided(Cuts)`: the head finishes at its floor, and then the rest's least distance to the face is never decided within `RUN_CUTS`. Seen on **ellipse edges against cylinder and cone faces** in `sweep::all`: start from `a_curved_pair_parting_beside_a_shared_arc::the_difference_holds_in_every_pose_at_f64` and `a_reflex_corner_on_a_cells_side::the_coaxial_seam_is_embedded_at_f64`.

The reporting lane's guess, which it did not trace: this is the curved form of what PR 9713 solved for straight parts beside planes. There, the part's foot on the other face's carrier lies off the trim, so the distance to the *carrier* is within the band while the distance to the *face* is not, and only a reading that knows where the trim is can tell. `by_projection` in `crates/topo/src/clearance/part_distance.rs` reads straight parts over planes alone.

Treat that as a hypothesis.

## Do

1. Set up: a worktree on `embed/rest-ask-wired` with `origin/embed/rest-head-edge-any-carrier` merged in (the head's other fix, in progress; take its newest push). Reproduce the refusal on one body of each kind, asked alone. Check that the refusal is still there with that branch merged.
2. Trace one rest of each kind to the cell or pair of pieces where the cuts go. For that pair give: the true distance to the face in closed form, by arithmetic that shares nothing with the kernel; the true distance to the carrier; what each of the reading's low ends says (separation, carrier floor, projection, placement); and why cutting does not help. Is the budget spent near the vertex, where the rest starts at the band's edge, or along the whole edge?
3. Say what reading would decide it, and what each of its premises rests on. Prefer one that reads curved and straight parts alike over a second special case beside `by_projection`; say what it would replace. The danger is a floor read too large: a rest cleared that touches the face.
4. Check your reading on paper or in scratch against the traced pairs, with its cost.

Then **stop and report** before building: at most 90 lines, marker `CURVED RESTS TRACED`. If the repair is small and plainly inside the reading PR 9713 merged, say so and say what you would build; I will answer quickly.

The rest-ask lane (`session_018u3gVGnEwUXh58bu9CjQEA`) is tracing two other causes, both on circle edges: against a torus face, and against a cone face. Do not take those. If you find they are yours after all, tell me.

## Added 2026-12-23: the circle against a cone face is yours too

The rest-ask lane traced it. The edge is a circle of radius 0.364; the face is on a cone of half-angle 50°, trimmed by two rulings and an ellipse. At the shared end the foot falls outside the ruling, so the nearest point of the face is the vertex itself and the true distance is the chord. The head stops where it should, at chord 1.1e-8. The rest's true least distance is therefore 1.1e-8, past the band, and it reads `AtBand (6.28e-9, 1.1e-8)`: the low end is the whole carrier's distance, 0.571 of the chord, and nothing lifts it to the trim's. It ends at the stall, not at the budget. So whatever reading you propose has to serve a cone, and has to decide a rest whose least distance is at its first point, one ε past the band.

Its other cause (a circle edge leaving a torus face over its interior) is the head's, and another lane has it: `briefs/build-surface-stratum-singular-charts.md`.
