probe-6 M31 report. Full text: probe/M31-REPORT.md on boxfinish/probe-6 (head 44ec1c8c3a); logs in probe/M31/. Tree: main 13a8c849fd + gather-carries 86b50730ad, box arm off as the feature `topo/probe-box-arm-off`. Instruments (gated): P6_MOVELOG (every held-body move and take, with frames), a DAG census of a blocked margin under the shape report, `demo-tour probe6` (pins at Sym over the box; and at Probe/f64 over 98 members).

ITEM 1: interim already sent. Arm off: stops at the pin export with 4× SliverDihedral Sign, low end -5.25e-5. Arm on: passes. main alone: stops earlier at chaintol.rs:297.

ITEM 2: the refusing margin (measured and traced)
- Body: chain pin index 1, link 2's base pin. It is an Extrude leaf, held as Held::Leaf, its vertices of zero width, placed by a spin θ₂=joint_1+joint_2 (map u.y ∈ ±0.0600). Pin 0 (θ₁, ±0.03) decides all 28 dihedral_sign decisions. Pins 2–4 (±0.09..0.12) refuse sooner, at dihedral_wedge reading Invalid in EdgeCertification/TangentPlanes. The command panics at pin 1.
- Edges 1v1, 2v1, 5v1, 6v1: the four cap-circle halves, each between a cylinder half (3v1 or 4v1) and a cap plane (2v1 or 1v1). The seams 3v1 and 4v1 pass.
- Call path (traced from a backtrace): certified_pin_boxes → export::body_in_space (export.rs:243) → Held::moved → its Leaf arm (framed.rs:215) → LeafBody::moved_by for AtRestBody (topo/finish.rs:1297: moved_body, then T::leaf of the image) → Sym's leaf_completed/finish_completed → validate → tier3 check 4 → edge_wedge_over → Corner::convexity → dihedral_sign. So the row's reading holds: it is the leaf's image, finished again from its moved values.
- Form: ((n₊×n₋)·τ̂)·arm, a DAG of 651 nodes with 0 opaque and 9 literals. It reads only joint_1 and joint_2: one Param node each, about 170,000 occurrences each when counted as a tree. Plain form: num 4 terms of degree 5 over den 1 term of degree 3, in sin/cos(j1+j2). EARLY FORM: the constant min(0.0008, MAX) = 8.0e-4, the pin radius. The tier is not asked, because the margin is not zero.
- What carries the box in: only the motion that places the pin. Nothing comes from the pin's own parameters, and nothing from stored opaque values. The finish re-derives the normals and τ from the moved image's enclosures.
- f64 (the Probe scalar, through the same export door, at the nominal, 16 corners and a 3⁴ grid): every dihedral_sign margin of every pin is 8.0e-4 ± 3e-19. None is negative, and no move refused.

ITEM 3: what a moved leaf is
- Census (pattern .moved(& / .moved_by( / ::moved( / .mirrored( / graft_leaf( over crates and demos). Three doors move a held value before any take: export::body_in_space (callers: step_for_node, the tour's world::in_its_space, certified_pin_boxes, pncad-py value/checks, pncad tests); the evaluator's twist (wire.rs:815); and the mirror (wire.rs:3438). Held::moved_by's Leaf arm is the only caller of LeafBody::moved_by outside topo.
- Second look: the ⊔ graft moves a leaf with moved_and_asked, which only asks the session box and does not finish; with the arm off it carries the leaf's verdict. The booleans read placed operands after a take.
- LeafBody::moved_by: at AtRestBody (f64, Probe, and the box scalars with the arm off) it runs the whole T::leaf on the image and keeps only the records and the bar. At Replay (duals, and the box scalars with the arm on) it maps the data and asks the box; no finish.
- Taken first, then moved (public doors: Held::finished, then FinishedBody::moved): ok at pins 0–4, with ONE decision (session_box_reach), in 2–3 ms.
- Arm on at the same place: the export moves a Replay and asks only the box; nothing takes it, so nothing asks the dihedral. A later taker would finish the image from values.

ITEM 4: census, arm off (the certified command, plus all 350 editor-core::all / sweep::all rows in modules named *_interval or *_sym)
- certified: 2 leaf moves, both at certified_pin_boxes (Sym): pin 0 decides, pin 1 does not. The command's other drives and evaluations make no other leaf move.
- Suites: leaf moves only through wire_mirror. m4_pr8_corpus_interval::every_document_evaluates_green_at_interval: 1 at Interval, decides. e6_split_reads_interval::moving_a_variable…: 14 at f64, decide. m10_4_r2_probes_interval::the_guided_dual_pass…: 2 at f64 and 1 at Dual, decide. The other 347 rows make no leaf move.
- The twist moved nothing. 6,216 finished moves are boolean operands after a take, all decided. No take refused.
- Read, not run: tour tests/chaintol.rs::the_whole_studys_pin_enclosures_are_the_lever_sum calls the same certified_pin_boxes.
- 16 suite rows are red with the arm off; none involves a leaf move: m10_3 ×3, m10_8 plain pin, m10_bulge ×3, m10_9_pins ×2, m10_10_pins ×3, decide_3, m10_sym_profile ×2, sym_9_retry. I did not run them with the arm on. Probe-4 M24b holds m10_3 and m10_8; sym_9 is work/green/main-red-sym-9-….

ITEM 5: a wide read? YES. The sign is definite (8.0e-4) at every member and the expression is the constant 8.0e-4, while the value channel reads [-5.25e-5, 2.355e-3]. Pins 2–4's dihedral_wedge Invalid is the same class (early form constant, value invalid).
- read-door 33c174a831 merged on top: the merge is trivial and it builds. Shipped as is (door on), the chain's Sym evaluation runs out of memory at 1, 2 and 4 links (peak 12.5 GB under a 13 GB cap, 51–64 s) before any pin is read. With SymRules::read=false the same tree runs at 7.0 GB and 43 s, identical to the run without the merge. I did not trace where inside the door the memory goes.
- With the door shut for the evaluation and open for the export only (a local switch, saved as probe/M31/read-door-merge-tree-local.patch, not committed): pin 1's dihedral_sign DECIDES, all 28 Positive. Pin 1 then refuses later: VolumeUncomputable on face 3v1, props_chart_junction_closed undecided over [0, 5.08e-5]. That move takes 38 s instead of 0.15 s, including 172,480 curve_face_window reads Invalid. Pins 2–4 now pass dihedral_wedge and refuse at dihedral_sign Invalid, which the door does not settle.

Notes: two of my runs were OOM-killed when I ran them next to builds; I reran both alone. Nothing is running now. Fixed nothing.
