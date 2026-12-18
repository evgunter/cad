# Round 8 (closing): the merged text, to sign

All three of you signed round 7's state, its one question, and that D1 replaces the `[placement.frame]` sentence on PR 9013 (withdrawn there, citing D1 and PR 9181). Your amendments are merged below. Where you differed, the merge took:
- D1: the wording one report gave (the joint named as "a place of the same kind as a crossing's root", lying along "two of the body's curves", so the half-turn centre, which lies on offset curves, is not caught by the first sentence; "asked with none of its lever in it", matching 9181's sentence just before it), plus "in any frame" from the other two.
- D3 (1): "nested" dropped (all three); the arc, not "points of the body", since both branches of fit measure the arc; the 3.78 ε figure out of the class sentence and into the PR body's measurements (two of three), with the reason it refuses rather than drops.
- D3 (2): the angle as a range until the build settles the factor (asin(box/reach) for one leg's rounding, twice that for both; the arc's middle moves by the two roundings' sum over 2·cos(sweep/2) ≈ sin θ near a half turn). One report wrote "6° to 12°" at 1e-12; that runs the factor the wrong way, so the merge took 11.5° to 23°. If you hold otherwise, say why.

Sign, or name an error that would make the text false. Wording preferences that do not change what it says are not needed now.

## D1. "Float rounding", after "so the pole's reach does not apply to it."

> A tangent joint is a place of the same kind as a crossing's root: it lies along two of the body's curves where they agree within ε, it claims nothing along them in any frame, and what is decided from it is asked with none of its lever in it (today: a fillet's fit asks how far its arc would move if the fillet ended at the leg's end). What is built from a place is not decided from it: where the place's lever moves the body's own points (today: a fillet's centre, which carries its arc, as the sweep nears a half turn), no re-posing removes it, and the pose's band reaches to the rounding reach as the least turn's pole's does.

## D2. The question to Ev

Approve D1? Yes: the fillet-centre unit builds the split with the pointwise fit; a fillet whose sweep is within about asin(box/reach) to twice that of a half turn, and whose offset curves are not decided tangent, refuses, where main built some of them. No: D1's first sentence stands either way; its second is replaced by "admitted" (a fillet near a half turn builds, a circle of the asked radius tangent to both legs within the band, whose arc may differ between frames by more than the band).

## D3. The class newly refused against main

> (1) A fillet whose leg runs on past its joint by a stretch over which ending the fillet at the leg's end would move its arc by between ε and K·ε. It refuses and drops nothing (main kept every run longer than K·ε). Below ε the fillet ends at the leg's end, tangent there, and its arc is within ε of the asked one. In run length the window is K·ε·R/(min(R, |ρ|)·s), s the sine of the sweep under a quarter turn and 1 beyond.
> (2) A fillet whose sweep is within asin(box/reach) to twice that of a half turn (the factor fixed by the built margin) and whose offset curves are not decided tangent: the rounding of its inputs would move the arc itself past the headroom. Today 0.011° to 0.023° at ε = 1e-9 and 11.5° to 23° at 1e-12. The exact largest-fit radius still builds, through the decided-tangent arm.
> (3) A leg whose ρ is within the band of zero.
> Newly built: small-sweep fillets on nearly tangent legs, which main refused through the deleted gate.
