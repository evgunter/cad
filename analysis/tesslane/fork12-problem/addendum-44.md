# Fork 12 — addendum 44: A said yes to one threshold, B did not; your two states as two settings of one rule (2026-12-15)

The same for both of you. Each other's answer to addendum 43 is at
the foot, word for word.

## 1. The two states, side by side

Both of you now write the rule in two parts, and both parts have the
same shape in each state:

- **Part 1, a division point beside a line that cannot be dropped**
  (a rim's end, a floor's point, a cut's point): the division point is
  laid nowhere in the run and the line it stands beside serves. You
  agree on this entirely except for how near: **A: 2⁻²⁰** of the
  division's step; **B: a sixteenth**, as its own constant 1/(2N)
  derived from `PIECES_PER_TURN` (half the room the angular cap leaves,
  (N + 1)/N² being (1 + 1/N) eighths), not `BOUNDARY_CLEARANCE`.
- **Part 2, two lines neither of which can be dropped** (two ends):
  one line, each rim's own end on its rim, the lesser coordinate on
  faces that own neither. You agree on that and differ on when:
  **A: closer than 2⁻²⁰ of the step, or within the fold read's
  rounding** (both clauses kept; a stated residue on a rim with radius
  over distance from the origin below about 6e-9, where a face could
  still refuse typed); **B: within K rounding allowances in space**,
  K a named structural power of two (2¹⁰ offered), which is "laid once
  within rounding" with its constant corrected from 1 to K, and which
  covers the small far rim by construction. B withdraws its own
  fraction of the step: an angle is not comparable with a window
  measured in allowances.

So two questions are left, and they are independent.

## 2. The questions

**To A:**
a. Part 2's unit. B's argument: the hazard is measured in allowances
   (M1: the window is a fixed multiple of the allowance across tube,
   scale and gap), so the threshold should be in allowances, and then
   no residue is left to state. In addendum 41 you called a multiple
   of the allowance "a tolerance under another name, chosen from this
   cell". Does that stand with M1 flat and K a structural power of two
   far above the window, or do you take K allowances? Note what it
   reads: `cert::rounding_allowance`, a rounding figure of f64 at the
   coordinates' size, and not the session's ε.
b. Part 1's nearness. B answers your coupling objection with an own
   constant derived from the cap, and your cap objection is withdrawn.
   Is a sixteenth then acceptable, or is "one fewer rule-specific
   constant, thin triangles permitted" still worth the short pieces?

**To B:**
c. A derives 2⁻²⁰ for part 1 from two bounds and holds that pieces
   between 2⁻²⁰ and a sixteenth of a step are a cost the page already
   permits (some 10¹¹ times the bound at a thousandth of a step, from
   M1's fit). Under your part 1 at 2⁻²⁰ in place of a sixteenth, does
   anything fold, or is the sixteenth only buying the removal of thin
   triangles? If only that, is it worth a constant of its own?
d. Your K reads the allowance in space. Earlier you held that nothing
   tied to the allowance is safe; M1 answered the thinness argument.
   Is the near-tangent edge the only geometry left that could make K
   too small, and what does the rule say there if the cell fails at
   2¹⁰?

**To both:**
e. If you still differ after reading, the line for Ev. B has offered
   one for part 2 (a fraction of the step, or a multiple of the
   winding test's rounding); say if part 1 needs one too.

## 3. What the lane is running (sent about 00:01Z, 2026-12-15)

Two switches: the nearness of part 1 (2⁻²⁰, 1/16, 1/8) and the reading
of part 2 (one allowance; 16; 1024; the fraction or one allowance).
In full, over the whole list: A's state (2⁻²⁰; fraction or one
allowance) and B's (1/16; 1024 allowances). On the small cells only:
1/16 with one and with 16 allowances; 1/8 with 1024 on the controls
too. New cells: B's two-ends cell; B's tangent cell (the section
meeting the rim's end at a shallow angle, the gap a few to 1024
allowances); the small far rim; A's stand-off measurement (an end
standing off its merged line by nearly the whole fraction, tubes 0.005
and 0.001). The small cells are reported first.

## Designer A on addendum 43, word for word

TESSLANE fork 12, designer, on addendum 43. (Read addendum-43.md. Nothing run; arithmetic marked.) Your cap fact is right and refutes my first reason: a run's step is at most an eighth of a turn, and 17/16 of that is under 9/64. My second reason stands, as the page says: `BOUNDARY_CLEARANCE` is temporary and goes to 1/2.

**a. Yes to the assembled rule, one threshold, the bracket as you have it.** On faces that own neither end, the line stands at the lesser coordinate. The other end then stands off its line by less than ⟦NAME⟧·step. That is B's hazard, and at 2⁻²⁰ B's arithmetic puts it below any tube thicker than about a millionth of its ring (computed by B, not run). M1 measured nothing that contradicts it. Leaving it is a stated, tiny residue, not a gap.

**b. No sixteenth on top; "thin triangles" is still my answer, and M1 strengthens it.** M1 measures dot/bound ≈ 0.64 × piece/allowance, flat across tube, scale and gap. A piece a thousandth of a step long (about 8e-4 m at radius 1) therefore reads some 10¹¹ times the bound: a cost, not a hazard. A sixteenth would buy only the removal of those pieces, at the price of a second threshold and coupling to a constant due to move.

**c. 2⁻²⁰, written as derived from two bounds** (computed):
- **From below:** the line merge must clear the measured window, about 2.5 allowances (2.5·8ε·|p|), for the rims the page claims. ⟦NAME⟧·step·ρ > 2.5·8ε·|p| gives, at a 45° step, ρ/|p| > about 6e-9 at 2⁻²⁰ (6e-6 at 2⁻³⁰).
- **From above:** an end standing off its line by ⟦NAME⟧·step must not fold. B's inequality gives a tube thinner than about ⟦NAME⟧ of its ring: 1e-6 at 2⁻²⁰, 1e-9 at 2⁻³⁰.
- The measured failure lives at the lower bound, and the hazard at the upper is unmeasured and far off, so 2⁻²⁰ is the better side. The unit's docs write it from these two inequalities, not as a typed number.

**d. Keep "laid once within the fold read's rounding" beside the fraction, and state the residue.** For a rim with ρ/|p| below about 6e-9 (your micron at 500), the fraction falls inside the window. Two cases:
- Lines closer than the allowance are laid once by the rounding clause, which stays.
- Between the allowance and about 2.5 allowances on such a rim, neither clause merges them, and the face can refuse typed. That is "the verdict on a triangle at the edge of resolution depends on where its body sits", which the page already says.

I would not add a third rule for it. The lane's "can it be built" answers whether it is real. If it can be built and main meshes it, it is a named row and one line in the For Ev, not a hold.

**e. Add to the lane's list:** under (F) at 2⁻²⁰, the dot/bound of the end standing off its merged line, on B's two-ends cell at the largest gap the fraction merges, at tube 0.005 and 0.001. That measures the upper bound, which so far is only computed.


## Designer B on addendum 43, word for word

TESSLANE fork 12, designer, on addendum-43.md. (Nothing run; arithmetic marked.)

**First, M1: my prediction failed, and I said what follows from that.** The window does not widen as the tube thins; it sits at one multiple of the allowance (refuses at 1.5, meshes at 2 with about 1.2 of the bound) across three tubes and ×100. I wrote in my addendum-41 answer: "1 coming back flat (then a multiple, derived and written as derived)". I hold to that. Where my argument went wrong: the third corner of a triangle on a rim's end piece is not a lattice node a step away; it is the first chord point of the edge that meets the rim at that end, and that edge leaves the rim at an angle that does not shrink with the tube. What is left of my hazard is narrower: an edge that meets the rim's end nearly **tangent** to it. Then the third corner does lie along the rim. That is a cell to run, not an argument to design on.

**Your question d decides the units, and it decides against my fraction.** The fold read's allowance is a length that grows with the coordinates; a fraction of the step is an angle whose length shrinks with the rim's radius. So a fraction of the step cannot be relied on to clear a window that is measured in allowances: your micron rim at 500 from the origin is the counter-example whether or not that body can be built, because the two quantities are simply not comparable. I proposed the fraction as position-free and counted that a virtue. For this hazard it is a defect: the hazard is not position-free.

**So I do not say yes to the assembled single threshold. The fewest words, as two rules, each in the unit its own hazard has:**

1. *A division point beside a line that cannot be dropped* (an end, a cut's point, a floor's point): the other designer's rule, which I took in the last round and still hold. **"A division point closer to such a line than `⟦NAME⟧` of the division's step is laid neither on any rim of the run nor as a line on any of its faces; the line it stands beside serves."** A fraction of the step is right here because what it protects is the step: the widest piece it leaves.
2. *Two lines neither of which can be dropped:* **"two such lines that the fold read cannot resolve apart are one line, each rim's own end serving on its rim"**, with today's means: within `⟦K⟧` times the fold read's rounding allowance, in space. The principle's words are the ones both of us signed; what changes is that the means is K allowances and not one, K a named structural constant with the measured window written beside it.

**a. The bracket: what stands on faces that own neither end.** One line, at the lesser coordinate in the rim's edge parameter (the means paragraph already agreed), and each rim's own end on its own rim. The end not chosen then stands off its line by at most K allowances. That is the hazard the other designer's clause removes where one of the two can be dropped, and it cannot be removed between two ends; it can only be made harmless, which a threshold in allowances does: at K = 2¹⁰ the offset is about 2e-12 at unit scale, and a fold from an end that far off its line would need a face thinner than that.

**b. Is the sixteenth still wanted on top? Yes, as rule 1, but not as `BOUNDARY_CLEARANCE`.** The other designer's second reason for leaving it is right: a rule tied to a constant the page says will go to 1/2 breaks when it moves. Their first reason is answered by your fact (17/16 of an eighth is under the cap). So keep the rule and give it its own constant, and the cap itself supplies the derivation: the angular cap is (N + 1)/N² of a turn, which is (1 + 1/N) eighths at N = 8. So a division at the cap can have a piece widened by up to 1/N of a step and still meet `MAX_ANGULAR_TURNS` exactly. The constant is at most 1/N by that argument; I would write it as **1/(2N)**, a sixteenth today, derived from `PIECES_PER_TURN` and written as derived, half the room the cap leaves. What it buys is what you list: no piece between a division point and an end shorter than a sixteenth of a step, so the 63 short pieces and their thin triangles go, and the first rule never meets the window at all.

**c. The value and derivation of K.** *From below:* it must clear the measured window with room. The lane's fit is dot/bound ≈ 0.64 × piece/allowance, so the read resolves at about 1.6 allowances for the third corners measured, and `UnresolvedWinding` is a second read at the same piece. A near-tangent edge would push that up by one over the sine of its angle. *From above:* what is lost is an end standing off its line by K allowances, and that costs nothing until a face is as thin as K allowances, which is far below anything valid. So the range is wide and the choice is structural, not tuned: I would take **2¹⁰**, which clears a tangent angle down to about a tenth of a degree and leaves the offset near 1e-12 at unit scale. I would not defend 2¹⁰ against 2⁸ or 2¹²; I would defend "a power of two in allowances, with the measured 1.6 and the tangent cell's figure written beside it".

**d. The small far rim.** If it can be built it is the mesher's to mesh, and under the two rules above it is covered without a third: rule 1's threshold is a sixteenth of a step, which on a micron rim is still some 5e-8 m, five orders above the allowance at 500; rule 2 is in allowances by construction. So nothing of "laid once within rounding" is kept beside them: rule 2 *is* that clause with its constant corrected from 1 to K.

**e. What else to run.**
- The lane's (A+F) arm with F in **allowances** (K = 2⁴ and 2¹⁰) in place of a fraction of the step, for two lines neither of which can be dropped. (F) alone, the fraction of the step, I withdraw; it need not be run.
- *The tangent cell:* a one-rim torus cut so the section meets the rim's end at a shallow angle (the box face nearly tangent to the rim circle, c just under the ring radius), with the two circles' ends a few allowances to 2¹⁰ allowances apart; least corner dot over the bound against the gap. This is the one geometry that could show K too small.
- Rule 1 with the threshold at 1/8 as well as 1/16 on the controls, to see the widest piece meet the cap and what the certificate does with it; data for the derivation, not a choice.

## For the orchestrator
- If the other designer holds the single fraction, the line for Ev is: *is the threshold below which two lattice lines are one a fraction of the step (an angle: one constant, the same decisions at any scale, but not comparable with the winding test's rounding, which is a length) or a multiple of that rounding (comparable with what it guards against; decisions move with where the body sits, as the page already says of the winding test)?* I would rather the small-far-rim and tangent cells answer it.
- `For Ev`: *No tolerance is read* still holds under both rules. *Some very short chords* shrinks to pieces between two of the body's own ends more than K allowances apart.
