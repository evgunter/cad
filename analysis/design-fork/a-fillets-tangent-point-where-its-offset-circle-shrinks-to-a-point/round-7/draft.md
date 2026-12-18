# Round 7 (closing): one drafted text, to sign or amend

All three round-6 reports hold the same state: a split. On the half-turn side the fillet refuses where `reach·sin θ − box` (on its enclosure, through the one `Tolerance` door, in `least_turn`'s shape) is not positive, unless the offset curves are decided tangent. On the small-sweep side nothing refuses for the centre or the joints, and fit reads pointwise: how far the arc would move if the fillet ended at the leg's end (under a quarter turn, the fillet tangent at the leg's end against the other leg, P_A from the inputs; from a quarter turn up, the distance between the two centres). ρ within its own band refuses. "Band both sides" is rejected by all three, on main's crossing sentence.

The orchestrator drafted the text below from the three reports. Sign it, or amend it clause by clause with your reason. Then answer the three points under it.

## D1. The sentence for "Float rounding" (crates/geom-core/README.md), after "so the pole's reach does not apply to it."

> A place along curves that agree within ε, a tangent joint as much as a crossing's root, claims nothing along them; what is decided from it reads how far points of the body would move. A place whose rounding moves points of the body is claimed (today: a fillet's centre, which carries its arc, as the sweep nears a half turn), and where no re-posing removes its lever, its pose's band reaches to the rounding reach as the least turn's pole's does.

## D2. The question to Ev (one, yes/no)

Approve D1? Yes → the fillet-centre unit builds the split, with the pointwise fit. No → the alternative named is "admitted": a fillet near a half turn builds, and is a circle of the asked radius tangent to both legs within the band, whose arc may differ between frames by more than the band ([placement.frame]'s "the same in any frame" then fails for those fillets).

## D3. The class newly refused against main (replaces "every run it drops lies within ε of the fillet's own circle")

> (1) A nested fillet whose leg runs on past its joint by a stretch over which ending the fillet at the leg's end would move its arc by between ε and K·ε. It refuses and drops nothing. Below ε the fillet ends at the leg's end, tangent there, and its arc is within ε of the asked one. In run length the window is K·ε·R/(min(R, |ρ|)·s), s the sine of the sweep under a quarter turn and 1 beyond.
> (2) A fillet whose sweep is within asin(box/reach) of a half turn and whose offset curves are not decided tangent: the rounding of its inputs would move the arc itself past the headroom. Today 0.011° at ε = 1e-9 and 11.5° at 1e-12.
> (3) A leg whose ρ is within the band of zero.
> Newly built: small-sweep fillets on nearly tangent nested legs, which main refused through the deleted gate.

## Points to answer

1. **The joint.** Two round-6 reports keep the `[placement.frame]` sentence already before Ev on PR 9013; one withdraws it as carried by PR 9181. Does D1's first clause (which names the tangent joint) replace the `[placement.frame]` sentence, or must that sentence stay beside it? If it stays, say what it decides that D1 does not. Note PR 9181's text speaks of a crossing's root; the joint is a tangent contact.
2. **The 3.78 ε clause.** One report says the pointwise fit bounds the refused window's runs on the arc by K·ε by construction, so the review's 3.78 ε case (a run standing K²ε²R/(2rρ) off the circle near ρ's band) leaves the sentence; two keep it. Which, and why? D3 leaves it out; put it back if you hold it is still true and worth saying.
3. **The margin's factor.** The arc's exact lever near a half turn is 1/cos(sweep/2), about 2/sin θ; the drafted threshold uses sin θ. One report suggests a margin on cos(sweep/2), which needs no side test. Is the factor and the form the builder's to settle (one place, against `least_turn`'s own `2·arm`), or does it change D1 or D3?

Reply with: signed / amended (each amendment with its reason), and the three answers. Keep it short; nothing needs running.
