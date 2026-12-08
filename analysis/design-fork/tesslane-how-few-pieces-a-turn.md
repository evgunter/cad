# Design fork: how coarse a round thing gets when δ asks for nothing, and what says so (TESSLANE, `how-few-pieces-a-turn-the-angular-cap-can-allow`, after the angular cap, PR 8683)

- Protocol: `docs/DESIGN-FORK-PROTOCOL.md` at `ddd201f411f`.
- Bytes (`od -An -N2 -tu1 /dev/urandom`, drawn 2026-12-08T01:01Z): **220, 59**.
  - Arm byte 220 (not below 86): TWO designers. Label byte 59, odd: the Fable designer is **A**, the Opus designer is **B**.
- The problem statement: `tesslane-how-few-pieces-a-turn-problem.md` (no candidate cures; pasted whole into both prompts). The designers read a detached checkout of `tesslane/ev-pieces-a-turn` @ `b2b87420578` (main with the cap landed, plus the row's measured section).
- Why it is expected to go to Ev: Ev asked for it ("merging now and then looking to decrease N sounds good!", PR 8683, 2026-12-07), the row carries `design: true`, and the measurement leaves more than one viable answer.
- Pending when dispatched, to be forwarded to both designers alike when they land: the N = 5 `sweep` probe (47951951380) and the tour's counts at N = 4 and 3.
- Designers dispatched concurrently 2026-12-08T01:02Z as background subagents of the orchestrator's session, identical prompts (designer.md by path; the problem pasted whole; the checkout read-only): A = agent a6689669210ebffd4 (harness model `fable`), B = agent a3f907ad223b0dd6a (harness model `opus`). Versions per the session's model list: Fable 5.2, Opus 5.5.

## First reports (recorded before any reconciliation; B delivered 2026-12-08T01:07Z, A 01:10Z; files `...-report-A.md`, `...-report-B.md`)

| | answer | one line of argument | confidence | rejected the framing? | proposes changing ratified text? | tokens / tool uses / seconds |
|---|---|---|---|---|---|---|
| A | N is computed from the reason the cap has, `[mesh.winding]`: a triangle with a short side along a circle of a cylinder or cone and its third corner a quarter turn round the axis reads as wound inward, so the cap times a triangle's reach (`1 + BOUNDARY_CLEARANCE` lattice steps) must stay under a quarter turn. `sizing` names the quarter turn once and N is the least count that keeps it: 6 today, 7 when the clearance goes to half a step. The number does not move until the fold refusals at 6 and 5 are traced. | Distance never limits a piece's width; the outward-winding promise does (a computed lemma: the normal's dot with the outward normal at the third corner is h·cos ψ on a cylinder). | likely (the lemma: sure; that the README's reach bound binds in every lane: unsure) | Corrected: the cap is read on every round under about 10·δ at any δ, not only when δ exceeds the body; one number carries a width and a count; the row's by-reading table is partly stale. | Yes: the README's `MAX_ANGULAR_TURNS` line (its kind becomes the winding's width, not "at least eight chords"); one new `[mesh.winding]` bullet. `[tolerance.chordal]` unchanged. | 190,493 / 37 / 440 |
| B | N is structural and computed: each lane that needs a piece narrower than some width states it as a named constant with its reason, and `PIECES_PER_TURN` is the least N ≥ 3 whose cap is under every stated width, checked at compile time. Expects 3, 4 or 5 (unsure); not 8. No lane is rewritten to bring N down. The untraced reds are traced first; the volume rows and count pins are rewritten. | `[tolerance.chordal]` gives the certified mesher no angular criterion, so the only reading of N the text allows is the fewest pieces the code is correct at; 8 was typed, not derived. | likely (the untraced reds: unsure) | Corrected: the question is not "is 8 too high" but that 8 is not derived; the row's by-reading table is stale. | Yes: the README's `MAX_ANGULAR_TURNS` line (N is the least count under every lane's stated width, not a measure of appearance). `[tolerance.chordal]` only under the alternative (keep 8 as a look). | 118,423 / 22 / 292 |

Agreement on first reports: N is derived, never picked, and not for looks (`[tolerance.chordal]`); the README's line is re-worded; the two volume rows assert what is not promised; the pole-circle refusal is a filed defect's; count pins compute from N; the untraced refusals are traced before the number moves; whether a coarse mesh owes anyone a look is the owner's. They differ on what the derivation is: A names one width, the winding's quarter turn over a triangle's reach, and gets 6 (7 after the clearance moves); B has every lane state its own width and expects 3 to 5, naming no winding width.

## Round 1 (sent 2026-12-08T01:11Z; each designer resumed and shown the other's first report whole, identical questions: `...-round1-question.md`)

Round 1 replies (B about 01:11Z, A about 01:12Z; files `...-round1-A.md`, `...-round1-B.md`): positions MOVED and CROSSED, not met.
- B moved to A's first derivation: N from the winding's quarter-turn reach, 6 today and 7 when the clearance goes to half a step; adds that a cone folds before a quarter turn and `reach_graded` covers it; signs a `[mesh.winding]` bullet.
- A moved to B's first final state: each lane states the width it needs, N the least count of three or more under all of them, and a width counts only when breaking it gives a wrong mesh or a refusal the lane cannot cure (a cured fold is `[mesh.sizing]`'s "first guess, a check decides"); withdraws 6/7 and its `[mesh.winding]` bullet, expects 5; notes the N = 5 bored-ball fold runs under a test-only forced-split switch.
- Met on: N computed, not chosen; not a look; the volume rows, count pins and pole-circle cell; the stale table; the traces owed.
- Apart on: whether the winding's reach holds N up (6) or only a width a lane assumes or cannot cure does (5 expected).
- Tokens after round 1: A 203,143 total (first report 190,493); B 130,871 total (first report 118,423).

## Round 2 (2026-12-08 01:13Z)

Dispatched: both designers (the same agents resumed), identical text (`...-round2-question.md`). Shown: each the other's round 1 reply whole. Asked: what moves it now; the rule that admits a width, quoting `[mesh.sizing]`; by reading, whether each lane cures or refuses a fold past a quarter turn at N = 5; whether the row's N = 5 evidence decides; one wording; position, or the split in two sentences.

Round 2 replies (B about 01:14Z, A about 01:15Z; files `...-round2-A.md`, `...-round2-B.md`), each written against the other's ROUND 1 reply:
- B moved to A's round 1 rule: a width holds N up only where a wider piece gives a wrong mesh or a refusal the lane cannot cure; the chart lane cures a fold (a point inside, up to `MAX_FOLD_ROUNDS` = 32), so the boundary reach does not count; the walked lane (`trimmed::walk_face` over `ruled_walk::Rows::walk`) refuses at the first fold with no cure and needs each piece under a quarter turn: N = 5 (likely). Says met.
- A held its round 1 rule and narrowed it: both rules, read as `[mesh.sizing]` reads a step (from a triangle within one cell), give N = 5 through the walked cylinder face; the cylinder's chart arm lays no lattice node, so "cap × (1 + clearance)" describes no face; adds no `[mesh.winding]` bullet. States a split against B's round 1 position (6/7), which B had left by then.
- Both name the same binding width and lane independently; both give Ev the same two questions (a look; the rule that admits a width).
- Tokens after round 2: A 227,760 total; B 151,248 total.

## Round 3 (2026-12-08 01:15Z), a confirmation

Dispatched: both designers (the same agents resumed), identical text (`...-round3-question.md`). Shown: each the other's round 2 reply whole. Asked: met or the one sentence that differs; any sentence of the other's wording it would not sign; anything wrong by reading.

Round 3 replies (both about 01:15Z; files `...-round3-A.md`, `...-round3-B.md`): both MET, no one moved.
- Each signs the other's README wording; B prefers A's round 2 wording because it names a walked *cylinder* face (a walked cone can fold at other angles, so the cone is a class of faces, not a width). B's precision: the fold comes at a corner a quarter turn from the midpoint of the opposite side.
- Both give Ev the same two questions: (a) is how round a thing looks, at a δ that asks nothing of it, any concern of the certified mesher (no); (b) does a width hold N up only where a wider piece gives a wrong mesh or a refusal the lane cannot cure (yes).
- Precisions for the orchestrator: `AnalyticRow::lattice_rows` lays one row on a cylinder strip whose boundary lies on one meridian, so "the cylinder's chart arm lays no node" is slightly too strong (it does not revive 6: that triangle is in the chart arm, which cures folds); "walked lane" and "chart lane" are one route (`tessellate::Route::Chart` → `trimmed::tessellate_trimmed`), so the quarter turn's named constant belongs beside `walk_face` in `trimmed.rs`.
- Tokens after round 3: A 232,961 total; B 157,931 total.

**Reconciliation ends: an AGREED recommendation, after three rounds** (round 1 crossed, round 2 met in substance, round 3 confirmed with no one moving). The rule: a width holds N up only where a wider piece gives a wrong mesh or a refusal the lane cannot cure. The binding width: a walked cylinder face's quarter turn (`trimmed::walk_face`). The expected value: N = 5, likely, pending the traces. Mapping (unchanged from the dispatch record above): A = Fable 5.2, B = Opus 5.5.

## Round 4 (2026-12-08T02:00Z), reopened by measurement after the `[ev]` PR (8752) opened

The traces lane (an implementer, Opus 5.5, session_01BJC3B4J3mf6vsB9KZ8qE1K) pushed traces 1 to 4 (`tesslane/pieces-a-turn-traces` @ 5a592e7c391). The walked cylinder's quarter turn is confirmed as a width (folds at 4, not reachable at 5), but a chart-arm torus face (a torus less a box) refuses naturally at N = 5 with its fold cure exhausted, and takes no round at 6 or 8. Dispatched: both designers (the same agents resumed by SendMessage, after a container restart), identical text (`...-round4-question.md`): the lane's section whole and the row it filed. Asked: what moves; whether the torus refusal is a width or a defect of the cure and what measurement decides; the value; the clause; Ev's questions. PR 8752's body was corrected first (by reading 5, traced 6).

Round 4 replies (B about 02:04Z, A about 02:07Z; neither saw the other's; files `...-round4-A.md`, `...-round4-B.md`): both reached the same reading independently.
- Both: the torus refusal at N = 5 is likely not a width but a defect of the frustum's class (a triangle on a rim chord whose third corner lies past the chord's midpoint radius; the chart arm's cure inserts a point nearer the rim, further out still, and walks onto the rim); it is reached at every N on a thin enough tube (r/R under about 0.13 at N = 8); the value stays 5 if a thin torus refuses at N = 8, and is 6 if not; the rule gains a clause (a refusal reachable at every N, a fold whose width shrinks with the body's proportions, is a defect and not a width); both defects are cured before N moves.
- A adds: its own error (the "test switch" reading of the N = 5 refusal was not traced); the filed thin-torus row may be this class at N = 8 already; a sweep of the box's position, not one cell; the cure touches the README's clearance bullet, so its design is Ev's.
- They differ in the clause's wording only (B keeps "One width binds: a quarter turn"; A drops "One binds" for "Stated today: the walk's quarter turn").
- Tokens after round 4: A 263,047 total (3 tool uses, 213 s this round); B 173,125 total (1 tool use, 86 s).
- The measurement both name was sent to the traces lane (02:05Z, additions 02:08Z).

## Round 5 (2026-12-08T02:06Z), a confirmation

Dispatched: both designers (the same agents resumed), identical text (`...-round5-question.md`), each shown the other's round 4 reply whole. Asked: met or the sentence that differs; one clause wording; Ev's question (b) in one sentence; whether the cure's design is Ev's and which row holds it.

Round 5 replies (B about 02:07Z, A about 02:08Z; files `...-round5-A.md`, `...-round5-B.md`): both MET; no one moved.
- The clause: B signs A's round 4 wording as it stands ("Stated today: the walk's quarter turn", not "One binds": which width binds is the code's assertion to state). A's round 5 wording takes B's defect sentence without its pointer to a work row. The wording carried to the README is A's round 5.
- Ev's question (b): A signs B's round 4 sentence ("…and not where some body reaches that refusal at every N").
- The cure of the rim-chord fold: A says its design is Ev's (a fork with at least three shapes over two lanes, one of which changes what the README's clearance bullet decides); B says it is Ev's only if the cure changes that bullet. Both: weighed by designers first; neither has designed it. Row: A a new row naming the class, with the frustum row and the thin-torus row as witnesses; B the thin-torus row retitled once its instrumented run shows the site, the frustum row kept separate. A's caution: one cell (tube 0.1, x ≥ 0.5) probably meshes without the class being absent; the sweep of the box's face is the instrument.
- Tokens after round 5: A 268,804 total; B 178,324 total.

**Reconciliation ends again: AGREED, after five rounds** (rounds 4 and 5 after the `[ev]` PR opened, on the traces). The rule with its added clause; the walk's quarter turn the one width stated today; the torus refusal at 5 read as a defect of the rim-chord class; the value 5 if a thin torus refuses at N = 8 and 6 if not; both defects cured before N moves. Mapping unchanged: A = Fable 5.2, B = Opus 5.5.
