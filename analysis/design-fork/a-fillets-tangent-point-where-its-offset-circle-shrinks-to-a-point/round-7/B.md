## For Ev

**Signed with three amendments**: D1's first clause, D3 (1) and D3 (2). D2 is signed as drafted. Each amendment is a correction of substance, not of style.

Terms used below:
- **θ** is the crossing angle of the two offset curves. It equals the fillet's sweep on the small-sweep side, and a half turn less the sweep on the half-turn side.
- **ρ** is the leg's offset radius; R is the leg's radius and r the fillet's.
- **reach** is `Tolerance::rounding_reach`, read as a door.

**D1, amended (first clause only).** The draft's opening, "A place along curves that agree within ε, a tangent joint as much as a crossing's root", is wrong about the root. A crossing's root sits on curves that cross; they do not agree within ε. What the root and the tangent joint share is that rounding moves them only along their own curve. The clause should say that, so PR 9181's case is described truly and the joint is named beside it, not folded into it:

> A place that rounding moves only along its own curve — a crossing's root along its curve, a tangent joint along curves that agree within ε there — claims nothing along it, in any frame; what is decided from it reads how far points of the body would move. A place whose rounding moves points of the body is claimed: it is held within the headroom of its exact place in every frame (today: a fillet's centre, which carries its arc, as the sweep nears a half turn). Where no re-posing removes its lever, its pose's band reaches to the rounding reach as the least turn's pole's does.

**D2: signed.** The yes branch's price belongs in the question, and D3 (2) carries it.

**D3 (1), amended.**
- **"Nested" is too narrow.** The pointwise fit widens the window on every leg once the sweep is under a quarter turn: by 1/s on a straight or outside leg, where min(R, |ρ|) = R. Only the factor R/|ρ| is particular to nesting.
- **The run-off-the-circle clause stays** (see point 2).

> (1) A fillet whose leg runs on past its joint by a stretch over which ending the fillet at the leg's end would move points of the body by between ε and K·ε. It refuses and drops nothing. Below ε the fillet ends at the leg's end, tangent there, within ε of the asked one. In run length the window is K·ε·R/(min(R, |ρ|)·s), with s the sine of the sweep under a quarter turn and 1 beyond. Near ρ's band such a run stands up to K²ε²R/(2r|ρ|) off the fillet's circle (3.78ε at |ρ| = 1.2·K·ε), which is why it refuses rather than drops.

**D3 (2), amended.** State the class by its lever, and carry the numbers the built margin gives (point 3):

> (2) A fillet so near a half turn that the arc's lever on its inputs passes reach/box, and whose offset curves are not decided tangent: the rounding of its inputs would move the arc itself past the headroom. Today that is a sweep within about 0.01° of a half turn at ε = 1e-9 and within about 6° to 12° at 1e-12 (to be fixed by the built margin's factor). The exact largest-fit radius still builds, through the decided-tangent arm.

**D3 (3) and "newly built": signed.**

**Point 1. Does D1 replace the `[placement.frame]` sentence? Yes, D1 replaces it.**
- D1 names the tangent joint explicitly, so the analogy with PR 9181's root no longer rests on inference: Ev approves the joint by name.
- What the `[placement.frame]` sentence decided was what "the body … the same in any frame" means at a joint: points and verdicts, not a place along ε-agreeing curves. D1's "claims nothing along it, in any frame" decides exactly that, in the section where rounding is governed. That is why the amendment adds "in any frame".
- A second sentence in DESIGN would be a second home for one principle (`[one-way.places]`), so it should not stay beside D1.
- The PR should withdraw the `[placement.frame]` sentence, citing D1.

**Point 2. The 3.78ε clause stays.**
- I said in round 6 that the pointwise fit bounds the refused window's runs by K·ε by construction. That was wrong. Both branches of fit measure how the arc would move: the rim gap under a quarter turn, the centre distance beyond. Neither measures the dropped run's own points.
- Those points stand x²|ρ|/(2rR) off the circle, which near ρ's band exceeds K·ε inside the window. Hence D1's "points of the body" and D3 (1)'s "points of the body", both written into the amendments above.
- The clause describes refused bodies, so it is harmless and true. It is worth saying because it is the reason the window refuses rather than drops.
- For the Zero arm, the dropped run stands at most ε²R/(2r|ρ|) off. That is within ε for |ρ| > εR/(2r); the review measured a worst of 0.041ε.

**Point 3. The builder settles the margin's factor and form, in one place, against `least_turn`'s `2·arm`. It changes D3 (2)'s numbers but not D1.**
- A margin on cos(sweep/2) is the better form. It is small only near a half turn, so the side test disappears into the margin itself, and the margin reads the arc's lever directly.
- sin θ ≈ 2·cos(sweep/2) there, so the threshold moves by a factor of about 2 in angle. D3 (2) is amended to carry the built margin's numbers rather than today's asin(box/reach) spelling.
- The unratified restatement of the admission floor would rescale those numbers again through the door. Neither change touches D1.

## For the orchestrator

- **What changed in my own account.** My round-6 claim that the pointwise fit bounds the refused window by K·ε is retracted (point 2). Fit's margin must account for the dropped run's points, not only the arc's move. In practice that matters only near ρ's band and for refusals; the Zero arm is unaffected.
- **Before the PR is rewritten:**
  - D3 (2)'s numbers want the built margin's factor.
  - The `[placement.frame]` sentence on PR 9013 should be withdrawn, citing D1.
  - DL5.2's list of sine-free questions gains fit's, landing with the code as its current means.
- **Rule check.** D1 is principle-first with its detail marked "today:", per the CLAUDE.md rule from PR 9181.
- Nothing run; `/home/user/cad` untouched.
