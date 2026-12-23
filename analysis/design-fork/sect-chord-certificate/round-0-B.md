## Recommendation (likely)

**A stored piece of a certified curve should be the certified curve itself plus an interval, and it should hold no certificate of its own. The parent's certificate is read for any interval inside the span it was derived over.**

The reason: a locus certificate is a statement about every parameter of a span. Reading it at a sub-span is using the statement, not re-using a cached computation. The equality rule in O5 was written for caches and has no word for this.

Terms:
- **Locus certificate**: C2's limbs 2–3. The carrier lies within the band of both surfaces over a span, and is the only branch of their section in a tube around it.
- **Support**: the exact data the certificate was derived from.
- **Component**: one connected curve of a pair's section, fitted and certified by the march.
- **Chord**: the arc of a component between two sites, stored as an edge.

Nothing was built or measured; this is from reading the tree at `72c0f1c0711` and PRs 7182, 7193 and 5872.

## Premise check

1. **"The chord's stored net is not the component's" is half right.**
   - On a closed component the chord already stores the component's own periodic carrier and an interval (`carried_chord_spec`, the `fitted_loop` arm: `carrier.clone()`). Ball ∪ rod's sections are loops, so this is the measured case. What differs is the net each reader builds from it: `base_opening` for the march, `clamped_view((a, b))` for the edge door (`reading_of`).
   - On an open component the stored net really is different: `cut_arc` re-cuts it with `split_at`.
   - A chord leaving backward stores a reversed carrier on the negated interval.
2. **The miss in PR 7193 is the interval, not the net** (sure). `LocusCertificate::reads` demands `p0.same_value(params.0) && p1.same_value(params.1)`. Its own doc says the stored carrier is the support and "a periodic carrier's view over the interval is a function of it and the interval". So for loops the carrier already compares equal, and only the interval equality blocks the read.
3. **The section's certificate names no support at all** (sure). `SsiCertificate` is five numbers and a tube. `CarriedComponent` has public `carrier`, `span` and `certificate` fields, and `PairSection::seat` re-spans a loop by struct update, keeping the certificate. Nothing ties it to what it certifies except sitting beside it.
4. **The tree already reads a component's certificate for a chord, loosely** (sure). `SplineArc::of_section` takes the cut arc as lying on both surfaces if `component.certificate` is `Some` (`.and_then(|_| …)`), with no comparison. The edge door then derives the same fact from scratch. One fact is established twice, by two rules.
5. **Precedents for "whole certificate read at a part" already exist** (sure).
   - `pcurves::site`: a fitted-grade row's check 4 "reads the WHOLE carrier … each child's certificate IS the parent's".
   - `analytic_rung3`'s doc: "a split edge keeps its parent's carrier".
   - `Curve3::clamped_net` returns a spline's net "whatever the span".

What the issue is evidence of: nothing represents "a certified curve" as one object, and nothing represents "a piece of one". A piece is rebuilt as a fresh uncertified `(carrier, interval)` spec, and the door has to rediscover what the join knew by construction.

## The recommended final state

1. **The section mints the locus certificate.** Where the march certifies a component, it produces a `LocusCertificate` whose support is the stored carrier, the whole span, the pair and the band. The component's fields become private, so the certificate cannot be separated from its curve. Only a derivation constructs one, as today.
2. **`reads` is by containment.** Same carrier content, same pair, same band, and the asked interval inside the certified span. A loop certified over its whole turn covers every span of at most one turn, so a seated span that straddles the base opening's end is covered. A child holds the parent's certificate (an `Arc` clone); no new one is made.
3. **A chord stores its component's carrier.** The open arm stores the component's net over the sub-interval and `cut_arc` goes. The loop arm is as today. Whole-net readers are safe on such an edge, because the whole net is certified on both surfaces.
4. **The certificate is of the stored curve, and each net is a reading of it.** The base opening and a clamped view are two rounded readings of one periodic function. No charge is made for the knot insertion's rounding, as none is made for any other `f64` evaluation (`decided_miss`'s doc: "at `f64` the reading it was decided on is the computation's rounded value"). At an enclosure scalar a view encloses the exact curve, so the restriction is rigorous there.
5. **Direction.** A locus is a point set, and `t ↦ −t` is exact for every kind (`Curve3::reversed`, `reversed_column`). So the certificate also reads the exact reversal of its carrier on the negated interval. The cleaner alternative is to mint each chord in its component's direction, so that no reversed net exists; I did not check whether `mef`/`mekr` can take the swapped order.
6. **Splits follow the same rule.** A split edge's children keep the parent's carrier and certificate. Pcurve rows whose check reads the whole carrier keep the parent's row certificate.
7. **`SplineArc::of_section` reads the same certificate** by the same rule, replacing the bare `Some` test.

**What it makes true.**
- One derivation per section component per operation; rung 3 runs zero times per chord.
- A chord cannot refuse where its component certified.
- "A piece of a certified curve is certified" is a property of the type, not a comparison a door performs.

**What it leaves possible that should be stated to Ev.**
- **Reading is no longer identical to deriving.** Under PR 7182 a read returns exactly what deriving would (D9), and the test pin asserts bit equality. A from-scratch derivation on a sub-span takes its own partition, and could in principle refuse or escalate where the parent passed. So a native body can be accepted where the same body, imported and derived afresh, refuses. That is a difference in completeness, never in soundness: no false claim is accepted. DESIGN's row "A body's at-rest validity | the scalar's `finish`, for native and imported bodies alike" still holds for the routine, but not for the guarantee that it reaches the same verdict.
- **The pin weakens.** For a sub-span read it can assert only that deriving on the sub-span also certifies, not that the records are equal.
- **The decision record.** "A read records what deriving would" cannot hold for a sub-span. The rule would become: a read replays the record of the certificate it reads. Lane parity then needs both lanes to read at the same doors. The march exists at `f64` only (`SsiLane::<f64>::marched()`), so carried chords have no interval partner; split edges do. Unsure; this is for the build to prove.

**Reversible:** yes. Tightening `reads` back to interval equality restores today's behaviour.

**Worked example.** Ball ∪ rod: one loop per section, certified once on its base opening at the operation's band. Eight chords, each `(loop, (a, b))`.
- Today: each chord's door builds `clamped_view((a, b))`, runs limb 2 against both surfaces and the tube; four partner copies run backward and derive again. 12 derivations.
- Proposed: each door checks carrier content, pair, band and `[a, b]` inside the turn, then reads. 0 derivations.

## Is limb 3 really monotone? (likely)

- **Limb 2** restricts trivially: a supremum over a subset is no larger.
- **Limb 3** proves that the solution set inside the box chain is one arc. Restricted to the boxes over `[a, b]`, what holds is: every point of the section in those boxes belongs to the component's one arc. That is the uniqueness an edge needs (no other branch near it).
- It is not the literal sentence "this sub-chain holds exactly one arc spanning the piece": the arc could leave the sub-chain and re-enter. The restricted claim should be worded as the former.

## Alternatives, as final states

- **B. Charge the cut** (the issue row's first idea). Keep the re-cut nets and add a bound on `|view − base|`. Loses: it adds certification arithmetic for a rounding the `f64` lane charges nowhere else, keeps two nets for one curve, and still needs containment for the interval. It solves a problem item 4 above says is not one.
- **C. Per-span certificates.** The certificate becomes a table keyed by the stored net's knot spans; a chord assembles the whole spans inside it and derives its two partial end spans. Keeps reading identical to deriving, and validity a function of the body's data alone. Loses: the tube's boxes do not align with knot spans, the end spans still derive or restrict, and it is much more machinery to preserve the letter of "bit for bit". This is the one to pick if Ev holds that a native body and its import must reach the same verdict.
- **D. As today, de-duplicating the reversed copies** (12 → 8). Coherent. Loses: two derivations of one fact that can disagree, `of_section`'s loose read stays, and about 0.86 s of a 0.5 s target remains.
- **E. A verdict memo.** Rejected in PR 7182 by both designers and not revived: it would miss here anyway, since the inputs differ.

## Ratified text

- **`crates/geom-brep/README.md` O5** changes. It says a certificate "is read wherever that support is bit for bit the same. Everywhere else it is derived again". The recommendation adds that a certificate over a span is read for any part of that span on the same stored curve.
- **Who wrote it.** The current O5 text was written by the SECT orchestrator in PR 7182. Ev asked one question there (memory or file) and approved: "if just saved in memory, yes certainly we can trust our own caches", then "great!". So the bit-for-bit wording is agent text approved in passing; Ev's own words are about trusting in-memory caches. My `git log -S'bit for bit the same'` returned nothing in this checkout, so this provenance is from the PR alone.
- **PR 7182's approved body already contained this answer**: "a chord's locus certificate is the section component's certificate cut to the chord's interval". It was dropped in PR 7193 on a fact (the nets differ), not on a ruling.
- **DESIGN.md**: no clause needs changing. `[surfaces]`' "read by its support (O5)" and the at-rest validity row stand. C4's "the net past the edge's ends is not the edge's" stands as a rule for derivation.

## Is this a question for Ev?

Yes, one, and it is short. The choice between the recommendation and C is not sequencing: it decides whether a certificate may be an inference from a wider one, or only a cache of the same computation. That binds future work, and it edits a ratified clause, so it waits for Ev under `CLAUDE.md` in any case.

Suggested question: **"May a certificate derived over a span be read for any part of that span of the same stored curve, although deriving the part afresh might refuse where the whole passed?"**
- Yes → the recommended state.
- No → C, or D until C is built.

Items 3, 5 and 7 (what a chord stores, direction, `of_section`) are not Ev's: they follow from the answer or are reversible details.

## Confidence

- Recommendation: likely.
- The interval, not the net, is what misses for loops: sure.
- No charge for knot-insertion rounding is consistent with the `f64` lane: likely.
- Limb 3 restricts in the form stated: likely.
- Record replay keeps lane parity: unsure.
- Minting chords in the parent's direction is feasible: unsure, unchecked.

## For the orchestrator

- **Brief correction.** The issue row's frontmatter says P1, and its body says re-banded P1; PR 7193's body calls it P2.
- **Not checked.** The 0.86 s, 12-call and 1.4 s figures (no build run); whether the pose's operands and the chord's pair (`body.add_slot(ctx.partner.clone())`) compare equal by content and in the order `reads` requires; how the march's certification is recorded in the decision log today.
- **Defects off the question, belonging to this row's build rather than new rows.** `SplineArc::of_section`'s uncompared read; `CarriedComponent`'s public certificate beside a re-spannable `span`.
- **Memory.** Nothing in this report came from memory; the session's note folder was empty.
- I read the row's "What is open" section only after forming the options above. Its second idea is close to item 3; its "shifted copy" worry falls away under item 4.
