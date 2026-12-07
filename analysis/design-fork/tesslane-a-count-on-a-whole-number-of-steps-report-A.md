## For Ev

**Recommendation** (`likely`): keep the count rule exactly as it is, and move the one constant that makes the problem. The angular cap `MAX_ANGULAR_STEP` stops being π/4 (an exact eighth of a turn) and becomes a value strictly between 2π/8 and 2π/7 that is no round fraction of a turn; I suggest 9π/32. No rounding slack enters any count, no ε is read, and no cell is ever wider than its step.

Terms. A **window** is a face's extent in one chart coordinate. A **step** is the widest cell allowed; a **count** is `ceil(window / step)`. The **cap** is the constant step used when δ is so large against the radius that δ asks for nothing finer. A **ceiling edge** is a window that is a whole number of steps, where the last bit of the window decides between n and n+1.

**What the measurements are evidence of.** Not the count rule, and not how a window is read. A step solved from δ varies continuously with δ, so a window lands on a ceiling edge there only by coincidence. The cap is the one step in the mesher that is a constant, and it was set to exactly an eighth of a turn, while the kernel's faces are overwhelmingly a quarter, a half or a whole turn. So the commonest faces sit on a ceiling edge by construction, at every coarse δ. Every measured case (the fillet slit, the 7 quarter-bands, the hemisphere, the donut) is a window of exactly two capped steps. (`sure` for the traced cases; the untraced totals `unsure`.)

**Premise corrections.**
- *No read of a window can be made exact* (`sure`). On the head the window is the bounding box of the face's polygon points, each a stored row's image evaluated at a chord parameter (`trimmed::tessellate_trimmed`). On the boolean hemisphere a polygon point sits 2.2e-16 below the equator. The rounding belongs to whoever built the body, and its size is unbounded from the mesher's side: 1 ulp here, 5 ulp on the fillet slit, about 250 on the retired inversion. "Who reads the window more exactly" therefore has no stable answer.
- *The cap's stated reason is half gone* (`sure`). `MAX_ANGULAR_STEP`'s doc and the mesh README say it keeps angle unwrapping unambiguous. That unwrapping lived in the chart-inverse walk (`walk.rs` at the unit's base: "unwraps the periodic coordinate(s) by continuity (chord steps ≤ π/4…)"), which unit 6 deletes. What rests on the cap on the head: a closed rim is a polygon; `trimmed::repeat_columns` assumes a full turn has 8 columns; a torus's rows between two copies of a vertex. All of these need "about eight cells per turn". None needs π/4 exactly.
- *The exposure is not only counts* (`sure`). `trimmed::reach_graded` tests `span <= π/2` to decide whether a cone face's rows are graded: a bare threshold sitting exactly on a quarter-turn window. Same class, outside `ceil_count`.

**Provenance.** π/4 was typed in the first mesh PR (2026-07-20) and never weighed. The README line naming the cap "structural" arrived in the `[ev]` README rewrite (`ff1f4265bb4`); I did not read that PR's thread, so I cannot say whether the line was your wording or approved in passing.

**The final states.**

*A. The cap moves off the round fractions (recommended).*
- Code: `MAX_ANGULAR_STEP = (9/8)·(π/4)`, written as derived. It is the value that puts every whole eighth of a turn as deep inside its count as the worst of them can be: 1/9 of a cell. `ceil_count` is untouched. The numbers that follow from the cap (`torus_cap_regime_is_sagitta_capped`'s thresholds) are computed from the constant instead of typed.
- Makes true: a quarter turn is 2 cells, a half 4, a whole 8, whether the window reads π/2, π/2 + 1 ulp or π/2 + 1e-9. Edges, rows and columns agree, because all three read the one constant (`sure`: `sizing.rs` is the only place the cap is applied). Every cell is still at most its step, so every theorem stands as written.
- Worked: the hemisphere's window is π/2 + 1 ulp. Today that is 2.0000000000000004 steps, 3 cells, 40 triangles. Under A it is 1.78 steps, 2 cells, 26 triangles, the same as a build that stores π/2 exactly.
- Leaves possible: a ceiling edge at multiples of 50.625°. None is a whole number of degrees; the only sixteenth is 202.5°. Also a coincidental edge at a δ-solved step, costing one cell in n, with both meshes keeping every promise.
- Changes: a capped window that is not a whole eighth may take one cell fewer (a 46° arc: 1 chord, not 2). Steps between 45° and 50.6° become δ-solved.
- Reversible: one constant.

*B. A rounding slack in the count* (the least n with `window/n ≤ step·(1+τ)`).
- Pro: covers every window at every step, including coincidences.
- Con: τ has no derivation, since the rounding is the builder's; a chain of rotations drifts past any ulp-sized τ, which A's 11% margin absorbs.
- Con: a cell may exceed its theorem's step, so a δ-solved cell lands past δ and passes only through the certificate's rounding allowance. `cert::verdict` applies that allowance only while ε dominates it, so sizing would lean on an ε read (`likely`), against `[tolerance.chordal]`.
- Con: the edge still exists, at `k·step·(1+τ)`.

*C. Leave the code and loosen unit 6's acceptance sentence.* The commonest faces keep paying half again as many cells by a builder's last bit. Not defensible.

**What two builds, and a face and its edge, owe each other.** Two builds of one geometry are two stored bodies, and the mesh is a function of (stored body, δ). They owe each other every promise of the page, not equal counts. Under A they get equal counts wherever the cap sets the count on a round window. A face owes its edge what `[mesh.sizing]`'s rim-chord bullet already says, and no more.

**Ratified text I would change** (yours to decide).
- Mesh README, "The mesher's other constants", the cap's line. It gives a reason unit 6 deletes. Suggested: "`MAX_ANGULAR_STEP` keeps a whole turn at eight cells, so a closed rim is a polygon and a vertex seen at both ends of a period has lattice lines between its copies. It is not a round fraction of a turn, so a window that is one never sits on a count's edge."
- `[mesh.sizing]`, one new bullet: "A count is the ceiling of window over step, with nothing added. A constant that a window is compared with is placed off the round fractions of a turn. Elsewhere two builds of one geometry may differ by one cell, and both keep the promise."
- `[tolerance.chordal]`: no change. "ε and rounding sit outside this choice" stays, and becomes true of the common faces.

**Not questions.** The exact value inside (2π/8, 2π/7). Unit 6's acceptance sentence, which stands as written: on the traced bodies the larger counts go away. Closing the filed edge issue, which A does.

## For the orchestrator

**Checked against the tree.**
- Every count site in the addendum's list goes through `ceil_count`; `sizing.rs`'s vocabulary sentence holds on the head.
- `cert.rs` names neither `MAX_ANGULAR_STEP` nor `cap_angular`. I did not read every bound's derivation for an implicit small-angle premise, so the addendum's item 7 open point is `likely` clear, not `sure`. Under A cells reach 50.6°, not 45°; `join.rs`'s foot argument needs under half a turn and states it as a test.
- `repeat_columns`' "nu ≥ 8" and `a-torus-faces-v-period-copies-are-held-off-678-by-the-row-cap-alone` both survive any cap under 2π/7.

**Not checked.**
- Where the hemisphere's −2.2e-16 enters (a stored row coefficient or its evaluation). It does not change the answer.
- The lemon wedge (the addendum says it is the fold cure, not this cause) and the spindle totals. These stay unit 6's to trace after the cap moves.
- That nothing outside `mesh` depends on π/4 exactly. `viewer/src/scene.rs` mentions `cap_angular` in prose only.

**Sequencing, not design.**
- The cap move is a sizing change under every curved arm, and the README line is Ev's. It can land before unit 6 or with it.
- Unit 6's base-against-head comparison must be re-run with the cap moved on both sides. The base's curved lane has the same edge, so comparing a moved head with an unmoved base would mix causes.
- A moves bytes on every capped face that is not a whole eighth of a turn.

**Stale text that goes with it** (lands with the change; not Ev's unless the README line is refused).
- `MAX_ANGULAR_STEP`'s doc: its first reason.
- `chords.rs` module doc: "capped at π/4".
- `repeat_columns`' doc: "caps at π/4".
- `torus_grid_steps`' "Uncapped here" paragraph: π²/64 and 1 − cos(π/8) are the cap's value typed by hand.

**Off the question: file under tesslane.** `trimmed::reach_graded`'s `span <= FRAC_PI_2` is a threshold on exactly a quarter-turn window. A cone face a quarter turn round whose polygon box reads π/2 + 1 ulp is graded, and its twin is not. Its own test, "a quarter turn keeps its rows", runs at exact windows. The proposed `[mesh.sizing]` bullet covers it, but the new threshold needs `GAP_TURNS`'s funnel measurement redone between a quarter and a half turn (the doc records a quarter turn and one radian as clean ungraded), so it is its own row.

**Considered and dropped.**
- Round-to-nearest on a capped count. It centres the eighths perfectly but lets one cell reach 67.5° and adds a second count rule.
- Reading a count from exact structure (a window stored as a fraction of a turn). The boolean's equator is not stored exactly, and a declared "this is the equator" is a property that should be derived.

**A doubt worth one line.** 2/15-turn caps such as 2π/7.5 look natural but put 144°, 240° and 288° on an edge. If the implementer prefers another value, the test is that no multiple of it up to a full turn is a fraction of a turn anyone types.
