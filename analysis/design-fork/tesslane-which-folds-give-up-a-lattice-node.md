# Design fork: the lattice-node rule as signed meshes two of the torus row's eight cells (TESSLANE, fork 12)

Protocol: `433c9b18c0` (`docs/DESIGN-FORK-PROTOCOL.md`).

Row: `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md` (P2). Raised by the implementer lane of the rule Ev signed on `[ev]` PR 8761 (fork 11), in its first measurement report (2026-12-14T20:18Z, branch `tesslane/lattice-node-out` at `cb13b8ce26`).

## Draw (2026-12-14T20:19Z)

`od -An -N2 -tu1 /dev/urandom` → **135, 210**.
- First byte 135 ≥ 86 → two designers.
- Second byte 210, even → Opus is A, Fable is B.

Mapping: **A = Opus 5.5, B = Fable 5.2** (versions as dispatched; confirmed from each session's record below once they run).

## Dispatch (2026-12-14T20:20Z)

Both concurrently, same statement: `analysis/tesslane/fork12-problem/problem.md` on branch `analysis/tesslane/fork12-problem` at `3b36893bfd` (the problem, where to look, and the implementer's first report verbatim; no candidate answers of mine). Checkout: `tesslane/lattice-node-out` at `cb13b8ce26`.

- A: session_01BJC3B4epBwwKNpcdsaEjh5, configured model `claude-opus-5-5` (Opus 5.5).
- B: session_01BJC3B4j3vXTKvUJ84qa6cC, configured model `claude-fable-5-2` (Fable 5.2).

## First reports (recorded before any reconciliation; files `…-first-A.md`, `…-first-A-addendum.md`, `…-first-B.md`)

Addendum 1 (the implementer's answers on what "no change" compared and the r 0.05 numbers) went to both alike at 20:22Z, before either reported.

- **A (20:25Z).** Two questions, not one. Widen the trigger: every fold with a lattice node gives up its lattice nodes, a fold with none keeps the centre cure (the signed reason, "the one corner the lane can give up", covers every such fold; the signed trigger is narrower than its reason and the removal makes folds it then sends to a cure known to cycle). The r 0.05 cells stay pinned typed refusals under a row of their own, a later fork. Confidence: likely. Rejected the framing in part: corrected the statement's relayed claim that no third corner clears the chord at r 0.05 (it proves too much; the row's table has thinner cells meshing). Proposes changing ratified text: yes (the second paragraph of "The lattice keeps clear of the boundary").
- **B (20:29Z).** One question, and the answer is not a wider removal. Every refusing cell has the rim's chord count and the face's column count differing by one (computed for every tabled cell, no exception either way). Lay the lattice's lines across an axis through the chord points of a rim that runs along it ("one division"); keep the signed sentence as it is; asks whether the signed removal still earns its place under that. Confidence: likely (the predicate: sure, computed; that it meshes all eight: likely, not run). Rejected the framing: yes (one cause, at the sizing layer; the same correction to the r 0.05 claim). Proposes changing ratified text: yes (one sentence added to "Rim chords use the face's grid step" or to the clearance bullet).

Agreement on the recommended final state: **no**. Both correct the same premise.

## Round 1 (dispatched 2026-12-14T20:30Z)

Each handed the other's first report whole (A also B's; B also A's addendum), via `analysis/tesslane/fork12-problem/round1-for-{A,B}.md` at `bfa3d07e44`, with the list of measurements the implementer's probe is running (count predicate; columns at the rim's chord points hacked; the wide removal exactly; the columns hack over the suites; third corners; two rims chorded differently).

### Round 1 answers (files `…-round1-A.md`, `…-round1-B.md`)

- **B (20:31Z):** moved. Now both changes as one final state: aligned columns at the cause, and the removal's trigger widened to every lattice node of a fold (takes A's argument that the signed removal makes folds it sends to a cure that cycles). Holds: one question, not two (the count predicate covers tube 0.05); removal alone is fragile (computed: the equator clears the chord by 0.0077 at tube 0.1 and not below tube 0.096). Asked for tubes 0.09 and 0.095.
- **A (20:31Z):** moved. Now holds B's first answer: aligned columns (checked the predicate by hand on four cells; it explains the r 0.02 cells its own reading could not). Withdraws the wider trigger as a cure; keeps it only as text conditional on the suites measurement: the signed removal stays for now, struck if no face takes a removal round once columns are aligned, widened only if a removal then leaves a fold of lattice nodes. Asked for: every arm with a rim along an axis, the outer half, cells near a count boundary.

Both now hold aligned columns. They differ on the removal: B widens it now, A keeps it as signed pending the measurement. Positions moved and did not meet.

## Round 2 (dispatched 2026-12-14T20:32Z)

Each handed the other's round 1 answer whole (`round2-for-{A,B}.md` at `dd512d3184`), asked for one final state written as a conditional on the measurements, each branch written out.

### Round 2 answers (files `…-round2-A.md`, `…-round2-B.md`)

- **A (20:32Z):** concedes one question, one cause; takes B's fragility arithmetic (the equator clears the widest chord by 0.004 at tube 0.1, not below 0.096). Writes the conditional: the rim sentence always (scoped to the arms measured clean); removal KEPT with the any-node wording if some face meshes with it and refuses without, at δ 1e9 or 1, with columns aligned; STRUCK whole otherwise. Leans strike. Will not sign an unconditional "every lattice node of a fold is taken out".
- **B (20:32Z):** withdraws "widen now"; signs A's rim sentence word for word; strike if no face takes a removal round with columns aligned; else the any-node wording unless it is measured to cost an outcome; else as signed. Will not sign "widened only if a removal is seen leaving a fold that cycles".

Both moved. One clause open: strike when no face takes a removal round (B), or when no face needs removal for its outcome (A).

## Round 3 (dispatched 2026-12-14T20:33Z)

Each handed the other's round 2 answer whole (`round3-for-{A,B}.md` at `b5e936edb0`) with the orchestrator's reading of what is agreed, asked to confirm or correct it, settle or state the one clause, and write the final `For Ev` with the measurements as named blanks.

### Round 3 answers (files `…-round3-A.md`, `…-round3-B.md`)

- **A (20:33Z):** confirms the reading; signs B's second and third branches word for word; holds "strike when no face needs removal for its outcome"; would move on a face where removal off costs correction rounds or nears the fold budget. Wrote the split as a two-line choice in case neither moved.
- **B (20:33Z):** confirms the reading; **signs A's strike test**; two small amendments (the branch condition read at every δ run, not δ 1e9 and 1 only; "can be wound" for "is wound" in the rim sentence's last clause, on A's round 2 wording).

## Round 4 (20:34Z, A only, inline)

A asked to sign or refuse B's two amendments. If it signs, the designers agree and the recommendation waits only on the implementer's measurements.

Times above are the session messages' queue times where a designer's answer is quoted, and `date -u` at dispatch for the rounds (the round headings were first written a few minutes ahead of the clock and are corrected here).

### Round 4 answer (file `…-round4-A.md`, 20:34Z)

A signs both amendments. **The designers agree after four rounds**: the rim sentence (B's amended wording of A's round 2 text); strike the removal paragraph when, with columns aligned, no face needs removal for its outcome at any δ run; else the any-node wording (budget gone), or the signed wording if the any-node one is measured to cost an outcome. The whole answer is conditional on the implementer's measurements, which both asked for and neither has seen.

## Measurements relayed (2026-12-14T20:44Z)

- Addenda 2 and 3 (M-a, M-b) committed on `analysis/tesslane/fork12-problem` @ 370824b7cd and sent to A and B in one identical message at priority now. M-a: the count predicate holds on 129 of 130 cells; the exception is r 0.02 c 0.95 (7 chords, 7 columns, refuses). M-b: with columns on the rim's chord points all ten cells mesh at five δ, removal on and off, no round on any face. Asked each: does the recommendation stand, change or fall; is a further measurement needed. `For Ev` not to be rewritten until M-d and M-h are in.

### Answers on M-a and M-b (files `…-MaMb-A.md`, `…-MaMb-B.md`, both queued 20:45Z)

Both: **the recommendation stands, the README sentence is unchanged, the stated cause is corrected.** The cause is a lattice node at an azimuth inside a rim chord's span and past that chord's line; a count mismatch is the usual way to get one, and on a thin tube (r 0.02) a window that overhangs the rim's ends by 4° does it with equal counts. Each computed this from the lane's numbers; neither ran anything. B withdraws "where the counts are equal nothing folds at any thickness". Both ask for: the corrected predicate over the 130 cells on main; thinner tubes on main and under the hack. B also asks for an overhang longer than one column step, and the odd cell on the row's own commit. No position moved against the other's.

### M-c and M-d relayed (2026-12-14T20:52Z)

Addendum 4 on `analysis/tesslane/fork12-problem` @ b41e2522ca, sent to A and B in one identical message. As the implementer reports it: the wide spelling and the boundary-corner spelling differ in nothing logged; with the columns hack no face of the ci set, the pole map or the cells needs a removal round to mesh (the hack is torus-only; the map's sphere faces still take removal, 30 meshings, and mesh the same 39 of 48 without it). Asked of each: which branch of the signed strike test this selects; which outstanding measurements block the question to Ev; the final `For Ev`; a `For the orchestrator`.

### Answers on M-c and M-d (files `…-McMd-A.md`, `…-McMd-B.md`, queued 20:53Z)

Both: M-d selects **strike** on everything measured, pending the two-rim body; README sentence as signed, scope left to the other arms' run; each wrote a `For Ev` with named blanks. They differ on what must come back before Ev is asked. A: the other arms, the two-rim body, thinner tubes under the hack, the overhang wider than a column, and a log read of rounds on the pole map. B: the two-rim body; the other arms only if the sentence is not scoped to the torus now; nothing else.

### M-e and M-f, and round 5 (2026-12-14T20:54Z)

M-f as the implementer reports it: the two-rim body's inner face at r 0.1 c 0.85 refuses on main, under the signed removal, and under the columns hack with removal off, and meshes under the hack with the signed removal on (one round, two nodes); at r 0.05 nothing measured meshes it; the hack takes columns from both rims (7 and 9 points). That is the last term of the strike test, and it answers the way that keeps the removal, on a face where the hack's columns are not aligned with either rim alone. Round 5 dispatched to both at once (`round5-for-{A,B}.md` @ abf578a06b on the problem branch): each shown the other's answer on M-c and M-d and addenda 5 and 6; asked for the final state of the rim sentence, the removal paragraph and that face, what moved it, and whether it holds its own blocking list. Further measurements asked of the implementer are listed at the end of addendum 6.

### Round 5 answers (files `…-round5-A.md` queued 20:55Z, `…-round5-B.md` queued 20:56Z)

Both moved, apart. Both read M-f as the cause again (two rims chorded at different points admit no columns at both rims' chord ends). **A** widens the rule to the rims (each rim's chords cut at the other rims' points; the lattice through all of them), makes the two-rim face part of this fork, and strikes the removal if a body with rims cut alike meshes without it; takes B's shorter blocking list. **B withdraws strike**: rim sentence as signed, removal kept in the every-lattice-node wording as what clears a node another rim's chord still catches, the thin two-rim face a row and the rims agreeing a later fork; back to strike only if columns from either single rim mesh the body without removal. Both asked for the rims-cut-alike measurement (A blocking, B not); it went to the front of the implementer's list at 20:56Z.

### Round 6 dispatched (2026-12-14T20:57Z)

To both at once, `round6-for-{A,B}.md` @ eb8630b9c3: each shown the other's round 5; asked to compare the two final states on the merits for each result the rims-cut-alike body can give, and to give one text or state the split in two sentences.

### Round 6 answers (files `…-round6-A.md`, `…-round6-B.md`, both queued 20:58Z)

**They meet, conditionally on the rims-cut-alike body.** B moved; A held.

- **If that body meshes with removal off:** both hold A's final state (each rim's chords cut at the face's other rims' chord points along the same axis; the lattice through all of them; the removal paragraph struck with its code). B gives the one text, A's sentence with a scope left blank for a count to fill ("On a torus face," or nothing). Neither would ask Ev on that body alone: both want the cut counted over the ci set first (A: ci set and pole map, removal off, outcomes, rounds, triangle counts, chord points added and on which surfaces; B: the ci set and the other arms with a rim along a chart axis, faces with two such rims whose points differ by surface kind, points added after closure, outcomes and triangle counts), and Ev asked once with cut, columns and strike together. B wants `For Ev` to say that the cut makes some meshes finer by the counted amount, that it revisits "one chord count for both rims" which fork 11 recorded as not chosen, and that it strikes a rule signed on PR 8761 the same day.
- **If it refuses either way:** rim sentence stays one-rim, the two-rim face is a row; the removal turns on the single-rim runs. B's wording of the condition (A's with one word fixed, not yet shown to A): keep if either single-rim choice meshes tube 0.1 only with the removal, strike if both mesh without it or both refuse with it.
- **If it meshes only with the removal:** both take B's round-5 state (one-rim sentence, removal kept in the every-lattice-node wording, the thin two-rim face a row). A adds a line to that row: cut plus removal meshed it.

Each also stated the split as Ev should read it if the question had to go before the count; not needed while the count is minutes away. Run order asked of the implementer (B's, which A's agrees with): the rims-cut-alike body, then the count, then the other arms; the single-rim runs only if the body refuses.

### The rims chorded alike measured, and round 7 dispatched (2026-12-14T21:08Z)

As the implementer reports it (addendum 7 on the problem branch @ cec59141d9): with each rim of the two-rim face cut at the other rim's chord azimuths and the columns at the union, all 24 runs mesh (tube 0.1 and 0.05, c 0.8 and 0.85, three δ, removal off and signed), no fold, removal or correction round on any face, 226 triangles in every run. The rims go from 8 and 6 chords to 14 and 12; only 180° was common before. That is the case in which both round 6 answers hold the same final state.

Round 7 to both at once (`round7-for-{A,B}.md` @ 4173922d70): each shown the other's round 6 word for word; asked whether the orchestrator's reading (they agree) is right, to fix before the count lands what the count must show for the sentence to bind every arm, to be scoped to the torus, or to be withdrawn, whether anything else is needed before Ev is asked, and for the `For Ev` with blanks for the count. The implementer's next run is the count over the ci set and the pole map.

### Round 7 answers (files `…-round7-A.md`, `…-round7-B.md`, both queued 21:08Z)

**Agreed.** Both confirm the orchestrator's reading: one final state (rims and lattice on one division, each rim cut at the face's other rims' chord points, the removal struck with its code), Ev asked once, after the count. Each takes points from the other (A: differing rims are ordinary, and the text must say it revisits fork 11's "one chord count for both rims"; B: the removal does not make the which-rim choice harmless). Both drop the single-rim runs, the thin tubes and the rest as not able to change the text. Both require the count to run with the columns laid through rim points on every arm it cuts (the other arms' columns run folded in), or the sentence is scoped to the torus.

**What the count must show, fixed before it landed.** Both gave a rule; they agree in form and differ in three figures. Recorded here as the stricter of each, which both said they would sign (A: "I'd take the other designer's if they state different ones now"; B: "anything from 5% to 20%"):
- outcomes: a face that meshes today and refuses, fails a check or ends a budget under the cut scopes its surface kind out; on a torus face it withdraws the cut (A excepts a refusal whose only cause is a point cut a rounding from an existing one, which is a defect of the probe, listed and not a scope result);
- rounds: fold rounds do not rise (A); no face's rounds rise by more than 2 or come within 4 of a budget (B); correction rounds do not reach 4 or rise by 2 (A); on the torus any of these withdraws;
- triangles: no face more than doubles (both; A allows it on a torus face that folded before); the ci set's total on faces other than torus faces rises by at most 10% (B; A said 25% over all faces); over either on a kind scopes that kind out, and is no ground to withdraw;
- closure: ends on every body, in at most 3 passes (B); adds only chord points of rims in the same run of coaxial faces (A); no rim ends with more points than the sum of the rims it was cut against (B); a closure that does not end or feeds itself withdraws;
- rims agreeing to a rounding and not bit for bit: each listed; a pair with no identity the unit can read (same vertices, same schedule count) withdraws for B and for A leaves the text standing with a rule owed by the unit before landing. **This is the one place the two rules differ in outcome**; it is put to both only if the count finds such a pair.
- a kind with no face the cut touches is said to be not reached, not measured (A); a mend on a face other than a torus face is stated and offsets nothing (B).

Both wrote a `For Ev` with named blanks for the count; the two are the same decision and the same sentence.

### Addendum 8 relayed, and both answers (files `…-add8-A.md`, `…-add8-B.md`, queued 21:08Z)

Addendum 8 (problem branch @ 36131373f2): the single-rim runs, the body's other faces, and the pole map's rounds with removal off against on, as the implementer reports them; sent to both in one identical message, to fold into round 7. Neither moves: the decision and the count's reading stand. Both amend their `For Ev` (the removal is not free on the pole map: each face it fires on takes a correction round it would not otherwise take; no single rim's columns cure the two-rim face). B adds that the wide wording is no longer settled for the fallback (it takes nodes from a face that needs none and doubles its triangles), so if the count withdraws the cut, signed against wide is weighed again; A keeps the wide wording for the fallback unless it costs an outcome. That difference is live only on a withdraw. B asks that the probe label the pole map's cells before a per-face statement goes to Ev (the pairing was by position, inferred).

### The count, first part, and round 8 (2026-12-14T21:32Z)

Addendum 9 (problem branch @ 87467f8c4c): the implementer's plan with its warning (columns through rim points on every arm, unguarded, turned 42 of 424 ci rows red; with its guards, 422, red where the baseline is), and items (1), (5), (6) of the count. As it reports them: the cut acts on 79 of 787 cylinder face meshings with two such rims, 40 of 66 cone, 2 of 127 torus; the sphere and the pole map are not reached; the closure ends in at most 3 passes and no rim passes the union of its run; some rims more than double (13 → 30, 44 → 104). **Item (6) lands on the one place the two round 7 rules differ**: 396 pairs agree to a rounding and not bit for bit, in two tests, with no shared end vertex, and the probe needed two tolerances (a 1e-9 column dedup, and a near-duplicate check within a pass) for faces that mesh today not to come back `UnresolvedWinding`.

Round 8 to both at once, the same five questions: is there an identity the code could read with no tolerance, and which pairs does it cover; if none, a tolerance, something else (the rims of a coaxial run chorded from one division in the first place), or no cut; what each reads from (1) and (5) against its own rule; whether a rule that needs the probe's guards is still the one sentence; whether the strike depends on any of it. The implementer is asked to trace how those rims come to be chorded and where the rounding arises, after items (2) to (4).

### The count, second part, added to round 8 (2026-12-14T21:34Z)

Addendum 10 (problem branch @ e26cf470b9), to both at once with three more questions. As the implementer reports it: over the ci set no face or body that meshes today refuses or fails, no rounds rise, 81 lattice face meshings change (other-than-torus total +1.8%, largest single face 2.00 on a cylinder), the pole map is untouched. Its blind spots, stated first: a seam guard kept the built columns on 127 torus and 267 sphere face meshings (rim columns were laid on 8 torus, 109 cylinder, 2 cone, no sphere); walked cylinder and cone faces are not logged; the slow set was not run. One control went the other way: the two-rim body's inner face has four coaxial rims, the general cut takes its rims to 18 and 14 chords, and tube 0.05 at c 0.8 then refuses where the two-rim cut meshed it. Questions 6 to 8: what scope this run supports by each designer's own rule and what further run it needs; whether that control is the probe's reading of "rim" or evidence about the rule; whether anything rests on digest rows that passed though their meshes moved.

### Round 8, first answers (on addendum 9; files `…-round8-A.md`, `…-round8-B.md`, both queued 21:32Z)

Both reject a tolerance and both keep the sentence's first clause (rims and lattice divide the axis as one). **They part on the means.**
- **A:** there is an identity to read, for pairs whose arcs end at vertices joined on the face by an edge that holds u (a ruling): the face reads each such vertex's u once, from that edge, and a rim's chord point k of n is placed in chart u from those ends, so equal counts and counts in a power-of-two ratio agree bit for bit. The cut stands with those two identities as its means; it falls back (one-rim sentence, removal kept, wide) only if a source pair on the ci set is left uncovered. "One division at the source" is cleaner but a larger question, not to be opened here unless the identities leave pairs uncovered. Asks: per distinct rim pair, whether the end vertices are joined by a u-holding edge, the counts in chords before the cut, and whether the pair exists before the cut or is made by its closure.
- **B:** no identity exists in the chords as made today (each arc divides its own span from its own ends); withdraws the cut as probed; recommends the axis own the division: the turn divided once from the chart's origin at the largest count its rims ask, rims and columns taking those points, compared as integers. Leaves an end vertex within a rounding of a division point, settled by the body's ε (a new reader of ε). Unread: whether the chord schedule's per-piece counts can sit on an anchored division. Order: one division, then the fallback (removal kept, wording reweighed), then the cut with a tolerance.
- Both: sphere and pole map are not measured and the sentence must not claim them; "rim" owes a definition that excludes a side collapsed to a pole or apex; the seam guard is an exception the text must state or the unit must close; the strike does not turn on items (1), (5), (6).
Neither had addendum 10 when it wrote this.

### Round 8, second halves (on addendum 10; files `…-round8b-B.md` queued 21:33Z, `…-round8b-A.md` queued 21:34Z), and round 9 dispatched (2026-12-14T21:43Z)

Both, each without the other's text: **the count supports no scope yet.** Rim columns were laid on few torus and no sphere faces (the seam guard kept the rest on their built columns) and the cut's rims sit mostly on walked faces, which the probe does not log. Both withdraw the digest and byte rows as evidence (their meshes moved and the rows passed). Both name r 0.1 c 0.95 as a second control that went the other way.
- **A:** the strike now depends on a run (R3: columns + cut with removal signed and wide on r 0.1 c 0.95, the two-rim r 0.05 c 0.8 and the implementer's own row that needs the removal); if one meshes only with removal the removal is kept, wide, unless the fold is the probe's. Narrows the sentence: the cut is read only from the rims of faces that lay a lattice, a walked face's rim taking points only where its edge is shared with one. Asks R1 (seam guard lifted) and R2 (walked faces logged, under both cuts), with a pre-stated scope rule (general / torus / withdraw). On the regressed two-rim control: the inner equator is a rim by the definition, and it may be evidence that aligned columns protect only a rim the face lies on the near side of (unsure); R4 (the first folded triangle's corners by boundary edge) tells a probe defect, a fold on the section curve, and evidence about the rule apart.
- **B:** needs the lifted-guard run with walked faces logged and c 0.95 in the controls, for whichever means. The regressed control shows "rim" is undefined (a coaxial line through the middle of a face); three explanations, each with the trace that would tell it. If something had to go to Ev today it would be the one-rim sentence scoped to the torus, the removal left as signed, the two-rim face a row; would rather wait.

Round 9 (problem branch @ 56353b152d, `round9-for-A.md`, `round9-for-B.md`), to both at once: each shown the other's round 8 in full, both halves, word for word; six questions (the other's means weighed; what outcome of the arms and of R1 to R4 would settle it; the sentence; "rim"; the removal for each outcome of R3; what goes to Ev and when). With the implementer, in order: R3, R4, R1, R2, the trace of the rounding-near pairs, what the digest rows hash, and the two tolerance-free arms.

### Addendum 11 relayed (2026-12-14T21:41Z; file `…-guards-polemap-lane.md`)

(The times in the section above, "21:43Z" for round 9's dispatch, were guessed and run a few minutes fast: by the clock round 9 went out between 21:37Z and 21:39Z.)

The implementer's report of 21:40Z, to both at once as addendum 11 (problem branch @ 73d192fd6a), to be read with round 9. As it reports: the seam guard lifted over the ci set turns nothing red and changes no outcome or round (rim columns then on torus 135, sphere 45, cylinder 121, cone 15 face meshings; 228 sphere meshings keep their lattice because their only rims are pole rows), so that guard was the probe's caution; a second guard (a face with no rim point keeps its built lattice) costs rounds on six meshings when lifted, no outcome. The wholly unguarded first run's 42 reds: 30 a broken mesh at the join census (pole-row copies taken as columns, inferred), 5 a refusal or a failed check, 3 a moved pin, 2 expected. The pole map paired by label: all 30 meshings the removal fires on take one correction round they do not take otherwise; no outcome changes.

### Round 9 answers (files `…-round9-A.md`, `…-round9-B.md`, both queued 21:40Z, both written before addendum 11), and round 10 dispatched (2026-12-14T21:43Z)

**The means converge.**
- **A moves to B's means** (one division at the source), keeping its vertex identity for the ends: an end vertex takes its u from the u-holding edge, and the body's ε is read only for what that does not cover. Fallback order: one division, then its own cut, then the one-rim sentence with the removal kept (wide). Sentence: "The rims a face has along one of its chart's axes, and its lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count any rim of its run of coaxial faces asks; each rim takes that division's points inside its arc, together with its own ends, and the lattice's columns are the division's points." Names a second ratified sentence the means touches (a count is the ceiling of a window over a step).
- **B moves part way to A:** takes both identities whatever the means, and A's narrowing to rims a lattice reads; holds one division as the better final state if the schedule admits it, and accepts the cut with identities if it does not or if its arm is clean and one division's is not. Same fallback order. Would not sign the cut clause inside the principle sentence (a means, after "Today's means:"). Computed that the inner-equator rim cannot make the fold (the face's normal there is horizontal), so A's "evidence about the rule" reading is, B thinks, wrong; prediction for R4: no folded triangle has its chord on that rim.
- **Both:** nothing is ready for Ev; "rim" is a boundary edge of nonzero length whose curve on the face holds the other chart coordinate, no exception written; the removal is struck if no cell meshes only with it under the final means. They differ on what is signed if a cell needs the wide removal (A: the wide wording; B: not on that alone), on the sentence's wording, and on the least set of results.

Implementer re-ordered on this: the schedule note first; R3 and R4 on the probe as it stands, guarded and lifted; then the one-division arm with the controls under removal off, signed and wide, the ci set and the map; the identities arm only if the note says no or the arm is not clean.

Round 10 (problem branch @ 88faf8d067, `round10-for-A.md`, `round10-for-B.md`), to both at once: each shown the other's round 9 word for word; six questions (one sentence; the guarantee clause and B's computation; the wide removal; addendum 11 and a rimless face's lattice lines; one least set before Ev and the question; the other ratified sentences the means touches).

### Replies to addendum 11 (files `…-add11-A.md`, `…-add11-B.md`, both queued 21:41Z), and addendum 12 relayed (2026-12-14T21:44Z; files `…-schedule-note-lane.md`, `…-trace6-lane.md`)

- **On addendum 11, both:** the seam face needs no words in the text on this evidence (the guard was the probe's caution), subject to the controls and triangles under the lifted guard; the rim definition (an edge of nonzero length) carries what the guards did at poles and apexes; the pole map's cost of the removal now stands as measured. **They differ on a rimless face:** A would add one clause to today's means ("a face with no such rim keeps its lattice's own columns"); B says no words are owed, since "the rims a face's lattice reads" is empty for such a face, and the unit takes it as a pin. A adds that the sphere can now be named for the columns half and is still not reached for the division across rims.
- **Addendum 12** (problem branch @ e49db4ee9a), to both at once, to fold into round 10, with each one's addendum-11 reply shown to the other (@ c0844acc62). As the implementer reports: one division is feasible for coordinate-line rims of analytic faces without rewriting the chord pass, as a post-pass over the chord pass's parameters; one condition (a rim's edge whose other side reads the span is several pieces at different counts, an exception to read, not counted); three costs (the count ceiling re-checked, the division read after the two floors, the patch memo's key unread). The trace of the rounding-near pairs: each arc divides its own span from its own ends and maps to u by its own expression, so agreement is a coincidence of span ratio and count; the last-place difference arises in `a + Δt·s` and in `phase + t`; and one pair's end vertices sit one ulp apart on one ruling as different vertices, so no recomputation from fractions makes that pair agree.

### Round 10 answers (files `…-round10-B.md` queued 21:44Z, `…-round10-A.md` queued 21:45Z; neither had addendum 12), and round 11 dispatched (2026-12-14T21:46Z)

Both confirm the orchestrator's reading of where they stand. **Now agreed:** the guarantee clause ("no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face"), B taking A's; the narrowing to faces that lay a lattice, A taking B's; the equator argument, A checking B's computation by its own (a rim along which the face's normal is horizontal cannot make this fold; the need is on rims where the normal leans out of the rim's plane); the rule stays uniform over rims, with the narrower need said in the PR body; a rimless face keeps its own lattice; the seam face owes no words; the question for Ev, in near-identical words.
**Still two texts:** whose count sizes the division (B: any rim or lattice of the run; A: any rim among the lattice faces sharing rims); whether a rimless face gets a clause (A) or no words (B); the opening words; a cell that meshes only with the wide removal where the fold is not a node inside a chord's span (A signs wide if it costs no outcome under one division; B only for a fold the signed removal's own gap made, and taking no node from a face that meshes without it).
**New from A:** the sibling unit's lens cut can add a rim chord point the division does not hold (on a cone rim, a chord end with no lattice line); the sibling lane has been asked whether and how often its cut lands on a coordinate-line rim of a lattice face.
Each lists the ratified sentences the means touches (the count-is-a-window bullet, the rim-chords bullet's first paragraph, `MAX_ANGULAR_TURNS`' readers, the coarse-as-possible bullet by citation, the whole-turn paragraph).

Round 11 (problem branch @ 90499a4c8b, `round11-for-A.md`, `round11-for-B.md`), to both at once: each shown the other's round 10 word for word; five short questions (the three wordings; the wide-removal case; the lens cut on a division's rim; addendum 12; the list of ratified sentences).

### Round 10, second messages on addendum 12 (files `…-round10b-A.md`, `…-round10b-B.md`, both queued 21:45Z; they crossed), shown to each other as a round 11 supplement (2026-12-14T21:47Z)

Both: the schedule note passes the gate; one division is the means and the identity arm the fallback only; the note's condition and costs are unit items except for one phrase (whose count sizes the division). **They cross on a rim's end beside a division point:**
- **A** withdraws both the vertex identity and the ε band: a division point closer to a rim's end than `BOUNDARY_CLEARANCE` of the division's step is not laid on that rim, the end serves, the column stays; the clearance bullet's own rule applied to chord points, no new constant.
- **B** considered that rule and rejected it (the lattice line at the dropped point then stands inside the end chord's span by up to that fraction of a step, which is the fold on the thin faces), and reads the body's ε: within ε of a division point the end serves; expects the count not to be zero, since vertices at quarter turns land on division points whenever the count is a multiple of four; Ev told in one line.
- Each has taken the other's earlier position on the rimless face (B now signs A's clause; A now takes "no words" if the means says "its run's division").
Supplement on the problem branch @ 57a3987a15 (`round11-supplement-for-A.md`, `-B.md`). The implementer builds the end rule as a switch and runs the controls under both, logging each rim end's distance to the nearest division point.

### Round 11 answers (files `…-round11-A.md`, `…-round11-B.md`, queued 21:46Z, before the supplement; `…-round11b-B.md` 21:47Z and `…-round11b-A.md` 21:48Z, on the supplement), and round 12 dispatched (2026-12-14T21:50Z)

- **Wording:** in the first answers each took the other's on the opening, the count and the rimless face, so the texts crossed without disagreeing; in the supplement replies they crossed again on the rimless face (B: "its run's division points", no clause, and will not swap again; A: the clause) and each offered one phrase for the count (B: "any rim asks", a rim's count read after the floors; A: "anything in its run asks, rims and lattices alike").
- **A rim's end beside a division point:** A withdraws its clearance rule on B's objection (the column kept there stands inside the end chord's span; B computes a fold for tubes under about 0.03 of the ring with the end 2.8° before a division point) and proposes a third state: the point is laid neither on that rim nor as a line of the faces the rim bounds, the end serves, no ε, no sliver, a column gap beside the end. B holds the ε rule (guarantee true to within ε; a new reader of ε; short end pieces laid as they are), and had written of dropping the column, before seeing A's form, that it leaves a gap two steps wide over the angular cap. Both drop the vertex identity. B names constructed thin-tube cells that separate the rules.
- **The wide removal:** nearly one rule (both: signed if it costs no outcome against the signed wording under one division; they differ on whether rounds and triangles on faces that need no removal are a condition, and on the node count).
- **The lens cut:** B: no conflict under the guarantee as worded (a cut splits a chord; every lattice line stays at a chord's end), the division first and the cut after. A: the cut's point joins the run's lines.
- Both sign each other's list of ratified sentences the means touches, with additions.

Implementer: the end rule built as a switch (ε; line dropped on the bounded faces; column kept as a control), run on the controls, B's constructed cells and the ci set; the patch memo's key read before any arm result is reported.

Round 12 (problem branch @ 0e30965e74, `round12-for-A.md`, `round12-for-B.md`), to both at once: each shown the other's round 11 and supplement reply word for word; one composite sentence set down by the orchestrator from wordings each has signed, for yes or the fewest words changed; the end rule to be fixed before the run; one rule for the wide removal; each to answer the other's lens-cut argument.

### Addendum 13 relayed: R3 on the cut probe (2026-12-14T21:51Z; file `…-R3-lane.md`)

The implementer's report of 21:49Z, to both at once (problem branch @ c103345b6b), to fold into round 12. As it reports: with the seam guard lifted both regressed controls (tube 0.1 at c 0.95; the two-rim body at tube 0.05, c 0.8) mesh at every δ with no round on any torus face, with the removal off, signed and wide alike; guarded, each refuses in places, both faces having sat behind the guard on their built columns. The implementer's own row's body (a small ball near a unit ball's pole) meshes with the removal off at every δ; its row asserts that a removal runs, not that the body needs one. So under the cut probe with the guard lifted nothing on the three bodies meshes only with the removal. Not under the one-division arm; run before the patch memo's key was read. R4 on the guarded probe dropped (it would explain the probe's caution only).

### Round 12 answers (files `…-round12-B.md` and `…-round12b-B.md` queued 21:50Z, `…-round12-A.md` 21:51Z), and round 13 dispatched (2026-12-14T21:52Z)

- **One sentence.** Both answer yes to the composite as written ("rims and lattices alike" kept as a safeguard; the rimless clause in).
- **The lens cut: agreed.** A withdraws the conflict on B's argument: a cut splits a chord, the lines stay at chord ends, no chord has a line inside its span; the division first, the cut after, its point a chord point of that rim only. Still owed by the sibling lane: whether a foot falls within ε of a division point.
- **The end rule: crossed.** A withdraws its line-dropped rule for ε (the window usually runs past the rim's end, the gap is then two steps, breaking per-chord sizing and the angular cap), and would add a derived floor if slivers do not resolve. B, before seeing that: signs line-dropped if it is no worse than ε anywhere, ε if line-dropped fails where the face runs past the end and slivers mesh, and line-dropped if both are clean "with the other designer"; adds a wide-gap cell to the run. B reconciles the two gap figures (a step and a sixteenth where the face ends at the rim's end; up to two steps where it runs past).
- **The wide removal: nearly one rule.** Both: the fold must be one the signed removal's own gap made, and wide must cost no outcome against signed under one division. B makes nodes and rounds on faces meshing under both a condition; A reports them in the PR body (taking B's round 11 offer).
- **On addendum 13 (B):** both regressed controls were the probe's seam guard; nothing measured needs the removal; the strike is the provisional branch, to be told to Ev only on the one-division arm's own run; R4 leaves the least set.

Round 13 (problem branch @ 23e3fae9bd), to both at once: each shown the other's round 12 word for word; the end rule for each outcome of the run now that its proposer has withdrawn line-dropped; the wide removal's third condition; and each asked for its `For Ev` section in full, bracketed where the one-division run fills a figure or a branch.

### A on addendum 13 (file `…-round12b-A.md`, queued 21:51Z), and addendum 14 relayed: R4 on the guarded probe (2026-12-14T21:53Z; file `…-R4-lane.md`)

- **A on R3:** it selects the strike, on the cut probe; to be re-read on the one-division arm; taken as evidence once the implementer says those runs could not have been served from the patch memo. R4 leaves the least set. Same reading as B's.
- **Addendum 14** (problem branch @ d15cbfb6fc), to both at once, for the PR body. As the implementer reports, on the count's guarded run at δ 1: on tube 0.1 at c 0.95 the first fold is a lattice node on a built column standing inside a chord of the v 90° rim, 1.23° from its middle, the face having sat behind the seam guard (a column missing: the probe's defect). On the two-rim body at tube 0.05, c 0.8 the first fold has no side on the v 180° rim (its boundary corners are that arc's own end vertex and a point of the seam ruling; the side between them is a diagonal across a polygon corner), and no corner is an end vertex imported from another rim; the node is on a built column the guard kept. So the prediction both designers made holds on these two cells: no folded triangle has its chord on the v 180° rim.

### Round 13 answers (files `…-round13-A.md`, `…-round13-B.md`, both queued 21:52Z; `…-round13b-A.md` 21:53Z on addendum 14): the designers agree

- **The end rule: agreed, ε.** Neither puts line-dropped first (B withdraws "if both are clean, line-dropped"; A: its gap can reach two steps past a rim's end, a breach of the angular cap, which a few clean cells cannot vouch for). If the sliver cells do not mesh: ε with a floor derived from the fold read's own resolution at that triangle, signed by both only if it is far below a sixteenth of a step; otherwise another round.
- **The wide removal: agreed in substance, crossed in form once more** (A now signs (iii) as a condition; B now signs the report-only form; each says either would do). The orchestrator records the superset, which both have signed parts of and neither refuses: (i), (ii), (iii) as conditions, and the nodes, rounds and triangles reported in the PR body. It acts only if the one-division run finds a cell that meshes with the removal and refuses without.
- **Each wrote its `For Ev` in full**, bracketed where the one-division run fills a figure or a branch, with the list of brackets that, filled the wrong way, send it back for another round. Both: two changes asked of Ev (the sentence added; the removal paragraph struck), the composite sentence word for word, the terms, the costs (finer meshes; a new reader of ε; a rule wider than the need), the other ratified sentences touched, the lens cut checked.
- **A on addendum 14 (R4):** cell (i) bears out the guard as cause. Cell (ii) bears out the equator prediction and shows a fold the guarantee does not speak to (a corner triangle beside an interior rim's end vertex); under the cut that end was imported as a column, under one division it is not, so the fold could return: the two-rim body at tube 0.05, c 0.8 is a must-watch in the one-division run and joins A's send-back list.
- B, for the orchestrator: the rim's definition is in the terms and nowhere on the page; it wants a home in the README and the PR should show which.

**Reconciliation stands here until the one-division run reports**: one sentence, one definition, one order of means, one end rule, one rule for the removal, each `For Ev` written. The run's results go to both as an addendum, and each fills its brackets or asks for another round.

### Round 14 dispatched: the ε end rule against ratified text (2026-12-14T21:56Z)

Drafting the README edit, the orchestrator read the agreed end rule against `docs/DESIGN.md` D4 `[tolerance.chordal]` ("The mesh layer never reads ε for sizing … an ε flip can never move emitted coordinates with δ held fixed"), `[mesh.sizing]`'s count bullet ("no ε is read") and the winding section's "No ε is read. The mesh stays a function of (body, δ)". Under the ε end rule whether a chord point is laid depends on ε with δ fixed. One designer had said in round 10 that DESIGN's rule for a new reader of ε was unread. Put to both as a premise check, the same text (problem branch @ e2200fe50b, `round14.md`): whether the reading is right and whose words the rule is; the end rule as a final state with that text in view (the ε rule with the three sentences changed; a rule reading no ε, the end serving within the fold read's own resolution, which one of them had named as the floor; every point laid and the existing reads left to refuse); what the sliver cells must show; the lines of each `For Ev` this changes. The implementer builds the no-ε states into the end-rule switch and re-runs each at two ε with δ fixed.

## B on addendum 14 (received 2026-12-14T21:54Z; recorded 22:01Z)

Full text: `tesslane-which-folds-give-up-a-lattice-node-round13b-B.md`.

- Cell (i) bears out the guard as cause; no fold on the v 180° rim.
- Cell (ii)'s fold is not a line inside a rim chord's span: it is a rim's
  end vertex with no lattice line through it, inside the span of a
  lattice row's edge (B's arithmetic, nothing run). The cut probe meshed
  the cell because it imported that end vertex and made it a column.
- **Prediction fixed before the arm reports:** under one division the
  two-rim body at tube 0.05 refuses again at c 0.8, and probably c 0.85;
  the tube-0.1 two-rim cells and all one-rim cells mesh.
- If it holds: the guarantee is true and not sufficient; the fuller rule
  is "the run's lines are the division's points and its rims' ends",
  ends shared across the run, which brings back an identity for two ends
  within a rounding of each other and short pieces on every rim of the
  run. B does not rewrite the sentence on a prediction.
- Relayed to A word for word as `round14-supplement-for-A.md` on the
  problem branch, with four questions folded into round 14. The lane was
  asked for the two cells and the ends-shared variant.

## Round 14 in (both received 2026-12-14T21:57Z; recorded 22:10Z)

Full texts: `…-round14-A.md`, `…-round14-B.md`.

- **Both withdraw the ε end rule.** Both read it as ε read for sizing
  and an ε flip moving emitted coordinates, against `[tolerance.chordal]`
  and the README's two sentences. Neither would put a change to D4
  before Ev.
- **Both now hold:** an end the mesher cannot tell from a division point
  serves and the point is not laid; no ε is read; the mesh stays a
  function of (body, δ).
- **Differ on the quantity:** A names the winding read's allowance
  (`cert::rounding_allowance`), widened to the largest resolution among
  the reads that touch the triangle if a laid sliver refuses. B says
  reuse what the triangulation already applies to two chart points, to
  be read by the lane first.
- **Both reject lay-every-point** (the notched pipe's one-ulp end would
  come back `UnresolvedWinding`; both predict it, neither ran it) and
  keep it as a control.
- Provenance, shallow reads only: the DESIGN sentence reaches a graft at
  PR 1041 and an agent editing pass; the README's winding-section
  sentence arrived through an `[ev]` PR (fork row 269); the count
  bullet's in an agent commit. Not traced to Ev's own words. My
  full-history `git log -S` did not finish in 280 s.
- Each shown the other's reply (`round14-other-for-{A,B}.md`), asked for
  one phrase for the end rule and for today's means, and the union of
  the measurement lists.

(Correction: the section above headed "Round 14 in" says "recorded
22:10Z"; the clock read 22:07Z when it was written.)

## A on B's addendum-14 reply, and the arm's controls (recorded 2026-12-14T22:08Z)

Full texts: `…-round14b-A.md` (received 22:01Z), `…-arm-controls-lane.md`
(received 22:01Z).

- **A accepts B's reading of cell (ii)** and withdraws its round-12 line
  as general. A's prediction: the two-rim body at tube 0.05 refuses with
  the removal off and meshes with the signed removal. A's final states
  if the fold comes back: (a) one division plus the removal as signed
  (first choice, the strike withdrawn); (b) B's ends shared across the
  run; (c) ends as lines on their own face only.
- **The lane's arm, controls (lane's figures, unchecked):** all 10
  one-rim cells and all 4 two-rim cells mesh at five δ under removal
  off, signed and wide, with no round on any torus face and identical
  triangle counts across the three. The δ row's body meshes under all
  three. The two-rim body at tube 0.05, c 0.8 and 0.85 meshes with the
  removal off: **both designers' prediction did not hold on these
  cells.** Run counts there are 12 and 14 (driven by the short section
  arcs), not 8. Shortest end piece 0.0127 of a step, no round. The ε
  comparison in the arm as built fired 0 times.
- Relayed as `addendum-15.md` to both, with A's message shown to B
  (`round14b-other-for-B.md`). Lane asked for a constructed mid-step
  cell, the ends-shared variant and the memo statement.

## Round 14 closed on the end rule; addendum 15 answered; the arm over the ci set (recorded 2026-12-14T22:14Z)

Full texts: `…-round14c-{A,B}.md` (22:08Z), `…-add15-{A,B}.md` (22:10Z),
`…-arm-ci-lane.md` (22:12Z).

- **End rule: one text, both.** "a division point that the fold read
  cannot tell from a rim's end is not laid, and the end serves";
  today's means `cert::rounding_allowance` in space, coarser only if
  a laid sliver above it refuses. B read `cdt.rs`'s coordinate floor
  and withdrew its own candidate (it is not a nearness test). No ε.
- **The count: both, independently, on addendum 15.** The arm's
  n = max ⌈count·2π/span⌉ is inflated by one-chord short arcs; the
  means should read "at the finest step anything in its run asks".
  Both say the two-rim controls' clean result is at a count the rule
  should not produce, and both keep the prediction for n = 8.
- **Order if the fold comes back: split, waiting on the run.**
  A: (a) one division + the signed removal, (c), (b). B: (c), (b), (a),
  naming a tube-0.02 cell the signed removal would not fire on.
- **Strike: provisional for both**, on the two-rim cells at the
  corrected n, the ci set, the pole map and the memo statement.
- **The lane over the ci set (its figures, unchecked, at the inflated
  n):** no face changes outcome; 3 moved pins; 1 probe artifact; 1
  `check_mesh` failure (a bitwise-duplicate position, cause inferred
  not traced); one correction round rises; 104 rims where two faces
  read different u at one t (the chart origin is per face);
  `repeat_columns` not composed; its own TAU·k/n defect fixed.
- Sent to both as `addendum-16-for-{A,B}.md`: four questions (the
  run's origin, the duplicate position, `repeat_columns`, exactness at
  the turn's ends) and each the other's two messages. Lane told: memo
  statement, the corrected count, the predicted cells with variants (b)
  and (c), the origin mismatch, a trace of the duplicate, then E-res.

## Addendum 16 answered; the near pairs' trace; the digest rows (recorded 2026-12-14T22:17Z)

Full texts: `…-add16-{A,B}.md` (22:15Z), `…-ghi-lane.md` (22:15Z),
`…-digest-rows-lane.md` (22:16Z).

- **Agreed:** the duplicate position is the end rule's case in space if
  the vertex is the rim's own end, a different case if not (both wait
  for the trace); `repeat_columns` and exactness at the turn's ends
  are the unit's, a row each, no word in the sentence; the inflated-n
  figures go nowhere; strike provisional.
- **Differ on the run's origin.** A: "in equal angles about its axis",
  every run coaxial. B: one set of points on each shared rim, laid in
  one face's chart and read into the others through shared rims; not
  "about the shared axis" (a torus's meridian circle shared with a
  pipe's end circle); can the offsets fail to close round a loop.
  Each shown the other's, with the bent pipe named, as
  `addendum-17-for-{A,B}.md`.
- B: the `patch_memo` row is not a probe artifact (the unit will read
  every analytic face's lift); it is a row the PR edits.
- **Lane, the near pairs under the cut probe (its figures):** every
  source pair's rim ends are joined by a u-holding edge and bit-equal
  to it, except rim 18v1's end at the π/2 ruling, one ulp off; source
  pairs' counts are equal or in ratio 2; every 40/79 pair is
  closure-made.
- **Lane, the digest rows (read in code):** `r1_probe_corpus_hashes`
  and `r2_byte_stability_report` print hashes and pin nothing; they go
  red only when a body refuses. A row for me to file.

## Addendum 17 answered (recorded 2026-12-14T22:18Z)

Full texts: `…-add17-A.md` (22:17Z), `…-add17-B.md` (22:18Z). The two
crossed.

- **A withdraws "every run is coaxial"** on the bent pipe and takes B's
  position. A's fragment: "the run's rims are divided once, at the
  finest step anything in its run asks, rims and lattices alike (…),
  and every face of the run reads that one division in its own chart;
  …"; "the axis is divided once" goes. Means: laid in one face's chart,
  chosen from the body's geometry and keys, carried through each shared
  rim's fixed offset and direction; a run where two routes disagree is
  counted and not claimed.
- **B's fragment** keeps "the axis is divided once, into equal parts, at
  the finest step…"; means: one face's chart fixes where the parts
  fall, every other face reads the same points through the rims it
  shares; the face chosen from the run's geometry and keys. B adds: a
  pipe closing on itself out of plane carries the tube angle round the
  loop and need not close, so the rule does not claim such a run; the
  unit refuses it typed or leaves one rim outside the division; one
  line in the PR body.
- Same final state, two wordings. B was sent A's text for yes or the
  fewest words (`addendum-17-other-for-B.md`) as B's own crossed it.

## The sentence has no open words between the designers (recorded 2026-12-14T22:19Z)

B answered `addendum-17-other-for-B.md`: A's text stands, yes as written (`…-add17b-B.md`, 22:18Z). The text as it now stands, assembled by the orchestrator from the pieces both signed (round 12's composite; round 14's end rule; addendum 15's count; addendum 17's origin):

> The rims a face's lattice reads along one of its chart's axes, and
> that lattice, divide that axis as one: no line of the lattice falls
> inside a rim chord's span, where a triangle on that chord can be
> wound against the face. Today's means: the run's rims are divided
> once, at the finest step anything in its run asks, rims and lattices
> alike (a run being the lattice faces joined through shared rims), and
> every face of the run reads that one division in its own chart; each
> rim takes the division's points inside its arc, together with its own
> ends; a division point that the fold read cannot tell from a rim's
> end is not laid, and the end serves; and the lattice's lines across
> that axis are its run's division points. A face with no such rim
> keeps its lattice's own columns.

Means beneath it, for the unit's docs and the PR body: the division is
laid in one face's chart, chosen from the body's geometry and keys and
never by the order faces are visited, and carried into each other
face's chart through the fixed offset and direction its shared rim has
between the two charts; a run in which two routes to one face give
different offsets is counted, and the rule does not claim it. A
division point is not laid where its distance in space from the rim's
end is within the fold read's rounding allowance at those coordinates
(`cert::rounding_allowance`, the factor `validate::normal_bound`
applies), or a coarser resolution if a laid sliver above it refuses.
No ε is read. A rim along a chart axis: a boundary edge of the face, of
nonzero length, whose curve on the face's chart holds one coordinate
fixed while the other runs along the axis.

Open, and not between the designers: the corrected arm's run (the count from steps; the division carried through shared rims; the end rule in space), the two-rim cells and the tube-0.02 cell (if a fold comes back: A ranks keep-the-signed-removal, then ends as lines on their own face, then ends shared; B ranks ends on own face, ends shared, the removal last), the sliver cells, the ci set and pole map, the count of runs whose routes disagree, and the memo statement. The removal: strike, provisional on those.

## The corrected count: the fold comes back; end lines cure it (recorded 2026-12-14T22:27Z)

Full text: `…-corrected-cells-lane.md` (received 22:26Z; lane's figures).

- Memo: no cell, control, pole-map or R3 run went through a memo.
- n from steps = 8 on the two-rim cells. The one-rim cells and the
  tube-0.1 two-rim cells mesh. **Two-rim tube 0.05 (c 0.8, 0.85), tube
  0.02 (c 0.617) and both mid-step cells FOLD under removal off, signed
  and wide alike**: both designers' prediction of the fold holds, and
  A's "the signed removal then meshes it" is refuted. The tube-0.02
  fold has two lattice nodes and one boundary point, as B computed.
- Variants (c) (a rim's end is also a line on its own face; the face's
  other rims take a chord point there) and (b) (shared across the run)
  mesh every folding cell and keep every control; (c) lays fewer
  triangles.
- Sent to both, identical, as `addendum-18.md`: a candidate text
  assembled from their words (the mirror clause in the principle; (c)
  in the means) for yes or the fewest words; the face across the rim;
  ends meeting as lines; the removal; what the ci run under (c) must
  show; each `For Ev` in full with brackets.

## The ci set at the corrected count, plain and under (c) (recorded 2026-12-14T22:28Z)

Full text: `…-ci-corrected-lane.md` (received 22:28Z; lane's figures).

- Plain arm: no face's outcome changes; 4 moved pins, 1 memo row, the
  duplicate-position row still red; rounds rise on two meshings; pole
  map identical; triangles within about 1 % by kind, cones down; 60
  rims get fewer chords than their own sizing asked because the arm
  took n from lattices alone; 104 origin mismatches unchanged.
- Under (c): one more red, the notched pipe at δ 0.005,
  `UnresolvedWinding` on two corners 2.2e-16 apart (the π/2 pair: an
  end laid as a line beside another rim's end one ulp off).
- Sent to both, identical, as `addendum-19.md`: does the end rule
  cover two ends; what a rim asks when a floor set its count; the two
  meshings whose rounds rise.

## Addendum 18 answered: both recommend the end lines and the strike (recorded 2026-12-14T22:30Z)

Full texts, each with its `For Ev` in full and bracketed:
`…-add18-A.md` (22:28Z), `…-add18-B.md` (22:29Z).

- **A withdraws state (a)** (one division plus the signed removal),
  refuted by the run. Both now recommend the candidate text with end
  lines, and **both recommend striking the removal**, subject to the ci
  set and pole map under the end-line rule: neither can name a face
  that needs it.
- **Principle:** B adds "strictly between two neighbouring lines".
- **(c) against (b):** A holds (c), B holds (b) until one cell runs.
  They state the same decision rule: (c) stands unless it folds a face
  across a shared rim where (b) does not. B argues the neighbour is
  safe where the shared rim is its far side from the axis and NOT where
  it is its near side (an inner-equator rim), and names the cell: a
  torus split along its inner equator, cut on the upper face only,
  predicted to fold the lower inner face under (c). A names mid-step
  cells at tubes 0.01 and 0.005 and a meridian-rim neighbour. Lane
  asked for all three.
- **Ends meeting as lines needs a word (both).** A: "of two of these
  points that the fold read cannot tell apart, only one is laid: an end
  before a division point", two ends left to the unit by keys. B:
  "points the fold read cannot tell apart are laid once: a rim's own
  end serves on that rim, and one line serves for all of them." B asks
  how the one-rim controls meshed with two ends at one coordinate.
- **Send-back bounds differ** (A: growth over 25 % or a face over 2×;
  B: about a tenth overall or a face more than doubling). I apply the
  stricter of each.
- Both: the memo key must hold the run's division (a row for the unit).

## Addendum 19 answered; addendum 20 sent (recorded 2026-12-14T22:30Z)

Full texts: `…-add19-A.md`, `…-add19-B.md` (both 22:29Z).

- **Agreed:** n is the turn over the finest step asked by every lattice
  and every side of every rim's edge; a floor is a count on its own rim
  alone and its extra points are treated as that rim's ends; the arm's
  triangle figures and the cones' "saving" are the lattice-only defect.
- **Differ on which of two ends serves:** A: identity first (an end's u
  read from the u-holding edge through it), then the lesser key. B: the
  least coordinate among them. I joined them as identity first, then
  the least coordinate, and asked both.
- **Differ on the spindle-sheet face** (corrections 0 → 2): A holds it
  back until traced (round 7's threshold); B reads it inside its bounds.
- `addendum-20-for-{A,B}.md`: one assembled text (B's "strictly
  between two neighbouring lines"; the (c)|(b) bracket; A's floor
  clause; B's "laid once" clause) for yes or the fewest words; the
  means paragraph; the spindle rule fixed before the trace; whether the
  two `For Ev` can go as they stand. Each shown the other's two
  messages whole.

## Addendum 20 answered; addendum 21 sent (recorded 22:37Z, 2026-12-14)

- **Text:** A and B both "yes as written". Means paragraph: B yes as
  written (caution for the unit: the edge through the end must be an
  edge of that face); A yes with five words, "(on a rim, in its edge's
  parameter)".
- **Spindle face:** the two crossed. B took A's threshold (a rise of 2
  on a face governs) and scopes spindle sheets out if the rise remains
  on a real circle with its own count; A took B's bound (0 → 2 is
  inside it) and scopes out only where the cause is a division line or
  point near the singular point. Addendum 21 assembles one case list
  (a–f) for yes or fewest words; I took A's "neighbour's step → one
  cost line" case and A's means clause over B's re-opening of the
  sentence, and said so.
- **For Ev:** both say send ONE, B's as base. A withdraws its own in
  B's favour, with three edits; B lists its edits, what it carries from
  A's, and one line of A's it corrects ("where it is needed"). B asked
  to write the one text; A to answer yes or fewest words. The
  orchestration model asks for each designer's `For Ev` verbatim; the
  PR body will carry the one text as both designers' agreed section and
  say where the two first versions are kept.
- **Lane, probe 5ed567fc84 (its words, unchecked):** the duplicate
  position was the probe's own defect (new ids minted at parameters the
  rim already had; 44 orphan pairs; fixed by reusing ids); origin
  mismatch is a phase of exactly π on all 104 rims (mirror-nappe cones;
  a cone beside a cylinder), cured by reading each face's offset from a
  shared rim and carrying it by a walk (0 mismatches after); the
  division bypasses `repeat_columns` (#678), which matters on a face
  with a pole side and a coordinate-line rim; no ci row went red for it.
- **Addendum 21** (problem branch 6c1a8bacfc): the five words; the one
  spindle list; the one `For Ev`; the lane's items with two questions
  (the origin walk's start; the final state for `repeat_columns`).
- **To the lane:** the count from every side of every rim's edge is
  next (item 1 of the 22:31Z order); spindle face 4v1 questions for the
  re-run; keep the phase arm and count runs whose routes disagree; do
  not compose `repeat_columns` yet, build one cell instead.
- Copies: `…-add20-A.md`, `…-add20-B.md`, `…-items345-lane.md`.

## Addendum 21 answered; addendum 22 sent (recorded 22:39Z, 2026-12-14)

- **Means paragraph:** both yes with the five words.
- **Spindle rule (a)–(f):** both yes as written, (c) and (d)'s means
  clause included.
- **Origin walk:** both yes, it is the means they wrote; both start it
  from the run's face of least key; both say a phase of π at even n is
  not to be relied on (B asks for a control with odd n and a turned
  chart). The count of runs whose routes disagree is still owed.
- **`repeat_columns`:** both: the unit's, with a row; no word in the
  sentence; n not raised. Crossed on the means: A, the face does not
  lay the one line (only where no rim end or point of that face needs
  it); B, the face takes a further line treated as a rim's end or a
  floor's point. Addendum 22 asks which, or that the unit chooses by
  the constructed cell.
- **The one `For Ev`:** written by B (copy `…-add21-B.md`, from
  "## For Ev"), figures left in brackets; shown to A in addendum 22 for
  yes or fewest words. B's notes for me: "130 cells" may be cited for
  the count form only; the duplicate position is out of every
  send-back list (the probe's orphan ids).
- Addendum 22 on the problem branch @ f8a9cfd84a.

## Addendum 22 answered; addendum 23 sent (recorded 22:41Z, 2026-12-14)

- **The one `For Ev`:** A yes, with two figures put in brackets
  ("⟦7⟧ of two rims", "at tolerances ⟦from unbounded to 0.1⟧"). No
  other word changed.
- **`repeat_columns`:** A withdraws "does not lay that line" for B's
  further line (dropping leaves no line between the copies, against
  the `MAX_ANGULAR_TURNS` note). B: the unit chooses by the
  constructed cell, leaning to the further line. Taken as settled: the
  unit's; it builds the further line and reads the cell with both
  means; n never raised; the text says nothing.
- **Addendum 23** (problem branch 642c606992, one file for both): the
  draft README diff, with the six clauses that are the orchestrator's
  assembly numbered for yes or fewest words.
- Copies: `…-add22-A.md`, `…-add22-B.md`.

## Addendum 23 answered; addendum 24 sent (recorded 22:43Z, 2026-12-14)

- Both read the draft README diff. Agreed as written: the rim
  definition's place; the lens-order sentence. A: tie-break detail out
  of the README (the unit's docs); two phrases on the count bullet;
  "at a step no coarser than this schedule's"; origin means left to
  the code, the undivided run and its consequence stated; "capped by".
  B: "interior chord points"; origin as a property (chosen from the
  body, never visit order), offsets "the fold read can tell apart",
  "its faces keep their own columns"; the no-such-rim sentence moved
  to the paragraph's end; "floor" and "fold read" defined in
  parentheses; an optional pointer in the clearance bullet.
- Addendum 24 (problem branch 1e17a69906) merges them in nine points
  and carries the second draft; each shown the other's reply.
- The one `For Ev` gains A's "its faces keep their own columns and
  chords, as today".
- Copies: `…-add23-A.md`, `…-add23-B.md`.

## Addendum 24: B yes; the lane's item 6; addendum 25 sent (recorded 22:44Z, 2026-12-14)

- **B on addendum 24:** yes as written, all nine points and the
  `For Ev` line; asks that "nothing in the division depends on the
  order faces or rims are visited" be pinned by a row in the unit (the
  same bytes with the faces met in another order). A's answer pending.
- **Lane, probe 6c92398101 (its words, unchecked):** the laid-once read
  is built on the winding read's own resolution
  (`cert::rounding_allowance`; 1.785e-15 m at unit scale), the
  largest existing resolution that touches such a triangle; the CDT
  keeps points one ulp apart as two vertices. Sliver cells (end 1e-3°,
  1e-6°, 1e-9° before a division point): laid, mesh, no round, bytes
  identical at ε 1e-9, 1e-6, 1e-12; the ε rule's bytes move with ε.
  Notched pipe under own-face end lines: refuses with every end laid,
  meshes with the read (9 imported ends dropped). Full candidate over
  the ci set and pole map, STILL at the lattice-only count: no outcome
  better or worse; rounds rise on the spindle face only (0 → 2); pole
  map 39 / 9; 53 ends between the read's threshold and a sixteenth of
  a step, all laid, all mesh.
- **Addendum 25** (problem branch 04ead35053): that report, with two
  things to look at (the 53 short pieces; the pipe meshing by the
  read's drop).
- **To the lane:** count from rims' sides and floors first; then the
  split-inner-equator cell; then the full candidate at that n.
- Copies: `…-add24-B.md`, `…-item6-lane.md`.

## The README diff is agreed; addendum 25 answered (recorded 22:45Z, 2026-12-14)

- **Addendum 24:** A yes as written, all nine points (B's yes is
  above). Both ask that clause 2 ("is chorded by that division") be
  re-read once the end-line clause is filled; A's fewest words if it
  reads wrong then: "and the next paragraph's points".
- **Addendum 25:** neither changes a word of the sentence or the README
  diff. Both add a line to the one `For Ev` on the very short chords
  (A as a half-line under "No tolerance is read"; B as its own item
  under "What it costs"; B's taken, with the page's own clause cited:
  `[mesh.winding]`, "a triangle may be thin"). Both read the pipe's
  nine dropped ends as "laid once" working as written; B asks a row of
  its own for it. B holds "confirmed" on the laid-once clause until
  slivers just above the threshold are read (2e-15, 1e-14, 1e-13 m,
  with corner dots), and the scaled and translated cells; sent to the
  lane.
- Copies: `…-add24-A.md`, `…-add25-A.md`, `…-add25-B.md`.

## The split-equator cell selects run-wide end lines; addendum 26 sent (recorded 22:53Z, 2026-12-14)

- **Lane (its words, unchecked), new arm `lane_div2.rs`:** n over
  every face's lattice count and every rim edge's carrier ask; floors
  per rim; laid-once in space; walk from the least-key face. Notched
  pipe green under plain, own-face and run-wide. Cell A (a torus from
  four quarter-arcs, inner half split along the inner equator, less a
  brick; tubes 0.05 and 0.02; two cuts; δ 1e9 and 1; n = 8): plain
  folds all 8 on the cut inner quarter (boundary points only);
  own-face end lines fold all 8 on the OUTER quarter across the shared
  rim (imported chord points, no line on the neighbour); run-wide end
  lines mesh all 8.
- By the designers' rule the bracket is run-wide. B had predicted a
  fold under own-face end lines on the lower inner face; the fold is
  on the outer quarter, by the mechanism B named (an imported point on
  a shared rim where the neighbour has no line).
- **Addendum 26** (problem branch a3765e634a): the clause; floor
  points under it; the schedule clause re-read; two `For Ev` lines;
  what would send the run-wide ci figures back.
- **To the lane:** run-wide is the candidate; ci set and pole map
  under it first, with the cost figures; two questions on its build
  (floor points run-wide or not; the face-scale clustering on faces
  with rims of different radii).
- Copy: `…-cellA-lane.md`.

## Addendum 26 answered: run-wide closed; addendum 27 sent (recorded 22:55Z, 2026-12-14)

- **Both:** the clause is run-wide and the one cell is enough; a
  floor's points are run-wide as ends are; the schedule clause as
  re-worded; the short-chords item.
- **B:** asks for the one fold round on 1v11 under run-wide to be
  traced (corners by kind, against 1v11's lines) before the result is
  called clean; "(one fold round, cured)" in the `For Ev` until then.
  Its send-back list: new fold rounds, cost concentrated in one kind of
  run, laid-once sites where both points were laid, route_disagree, the
  spindle face.
- **A:** the plain arm's fold on this cell is a third shape the
  principle does not name (a rim's end inside another rim's chord
  span, boundary points only); adds "or inside a rim chord's span" to
  the principle and a third line to "Why". Reads the lane's floors as
  built on the rim's own faces only, short of the text. Its send-back
  list: runs with many ends, short pieces made by imports,
  route_disagree, any rim under-chorded, the spindle face.
- **Addendum 27** (problem branch 35ab577853): the closed list; A's
  four words to B for yes or fewest words.
- **To the lane:** floors run-wide; the 1v11 trace; the cost figures
  both lists ask.
- Copies: `…-add26-A.md`, `…-add26-B.md`.

## Addendum 27 answered; the principle gains four words; addendum 28 sent (recorded 22:56Z, 2026-12-14)

- **A:** holds the words, as "or inside another rim's chord span";
  takes B's stricter bounds and the 1v11 trace.
- **B:** the two clauses already imply the third shape on a face that
  has lines, so would rather say it in "Why" as a consequence; signs
  the words with "another" if A holds; would want them in if a divided
  face has no lattice line across the axis.
- **Taken by the orchestrator without a round** (both sign the same
  words): the principle reads "…no end of a rim stands strictly
  between two neighbouring lines or inside another rim's chord span…".
  Reason given to both: clause 2 says nothing of an end outside the
  face's outermost lines, so the implication is not general. The lane
  is asked for both counts.
- **Addendum 28** (problem branch 760f4a53f7): that, and the `For
  Ev`'s "Why" re-worded to three shapes, for a one-line yes.
- Copies: `…-add27-A.md`, `…-add27-B.md`.

## Addendum 28 closed; the rebuilt arm over the ci set; addendum 29 answered (recorded 22:59Z, 2026-12-14)

- **Addendum 28:** both yes (the principle with "or inside another
  rim's chord span"; "Why" in three shapes). B withdraws "not needed":
  an end outside a face's outermost lines is where the words work.
  Both replies were one line each and are quoted in the session's
  record only.
- **Lane, probe a238e62f37 (its words, unchecked), plain / own-face /
  run-wide on the rebuilt arm:** no outcome better or worse; pole map
  39 / 9; no fold or correction round rises under end lines; the
  spindle face is case (a) (rounds 0 and 0; 400 → 480 triangles through
  a neighbour's floor lines); of the 60 under-chorded rims 58 were
  step-short and are cured, 2 are "floor-short" at 20; route_disagree
  0; triangles plain division → run-wide +0.6% overall (the
  orchestrator's sum of the lane's rows), walked cone +9.5%.
- **Addendum 29** (problem branch 33e2848f92) put four questions.
  **Both:** nothing sends it back; the brackets as proposed; the walked
  cone wants a half-line in the `For Ev` (a face that lays no lattice
  but shares a rim with a run takes that rim's points); **not yet
  enough to open the PR.** In first, by both: triangles against main
  (by kind, the largest face); the 1v11 fold's corners; floors built
  run-wide and re-read. A adds the five tolerances on the controls
  under the final arm (B would list them as still being measured);
  B adds an explanation of the "floor of 20" on two full circles,
  which neither floor in the README's parenthesis can give. The
  stricter of each is held: all four, and the explanation. B: say in
  the body that every figure is a probe's and the unit re-measures.
- Copies: `…-add29-A.md`, `…-add29-B.md`, `…-ci-div2-lane.md`.

## The arm divides u only; addendum 30 sent (recorded 23:10Z, 2026-12-14)

- **Lane (its words, unchecked), probes 3a62476af0 and before:** the
  thin two-rim cells (tubes 0.01, 0.005) fold on the plain arm and mesh
  under own-face and run-wide end lines alike; the meridian-rim
  neighbour meshes under all three but **the arm divides only u**, so
  a rim that holds u (a meridian) is neither divided nor imported
  onto, and the cell does not test what was asked; the pole-guard cell
  (one column strictly between a pole side's two copies) meshes on the
  plain arm and passes the manifold check; the one-rim cells' two ends
  give one line each with no merge, the polygon's corners 1 to 3 ulps
  off it (two expressions for one end); the odd-n turned-chart control
  meshes under run-wide; the memo key holds chord parameters and not
  columns.
- **The orchestrator's reading, put to both as a question and not an
  answer:** every measurement in the fork is of u; the signed sentence
  says "one of its chart's axes"; by the rim definition as written a
  straight ruling or the seam is a rim along v, chorded once, with no
  lens, and today every lattice row falls inside its chord's span. What
  does the text claim about the other axis, and what is measured before
  Ev is asked?
- **Addendum 30** on the problem branch @ e6e90fc677.
- **To the lane:** no v-axis arm yet; a count from the code of lattice
  faces with an edge holding u (straight, curved); the four held items
  first.
- Copies: `…-BC-poleguard-lane.md`, `…-itemD-lane.md`,
  `…-oddn-memo-lane.md`.

## Addendum 30 answered, differently; addendum 31 sent (2026-12-14 23:20Z)

Both replies are beside this file, word for word (`…-add30-A.md`,
`…-add30-B.md`). Neither changed its position in this round from an
earlier one; this is the first round on the question.

- **A:** keeps the principle on either axis; narrows the rim to an
  edge "curved in space" (a straight edge is not one); today's means
  states that the division is laid on the angle about the axis of
  revolution and a meridian rim keeps its own chords; a tracker row
  for the other arm; one count before Ev (lattice faces with a
  meridian rim, and whether any folds today).
- **B:** scopes the definition and the principle to the turn about the
  face's axis of revolution, with a closing sentence that nothing is
  divided along the other axis; every run is then coaxial, so the
  undivided-run sentence and the `For Ev`'s "one case is not claimed"
  go; nothing more to measure on the other axis; a `For Ev` paragraph
  on what was not measured; a row for a meridian rim near the axis.
  Computed (not run): the fold on a meridian is unlikely where the
  ring is much wider than the tube, not provably absent near the axis.
- Agreed by both: item D (one expression for an end, a bit-equality
  row), the memo key, no arm on the other axis in this fork, the four
  held items stand.

Addendum 31 (problem branch @ 571074f1df) shows each the other's reply
whole, with the same three questions and one constraint of the page's
(present tense, no status). Sent to both at 23:20Z.

## Addendum 31 answered: both on the scoped rule; addendum 32 sent (2026-12-14 23:18Z)

Correction to the section above: addendum 31 was sent at about 23:15Z
(the designers' sessions show 23:15:36Z), not 23:20Z; I wrote that time
without reading the clock.

Both replies are beside this file (`…-add31-A.md`, `…-add31-B.md`).

- **A moved** to B's definition and principle, word for word. What
  moved it, in its words: under its own text a torus's seam meridian
  is a curved rim on the other axis and today's means does not divide
  that axis, so the page would state a principle that is false on
  every torus face holding its seam; and its "change of means under a
  sentence Ev has signed" depended on the principle already being
  true. It now holds that an arm on the other axis goes back to Ev.
  It re-worded B's closing sentence to carry no status.
- **B held**, taking A's reason for which edges the rule is about
  (those whose chords are not their arcs), and gave a closing sentence
  with no status and no list.
- Agreed by both: the not-divided-run sentence and the `For Ev`'s "one
  case is not claimed" go (the walk's check stays as an assertion);
  "the lattice's columns"; a `For Ev` paragraph on what was not
  measured; a tracker row for a meridian rim near the axis, carrying
  B's computation as a claim to test.
- They differ only in the closing sentence. Addendum 32 (problem
  branch @ a23d768359) puts one assembled paragraph to both for yes,
  with B's shorter closing sentence chosen and the reason given, the
  three smaller README edits, the `For Ev` edits, and the lane's two
  reports (triangles against today's main: +0.63% overall, walked
  cones +9.43%, no face more than doubling; the scaled sliver cells),
  both beside this file word for word and unchecked by me.

## Addendum 32: both yes; addendum 33 sent (2026-12-14 23:20Z)

Both designers said yes to addendum 32 as written (the paragraph with
the shorter closing sentence, the three smaller edits, the `For Ev`
edits), and both read the lane's triangles as inside the bounds
(`…-add32-A.md`, `…-add32-B.md`). Neither holds the PR on the ×100
cell's untraced round or the corner dots; both ask whether the on-point
×100 cell at δ 0.1 takes the round too (lane asked). B gives a line
for the PR body on the round if it proves to be the sliver's: it could
move the threshold named in the unit, not the sentence.

The lane's trace of cell A's fold round on 1v11 is in
(`…-held2-1v11-lane.md`, unchecked by me): two folded triangles, each
two lattice nodes and one boundary vertex; the vertex is an imported
rim end with a column on the face, and the node on that column is
dropped by `BOUNDARY_CLEARANCE`. Addendum 33 (problem branch @
29aac8e041) puts it to both with three questions.

## Addendum 33 answered: no word changes; the cause read two ways; addendum 34 sent (2026-12-14 23:22Z)

Both replies beside this file (`…-add33-A.md`, `…-add33-B.md`). Both:
no word of the paragraph changes; not a send-back.

- **A:** the fold lies along the other axis (a short rim 0.573° off
  the face's one row); the clearance did its job; today's centre cure
  mends it; first witness for the other-axis row. Bracket: "(one fold
  round, cured; along the other axis)".
- **B:** the corners are three points nearly on one row with three
  lines within 3°; the node that folds is laid only because the probe
  took the clearance box from the gap between lines and not from the
  division's step (computed, not run). A defect of the build, with a
  row; leans to four words in the clearance bullet ("on a divided
  axis, the division's"); a half-line under *Some very short chords*
  on lines standing close together. Predicts no round with the box at
  the division's step.

The lane was asked at 23:21Z to trace which step the arm takes and to
run the cell, the controls and the test set with the u box at the
division's step. Addendum 34 (problem branch @ 64040780ba) shows each
designer the other's reply with the same three questions.

## Addendum 34 answered: one account, conditional on the lane's run (2026-12-14 23:23Z)

Both replies beside this file (`…-add34-A.md`, `…-add34-B.md`).

- **A moved** to B's account pending the run: B's corner order is
  right (N0 lies between B7 and N1), and under a box of the division's
  step the vertex is inside N0's box on both axes. A withdraws its
  round-7 ask for "each gap its own clearance box" as wrong for the
  box.
- **B** takes A's point that the vertex is off the row into the
  other-axis tracker row, and holds that the node is laid because of
  the box.
- **If the run takes no round** with the u box at the division's step:
  both yes to the four words in the clearance bullet ("on a divided
  axis, the division's") and to "…and where several rims end close
  together their lines do too" under *Some very short chords*; the
  unit says the cell bound on a narrow gap holds a fortiori and which
  step each reads.
- **If it still takes the round:** a "cured by today's centre cure"
  bracket (A's shorter form, B's longer), the reason in the PR body,
  the "close together" half-line still added.

Nothing more is asked of the designers until the lane's run is in.

## Held items 3 and 4 in; addendum 35 sent (2026-12-14 23:28Z)

Beside this file, word for word and unchecked by me:
`…-held3-floors-lane.md`, `…-held4-tolerances-lane.md`.

- Floors: the "floor of 20" was the lattice step of a spindle face the
  probe's arm skipped; with spindle read, that body equals main and no
  floor fires on the test set.
- Five tolerances: run-wide end lines mesh 100 of 100 runs (50 one-rim,
  20 two-rim, 30 split-equator); the division without end lines 65;
  today's main 28. Six split-equator runs take the one fold round of
  addendum 33. Small cut bodies grow by up to ×1.54 (a two-rim body
  +57% at coarse tolerances); none doubles.

Addendum 35 (problem branch @ e60bd4bf61; its first commit 2baf6a1991
carried a wrong sum, 85 for 65, corrected before it was sent) asks
four things for yes: the floor clause stays with a constructed row;
the `For Ev`'s first "Measured" bullet; a sentence on small bodies
under *Finer meshes* and whether +57% on a body is inside the bound;
"all three shapes" under Confidence. The lane was re-ordered at 23:27Z
to do the clearance trace and run first.

## Addenda 35 and 36 answered; addendum 37 sent (2026-12-14 23:30Z)

Replies beside this file (`…-add35-A.md`, `…-add35-B.md`,
`…-add36-A.md`, `…-add36-B.md`).

- Addendum 35: both yes to all four points (the floor clause stays
  with a constructed row; the "Measured" bullet; the small-bodies
  sentence, inside the bounds; "all three shapes"). B added a clause
  on why small bodies grow (the end lines), a pointer that "wider than
  the need" should not read as excess only on faces that never fold,
  and a truer Confidence parenthesis (two shapes predicted, the third
  measured).
- Addendum 36 (problem branch @ 257e28ffd9) put those three wordings
  to both. Both yes to the first and third. On the second (my wording
  of B's pointer) B added "up to"; A corrected it on a fact: the growth
  figures exist only where main meshes, and the +57% body and the
  ×1.54 cell mesh on main and without end lines, so "where the rule is
  needed" was false of them. I checked that against the lane's item 4.
- Addendum 37 (@ bd2d31f2e3) puts the corrected sentence to both:
  "The excess is largest on small cut bodies that already mesh today:
  up to half again on the ones above."

## Addendum 37: both yes; the other-axis count in; addendum 38 sent (2026-12-14 23:31Z)

Both designers said yes to addendum 37's sentence (`…-add37-A.md`,
`…-add37-B.md`); B says it had the fact wrong.

The lane's count of edges that hold the angle fixed is in
(`…-uedges-lane.md`, unchecked by me): 204 on lattice faces of the test
set, 49 straight and 155 curved on 114 faces; rows read no chord point;
counts equal on 139, places equal on 65, no chord point on a row on 27;
none refuses on main. Rounds on those faces today were not reported
and are asked. Addendum 38 (problem branch @ 5aabb1aed3) asks both
whether it reopens the scope, the bracket, and what the tracker row
should say. The lane was interrupted at 23:31Z to do the clearance
trace and run first.

## Addendum 38 answered: the scope is not reopened (2026-12-14 23:32Z)

Both replies beside this file (`…-add38-A.md`, `…-add38-B.md`).
Neither changes its position. Both: the count does not reopen the
scope; the text claims nothing on the other axis and every one of
those faces meshes today. What the rounds still owed could change:
A, a fold round today on those faces makes the tracker row a defect
with witnesses and a line to Ev, and more rounds under run-wide than
on main would be a send-back; B, only a face that refuses for that
reason would reopen the scope, and none does. Each gave a bracket for
"What was not measured" (to be assembled when the rounds are in) and
content for the other-axis tracker row: rows read no edge; the 27
out-of-step edges as candidates, spindle ones first; the 4 edges with
chord points and no row in their span; that the arm is not "the same
code with the axes swapped" and goes back to Ev; B's computation as a
claim to test with its cell.

## The clearance run and the other-axis rounds in; addendum 39 sent (2026-12-14 23:37Z)

The lane's report is beside this file (`…-clearance-rounds-lane.md`,
unchecked by me).

- Clearance: the probe gave every node of a divided face one u step
  for its box, the face's tightest gap. With the division's step: no
  fold round on the six runs, no round on any of the 100 control runs,
  the test set unchanged. B's prediction holds. One exception: the
  ×100 on-point cell takes a new correction round with the wider box
  (untraced; asked).
- Other-axis faces on today's main: test set, 106 of 114 take no
  round, 8 take rounds in rows built for them. Pole map: 80 face runs,
  38 no round, 33 fold rounds and mesh, 9 refuse near the pole. Cause
  not traced; the lane is asked for the first fold's corners by kind.

Addendum 39 (problem branch @ ac5e689352) asks both: the replacement
for the fold-round bracket and whether the exception holds the PR;
whether the PR waits for the pole-map trace and what changes if the 9
are the other-axis shape; the assembled bracket for "What was not
measured".

## Addendum 39 answered; both traces in; version 8 of the text sent as addendum 40 (2026-12-14 23:47Z)

Replies and the lane's report are beside this file (`…-add39-A.md`,
`…-add39-B.md`, `…-polemap-x100-lane.md`; the lane's unchecked by me).

- Both: yes to the replacement for the fold-round bracket; the ×100
  correction round goes in the PR body and changes no word. A: the PR
  does not wait for the pole-map trace. B: it waits for one trace of a
  refusing cell's first fold, and says what would change either way
  (the signed sentence in neither case).
- The trace (lane): none of the pole map's 42 first folds has a chord
  of an angle-holding edge for a side. 30 are two chord points of the
  cut's own curve beside the pole with a node of the row nearest the
  pole; 12 are two such points with the pole vertex. Not the
  other-axis shape; B's prediction holds, so only the bracket changes.
- The ×100 on-point cell (lane): the wider box drops four nodes, each
  0.018° in u from a boundary point; four triangles then read 1.0421 δ
  and are corrected. The 1e-9° cell takes the same round with or
  without the wider box. The on-point cell had no round before because
  a window end one ulp from a division column made its tightest gap,
  and so its box, about zero. A cell for the unit to pin under "laid
  once".
- The chord-cut lane's count: one test puts a cut on a lattice face's
  rim about its axis (a pocketed cone, 12 cuts over three δ), at the
  pocket point's own angle.

Version 8 of the joint `For Ev` (`…-for-ev-v8.md`) fills every bracket
but two counts (short pieces; points laid once), which the lane is
re-taking on the final probe. Sent to both as addendum 40 (problem
branch @ 6d58be1cdf) for one last yes.

## Addendum 40 answered with two different changes; a regression found; addendum 41 sent (2026-12-14 23:52Z)

Replies and the lane's three reports are beside this file
(`…-add40-A.md`, `…-add40-B.md`, `…-regression-lane.md`,
`…-recounts-slivers-lane.md`, `…-x100-main-lane.md`; the lane's
unchecked by me). Version 8 is not sent to Ev.

- **A: yes with two changes.** A figure (the thinnest tube run is a
  two-hundredth of the ring). And the lens cut's point on a divided
  rim is a chord point with no line through it, the shape that folded
  the split-equator face: the principle says "no chord point of a rim"
  in place of "no end of a rim", and today's means makes a cut's point
  a line as a rim's ends are.
- **B: yes with one paragraph changed.** The README sentence stays;
  the `For Ev` paragraph on the chord cut says the two rules have not
  been run together and leaves whether a cut's point is a line to the
  unit that first builds both, with a tracker row. B says its own
  round-12 argument (a chord point with no line is harmless) was
  refuted by the split-equator cell.
- **The regression (lane):** one-rim cell, tube 0.1, the rim's end
  2.66e-15 m inside a division point (1.5 times the laid-once
  allowance). Main meshes at three δ; the arm refuses `Triangulation`
  on one face at δ 1e9 and 1, with or without end lines and the
  clearance change. The folding triangle is the division point, the
  end and a section chord point. Gaps of 4e-15 m and up mesh, the
  worst corner at 1.39 times the fold read's bound at 4e-15 m.
- **The re-counts (lane):** unchanged, 63 of 1,993 rim-calls and 21
  laid once; 10 of 368 distinct rims as a lower bound.
- **To the lane (23:52Z; my message to it says 23:53Z, written
  without reading the clock):** characterise the window first (the
  fold read's numbers on the failing triangle; whether the window is a
  multiple of the allowance or moves with the third corner; the
  lattice sliver's worst case), then two readings of "laid once" as
  data for the designers.

Addendum 41 (problem branch @ 78078286af) puts the regression to both
with four questions, and shows each the other's answer on the cut's
point.

## Addendum 41 answered: the cut's point agreed; the regression's means differs; addendum 42 sent (2026-12-14 23:57Z)

Replies beside this file (`…-add41-A.md`, `…-add41-B.md`), and the
lane's numbers on the failing triangle (`…-failing-triangle-lane.md`,
unchecked by me).

- **The cut's point: B moved to A.** "No chord point of a rim…" in the
  principle; a cut's point on a rim is a line as the rim's ends are.
  What moved B, in its words: its round-12 argument is refuted, and
  leaving it to the unit would have the page false once both rules are
  on one branch. A took B's sentence that the two rules have not been
  run together. No line for Ev.
- **The regression's diagnosis: the same from both, independently.**
  The principle stands; the probe's reading of it as a distance is
  wrong, since the fold read judges a triangle whose third corner is
  not known when the rim is laid; no multiple of the allowance. Both
  call it a hold on the PR.
- **The means: they differ, first round on it.** A: a division point
  within `BOUNDARY_CLEARANCE` of the division's step of a rim's end is
  not laid anywhere in the run; the end serves. B: lines closer than a
  fixed small fraction of the step (2⁻²⁰ or 2⁻³⁰) are one line, a new
  named constant; computed, the failing window widens as the tube
  thins.
- **Lane:** the failing triangle is not reversed; its normal is 1.03
  times `normal_bound` and its dots 0.948 to 0.956 of the bound.

To the lane (about 23:56Z): the window against thinness; A's rule and
B's at two fractions as data over the sweep, a thin tube, the
controls, the ci set and the pole map. My two readings (multiples of
the allowance; the triangle's own resolution) are dropped, both
designers having rejected them. Addendum 42 (problem branch @
bde00efd39) shows each the other's reply with three questions.

## Addendum 42 answered: both moved and passed each other; addendum 43 sent (2026-12-14 23:59Z)

Replies beside this file (`…-add42-A.md`, `…-add42-B.md`) and two
lane reports (`…-M1-thinness-lane.md`, `…-window-lane.md`, unchecked
by me).

- **A moved to B's fraction**, one threshold, with a clause that the
  one line stands at a rim's end where one of the two is an end. What
  moved it, in its words: a 17/16 gap against the angular cap, and that
  its rule tied the threshold to `BOUNDARY_CLEARANCE`, which the page
  calls temporary.
- **B moved to A's sixteenth** for a division point beside an end (it
  had read A's rule as round 11's, in which the end stood off its
  line), and keeps its fraction only for two lines neither of which
  can be dropped; its new point is that between two ends nothing
  removes the window.
- **Positions moved but did not meet**, so the round goes on. Read by
  me from the tree: a run's division is of the whole turn, so its step
  is at most an eighth and 17/16 of it is under the cap (A's first
  reason does not hold there); the page does call the clearance
  temporary (A's second does).
- **Lane, M1:** the failing window does not widen as the tube thins
  (3.46, 3.69, 3.72 times the bound at tubes 0.1, 0.01, 0.001 and a
  1e-14 m gap). B's computed prediction is not borne out on this body.
  **1(b):** the window is a fixed multiple of the allowance across
  scale; `UnresolvedWinding` is a second refusal at the same piece.

Addendum 43 (problem branch @ c036763c9b) puts one assembled rule (a
single threshold, the line at the end) to both for yes or the fewest
words, with five questions, one of them mine: the fraction is of an
angle and the fold read's allowance is a length, so a small rim far
from the origin can have lines farther apart than the fraction and
still inside the window. The lane runs three rules as data: (A),
(A+F), (F).

## Addendum 43 answered: A yes, B no; addendum 44 sent (2026-12-15 00:02Z)

Replies beside this file (`…-add43-A.md`, `…-add43-B.md`).

- **A: yes to the single threshold.** 2⁻²⁰ of the step, derived from
  two bounds; no sixteenth; the rounding clause kept beside the
  fraction; a stated residue on a rim whose radius over its distance
  from the origin is under about 6e-9. A withdrew its cap objection on
  my fact.
- **B: no, and it moved again.** M1 refuted its thinness prediction,
  and my question on units (a fraction of an angle against an
  allowance that is a length) decided it against its own fraction. Its
  state: a division point beside a line that cannot be dropped is not
  laid when within a sixteenth of the step, as a constant 1/(2N) of
  its own derived from the cap; two lines neither of which can be
  dropped are one within K rounding allowances in space, K = 2¹⁰.
- Positions moved and did not meet. What is left is two independent
  settings of one two-part rule: the nearness in part 1 (2⁻²⁰ or a
  sixteenth) and the unit in part 2 (a fraction of the step with the
  rounding beside it, or K allowances).

To the lane (about 00:01Z): two switches for those two settings; both
designers' states in full, other combinations on the small cells;
B's tangent cell and two-ends cell, the small far rim, A's stand-off
measurement. Addendum 44 (problem branch @ 4803cca470) puts each
designer the questions the other's state raises.

## Addendum 44 answered: the designers crossed; addendum 45 sent (2026-12-15 00:07Z)

- A (00:01Z, `tesslane-which-folds-give-up-a-lattice-node-add44-A.md`): takes K allowances for two ends and a
  sixteenth as 1/(2N) for a division point; new reason against 2⁻²⁰
  alone for a division point (an angle: on a small far rim it falls
  inside the allowance window).
- B (00:02Z, `tesslane-which-folds-give-up-a-lattice-node-add44-B.md`): gives up the sixteenth and the
  two-rule form; signs A's single rule with K for 1 and the "or"
  reaching a division point too; new reason against K alone for two
  ends (a shallow tangent: no K covers it, the fraction does to about
  1e-8 rad).
- Addendum 45 (problem branch @ ccf3480173) puts B's text of this
  round to both as the one text, with each designer's unseen reason,
  and asks A (a, b), B (c, d). Sent to both at 00:07Z.
- Lane re-pointed at 00:07Z (priority now): State 3 = (2⁻²⁰ of the
  step OR K allowances) on both parts, K 16 and 1024, in full; State 2
  = (1/16, K 1024) in full; State 1 only on the small far rim; the
  deciding cells first (tangent, small far rim, two ends, a division
  point between 2⁻²⁰ and 1/16 of a step from an end with a
  near-tangent section).
- Correction to the previous heading: addendum 44 went out at 00:01Z
  by the clock, not 00:02Z.

## Addendum 45 answered: both yes to the one text (2026-12-15 00:11Z)

- A (00:07Z, `tesslane-which-folds-give-up-a-lattice-node-add45-A.md`): yes to the text and its means; nothing
  else holds it to the sixteenth; B's tangent argument stands. What is
  left needs both at once (a tangent under about 1e-8 rad on a rim
  small and far enough that the fraction is inside K allowances): one
  line of the PR body, not the page.
- B (00:07Z, `tesslane-which-folds-give-up-a-lattice-node-add45-B.md`): yes to the text as written; holds it
  and moves only on a measurement (a piece between 2⁻²⁰ and a
  sixteenth of a step costing a round or an outcome under this text;
  or the tangent cell failing above the fraction at an angle a body
  can have). One clause for today's means: "both thresholds apply to
  a division point beside a line that cannot be dropped and to two
  such lines alike."
- Agreed, subject to the lane's runs under this text. Lane told at
  00:11Z: State 3 in full (K 1024, with 16 beside it on the small
  sets), State 2 as data only, and to report B's two reopening
  conditions explicitly.

## The lane's runs under the agreed text; the owns-neither branch does not hold; addendum 46 sent (2026-12-15 00:38Z)

- Lane reports filed beside this file: `tesslane-which-folds-give-up-a-lattice-node-M3-lane.md` (the "boolean
  panic" is a typed refusal; the pole map's nine cells are pinned by a
  row on main and have a tracker item), `tesslane-which-folds-give-up-a-lattice-node-farrim-lane.md`,
  `tesslane-which-folds-give-up-a-lattice-node-twoends-lane.md`, `tesslane-which-folds-give-up-a-lattice-node-controls-state3-lane.md`,
  `tesslane-which-folds-give-up-a-lattice-node-ownsneither-lane.md`.
- Clean under the text: small far rim, two ends, the 100 controls.
- Not clean: a full-circle rim shared between a face that owns an end
  and a face that owns neither takes both positions of a merged line
  (run with a forced threshold on the split-equator cell; no physical
  body with this topology built).
- Addendum 46 (problem branch @ 68db30ba6c) sent to both at 00:38Z
  with the runs and that one question.

## Addendum 46 answered: the same clause from both; addendum 47 sent (2026-12-15 00:40Z)

- A and B (both 00:39Z, `tesslane-which-folds-give-up-a-lattice-node-add46-A.md`, `tesslane-which-folds-give-up-a-lattice-node-add46-B.md`), each
  without the other's: the probe read the text correctly; the fault is
  that a face chose the line's position. Same cure: one line for the
  run at the lesser end, on every face; an owning rim keeps its own
  end and takes none at the line; a rim that owns neither takes the
  line's.
- B adds: clusters of more than two and chaining (width not bounded by
  the threshold as written); the unit owes a physical body.
- A adds: "no line inside a rim chord's span" then holds to within the
  merge; say so in the PR body's residue line.
- Addendum 47 (problem branch @ f74dbfdff0): the one clause for a yes,
  and the cluster question to both. Sent 00:40Z.
- Lane re-pointed at 00:41Z (priority now): build the corrected
  clause; forced cell again; say how the probe forms clusters today;
  try a physical body; then the controls and the long sets again.

## Addendum 47 answered: both yes to the clause; cluster rule nearly the same; addendum 48 sent (2026-12-15 00:41Z)

- A (00:40Z, `tesslane-which-folds-give-up-a-lattice-node-add47-A.md`) and B (00:40Z, `tesslane-which-folds-give-up-a-lattice-node-add47-B.md`): yes
  to the clause. Both anchor a cluster at its least line, no chaining.
- Differences: the start of the scan on a whole turn (A: the run's
  origin, its cluster up to two thresholds wide; B: just after the
  widest gap); B alone: a division point within the threshold of any
  member of a cluster is not laid; where the text goes (A: the unit's
  docs; B: the unit's docs and a few words in the page's sentence).
- Addendum 48 (problem branch @ ddc571ae4a) sets the three side by
  side, says the orchestrator would take B's on each and why
  (intrinsic to the lines; closes the short piece; the page must not
  say what the code does not do), and asks A for a yes. Sent 00:41Z.

## Addendum 48 answered: agreed on the cluster rule (2026-12-15 00:42Z)

- A (00:41Z, `tesslane-which-folds-give-up-a-lattice-node-add48-A.md`): yes to 1, 2 and 3; nothing in the
  origin rule does work the widest-gap rule does not; the origin
  enters only as the tie-break.
- B (00:41Z, `tesslane-which-folds-give-up-a-lattice-node-add48-B.md`): nothing to add to the rule; one
  reading for the unit's docs and a row: across the wrap "the lesser
  in the division's angle" is the first line the scan meets, not the
  smaller number, and the wrap row asserts which end the line stands
  at. No change to the page's clause.
- Agreed text for the page: "lines of the run within `NAME` of the
  division's step of one of them, or that the fold read cannot resolve
  apart from it, are one line: where one of them is a rim's end the
  line stands at that end, and a division point that close to it is
  not laid; where both are ends the line stands at the lesser of them
  in the division's angle, on every face of the run; a rim that owns
  one of them keeps that end as its chord point and takes none at the
  line, and a rim that owns neither takes the line's".
- For the unit's docs: anchored clusters (no chaining), the scan
  starting after the widest gap, a division point within the threshold
  of any member not laid, and the four rows.
- Lane told at 00:42Z (priority now). The question to Ev waits on its
  runs under this text.

## The corrected clause built and run on forced cells (lane, 2026-12-15 00:53Z)

- Report: `tesslane-which-folds-give-up-a-lattice-node-corrected-clause-lane.md`
  (probe `2e48e2a825`, switch `LANE_R2C`; the lane's figures, not
  re-run by the orchestrator).
- Before this build the probe chained, per face; the earlier
  three-end merge on the forced cell was a chained cluster (0.053 rad
  wide against a forced threshold of 0.03).
- Under the agreed clause and anchored clusters the forced cell
  meshes (186 triangles); rims owning no end carry one point per
  line; the owning rim keeps its end and takes none at the line;
  every face holds the line at the lesser.
- The four rows: three chained ends give two lines; reversed visiting
  order gives the same canonical mesh; the wrap gives one line at the
  first end the scan meets, but that cell refuses `FoldedTriangle`
  under the forced 1.6 rad threshold (main meshes it); a division
  point near a cluster's last member is not laid.
- Not built: a physical body with the owns-neither topology, or one
  with two ends near the wrap. Both stay owed by the unit.
- Open with the lane: what "the nodes at the −333.20 and −26.80 lines
  are dropped by the clearance" on face 1v11 means for the line being
  held on every face (asked 00:58Z).
- Not sent to the designers as a round: nothing in it asks them for a
  decision. It goes with the final text of the question.

## The agreed rule refuses a body that meshes on main (2026-12-15 01:01Z)

- Lane reports 00:54Z to 00:58Z: `…-oldclause-ci-lane.md`,
  `…-corrected-ci-lane.md`, `…-reopen-i-lane.md` (its figures; none
  re-run by the orchestrator).
- Held under the corrected clause: ci set (same outcomes and triangles
  as the earlier clause, +0.56% against main, shortest rim piece
  8.89e-4 of a step, every merged cluster a pair of ends one or two
  ulps apart), pole map identical to main in outcome and rounds, 100
  controls mesh with no round, both notched-pipe rows pass, every
  built near-tangent cell meshes.
- Did not hold: ring 1, tube 0.001, one rim ending 1e-2 rad inside the
  45° division point. main and a sixteenth as the threshold mesh it;
  the fraction-or-K rule refuses `FoldedTriangle` at δ 1e9 and 1 (a
  fold of 40% of |n|, not a rounding one). The rim piece is 1.27e-2 of
  a step, between the two thresholds. This is the first of the two
  reopen tests the designers set for the agreement of addendum 45.
- Addendum 49 (problem branch @ e6c7ea3ad7) hands both designers the
  reports and asks what the cell is, whether the agreement of
  addendum 45 stands, and what else to measure. No options offered.
  Sent 01:01Z.
- Asked of the lane at 01:00Z (priority now): the gap sweep on that
  body on main, a sixteenth and the fraction (is a sixteenth a cure
  or a moved window); which tubes; the fold's make-up, and the same
  triangle with the rim's end in the division point's place; the
  column without the rim's point and the reverse, if cheap.
- The correction of the earlier section: its last bullet said the
  corrected-clause results would go to the designers with the final
  text. They went with addendum 49 instead.
- Next addendum = 50.

## Addendum 49: A's answer; addendum 50 (2026-12-15 01:03Z)

- A (01:02Z, `…-add49-A.md`): the cell falls under no clause of the
  principle (the first corner is a chord point of a curve that holds
  neither coordinate, standing inside the strip between the end's
  line and the division point); the two-ends part of addendum 45
  stands; the part for a division point beside an end is refuted as
  argued and held only pending the gap sweep: back to a sixteenth
  derived from the cap if that cures it with no fold above, else the
  cause is not a threshold and the question is what the division owes
  a section chord point between two of its lines. Four further
  measurements, handed to the lane as written (01:03Z).
- B: not in yet.
- Lane 01:02Z (`…-fold-anatomy-lane.md`): the section edge bows
  0.058° into the face; the fold's triangle with the rim's end in the
  division point's place is the right way round; main lays no column
  at −315° on that face.
- Addendum 50 (problem branch @ b59f016122): that report, the
  controls and the 1v11 clearance answer, as data to both. Sent
  01:03Z. Next addendum = 51.

## Addendum 49: B's answer; addendum 51, a round (2026-12-15 01:04Z)

- B (01:03Z, `…-add49-B.md`), written before the sweeps landed: the
  cell is the principle's second fault with the first row's real
  points in place of lines (the node on the division point's line is
  dropped by the clearance; the boundary point that serves stands
  0.53° off the line against an allowance of about 1.7 tube-radii,
  0.096° at tube 0.001, computed). Takes the sixteenth back in, as the
  clearance's own constant; the fraction and K stay for two lines that
  cannot be dropped. Predictions recorded for the lane's four
  measurements (a thin refusing band just above a sixteenth, roughly
  2.81° to 2.85° of gap; tubes under about 0.0055 refuse at this gap;
  the column without the rim's point meshes). Names a class no
  threshold reaches (a slanted cut, the fold on the end's own line)
  and asks five measurements, handed to the lane as written (01:04Z).
- Positions after 49: both drop the fraction for a division point
  beside a line that cannot be dropped; they differ on what the cell
  is and on which constant the sixteenth is (A: 1/(2N) from the cap;
  B: the clearance's own). Positions moved and did not meet, so a
  further round: addendum 51 (problem branch @ 792da3d540) hands each
  the other's answer. Sent 01:04Z. Next addendum = 52.

## Addendum 50 answered (2026-12-15 01:05Z)

Both answers crossed addendum 51 (sent before it reached them).

- A (01:03Z, `…-add50-A.md`): changes its reading of the cause to the
  dropped first-row node: a rim chord point standing over a row edge
  whose line has lost its node; the narrow strip is not what folds. A
  sixteenth cures this cell only because the section nearly holds the
  angle. Adds a cell (a section crossing a division column near a
  row, the rim's end a step away): if it folds, the cure is not a
  threshold. Handed to the lane at 01:05Z, to run with B's slanted
  cut.
- B (01:03Z, `…-add50-B.md`): its answer to 49 stands; prediction 3
  confirmed (0.72 of a tube-radius against "about 0.7"). Adds that
  main divides the face's window, so on main no lattice line can
  stand within a step of a rim's end; dividing the turn is the first
  thing that can put a line nearer a rim's end than the lattice's own
  clearance.
- So on the mechanism the two now read alike, each from the dump and
  neither from the other. Open between them: whether a sixteenth is
  the cure (and whose constant), which both make wait on the same
  kind of cell (A's cell 5, B's slanted cut).

## Addendum 51 answered; addendum 52, a round (2026-12-15 01:06Z)

- A (01:04Z, `…-add51-A.md`): B's mechanism moves it and answers its
  strip reading. Not moved on the constant, for two reasons (the
  threshold on a rim end's distance is a proxy for the first-row
  boundary point's distance; tied to the clearance, at its announced
  value of 1/2 the rule leaves a gap of 1½ steps, over the cap). Puts
  the cure at the mechanism: B's candidate c-ii, with the fraction or
  K kept, if the slanted cut refuses where main meshes; else a
  sixteenth as 1/(2N). Adds: c-ii on the cell, the slanted cell, the
  controls and the ci set (handed to the lane 01:06Z).
- B (01:04Z, `…-add51-B.md`): the two readings are one fact; takes
  A's statement of the condition, keeps its own for why it folds and
  how thin. The pole-map row is kin, to cross-reference. Predicts
  main with only the column forced meshes unchanged. Holds that the
  threshold is the clearance's own constant.
- Positions moved (both on the mechanism) and did not meet (where the
  cure belongs; whose constant). Addendum 52 (problem branch @
  f9844994cf) hands each the other's answer and asks each about the
  other's reasons. Sent 01:06Z.
- The orchestrator's note to both (01:06Z): in the refusing cell the
  section edge never crosses the division point's line (−315.573° to
  −315.515° against −315°, the lane's dump), so c-ii as worded has no
  crossing to take there. Asked the lane whether "where it crosses"
  is well defined before it builds c-ii. Next addendum = 53.

## Addendum 52 answered: met again on the cure; addendum 53 (2026-12-15 01:08Z)

- A on 52 (01:06Z, `…-add52-A.md`): reason 1 answered for this cut,
  not in general; reason 2 is its reason for a cure at the mechanism,
  not for 1/(2N); a sixteenth, if it is the means, as the clearance's
  own with a sentence in the clearance's debt paragraph.
- B on 52 (01:06Z, `…-add52-B.md`): drops the clearance-constant
  argument on both of A's reasons; a sixteenth is a stopgap if kept.
  c-ii cannot act on this cell (the section edge never crosses the
  line, read from the dump independently of the orchestrator's note).
  Proposes c-iii: a rim takes a division point only where the lattice
  lays the node beside it on that line; else the point is taken on no
  rim of the run and the line is not laid. c-ii stays for a rim's end
  on a slanted cut.
- A on the crossing note (01:06Z, `…-crossing-A.md`): c-ii read too
  broadly; the cure has two halves by whether the displacing edge
  crosses the line: (ii) the edge takes a point at the crossing;
  (iii) the division point is not laid and the end serves.
- B on the crossing note (01:06Z, `…-crossing-B.md`): the same as its
  answer to 52.
- Lane 01:06Z (`…-item4-lane.md`): the fold needs the rim's point,
  not the column; both designers had predicted it.
- So both wrote the same cure for this cell before seeing the
  other's. Not yet settled, and put to both in addendum 53 (problem
  branch @ 9e3f2339b8, sent 01:08Z): a division point displaced by an
  edge that does cross its line (A: the edge takes a point; B: the
  division point is dropped); which node on which face of a run
  decides; what the page says.
- Lane re-ordered at 01:07Z: sweeps, slanted cells, a count with no
  build, then c-iii built and run; the forced column on main skipped
  as answered. Next addendum = 54.

## The tube sweep; addendum 54 (2026-12-15 01:09Z)

- Lane 01:07Z to 01:08Z (`…-tubes-lane.md`, its figures): under the
  fraction or K a window of gaps folds on tubes 0.01, 0.003 and 0.001
  (lower edge 0.038, 0.0127, 0.0064 of a step; upper edge near 0.06
  to 0.08); the thinnest refuses, the others take up to 23 rounds.
  Under a sixteenth at tube 0.01 the fold persists just past the
  threshold (0.076 of a step, one round). main meshes every cell with
  no round.
- B's prediction of the refusing tubes at 1e-2 rad (under about
  0.0055): 0.01 clean, 0.003 folds and converges in 7 rounds, 0.001
  refuses.
- Addendum 54 (problem branch @ cedf151693), data to both, sent
  01:09Z. Next addendum = 55.

## Addendum 53 answered: agreed on the rule; addendum 55 (2026-12-15 01:11Z)

- A (01:08Z, `…-add53-A.md`) and B (01:08Z, `…-add53-B.md`), neither
  having seen the other's: three cases by what the displacing edge
  does (crosses the line: the edge takes a point at the crossing, the
  division point stays; does not cross and ends on that rim within
  the clearance: the point is laid on no rim and no face of the run,
  the end serves; neither: no rule until counted). B moved to A's
  half (ii) for the crossing case, on the two-step gap that dropping
  a mid-rim point leaves. Both: the row beside a rim only, read on
  every face the rim borders, the decision the run's.
- They differ on the page: A, today's means under the sentence as it
  stands; B, a clause in the principle (", and each stands on a line
  that has a point of the face on the row beside that rim"). B would
  not sign the clause before the slanted cells, the count and the
  crossing case are run.
- Lane 01:08Z to 01:09Z (`…-gap-sweep-lane.md`): at tube 0.001 the
  fraction-or-K refuses from 1e-2 to 0.0625 of a step, clean from
  0.065; a sixteenth never refuses and takes no round; main refuses
  the body with the end 0.5 and 0.9 of a step inside; tube 0.0003 and
  the ×100 body refuse under the fraction-or-K at 1e-2 rad.
- B's predicted band just above a sixteenth (about 0.0624 to 0.0633)
  is straddled, not tested; 0.0627 and 0.0630 asked of the lane.
- Addendum 55 (problem branch @ eecd2ea557) hands each the other's
  answer and asks each about the other's reason on the page. Sent
  01:11Z. Lane told the three-way count and that the build is case 2
  first, case 1 only if it occurs, case 3 reported. Next addendum =
  56.

## Addenda 54 and 55 answered: the direction signed; addendum 56 (2026-12-15 01:12Z)

- Correction: the previous section's heading and its "Sent" time
  said 01:11Z; the clock read 01:10Z.
- A on 54 (01:09Z, `…-add54-A.md`): the window's upper edge is the
  clearance plus the section's lean; drops "within the clearance"
  from case 2's trigger (the tube-0.01 cell at 0.076 of a step).
- B on 54 (01:09Z, `…-add54-B.md`): the lower edge is its computed
  allowance on all three tubes (2.4 tube-radii, each between the last
  clean and first folding cell); the upper edge's width under-read;
  asks the corners of the tube-0.01 fold at 0.076 and whether that
  node is laid.
- A on 55 (01:10Z, `…-add55-A.md`): B's reason answers it; the words
  go in the clearance bullet, saying what "serves" means. Signs the
  three cases and the "which node" rule as the unit's direction.
- B on 55 (01:10Z, `…-add55-B.md`): signs the same as the direction,
  the page's words held; a clause naming no row (", and each stands
  on a line that the lattice lays up to that rim"); a fallback (A's
  means clause, the question to Ev saying the principle's clauses
  were met by a cell that folded). Wants main's refusal at 0.5 and
  0.9 of a step in the question as a measured gain.
- Agreed: the direction. Open: the page's words only (three
  wordings). Addendum 56 (problem branch @ 8ca2d76d24) puts each to
  the other and says a split on placement goes to Ev as it stands.
  Lane told case 2's trigger without the distance limit, and the
  dump of the tube-0.01 fold ahead of the build. Next addendum = 57.

## Addendum 56 answered: crossed on the page; addendum 57, one text (2026-12-15 01:13Z)

- A (01:12Z, `…-add56-A.md`): B's "lays up to that rim" answers its
  objection and B's point about the division's sentence moves it;
  would sign both (B's clause in the principle, its own sentence in
  the clearance bullet with "and the line then reaches the rim
  through it"), or one clause in the principle naming the boundary
  point.
- B (01:12Z, `…-add56-B.md`): takes A's placement and A's sentence in
  place of its clause, with two changes ("the one beside a rim … that
  rim's"), a pointer in the principle ("(and see the clearance,
  below)"); withdraws its fallback; notes the sentence's last clause
  is a rule for case 3 as well, to be said in a tracker row.
- Each moved to the other's side. Addendum 57 (problem branch @
  18fafd6773) assembles one text (B's latest: the sentence with the
  two changes, the pointer, A's means clause, the debt sentence, the
  line in the question to Ev) and asks each for a yes. Next addendum
  = 58.

## Addendum 57 answered: agreed on the page; the dense sweep; addendum 58 (2026-12-15 01:15Z)

- A (01:13Z, `…-add57-A.md`): yes to the text and to B's two changes.
- B (01:14Z, `…-add57-B.md`): yes to all five items, no words
  changed. Its yes to "a line for which none does is not laid" holds
  while the three-way count finds no case 3 on ordinary bodies; a
  tracker row is to say what the sentence does in case 3, that it is
  unmeasured, the count's figures, and that the first body found
  there reopens the sentence.
- **Agreed text for the page:** (1) the principle's clauses
  unchanged, with "(and see the clearance, below)" after "…where a
  triangle can be wound against the face"; (2) in the clearance
  bullet after "…the boundary point already there serves.": "Where
  the node is the one beside a rim and stands on a line that that
  rim's chord point also stands on, the point that serves stands on
  that line too; a line for which none does is not laid."; (3) in
  today's means of the division, after the merged-lines clause: "a
  division point whose line has no node beside a rim (the boundary
  clearance leaving it unlaid for a point of an edge that meets that
  rim without crossing the line) is not laid either, the end
  serving"; (4) the clearance's debt paragraph: when that constant
  moves, this is re-measured with it; (5) the question to Ev says a
  cell met the division's clauses and folded, what closed it, and
  that main's own refusal on that body is cured.
- Lane 01:13Z (`…-plan-lane.md`): its order for the build (the other
  edges' chord points, then the nodes beside the rim under the
  clearance, then the rims; no circle); one to two hours; the
  designer's cell with the end a whole step away cannot be cut by a
  plane on tube 0.001 (at most about 17°). Told to build the 17°
  version and the signed wording.
- Lane 01:14Z (`…-dense-sweep-lane.md`): corrects "a sixteenth is a
  cure at tube 0.001": under a sixteenth the body refuses at 0.063 of
  a step (clean at 0.0625 and 0.064); on tube 0.01 rounds from 0.063
  to 0.075. The window's upper edge does not depend on the rule. B's
  band predicted before the sweep (about 0.0624 to 0.0633) holds the
  refusal; on tube 0.01 the edge is past B's 0.071.
- Addendum 58 (problem branch @ 6c0371027b): the agreement and the
  sweep, to both, nothing asked. Next addendum = 59.
- Before the question opens: the tube-0.01 fold's corners; the
  slanted cells; the three-way count (ci set, controls, pole map);
  case 2 built and run on the cell, both sweeps, the slanted cells,
  the controls, the ci set and the pole map.

## A fold the signed rule does not reach; addendum 59 (2026-12-15 01:16Z)

- A on 58 (01:15Z, `…-add58-A.md`): nothing changes.
- Lane 01:15Z (`…-tube001-fold-lane.md`): the tube-0.01 fold at
  0.076 of a step is not case 2: the node beside the rim on the
  division point's line is laid; the middle row's node on that line
  is dropped for the section edge's point; the fold is that point and
  two lattice nodes, no rim point. One round, 144 triangles against
  main's 108.
- Lane 01:15Z (`…-main-fold-band-lane.md`): the band above a
  sixteenth at tube 0.001 is 0.0627 to 0.0633 refusing, 0.0636
  rounds, clean at 0.0624 and 0.064 (B's prediction: about 0.0624 to
  0.0633); main's own refusal on that body is a column 0.099° inside
  a rim chord's span (the fork's first fault).
- The designers' "a node unlaid in a deeper row is the clearance's
  ordinary work, the same on main" does not hold on this body: main
  lays no column there. Addendum 59 (problem branch @ 4b6059de32)
  asks both whether this is inside what the fork owes, whether the
  agreed sentence reaches it with its two limiting phrases removed,
  and what to count. Next addendum = 60.

## Addendum 59 answered: inside the fork; addendum 60, one sentence (2026-12-15 01:19Z)

- A (01:17Z, `…-add59-A.md`): inside the fork; the same mechanism one
  row in; its "interior rows are the clearance's ordinary business"
  was wrong for a line the division lays. The sentence reaches it
  with "the one beside a rim" removed.
- B (01:18Z, `…-add59-B.md`): inside; computes the fold condition
  (the row chord's sag at the line against k·r) and a window that
  fits the tube-0.001 refusals at both edges (0.0044 to 0.0638 of a
  step), so those refusals are likely this shape and the rule as
  first signed (the row beside a rim) would cure little. Moves the
  sentence's limit from the row to the edge ("and the point belongs
  to an edge that meets that rim"), so a hole deep in a face does not
  unlay a line across the run. Cannot place the 4 rounds on tube 0.01
  at 1/32 and 0.04. Asks the corners at tube 0.001, 0.03 of a step.
- Addendum 60 (problem branch @ 0850c7ad70) puts B's sentence and
  means clause to A for a yes. Lane told the new trigger (a node in
  any row; an edge that meets that rim without crossing), the corners
  ahead of the build, and B's additions to the count. Next addendum =
  61.

## Agreed again; the slanted cut; addendum 61 (2026-12-15 01:20Z)

- A on 60 (01:19Z, `…-add60-A.md`): yes to B's sentence; the edge
  limit is right because the line can go only where the rim has an
  end to serve. A tracker row beside case 3 for a hole's point
  displacing a division line's node, the line kept.
- **Agreed text for the page:** addendum 57's items 1, 4, 5; item 2:
  "Where the node stands on a line that a rim's chord point also
  stands on, and the point belongs to an edge that meets that rim,
  the point that serves stands on that line too; a line for which
  none does is not laid."; item 3: "a division point whose line has a
  node the boundary clearance leaves unlaid for a point of an edge
  that meets that rim without crossing the line is not laid either,
  the end serving".
- Lane 01:19Z (`…-slanted-lane.md`): the slanted cut. Tube 0.001 not
  built (the boolean refuses, typed). Tube 0.01: main refuses at
  0.3°, 1° and 2°; the division meshes 0.3° and refuses 1° and 2°,
  the two thresholds identical. No cell meshes on main and refuses
  under the division.
- Addendum 61 (problem branch @ f9a4a812eb): the agreement and the
  slanted cut; asks both whether this closes the branch "the rule
  must cover ends" and what the question to Ev says of it. Next
  addendum = 62.
- To file with the question's PR: a tracker row for the slanted
  section on a thin tube refusing on main (the corners in the lane's
  report), cross-referenced with the pole-map row; a row for case 3
  and the hole's point.

## Addendum 61 answered; which shape the refusals are; addendum 62 (2026-12-15 01:21Z)

- A (01:20Z, `…-add61-A.md`) and B (01:20Z, `…-add61-B.md`): the
  slanted cut closes the branch "the rule must cover ends"; case 1 is
  not owed by this fork unless the cell still out (the section
  crossing a division column, the end 0.38 of a step away) meshes on
  main and refuses under the division. The slanted section gets a
  tracker row (B: unmeasured below tube 0.01, with the boolean's
  refusal as the reason; the three cells and the fold's shape) and
  one line in the question to Ev (each gave a sentence).
- Lane 01:20Z (`…-dumps-lane.md`): the corners at tube 0.001 (0.03
  of a step under the fraction; 0.063 under a sixteenth) and tube
  0.01 (1/32, 0.04): all the rim-point shape, and the division
  point's line has no node laid in any row. B's computed reading (the
  middle-row shape) is not what the corners show there; the
  middle-row shape is the tube-0.01 cell at 0.076 only. The agreed
  trigger covers both.
- Addendum 62 (problem branch @ 8a3667eae3): that, as data, to both.
  Next addendum = 63.
