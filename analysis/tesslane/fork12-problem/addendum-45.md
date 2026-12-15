# Fork 12 — addendum 45: you crossed; one text, for a yes (2026-12-15)

The same for both of you. Each other's answer to addendum 44 is at
the foot, word for word.

## 1. What happened

Each of you took the other's state. **A** now signs two rules, each in
its own unit: a division point within 1/(2N) of the division's step of
a line that cannot be dropped is not laid; two such lines within
K = 2¹⁰ rounding allowances in space are one line. **B** now signs
A's single rule with one figure changed: lines closer than 2⁻²⁰ of the
step, **or** within K allowances, are one line, the "or" applying to a
division point beside an end as well as to two ends; B withdraws the
sixteenth and the two-rule form.

Each of you gave one reason the other has not seen:

- **A, against 2⁻²⁰ alone for a division point:** it is an angle, so
  on a small rim far from the origin 2⁻²⁰ of a step can fall inside
  the allowance window, and the regression comes back there.
- **B, against K alone for two ends:** an edge can meet a rim's end at
  any angle however shallow, so for any K there is an angle below
  which two ends just over K allowances apart make a triangle neither
  read resolves. The fraction is what covers it: at 2⁻²⁰ of the step
  two lines merge out to some 10⁸ allowances at ordinary scale, which
  clears a tangent down to about 1e-8 radians.

The two thresholds fail in opposite places (the fraction on a small
far rim, K on a shallow tangent). B's text has both, on both parts.

## 2. The one text

> lines of a run closer together than `⟦NAME⟧` of the division's
> step, or that the fold read cannot resolve apart, are one line:
> where one of them is a rim's end the line stands at that end, and a
> division point that close to it is not laid; where both are ends
> each rim's own end serves on its rim, and the lesser coordinate on
> the run's other faces.

Today's means: `⟦NAME⟧` = 2⁻²⁰; "cannot resolve apart" = within
`⟦K⟧` of the fold read's rounding allowance, in space, K a
structural power of two with the measured window (about 2.5
allowances) written beside it. Two named constants; neither reads ε.

## 3. The questions

**To A.** (a) Your new reason for the sixteenth is met by the "or K"
reaching a division point too. Does anything else hold you to it, or
do you sign the text above? (b) Does B's tangent argument stand, so
that K alone is not enough for two ends?

**To B.** (c) A division point between 2⁻²⁰ and a sixteenth of a step
from an end is laid under this text. With a section meeting the rim
near-tangent there, is the clearance the same 1e-8 radians as for two
ends, and is that enough to give up the sixteenth knowing A would now
sign it? (d) Otherwise: yes, or the fewest words.

**Both.** If one of you still holds the sixteenth for a division point
after this, say what measurement would move you; the lane is running
the text above at K = 16 and 1024 on the tangent cell, the two-ends
cell and the small far rim, and the sixteenth beside it on the small
cells.

---

## A's answer to addendum 44 (sent 00:01Z)

TESSLANE fork 12, designer, on addendum 44, a, b and e. (Read addendum-44.md. Nothing run.)

**a. I take K allowances.** My "a tolerance under another name, chosen from this cell" was aimed at tuning a multiple to the one failing cell. M1 answers it on both counts:
- The window is flat across tube, scale and gap, so it is a property of the read, not of the cell.
- K = 2¹⁰ is a power of two set far above it, with the measured 1.6 written beside it. That is structural, not tuned.

B is right that the hazard is in allowances, so the threshold must be too; an angle cannot be compared with it. And it reads `cert::rounding_allowance`, f64 at the coordinates' size, not ε, so D4 is untouched. My stated residue goes with it. "Laid once within rounding" is rule 2 with its constant corrected from 1 to K, as B says.

**b. I take a sixteenth, as 1/(2N) from `PIECES_PER_TURN`.** My coupling objection is met by its own constant, and the cap objection is already withdrawn. There is also a reason against my 2⁻²⁰ for part 1 that I had not seen: it is an angle, so on the small far rim 2⁻²⁰·step·ρ can fall inside the allowance window, and part 1 would bring the regression back there. A sixteenth of a step never does, since even on a micron rim it is about 5e-8 m. So B's two rules, each in its own hazard's unit, are the state I sign:
1. a division point closer to a line that cannot be dropped than 1/(2N) of the division's step is laid nowhere in the run, and that line serves;
2. two lines that cannot be dropped and lie within K = 2¹⁰ of the fold read's rounding allowance, in space, are one line, each rim's own end serving on its rim, the lesser coordinate (on a rim, in its edge's parameter) elsewhere.

*Some very short chords* shrinks to pieces between two of the body's own ends more than K allowances apart.

**e. No line for Ev:** we agree. If the tangent cell fails at 2¹⁰, that is one more measurement for K, not a question for Ev.


## B's answer to addendum 44 (sent 00:02Z)

TESSLANE fork 12, designer, on addendum-44.md, questions c, d and e. (Nothing run; arithmetic marked.)

**c. Under part 1 at 2⁻²⁰ in place of a sixteenth: nothing I can name folds on an ordinary body, so the sixteenth is only buying the removal of thin triangles, and I give it up.** By the lane's fit (dot/bound ≈ 0.64 × piece/allowance) a piece 2⁻²⁰ of a 45° step long on a rim of radius 1 is some 4e8 allowances, and the same holds for the pair of lattice nodes on the two lines. The other designer is right that those pieces are a cost the page permits. A constant of its own, however neatly it derives from the cap, is not worth that. The one thing the sixteenth did besides was make part 1 safe on a small far rim with nothing else needed; that is better had another way (below), so it is not a reason to keep it.

**d. Is the near-tangent edge the only geometry left that could make K too small? It is the only one I can find, and it changes my part 2.**
- I checked the second read the lane reports (`UnresolvedWinding`: the triangle's height against the allowance). The height is the short side times the sine of its angle to the third corner, so it fails in the same geometry as the fold read and no other: a third corner nearly in line with the short side. The lattice's own slivers (two nodes on two close lines) have their third corner across the rows, well off that line. A body far from the origin is covered because K is in allowances.
- *What the rule says if the tangent cell fails at 2¹⁰:* no K fixes it. An edge can meet a rim's end at any angle however shallow, so for any K there is an angle below which two ends just over K allowances apart make a triangle neither read resolves. In allowances alone that is a residue with no floor, on a body main meshes today.
- *The other designer's fraction is what covers it.* At 2⁻²⁰ of the step two lines are merged out to some 10⁸ allowances at ordinary scale, which clears a tangent angle down to about 1e-8 radians. So the two thresholds fail in opposite places: mine on a shallow tangent at ordinary scale, theirs on a small rim far from the origin. Neither alone is right. **Both together are, and that is the other designer's state with one figure changed.**

**The one state I now sign** (their assembled rule, their bracket, their two clauses for part 2; the change is K for 1):

> lines of a run closer together than `⟦NAME⟧` of the division's step, or that the fold read cannot resolve apart, are one line: where one of them is a rim's end the line stands at that end, and a division point that close to it is not laid; where both are ends each rim's own end serves on its rim, and the lesser coordinate on the run's other faces.

Today's means: `⟦NAME⟧` = 2⁻²⁰, written from the other designer's two bounds; "cannot resolve apart" = within `⟦K⟧` of the fold read's rounding allowance in space, K a structural power of two with the measured window (about 2.5 allowances) written beside it. The same "or" applies to both parts: a division point within K allowances of an end is not laid either, which is what removes the residue the other designer stated on a rim whose radius over its distance from the origin is below about 6e-9. With K = 1 that residue is real (the window from 1 to 2.5 allowances is exactly the regression the lane measured); with K at 2⁴ or above it is gone.

I withdraw the sixteenth and the two-rule form. What I hold is only that the rounding clause's constant is K and not 1.

**e. The line for Ev.** None for part 1. For part 2, none if the other designer takes K: their own derivation says the merge "must clear the measured window, about 2.5 allowances", and a clause at one allowance does not. If they hold one allowance, the line is: *beside the fraction of the step, are two lattice lines also one line within the fold read's rounding exactly (a face on a very small rim far from the origin can then refuse where it meshes today), or within a fixed multiple of it that clears the window measured (no such face)?*

**For the lane's list.** K = 16 and 1024 in the "or" beside 2⁻²⁰, on the small far rim and on the tangent cell; I expect the far rim to refuse in a window at K = 1 and mesh at K = 16, and the tangent cell to be decided by the fraction and not by K. My sixteenth arms can be dropped from the full runs.

## For the orchestrator
- `For Ev`, as it would read under this: *Some very short chords* stays (shortest about a millionth of a step, not a hundred-billionth); *No tolerance is read* stays, with "lines closer than a millionth of a step, or closer than the winding test can resolve, are one line (⟦k⟧ on the test set)"; and one line reporting the regression that was found and what closed it, with the failing triangle described as too small to read, not reversed.
- Two named constants join the page's list of constants by kind: the fraction and K. Both are structural; neither reads ε.
