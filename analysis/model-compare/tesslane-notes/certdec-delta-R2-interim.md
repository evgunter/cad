PR 7615 delta at 0c8419b36d (base 080fefddfe): INTERIM. Your 03:50Z note never reached this session; this is the first I have seen of it.

Verdict so far: APPROVE-WITH-FIXES, the three fold rows aside. No MAJOR.

Demonstrated so far:
- **No row holds "fires on Exceeded alone" (MINOR).** Mutant: `trimmed::TrimmedFace::emit` takes a point on `verdict != Certified`, so Unresolved fires too. It survives all of `mesh` at ε 1e-9; only the fold row is red.
- **The rectangle lane's refusal of a point it cannot insert is held only by the out-of-contract strutted cap (MINOR).** Mutant: `curved.rs` loop goes back to `continue` on an `OnVertex` or `OnEdge`-constraint location. The only rows red are `loops_the_meridian_guard_admits::four_cells_of_two_strutted_caps_outside_the_contract_answer_as_pinned` and the fold row.
- **"No builder of the valid seamed cap exists in mesh's tests" is false (MINOR).**
  - `sweep::test_support::ball_poled_y(1, 0)` ∩ `brick(y ≥ y0)` via `topo::boolean::intersect` builds it; these are the builders `a_remnant_keeps_its_seam.rs` already uses.
  - `validate_closed` is Ok at y0 = 0.9, 0.5, 0 and −0.6. Its sphere face goes to the rectangle lane (Curved), and it meshes with `check_mesh` Ok at 6 δ.
  - The ruling's point 3 asked for the pins to move there if such a builder exists.
- **NOTE, test seam only.** `correction::first_guess` scales the rectangle lane's grid but not its rims (`chords.rs:544` reads `steps(delta)` directly).
  - At ×4 to ×8 on a coarse δ, the ball and the seamed cap hit the census panic with 0 rounds: no correction is involved, and the grid is coarser than any natural step.
  - At natural δ up to 10, ball, cone, donut, washer and sphere wedge all mesh.
- **Claim 1 attacked, holds on valid bodies.** I forced first guesses ×1.5 to ×8 at 5 δ on 10 valid bodies: ball, bands, cone, washer, donut, wedges, two seamed caps.
  - 283 meshes Ok and checked, 11 refused CertificateExceeded, and 6 census panics, all at rounds = 0 (the seam artifact above).
  - Every corrected mesh (rounds 1 to 6) checks.
- **`mesh` with its slow set, both trees.**
  - ε 1e-9 and 1e-6: head 573/574, the one red the fold row. Base 569/569.
  - ε 1e-12, `quadric_pair_sections` left out: base reds exactly the PR's four main rows; head reds those four plus the fold row.
  - `chord segment` panics in any run: 0.
- **Per-face differential, ε 1e-9, 1e-6 and 1e-12.** No face lost beyond the fold row. Walked, spline, and rectangle cone, torus and spindle faces are byte-for-byte the same counts. No rectangle-lane or planar face moved without its boundary moving.
- **Mutants, 12 run, the PR's 6 among them.** All caught except the two above.
  - `free` filter dropped: only the new unit row catches it.
  - Budget off by one: only `a_pass_buys_a_round…` catches it.
  - Sphere arm at δ/2: 5 rows, including the forced row's new `far > δ/2` check.
- **Rounds.** Natural `mesh` faces take at most 3 (`wide_tilted_above`). Rectangle lane and spline take 0 rounds.
- **The cone faces with more triangles.** On this head they are two faces of `reach_probes::a_ringless_cone_face_near_its_apex_meshes_sound`: +2 triangles, boundary −2, interior +2.
- **CI 47390742826.** Kernel is red only on `topo::ruled_region…a_cones_circle_legs_read_no_chart_frame_at_the_escalation`, which the unit cannot touch (no `topo` file in its diff). App is red only on the fold row.

Still running: head `sweep`, 137 modules, 1,036 tests, 4-minute cap per test, now at 907/1036. Base was 1018 pass, 13 failed (exactly the PR's 13 main rows), 5 hit the cap. The head should finish in about 5 minutes, then the per-face diff. Full report in about 20 minutes.
