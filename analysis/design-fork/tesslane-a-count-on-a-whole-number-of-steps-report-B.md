## For Ev

**Recommendation: stop treating the π/4 cap as a step. Make it a count, stated in turns and rounded to the nearest whole piece. Leave the δ theorem's count as the ceiling it is today.** Every angular count, whether a face's rows or columns or an edge's chords, becomes

`count = max( ceil(span / h), nearest_whole(span / (π/4)), 1 )`

Here `h` is the step the δ theorem grants, uncapped, and `nearest_whole` rounds to the nearest integer. The second term is the structural floor: "a full turn is cut into 8 pieces, and any part of a turn into its nearest number of eighths". With this rule a quarter turn gives 2 whether the stored window reads π/2, π/2 + 1 ulp or π/2 + 5.6e-14. A full turn gives 8, as it does today. Confidence: **likely**. I am sure of the diagnosis and less sure of the exact form of the floor (see the alternatives below).

**Premise check: what the measurements are evidence of.**
- They are not evidence of the window read, the stored lift or the acceptance sentence. They point at the cap: `MAX_ANGULAR_STEP` is a structural decision written as if it were a sizing step. It is then fed into `ceil`, which is discontinuous exactly at whole multiples of it. Quarter, half and full turns are the windows designs produce most often, and they all sit on that discontinuity. So the count there is decided by rounding below the accuracy of the read. **sure**
- A better window read cannot close this. On the hemisphere boss the boolean really computes the equator a hair below v = 0, so no lane reads it exactly on every body. The base lane erred upward on the fillet bands, and the lift is exact there. **sure** (from the measurements; the addendum's diagnosis agrees, and I did not re-run it)
- Nothing promised rests on a cell being no wider than the cap. Where the cap binds, the theorem's own step is larger than π/4, so a cell of π/4 + 1 ulp still sits strictly under δ by the theorem. On top of that, every triangle is certified from its own corners (`[mesh.sizing]`: "the certificate decides"). **sure** for the first point; **likely** for the second (taken from the addendum and the trimmed lane's docs; I did not read every bound in `cert`).
- **On the thin lemon wedge:** the implementer's diagnosis says its extra triangles come from the fold cure, not from this ceiling. That is unchecked, and it is a separate question.
- **What the cap actually holds today**, checked in the tree:
  - `repeat_columns`: seam copies a turn apart have 7 columns between them, because a turn is cut into at least 8.
  - The torus's v-period copies are held off by the same cap on the rows.
  - `join`'s foot read assumes no side spans half a turn or more.
  - The cap gives "a full-period rim polygonalizes with at least 8 chords".
  - The README's stated reason, "keeps angle unwrapping unambiguous", mostly belongs to the chart-inverse walk this unit retires. **likely**

  Each of these is a statement about **counts per turn**, and each has wide margin. None of them needs π/4 to be exact.

**The final state**
- `sizing.rs` holds one function for angular counts, `turn_count(span, h)`, in the form above. `MAX_ANGULAR_STEP` and `cap_angular` go. In their place goes a count constant, for example `PIECES_PER_TURN = 8`, with its structural reasons. A step is then only ever what a theorem grants, which is what `sizing.rs`'s own vocabulary rule wants ("step" names an increment). Today a capped step is a count rule dressed as a step.
- Every angular `ceil_count` goes through `turn_count`:
  - `rows_at_steps` (sphere, torus and spindle rows);
  - the trimmed lane's `nu`;
  - `compute_chords`' circle, ellipse and spiric arms;
  - `tighten`'s `ceil_count(s·span, h)`. Here a conservative speed bound of `1 + ulp` re-creates the same knife edge, so the theorem term should take the uncapped step and the floor should be applied once, as a count.
- NURBS counts keep plain `ceil_count`. Their parameter is not periodic, nothing caps their step, and their knots are exact in practice.
- **The theorem's ceiling keeps its knife edge, and that is not a question.** A step solved from δ varies continuously with δ and the radius, so a window lands on a multiple of it only by coincidence, not by design. If one does land a rounding over, the extra deviation is a rounding of δ. The page already puts that outside sizing ("ε and rounding sit outside this choice", written in your `[ev]` PR S29, `ff1f4265bb4`), and the certificate holds it.
- **What two builds of one geometry owe each other:** the same count, except where a window sits within a rounding of an odd multiple of π/8 (the floor's edge) or of the theorem step (coincidence). No count of a float read can promise more. This rule moves the edges off the windows designs produce.
- **What a face owes an edge it shares:** the same rule applied to its own span. A quarter-turn face window and its quarter-arc edge then both give 2, whichever reads a few ulps over. Today the edge gives 3 and the face 2 on the filed fillet slit.
- **What the floor costs:** a piece can now reach 1.5 × π/4 (3π/8) where the floor alone decides, against π/4 today. That only happens where δ is so large against the radius that the theorem's step already exceeds the piece. So no promise moves, and every structural margin above still holds: 3π/8 is well under half a turn, and a full turn still gives 8. The sphere's one-cell aspect argument (`SPHERE_CELL_ASPECT`, under 2√2) has to be re-checked on realized cells. I estimate it holds (1.5 is under 2√2) but did not prove it. **unsure**

**Alternatives weighed**
- **B. Keep the cap as a step, nudged:** use π/4·(1 + η) for a small η. This also takes the edge off designed windows. But η is a typed number with no derivation, against `[mesh.sizing]`'s "derived numbers are written as derived", and it keeps a structural decision posing as a step. Defensible, smaller, and easy to reverse. I lean against it.
- **C. An ulp-tolerant ceiling:** treat a quotient within k ulps above a whole number as that number. k has no derivation: the reads measured differ by 1 to about 250 ulps. It is also a tolerance in disguise. Reject. **likely**
- **D. Snap the window with ε:** forbidden by `[tolerance.chordal]` ("never reads ε for sizing"), and rightly so, because it would make counts depend on ε. Reject. **sure**
- **E. Make every stored lift exact:** cannot be done in general (the boolean's equator). Reject. **sure**

**Ratified text this changes (your sign-off):**
- `[mesh.sizing]`'s "other constants" list: `MAX_ANGULAR_STEP` is replaced by the per-turn count floor, with its real reasons (seam copies, period copies, sides under half a turn, 8 chords a turn) in place of "keeps angle unwrapping unambiguous".
- Add one bullet: "a structural floor is a count per turn, rounded to the nearest, applied after the theorem's ceiling".
- `sizing.rs`'s module doc changes from "every count is `ceil_count(span, step)` or a rule applied to one" to name the turn floor as the one such rule for angles. That is a code doc, not ratified text.
- `[tolerance.chordal]` is unchanged.

**Unit 6's acceptance needs no change.** It already demands this: the +14 triangles on the hemisphere boss and the donut less a slab are "greater" with no page promise behind them, so "the arm that breaks the page is fixed for every face it takes". That arm is the count rule, shared with edges. This rule also closes the filed edge row (`a-quarter-arcs-chord-count-sits-on-the-capped-steps-ceiling-edge`). **likely**

**Yours to decide:**
1. The recommended rule or B.
2. Whether 8 per turn stays the floor. Nothing on the page needs exactly 8, but changing it is a separate density choice.

## For the orchestrator

- **Context missing or assumed:**
  - I did not read `cert.rs`'s bounds for small-angle assumptions; the addendum flags this as unchecked. `rg` found no π/4 or `FRAC_PI_4` in `cert.rs`, but that is weak evidence. Check it before landing.
  - The spindle differences in the measurement are untraced. My guess is the same mechanism (its rows go through the same `rows_at_steps` arm), but that is unverified.
- **Errors in the brief:**
  - The brief calls the cap "structural" as if that settled its value. On the head its stated reason (unwrapping by continuity) belongs mainly to `walk::loop_polygon`, which this unit retires. Its live dependents are the ones listed in the For Ev section, each a count-per-turn claim: `repeat_columns`' doc and the test near `trimmed.rs:5514`, `join.rs`'s "copy" paragraph, and `work/tesslane/a-torus-faces-v-period-copies-are-held-off-678-by-the-row-cap-alone.md`.
  - The `[mesh.sizing]` README line naming the cap's reason should be re-worded whichever option lands.
- **Knock-on sites:**
  - `chart_table::lattice_steps`: the torus and spindle `cap_angular`.
  - The cone row step `lever * hu` reads the capped `hu`. Under the recommendation it should read the realized column width `(u1 − u0)/nu`; "square in 3-D" is a statement about realized cells.
  - `sphere_grid_steps`' aspect logic reads capped `sagitta_step`s.
  - `torus_grid_steps`' doc paragraph on the capped regime.
  - `correction::first_guess_target`'s doc ("every structural cap").
  - The viewer's `scene.rs` docs at about lines 1042 and 1328, which cite `cap_angular`.
- **Sequencing:** the fold-census precedent fits here. Land the count rule as its own row and PR ahead of unit 6, so unit 6's table then reads equal on the hemisphere boss and the donut, and the fillet bands keep 2.
- **The design fork for Ev is the README clause.** The code change follows from that text.
- **Provenance:**
  - "ε and rounding sit outside this choice" first appears in `ff1f4265bb4`, `[ev]` S29, "Ev's review"; it was later touched in `0fee77e3e7b`. I did not read the PR thread.
  - The "other constants" README line also comes from `ff1f4265bb4`.
  - The `MAX_ANGULAR_STEP` rationale goes back to `b525c4e8bbf` (M2 PR 6, 2026-07-20). It is agent-written, and I found no sign that Ev chose π/4.
- **Off-question:** the addendum's open item on the lemon wedge is "does the base's 2-triangle mesh fold under the corner read?". It belongs on unit 6's own row, not here.
