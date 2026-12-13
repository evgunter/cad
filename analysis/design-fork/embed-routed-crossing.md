# Design fork: what ends a routed walk on a body whose faces cross beside a shared edge

Program EMBED. Protocol `01b2fbcb3f` (`docs/DESIGN-FORK-PROTOCOL.md`).
Item: `work/embed/a-routed-pair-the-certificate-never-certifies-walks-to-the-pair-budget.md`, with `work/embed/a-crossing-between-faces-that-share-an-edge-is-refused-without-a-witness.md`, both on `embed/wedge-clears` (PR 8359, head `b014f389d8`).

## Draw

Drawn 2026-12-13T11:23Z: two `/dev/urandom` bytes (`od -An -N2 -tu1 /dev/urandom`), **73, 139**.
- First byte 73 is below 86, so **three designers**.
- Second byte 139 is not 255. 139 mod 3 = 1, so **Fable is B**, and the two Opus designers are A and C.

All three are fresh cloud sessions with no context of earlier forks. They get one identical statement: `embed/w3-briefs` `briefs/design-routed-crossing.md` at `fa237002ce`, dispatched concurrently. Exact versions are read from each session at its report.
- Dispatched 2026-12-13T11:24Z, concurrently:
  - A `session_018u3gVFyHAvEdohFkjhyNb5`, configured `claude-opus-5-5`;
  - B `session_018u3gVKZMd8PQoGq8vBw8cm`, configured `claude-fable-5-2`;
  - C `session_018u3gVHKEkomGZhmbrvGjbY`, configured `claude-opus-5-5`.

  Each gets the same prompt text, pointing to the brief at `fa237002ce`.
- 2026-12-13T11:26Z: one addendum, sent identically to A, B and C at priority "now": the wedge lane's measurement of the mitre row as a fourth crossing row of the class (707 s to `Budget{Pairs}` against a 9.85 s pin of `Uncertified{.., Departure}`).

## First reports (recorded as each arrives, before any reconciliation)

- **C** delivered 2026-12-13T11:31Z (7 min from dispatch; it read the code and built nothing). Verbatim: `embed-routed-crossing-C-first.md`. Served model (`get_session` `last_served_model`): `claude-opus-5-5` (Opus 5.5). Tokens, read after its turn ended: input 54, output 31,170, cache read 3,628,513, cache write 110,387, cost USD 2.23.
  - Answer: the certificate gains a fifth outcome, `Crosses { witness }`, shown by sides. Two points of one face's cell are decided more than the band from the other's carrier, on opposite sides of it, and the carrier's zero set between them is decided inside both trims. No stop is needed. The pair budget stays as the backstop for crossings shallower than the band. It would also build PR 8452's part asks (near-run), which convict a subset before the walk.
  - Argument: every stop is a count standing in for an outcome that does not exist, so the defect is the missing outcome.
  - Confidence: likely (premise sure; soundness on free-form unsure; cost not measured).
  - Rejected the framing: y (not "which stop").
  - Proposed changing ratified text: y (adds a sentence to `[topology.tiers]` beside "a distance only clears", and the certificate paragraph's dual).
- **B** delivered 2026-12-13T12:40Z (1 h 16 min from dispatch; it prototyped on the branch). Verbatim: `embed-routed-crossing-B-first.md`. Served model: `claude-fable-5-2` (Fable 5.2). Tokens, read after its turn ended: input 99, output 46,003, cache read 8,676,091, cache write 172,771, cost USD 6.34.
  - Answer: the certificate shows `Crosses` by a change of side. A connected piece of one face stands more than the band off the other's surface on both sides, over a part of that face decided inside its trim. No stop on a depth or a count.
  - Measured with an f64 prototype: every crossing row ends in 0.03–1.6 s, and no valid body is convicted.
  - Two rows the brief listed among the crossings are not crossings: the control tongue is valid, and the far corner is band proximity. Those go to PR 8452's part ask (near-run).
  - Argument: the certificate has only a positive finding, so any stop is a guess at "never"; the missing thing is the second finding. It reads two distances past the band with their signs, which PR 8533 allows, so it does not undo PR 7994.
  - Confidence: likely (soundness sure; enclosure likely; valid-body cost likely small).
  - Rejected the framing: y.
  - Proposed changing ratified text: y (a new `[topology.tiers]` sentence, "A change of side", and E7 on the branch).
- **A** delivered 2026-12-13T13:14Z (1 h 50 min from dispatch; it prototyped on the branch). Verbatim: `embed-routed-crossing-A-first.md`. Served model: `claude-opus-5-5` (Opus 5.5). Tokens, read after its turn ended: input 176, output 55,537, cache read 16,086,057, cache write 172,563, cost USD 5.71.
  - Answer: the certificate gains a conviction read by sides, not by distance. B's cell holds a point decided more than the band above A's surface and a point decided more than the band below it, joined over A's cell, with both cells decided inside their faces. That is `Crosses` with a point. No stop is added; the budget stays as the backstop.
  - Measured with an f64 prototype:
    - the crossing rows end in 0.02–2.6 s;
    - the dip grid takes 166 s, its shallowest settings at pair depth 45–50;
    - no valid body is convicted;
    - the prototype's own cost on the flat cone is 86 s → >900 s, and on the far-corner grid 567 s → >1,700 s (iterative feet). A closed-form side is expected to remove that, but is not measured.
  - Argument: depth is not what tells a late certifier from a crossing; a change of side is. Each reading is a clear past the band, so nothing in the band is read.
  - Confidence: likely (soundness sure).
  - Rejected the framing: y.
  - Proposed changing ratified text: y (a `[topology.tiers]` paragraph, E7, `Embedding::Crosses`).

## Agreement (2026-12-13T13:17Z)

All three recommend the same final state:
- the certificate gains a conviction, `Crosses` with a point;
- it is shown by a change of side, read as two signed distances past the band, with the cells or the crossing point decided inside both trims;
- no stop on a depth or a count;
- the pair budget stays as the backstop for what no reading decides (one-sided touches, crossings shallower than the band, free-form carriers until presented);
- a new `[topology.tiers]` sentence beside "a distance only clears", which stays.

They differ only in points that are not the recommendation, carried to the PR as stated:
- **Scope.** A says routed pairs only. B says one finding for every pair of cells sharing nothing, since faces sharing only a vertex, and a face against itself, are still convicted by distance. C says routed.
- **What `Crossing` carries.** A and B: it should say which evidence it carries.
- **PR 8452's part asks.** B and C: build them as well (near-run, dispatched), for band proximity at a boundary part, which no side change can end.
- **Cost on valid bodies.** A measured its prototype's iterative cost as large, and expects a closed form to remove it. B measured +33% on the control tongue. C did not measure.

So no reconciliation round is run (rule 5: rounds run when the designers disagree).
- **Closing round**, dispatched 2026-12-13T13:22Z. One assembled draft and two marked choices (scope; what the witness carries) went to all three, each shown the other two first reports verbatim (`embed/w3-briefs` `briefs/design-routed-crossing-closing/to-{A,B,C}.md` at `be3e378591`; the common text is `embed-routed-crossing-closing-round.md` beside this file).
- Correction to two times above: they were written without `date -u`. The agreement section was written at 13:15Z, not 13:17Z, and the closing round was dispatched at about 13:15:40Z, not 13:22Z (the commit times are `118e494f9a` 13:14:54Z and `3402a4802a` 13:15:55Z).
- **A, closing round**, 2026-12-13T13:16Z: AMENDED, two sentences; the rest is signed. Verbatim: `embed-routed-crossing-A-closing.md`.
  - Sentence 2: the crossing point exists by the intermediate value theorem and is not decided. The path stays over a part of the other face decided inside its trim, and the cell is decided inside its own trim, which also excludes a two-sheet carrier's other sheet.
  - The parenthesis adds "a face's edge or corner within the band of the other face".
  - Choice 1: (b), every pair of cells sharing nothing; whether distance's conviction then goes for vertex-only and self pairs is left to that class's own measurement.
  - Choice 2: yes. The clause says only "with that point and the two sides it was shown by"; the variants are the unit's.
- **B, closing round**, 2026-12-13T13:16:47Z: AMENDED, three sentences; the rest is signed. Verbatim: `embed-routed-crossing-B-closing.md`.
  - Sentence 1: "two cells that share nothing cross" (the argument never uses the shared edge).
  - Sentence 2: the crossing is a set, not a point held: everywhere the path can meet the surface is decided inside the other face's trim, off what the two cells share; the path is decided inside its own face.
  - Sentence 3: "Each side is a distance decided past the band, with its sign" (the trim placements are readings and are not distances).
  - Sentence 6: the parenthesis is not the whole list; "a touch from one side and a crossing no deeper than the band never resolve".
  - Choice 1: (b) in the text, (a) in the unit; distance's conviction stays where the pieces do not meet; vertex-only and self pairs are their own decision.
  - Choice 2: yes, in the unit, not the clause.
  - For the PR: it does not end the far-corner rows; the two prototypes' cost differs by an order of magnitude (seek the point first); the reach is searched, not fixed; free-form faces likely have no gap (interval Newton or Miranda), unmeasured; E7 is agent text; pose variance is covered by PR 7319; PR 7994's answer stays true.
- **C, closing round**, 2026-12-13T13:16:52Z: AMENDED, three sentences (2, 3, 6); the rest is signed. Verbatim: `embed-routed-crossing-C-closing.md`.
  - Sentence 2: every meeting of the path with the surface is decided inside both trims, off what the cells share (or an existence proof on a box decided inside both trims).
  - Sentence 3: two side readings are distances, and the rest are placements.
  - Sentence 6: a touch away from both faces' boundaries (PR 8452's part distance refuses one at a boundary by name); "budgets".
  - Choice 1: (b) for the reading; distance's conviction stays.
  - Choice 2: yes, two variants in the type; E7 names both.
  - For the PR: what stays refused, and its cost; cost unmeasured (closed form, subtree roots); why both sides must be past the band (an edge ε off at a shallow angle crosses in a strip about ε/sin θ wide at depth about ε); free-form keeps the walk; E7; the `Departure` refusal text misleads; the two "never `Crosses`" valid rows stay pinned.
- **What moved.** All three amended sentences 2, 3 and 6 for the same reasons, and agree on both choices. The wording differs.
- **Second closing round**, dispatched 2026-12-13T13:19Z (`date -u`): one merged text to all three, with the source of each change, asking SIGNED or one amendment per sentence (`embed/w3-briefs` `0db0942bdb`; `embed-routed-crossing-closing-round-2.md` beside this file).
- **Second closing round replies** (verbatim: `embed-routed-crossing-closing-2-replies.md`):
  - A, 13:19:39Z: SIGNED.
  - C, 13:19:45Z: SIGNED. For the PR body: say why both sides must be past the band.
  - B, 13:19:46Z: signed S1–S5 and amended S6. Under scope (b), distance convicts a touch between pieces that do not meet, so "never resolves" holds only "between faces that meet". For the PR body: the colon is not the whole list (valid bodies not yet certified end at the budgets too).
  - B's S6 amendment was taken without a further round: it follows from the choice-1 answer all three gave (distance's conviction stays where it reads), and it contradicts no one's text.
- **Agreed.** The `[ev]` PR 9184 (`embed/ev-routed-crossing`) opened 2026-12-13T13:21:30Z. Commits: the DESIGN paragraph `18cfa92794` and the row's recommendation half `d9161e99f2`. The body carries each `For Ev` section verbatim, labelled.
- Tokens for the row, filled in with the mapping: read each designer's `get_session` usage after Ev answers. The first-report numbers are above.
