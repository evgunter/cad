# A stored piece of a certified curve: what it is, and what its certificate rests on

Read at main `72c0f1c0711`. I built and measured nothing in Rust; the one number of my own is marked.

## Recommendation (likely)

**A piece of a curve is stored as the whole curve plus a span. A certificate of the curve over a span is read for any span inside it.**

1. **Storage.** A chord stores its section component's own carrier, uncut, with the chord's span. The kernel already does this for closed forms, closed fitted loops and split edges. The one exception is an open fitted component, whose chord is a re-cut net (`chord_join::cut_arc`). That function goes.
2. **Reading.** A locus certificate (C2 limbs 2 and 3: "the carrier lies on both surfaces, and is the only branch near") has two parts.
   - Its **support** is what the proof read: the curve, the two surfaces and the band. This must match bit for bit, as today.
   - Its **claim** is the span it was proved over. This must *contain* the span asked about.
   - No certificate is cut, restricted or minted: the chord holds the component's own.
3. **Origin.** The carried component holds that certificate from the march, so a chord derives nothing.

**Reason:** what holds at every point of a curve holds at every point of a piece of it. That theorem needs the piece to be a piece of the *same* curve, so storage is the half that matters. Containment then needs no error term. It compares two pairs of stored parameters exactly, with no tolerance.

**For Ev?** Yes, one short yes/no question, because item 2 contradicts a sentence of O5 (below). Items 1 and 3 follow from text already in the README and are not questions.

## Corrections to the premise

- **"The chord's stored net is not the component's" is false for a closed component (sure).**
  - `carried_chord_spec`'s `fitted_loop` arm stores `carrier.clone()`: the same `PeriodicNurbs3`, bit for bit. `PairSection::seat` changes only the span.
  - What differs is the *clamped view*, a net derived for reading (`ReadSpec::of`). `LocusCertificate` already compares the stored carrier, not the view.
  - A run-back loop is the same data with its `flipped` flag set.
- **A split edge's stored carrier is also its parent's (sure).** `EdgeCurve::split_specs` changes the interval only. The certificate misses solely because `LocusCertificate::reads` compares interval ends for equality.
- **Only the open fitted chord has another stored net.** `cut_arc` came with b1ef609f10a (PR 5872). Its stated reason is that "every reader of the chord reads only that". The README says the opposite: "A curve is the whole curve, and an edge is a span of it". Split spline edges already oblige every reader to respect the span.
- **The component's `SsiCertificate` names no support.** It is a bundle of bounds, so nothing can ask what it is a certificate of. That is the missing concept.
- **Deriving again is not merely slow; it can refuse a proved arc (sure that it was measured).** `work/sectarms/a-clamped-view-ending-within-three-ulps-of-a-knot-holds-a-span-no-hull-reads.md` records whole-turn views, cut 1–3 ulps under a knot, that limb 3 refuses 6 times in 36. Cut on the knot, or 4 or more ulps under it, none refused. This is the best argument for Ev: today the answer can depend on where a proved curve was cut.

## Ratified text

**O5, `crates/geom-brep/README.md`.** Now: "One that the kernel derived in this process is read wherever that support is bit for bit the same. Everywhere else it is derived again."

- **Who wrote it.** The rule is 308ad0814b5 and 84cc9d02ccb (PR 7182). The present wording is a94b23380e8 (PR 9945, agent-written, no comments on the PR).
- **What Ev said on PR 7182.** Ev's words cover one point, memory against file: "if just saved in memory, yes certainly we can trust our own caches", then "great!".
- **What Ev had in front of them.** That PR's body already proposed that "a chord's locus certificate is the section component's certificate cut to the chord's interval". The diff never stated it, and PR 7193 left it out ("Containment is not used"). So this completes PR 7182 rather than reversing it, but the sentence as written forbids it.

Proposed text:

> **O5 — A certificate is read only for what it proves.** It is a fact about exact data, its *support*, and where it speaks of a curve it speaks of a span of it. One that the kernel derived in this process is read wherever its support is bit for bit the same and the span asked about lies in its own, since what holds at every point of a curve holds at every point of a piece. Everywhere else it is derived again.

The rest of O5 stands. DESIGN's "A body is finished once" paragraph stays true as written, since the span is claim and not support. C2 and C4 are unchanged.

## What restricts and what does not

The criterion is that **a statement about every point restricts; a statement about the ends or the size does not.**

| Statement | Restricts? |
|---|---|
| Limb 2: distance from each surface at most ε along the span | yes: a supremum over a subset |
| Limb 3: the solution set in the tube is one arc | yes: the component's tube contains the chord's |
| Ends on vertices, witness at mid-parameter, wedge transverse over the faces' reach, contact class | no: the door still runs these on every edge |

**One trap (likely).** Limb 3's *decision* is not monotone, though its theorem is. `certify_branch` multiplies the crossing angle by an extent: the operation's in the march, the edge's own length at the edge door. A short shallow chord could therefore refuse when derived and pass when read. I think that is right: "too shallow for this edge's size" is a per-edge question, and check 4 still asks it at the edge's reach. The builder should pin it with a short, shallow chord.

## The final state

- `LocusCertificate` holds the curve, the certified span, the pair, the band and its decision record. `reads` becomes `covers`: same support, span contained. Containment is tested on the parameters' outer ends, as the limbs already read them.
- `CarriedComponent` holds a `LocusCertificate` wherever both surfaces are analytic. A split child holds its parent's.
- **A curve run back is the same point set.** Reversal is exact for a net (`reversed_column`) and for a loop (`flipped`), so `covers` compares up to reversal, on the negated span. Without this the 4 partner copies still derive.
- **A loop must be one curve.** Today its base opening and its two-turn opening are separately rounded nets, and the type's docs say "Nothing rests on their agreeing". Now something would. Two conditions:
  - *A whole-turn shift is exact.* The fit chooses the knots, so it can place them on multiples of 2⁻⁵², with period 1. My check: `u + 1` rounds for 87 % of 100 000 random knots, and for none on that grid.
  - *The certifier cuts the loop itself, in certification arithmetic*, instead of being given a cut rounded at `f64`. `edge_piece` already does this for clamped nets.

  A view is then only a way of evaluating the loop, like `eval`. (Exact shift: sure. That both conditions are needed, not just tidier: likely. At `f64` the gap is about 1e-15 of the loop's size, the evaluator rounding no `f64` claim charges. Fitted components are marched only at `f64`, so no box scalar meets it today.)
- **Pcurve rows follow the same rule** where the child keeps the parent's image. For fitted and general images `pcurves::site` already says "each child's certificate IS the parent's". A closed-form or projected child is placed afresh over its own span, possibly whole turns away. It is another image, and derives.

**Makes true:** cutting a proved arc never re-asks whether it is proved; one proof per component per operation.
**Leaves possible:** a certificate's stored numbers become upper bounds on a piece, not its own tightest values. A piece whose support later changes derives over its own span, so the near-knot refusal remains there.
**Reversible:** yes. Restoring equality on the span gives today's behaviour.

*Worked example.* A rod through a ball gives a loop certified over one turn, `[0, 1]`, seated at 0.3 and cut into chords `[0.3, 0.55]`, …, `[0.8, 1.3]`. Today each is cut to a new net and proved again. Under the proposal each stores the loop and its span. The last straddles the turn: 1.3 is the same point as 0.3 exactly, so the closed loop's certificate covers any span of at most one turn.

## Alternatives

- **Derive each piece (today).** Coherent and simplest to state. It loses because the answer depends on where the cut falls, and one fact is proved several times by routines with different extents.
- **Charge the cut:** keep the re-cut nets and add a bound on `|piece − parent|`. Sound, but it keeps two descriptions of one curve and adds arithmetic to reconcile them. Limb 2 also stops at the first bound that clears, so a bound near ε plus the charge would sometimes miss.
- **Store the component's clamped net on the chord.** For an open component this *is* the recommendation. For a loop it gives a curve with no start an arbitrary one, and a chord across it needs a shifted copy.
- **Certify chords and not the component.** The march needs the component's tube to prove it missed no branch, so nothing is saved.
- **Remember verdicts by input.** Rejected on PR 7182 as hidden state. It would also miss, since the inputs differ.

## For the builder

- **Decision record.** A read now replays what deriving would record. A contained read cannot, so the rule becomes: *a read replays the decisions its certificate rests on*. `f64` and box runs stay equal as long as both read or both derive. The limbs' operand order then no longer matters to a read, which may also close `a-same-kind-pairs-canonical-order-reads-arena-keys` (likely).
- **The test-build pin** should re-prove a certificate on *its own* span, once per certificate, not on the question's. For one born in the march, pin the outcome through the at-rest routine, not the record: the march used an extent and a box that only the search knew, and C2 bars needing those at rest.
- **Cones.** The march reads the double cone (`Limb2Locus::Carrier`), the edge door one nappe (`Face`). The claims agree while the arc stays off the apex, which limb 3 should guarantee (likely). Settle this before a cone chord reads its component's certificate.
- **Moving a body** drops its locus certificates (`EdgeCurve::carried`), so a chord there still derives.
- **Cost.** All 12 rung-3 calls go (likely), about 0.86 s by your figure. The march's 1.4 s is untouched, so this alone does not reach 0.5 s.

## Not checked, and found on the way

- I did not audit every reader of an open fitted chord for reliance on its trimmed net. Split edges imply they are safe (likely).
- Edges with a spline operand appear to hold no locus certificate at all, so every door derives theirs. Same rule, separate row.
- `read_or_derive`'s docs credit the replay rule to "Ev's ruling on PR 7182". PR 7193 calls it the orchestrator's ruling, and nothing Ev wrote on 7182 mentions it. Correct the comment.
- I read the row's "What is open" section only after reading the code. Its two options are "charge the cut" and "store the component's net", both answered above. Nothing here came from user memory.
