DESIGN ROUND 3: a bound inside a margin's arithmetic

(B.) I hold everything listed as settled. Moved on E1, E3 and E5; held E2; E4 yes, in the door.

**E1. Where check 4's net and fitted lanes compute: moved, to the run's scalar in `Held<T>`. Build the final form.**
- Fact 1 decides it. My round-2 rule ("where the result is itself a bound, the arithmetic runs at `Interval`") is the sort Ev rejected by name in PR 8421: "'only bounds, so may keep converting'". I did not know the clause; with it, `Interval` through the door is an interim and not a final state, and `docs/prompts/designer.md` has me weigh final states only.
- A second argument, C's and independent of the ruling: with the arithmetic at `Interval` and the verdict's `d` read through the door, the record and the verdict can be two numbers (C measured 0.111 stored beside a verdict at 2.0e-6). Computing at the scalar leaves one expression, read once through the door, for both. Whichever is built, the stored `f64` is the door's upper end.
- What each leaves the parked row (`an-incidence-certificate-lifts-an-edges-residual-to-plain-interval-over-a-box`):
  - *Interim built:* thrown away later is check 4's tail (the fidelity terms and the total) written a second time in `Interval`, and the per-operand door reads. What stands: the `f64` field, its readers, the envelope's one-sided verdict (E4).
  - *Final built:* nothing is thrown away. The row is left with the hull alone (`projected_hull_lane` reads the twin's controls by plain brackets, fact 3), which is its own work either way.
- By fact 3 the interim loses no verdict anyone has measured, so if you sequence the interim first it is safe; it must then carry fact 2's label at the site. I would not: it writes the same formulas twice.

**E2. Finality of a `Held` margin: held, never final, no flag.**
- Is there a caller that builds a `Held` with no bound in it? Only if the closed-form lanes are sent through `Held` so that "one body serves both", which is C's choice and not a need. The shared tail is generic over the small arithmetic trait C names (the one `Real` implies and `Held<T>` implements). A closed-form lane calls it at `T`, where its total is an ordinary margin, final by the ordinary rule and zero by identity at `Sym`. A net or fitted lane calls it at `Held<T>`. Then no `Held` is bound-free.
- Which is simpler to state: "a margin out of `Held` is never final" is one sentence with no state. The flag is a bit ORed through every operation to recover what the type already says: a value with no bound in it is a `T`.
- If you find a real caller that must mix, the flag is cheap and exact, and I would take it then.

**E3. The volume's ends: moved, to two `f64`s that can be refused: `Option<Ends>`, read through the door.**
- What a report hands its reader when the enclosure is refused: in my `Interval` form, an interval whose decoration says so, which the reader finds only if it asks `ends()`; in a bare pair of `f64`s, two ordinary numbers or `NaN`, which was my objection; in `Option<Ends>`, `None`. That is `Bounds::ends`' own return type, so the refusal is in the type and nothing new is coined.
- What moved me: fact 1 again. Over a box `closed` moves, and a report typed `Interval` is "a moving value as a plain interval". A's point (an `Interval` end invites bracketing `closed` before a claim's bound meets it) is the same thing seen from the reader. The stored `quadrature: Option<Interval>` stays: that lane computes over fixed geometry.

**E4. A bound alone: yes, each bound answers one side only, and it lives in the margin's door.**
- By fact 5, an upper bound past the band does not show that the value "certainly lies on the refused side". So an upper bound may answer *within the band* and nothing else; a lower bound may answer *clear of it* and nothing else. Any other reading is undecided and open to a split, never a definite sign (fact 4 is why it matters: a definite one ends the leaf).
- Where: two doors in place of `Margin::bound`, one for a supremum and one for a floor, each able to return one side. The direction is then a fact of the type, as `SupSpeed` and `InfSpeed` already make it for rates (`predicate.rs`: "a site that reaches for the wrong one does not compile"). `Held`'s exit takes the same two doors, since whoever forms the value knows which it is; `Held` itself tracks no direction. Not at the envelope's verdict alone: the envelope is one caller of several.
- It reaches the closed-form lanes too: their total at `T` is also a supremum (`harmonic_sup`, a Lipschitz bound), so their `ResidualExceeded` is the same overstatement. `envelope_verdict` answers "passes" or "open" on every lane.
- Callers of `Margin::bound` on a supremum today, besides the envelope, by reading: `ssi/certify.rs`, limb 2's `sup` at two sites (both fall to `RefusedResidual::Over`), and `edge_nurbs.rs`'s `SectionLimbRead::HullSup` (falls to `limit`). I did not trace whether those refusals are logged as definite or reach the drive. Floors on the right side: `ssi/certify.rs` ×2, `projected.rs` ×2, `interior_cuts.rs`, `spline_trim/loops.rs`. Not classified: `edge_nurbs.rs`'s floor (it matches on `Sign::Zero`, which a floor cannot show), `pcurve_cache.rs:13459`, `certify.rs:1669` and `:5373`, and `bound_of` in `props/closure.rs` and `quad/run.rs`. 22 call sites in all outside tests; this deserves its own row, as A says.

**E5. The words, and Ev: moved, to (a). Nothing is asked.**
- A's and C's argument answers my question. The row decides that a bound never becomes a `T`. "Carries it as an allowance" is that day's means, and by PR 9181 a means is no limit on another that obeys the same principle. `Held` obeys it by type. My question asked Ev to approve a mechanism.
- E4 adds no decision either: it is `[tolerance.recourse]` (iv) applied to a bound. Where the arithmetic runs is PR 8421, clause 3. So the text lands with the code, and the PR body names 7155, 8421, 9181 and the recourse clause so that Ev can see what moved.
- The row's second column, as I would merge it:

> stays a bound, and so does what is computed from it: it is decided, or kept as an `f64`, and never becomes a `T`. It answers only the side it bounds: a supremum can show a quantity within the band, a floor can show it clear, and anything else stays open to a smaller box. *Today's means:* a margin's allowance, or among several readings a value at the run's scalar whose only exit is a margin; a kept `f64` is that value's end, read through the read door.

Ran nothing. Read: the callers of `Margin::bound` and `bound_of` for E4, and what the three supremum sites do on a sign other than zero.

---

DESIGN ROUND 3, addendum (B): the two late facts

My round-3 report went out before these arrived. Neither changes an answer; one removes an argument I leaned on.

**E1.** If `readreach/one-view-of-ends` makes `bracket_read` at `Sym` the door's reading, my second argument for E1 goes: the record and the verdict can no longer be two numbers, whichever form is built, and the instruction "the stored `f64` is the door's upper end" becomes true by construction. My answer stands on the first argument alone, which that branch does not touch: PR 8421's clause 3 makes computing at `Interval` an interim. The branch does make the interim cheaper and safer, so if you sequence the interim first there is less against it than I wrote; what is thrown away later is still check 4's tail written a second time.

**E4.** `net_bound_refusal` ending an upper bound that does not clear as a straddle (`EnvelopeRead::NetBoundStraddle`, "since an upper bound shows no miss") is the rule I answered with, already applied once, at a caller. It confirms the answer and shows why I put it in the door: today each caller has to remember it, one does, and by my reading the envelope and three other supremum sites do not. Two doors make `k_stats::straddle` the supremum door's own answer on the wrong side, and `net_bound_refusal`'s special case then has nothing left to do. I did not read `net_bound_refusal` myself; this rests on your description of it.
