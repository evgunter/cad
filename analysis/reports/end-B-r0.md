## Designer B report: the three readers that say what a span's end owns

**Recommendation.** This is one question, not three. Each reader decides that a root belongs to an end by reading the end's **vertex**: its record on the split plane, its record-aware side of the face's plane (`vertex_face_side`), or its distance from a bisector plane (`plane_side`). It does this where the end rule's run did not join the root to the end, or it reads a root the run *did* join by its chords alone. Either way it is a second statement of what an end owns, and it uses the vertex's standing (is the vertex on the object) as a stand-in for the run (is the carrier between the root and the end on the object). That breaks `[intrinsic.meaning]` and `[one-way.readings]`.

The final state I recommend:
- **Ownership** (which roots near an end are the end's meeting) is `Span::place_root`'s answer and nothing else.
- **The vertex's standing** is read by the vertex rows and nothing else (today `vertex_on_face`, `vertex_on_curved_face_at` and the endpoint posture).
- A reader puts the two together and decides neither. `face_reading` already does this for a joined end; so does `classify`'s joined arm.

What each reader becomes:
1. **`classify::edge_roots`**: delete the window arm, and `geom_brep::curve_face::window_at_an_end`, whose only caller it is. A window left at an end refuses (`CrossingEscalated`) like any other window. Keep the joined arm. Also delete the line short-circuit in `insert_crossings`, which skips any line with an end recorded on the plane (same stand-in; not in the brief).
2. **`factored_crossing::plane_reads`**: take `cross`'s answer as the rule gives it. An inside meeting is a crossing to land. A meeting at an end, by chord (`End`) or by run (`Joined`), is that end's and goes to the endpoint posture, which reads the vertex. `plane_side` survives only as the vertex rows' reading of the vertex, not as a decision about ownership. The straddle test survives only as a contradiction check. Delete the `own_place` re-reading. What a joined run is to the partner wall's trim is `face_reading::joined_on_face`'s question.
3. **`reduce::end_owned_tangencies`**: delete. Its window branch is dead or redundant (premise check). Its joined-touch branch is a statement of what a joined touch is to a face, which belongs in `joined_on_face`. Its belly predicate `bool_plane_end_tangency` re-decides, under a second name, the belly the conic × plane pose already decides (`curve_face_pose_belly_graze`).
4. **`curve_face::own_place`**: goes once its last two production readers go (the bisector arm, and `reduce::covered_posture`, not in the brief). It is the chord-only placement from before PR 7920; that PR's own body calls it "the point-by-point reading the ruled text retires".

**What this costs.** The cases these readers cover where no run certifies the root now refuse typed. That is C5 as written. The largest such class is **stacking**: the vertex decided on the object (at most ε off it), and the carrier's end at most ε off the vertex, so the carrier's end can sit up to 2ε off, in the band's gap. That is exactly the still-open gap-band half of `an-end-on-a-torus-past-a-shallow-crossing-…`. If Ev rules that such an end is owed a meeting, the ruling belongs in `place_root` / `run_within_reading`, its one home. Confidence: recommendation likely; "one question" sure.

## Premise check
- **"Each is reached only on what the run certificate did not certify" is false for two of the three.** `factored_crossing`'s `OnSpan::Joined` arm and `end_owned_tangencies`' joined-touch branch read meetings the run *did* certify (sure, code; also measured). In the bisector arm, `own_place` re-places a joined root by its chords: for a conic, a joined root more than the band from the end is pushed as an inside crossing and becomes a `Pierce` (likely; probe did not run). For a line, a joined root whose chord to the end is in the band's gap gets `OwnPlace::Window` and refuses, where the rule owes the end a meeting (sure). The row's "this arm drops it" is stale.
- **`end_owned_tangencies`' window branch looks unreachable.** A conic × plane tangency window is `PlaceWhy::Together`, which needs the pose's belly decided Positive; the branch then needs the same belly decided Zero; both only by rounding. A belly decided Zero makes the pose a touch, which the end rule places. Likely; probe saw 0 firings over a partial run.
- **"Vertex reads on the face" in `end_owned_tangencies` is the vertex's side of the face's plane** (`vertex_face_side`), not whether the trim contains it (sure).
- **`window_at_an_end` also swallows PR 9591's fail-loud refusal**: it accepts any plane-crossing `Escalated` window, and `PlaceWhy::Unjoined(Some(diag))` maps to `MeetFault::Escalated` (likely).
- **For a line against a plane the run certificate is exact**: the piece bound equals the larger end distance of an affine function, so it certifies whenever both run ends are within the zero; the line arms' linearity argument adds nothing over the run except reading the vertex in place of the carrier's end (likely).

## Measured (scratch copy with probe prints)
- One run of `sweep`'s lib tests and about 1,960 tests of `sweep --test all` completed before the box restarted; `topo`'s own tests never ran; a second targeted run waited 20+ minutes for a build slot and was stopped.
- Firings: `end_owned_tangencies` joined-touch set-aside **278** (load-bearing); `factored_crossing` joined arm **92**, 18 on conics, with the end vertices reading `Zero` on a plane; `end_owned_tangencies` window set-aside **0**; `classify` window arm and line skip with an inside or refused answer **0** (split plane barely exercised by sweep); factored line inside-root dropped by the straddle filter, and factored refusals **0**.
- The same run had 13+ failures unrelated to these readers; not investigated.
- Still needed: the second probe (patch at `scratch/probe/crates/topo/src/boolean/factored_crossing.rs`), plus the outcome of `sweep`'s `short_arcs_at_a_crescents_tip` and `a_rim_whose_bisector_window_is_refused_escalates_on_it` with each reader removed.

## Final states
- **A (recommended): one ownership rule, one vertex reading, readers compose.** Makes true: one statement of what an end owns, the vertex decided once (`[intrinsic.absolute]`). No reader can grant a root `cross` refused, or split at a root `cross` gave to an end. Leaves possible: typed refusals where rows build today, expected: the crescent tip's union, until `joined_on_face` reads a joined touch whose vertex sits on the face's boundary; the bisector rim row (PR 7920 says a joined root read as an end there panicked downstream on "a vertex 1.1ε off its carrier"; that panic should be a typed refusal; `own_place` hides it). Reversible.
- **B: keep all three, each stated at its own site.** Two statements of ownership remain, and they disagree inside the band: `classify` gives a root at a 3ε chord to a recorded vertex where `cross` refuses; the bisector arm pierces a joined conic root; `covered_posture` reads a joined root past the band as `Negative`. Loses on `[one-way.readings]`.
- **C: make the vertex an input to the end rule** (a run joins a root once it reaches the end's chord ball). Loses as an answer here: the vertex's standing does not imply ownership. The useful part changes C5's text and belongs to the P0 row's fork (b). unsure.
- **A sub-fork inside A: what is a joined touch to a face whose boundary reaches its run?** A-i: the guard and the stretch reading, as for any joined end (crescent refuses until the stretch reading learns touches). A-ii: a touch the pose certifies is the vertex's whatever the trim. I lean A-i (likely). Measure the crescent first.

## Ratified text and whether Ev must rule
- C5's end-rule clause is Ev-approved (PR 7887, agent-written, `aece98e459`, `6a801e7c73`). A carries it out and changes nothing in it.
- To change: the per-reader list in C5's "Implemented" paragraph (`3318e3d1dc`, PR 7920 fix pass 1; agent-written, not an Ev ruling): every reader takes a joined end as the end's meeting and reads its vertex by the vertex rows; `face_reading::joined_on_face` is the one reading of a joined end against a face's trim. Also the docs of `own_place` and of `OnSpan::Joined::several`.
- Ev ruling needed? No for A. Only if (a) sub-fork A-i costs the crescent's union, or (b) C's wording is pursued.

## Defects off the question
- `classify` / `window_at_an_end` accept `Unjoined` refusals (belongs with the gap-band half of the P0 row).
- `reduce::covered_posture` reads a joined root through `own_place`; one past the band becomes `Negative`.
- `factored_crossing` refuses a joined line root whose chord is in the band's gap, and pierces a joined conic root inside the span.
- PR 7920's body names a fixture vertex 1.1ε off its own carrier (`sloped_off`, in `sweep` `crossing_equal_rods`); `Span::joined`'s `debug_assert` allows up to Kε, looser than the premise it cites. Not checked.
- `classify`'s line skip: a line with both ends recorded on the plane is never entered into `lies`. Not checked whether intended.
