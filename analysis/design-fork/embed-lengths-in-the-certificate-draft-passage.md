# One assembled draft, for all three designers

Assembled by the orchestrator from the three round-2 reports (`/root/embed-fork9/{A,B,C}-r2.md`). The same file goes to all three. The text edited is `[topology.tiers]` as PR 8521 leaves it (`/root/embed-ev-edges/docs/DESIGN.md`, search "the angle between them is zero").

## Substance taken as agreed (say so if it is not)

1. No rate in the certificate is multiplied by a length: no run, no tie arm, no cell or piece width.
2. Beside a tangent contact the certificate reads two things over each cell: the sign of the relative curvature, and one distance, the depth of the crossing the first order may leave there (the square of the rate at which a face leaves the contact, over twice the least relative curvature over the cell), decided within ε. The certificate owns it, as it owns the corner-vertex gap and the pencil's residual. It decides a thing tier 3 never decided.
3. At a tied vertex that distance replaces the first-order check (`level`) and both arm readings. At an edge's end it is new and closes the gap between tier 3's stations. At a lens node the pencil's residual already is that distance, and only the sagitta becomes a sign.
4. The five-more sites and the corner leans read signs at their enclosures. The corner-vertex gap stays, a distance.
5. The cusp site fires only where tier 3 classed nothing and only names a refusal: it reads "the normals' sum is not decided nonzero" at the enclosure, no reach.
6. Main today: the conceded depth is at most ε/(4K) at an end's stations and at a tied vertex, at most ε at a lens node, the shared edge's own error (at most ε) beside each; between an end's stations nothing bounds it. Ev was told "at most ε" on PR 8059 with no such caveat, and the PR will say so.

## The draft text

**(T1) The second-order sentences.** Old (as PR 8521 leaves them):

> the angle between them is zero and the parting is read one order up: half the square of a face's run, how far it reaches from what they share, times their relative curvature passes by more than the band, the two curvatures decided apart. A cell holding such a contact is read by that reading and never cut down to the walk's floor; where the curvatures are not decided apart it refuses at once as ambiguous, naming the contact, its recourse the relative curvature's reciprocal ([tolerance.epsilon]). Where tier 3 holds no fact, that reading is the only one.

New:

> the angle between them is zero and the parting is read one order up, by two readings over each cell: their relative curvature across the contact is decided one sign, as the first order decides each face's side; and how deep the two could cross beside the contact, for the angle the first order leaves undecided there, is bounded as a distance and decided within ε, a crossing the proof concedes. That the two curvatures are apart is tier 3's fact where it holds one (an end, a tied vertex), and how far the faces part is asked by the distances above; neither is decided again over a cell. [REFUSE] Where tier 3 holds no fact, these readings are the only ones.

**[REFUSE], two candidates; choose one or say indifferent:**

- **R1:** "A cell where either reading does not resolve is split, and where no smaller cell can resolve it the question refuses naming the contact, its recourse the relative curvature's reciprocal ([tolerance.epsilon])." ("Never cut down to the walk's floor" and "at once as ambiguous" both go: a cell whose sign does not resolve may be split to the walk's stop.)
- **R2:** "A cell holding such a contact is read by these readings and never cut down to the walk's floor: where the relative curvature at the contact itself is not decided one sign it refuses at once, naming the contact, its recourse the relative curvature's reciprocal ([tolerance.epsilon]); otherwise a cell where a reading does not resolve is split." (Keeps the promise that a tangent contact does not spend the walk's budget, by reading the curvature at a point of the contact inside the cell.)

**[DEPTH], what "within ε" covers; choose one or say indifferent.** The text above does not say; the PR body will, and the unit will build it:

- **D1:** the depth and the shared edge's own offset from the other face's carrier are each decided within ε (the stored faces may cross by up to 2ε beside a tangent contact).
- **D2:** their sum is decided within ε (at most ε, as Ev was told; a stored edge whose own error is already near ε refuses beside a tangent contact).

**(T2) The sentence of principle**, added after "no length gates that proof, and it answers for no part of a boundary.":

> Each reading it stands on is a sign, read off its enclosure and held against no band, or a distance it concedes beside what the cells share, decided within ε; no rate in it is multiplied by a length.

(The clause "what tier 3 decided there it reads and does not decide again" is left out as already ratified twice nearby: "never re-deciding one over a cell", "decides none of it".)

**(T3) Nothing else in the clause changes.** No formula for the depth goes in DESIGN (Ev's ruling on PR 8521's fork took the flat-face formula sentence out of this clause); the formula is stated on the crate page beside the code and in the PR body.

## Outside this fork's text

Whether tier 3 should refuse a tie whose first-order angle lies inside the band (as it escalates one at an edge's end) is a question about which bodies tier 3 accepts, not about the certificate. It is not put to Ev in this PR; it will be filed as a row carrying both arguments (for: one rule at an end and at a tie; against: it refuses valid ties whose small angle opens the way the bend does, and bounds the depth at the vertex only). Object only if you think this fork's text is wrong without it.

## What to send back (≤ 60 lines)

1. For each of the six "taken as agreed" points: agreed, or what is wrong.
2. (T1): sign it, or give the exact words you would change and why. Wording preferences that change no meaning: say "indifferent".
3. [REFUSE]: R1, R2 or indifferent, with the one argument that decides it for you.
4. [DEPTH]: D1, D2 or indifferent, likewise.
5. (T2): sign it or amend it.
6. Your final `## For Ev` section, complete and self-contained (it goes into the PR verbatim, labelled with your letter, beside the other two): lead with the decision, define every term, at most 60 further lines.

Do not move toward another designer in order to converge. A split on [REFUSE] or [DEPTH] goes to Ev as a one-line choice.
