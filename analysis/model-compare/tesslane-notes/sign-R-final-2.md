PR 8233 review, FINAL (part 2/2).

CLAIMS, continued
11 PARTLY FALSIFIED.
- signed_volume, check_volume (passes zero at δ·A ≥ V and inverted at ≥ 2V) and check_mesh: true.
- check_winding's "which check_volume and check_shell_signs take" overstates: neither reads per-triangle outwardness (unsure).
- README: NOT only "how the sign is known". The ratified text (21835d7f6f, merged with Ev's PR 7592) reads "that the mesh's signed volume has that shell's sign". The added sentence makes the owed sign a function of mesh size, so the two disagree on rod∖prism. The gap and the cavity-larger refusal are absent from the README. CLAUDE.md sends this to Ev, or to a rewording that defers to the validate.rs doc.
12 CORRECTED. The binding reading is accurate: HostBody is Plain|Held, NodePick.mesh exists, StlRefusal has 4 arms. "More than a small change": agreed. The band and premise are wrong: Python can extrude and subtract an at-rest rod∖prism and write an STL that admesh reverses today, with no refusal. That is "a wrong file", not "a door left open". P2 needs re-weighing.
13 CORRECTED. lint ok. The three logs and the EXPORT section are dated, and nothing of theirs is closed. "Closes" overclaims "Owed to close it": "PR 7573's class re-measured through the check" was not done (lenses/caps on main ≠ the 2,048-cell class), sweep stopped at 229/651 (now done here: 0), and the measured "none fails" is false (8).
14 HELD with an addition. My pattern (outward…volume|enclos|inside; signed_volume( outside validate.rs) adds demos/tour/src/klein.rs:784. That one asserts a band, not a sign, so it is fine. New: the pncad prelude (prelude.rs:697) re-exports write_ascii/write_binary but not solid_boundary/NoInside. A prelude user never meets the door, and the prelude comment's own argument (carry what the caller needs to match on) applies.
15 HELD. topo moved from dev-dep to dep. mesh already depends on topo, so there is no new transitive crate and no third party. geom was added as a dev-dep.
16 CORRECTED. "No at-rest body is refused at any δ" is false (8). "No body admesh passes today is refused" held on my sets. The mesh 13,521/41, stl 494/0 and tour 96/0 counts were not re-taken. "Not run" is complete as far as I can tell.
17 CI on the head:
- test (kernel): 1 FAIL, topo ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation, at all 3 ε (merge ref 00a3f87 = main faef0012 + head). It PASSES locally on the base, on main faef0012 and on that exact merge ref (debug, default ε). The same row fails hosted CI on another branch (run 47409209061). The diff touches no topo. Not this PR's; environment-dependent.
- Everything else green: demos, lint, python, app, viewer, corrupt input, tools, the falsifier.
- sweep: the four rows the PR names (bisector_nodes ×3: a_rim_near_a_node…, an_edge_near_a_node…, the_near_node_poses…; a_hole_sharing_the_rim…) are red on the BASE too. So are offer_rows::every_sphere_offer_passes_just_below_it and a_cone_apex_meets_a_vertex::the_body_two_tipped_cones…, outside the meshing filter.
18 See Style.

FINDINGS
- MAJOR, governance, BY-INSPECTION plus the rod∖prism cell: crates/mesh/README.md [mesh.winding]. The sentence changes ratified text's meaning (11).
- MAJOR, DEMONSTRATED: claim 8 is false. It is the PR body's headline, it is the unit's "Built" answer to its own open question, and it is the pydoor filing's premise (8, 12). It needs an at-rest refusal row and the text corrected.
- MINOR DEMO: stl/src/solid.rs solid_boundary hands on open meshes (1).
- MINOR DEMO: validate.rs check_shell_signs has no net check per solid, and the tie depends on storage order (3b, 3c).
- MINOR DEMO: the NoInside Display literals carry 18-space runs; the cause sentence is wrong for an empty shell and the role is wrong for the cavity (5, 3a).
- MINOR DEMO: the allowance's size and the anchor are unpinned (10).
- MINOR: "Closes" overclaims (13); the prelude omits the door (14).
- NOTE: the eight split-ball cells and the door row pin today's diagonals, not a contract (9).
Spec deviations: the door taking AtRestBody and roles read off the mesh are REPORTED (orchestrator-ruled). The README sentence that turns a ruling into decided text is presented as "not changed": SILENT as to its weight. The missing closedness precondition on the door is SILENT.

## Style
- validate.rs:366 volume_and_rounding is a second spelling of signed_volume's fold: different anchor (the shell's corners vs all positions), two_sum. ShellVolume.volume's doc calls it "the fold of signed_volume over those patches", which it is not, bit for bit. Q1. sure.
- validate.rs:457 role by mesh size beside topo::classify_shells_of (props.rs:7016), the body's own per-shell role reader: two role readers that disagree on rod∖prism. Q1. likely.
- solid.rs:63 "The body is at rest, so its own shells are wound as a solid's are … and what is read here is the mesh's". This justifies a type the computation never uses. Q2/Q7. likely.
- solid.rs:26/31/43: whitespace runs in a user-facing message, and no row reads the message beyond a substring. Q3. sure.
- shell_signs.rs: "the allowance is rounding's: < 1e-12" is an upper ceiling only. Nothing goes red when the allowance degrades downward (halving survives). Q3 monotone. sure.
- solid_boundary.rs, the guard: a hand-written text census closing an "only one caller" invariant, the fix-mints-its-class shape (alias, fn pointer, shell_volumes). Q1/Q3. likely.
- validate.rs:321 shell_volumes re-walks every patch 3× per shell (S·P·3) and does a get_face per patch per shell; check_shell_signs is O(S²) via outer_of inside owes. Fine today, odd shape. Q7. unsure.
- demos/tour/src/lib.rs:603: tessellate on sb.body, then door on finish(clone). Not how a user writes it (memories/demo-purpose). Q7. likely.
- The README added sentence reads as fact, not as the check's rule ("is the outer one"). Q5. likely.
- check_winding doc (validate.rs ~563) credits check_shell_signs with reading outwardness. Q5. unsure.
- Class: all four rows pin "inside" by today's arithmetic (split_rulings:1416, the stl door row). Look also at reach_probes callers of geometry_of_no_inside. Q4. likely.
Questions exercised: Q1 (prose sweep plus constant: the ROUNDING_ULPS reuse is shared, fine), Q2, Q3, Q4, Q5, Q6 (Python deferral is scheduled as a pydoor issue; the role-rule gap has no schedule, only a doc line: unsure), Q7, Q8 (validate.rs read whole, 676 lines).

RUBRIC
- idiom/structure 3: tight code, but a duplicated fold, a door type unused by the computation, and a broken literal.
- test quality 3: the rows can fail on sign and on aggregation, but not on the allowance's size or a far anchor. The door rows rest on a split stand-in.
- doc/comment honesty 3: careful and mostly true. The README sentence, the "none refused" record and the pydoor premise are not.

EXECUTED: the 8 rows plus reach_probes (35 tests); 3 mutants; probes (scratch zz_review_probe.rs, not committed): hollow/lump/offset balls, ball∖cube, rod∖n-gon prisms, open/tie meshes, STL plus admesh of rod∖prism; the exact-rational stress (20k); full sweep meshing set (651 tests) with a logging tessellate; export_acceptance plus check_admesh; base/main/merge-ref runs of the CI reds; work.py lint; the CI job logs. READ ONLY: pncad-py binding, the tour and wild sources, the PR's mutants, the tracker files. Nothing committed or pushed.
