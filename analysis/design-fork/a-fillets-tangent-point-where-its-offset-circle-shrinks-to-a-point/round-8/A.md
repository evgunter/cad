## For Ev

**Signed.** I found nothing in D1, D2 or D3 that is false.

Points I checked:
- **D3 (2)'s range runs the right way.** The arc's middle moves by the two legs' roundings summed, over 2·cos(sweep/2), which is about sin θ near a half turn. The refusal therefore starts at sin θ = box/reach when one leg's rounding counts, and at twice that when both do.
  - At ε = 1e-12 that is asin(0.2) = 11.5° up to asin(0.4) = 23.6°.
  - At ε = 1e-9 it is 0.011° up to 0.023°.
  - "6° to 12°" runs the factor the wrong way, so the merge is right to reject it. "23°" is a fair rounding of 23.6°.
- **D3 (1), "main kept every run longer than K·ε":** true. Main decided fit on R·Δθ against the band.
- **D3 (1), "below ε … its arc is within ε of the asked one":** true provided a Zero fit emits the fillet tangent at the leg's end, which is what "tangent there" says.
  - If the build instead kept the crossing's centre and moved the joint onto the anchor, the anchor could sit up to ε²R/(2r|ρ|·sin²θ) off the stored circle, and the clause could fail on the small-sweep side.
  - This is a constraint on the build, not an error in the text.
- **D1:** "two of the body's curves" excludes the half-turn centre, which lies on offset curves, so the two sentences do not overlap.

## For the orchestrator
- Nothing run; `/home/user/cad` untouched.
- One constraint to hand to the builder: on a Zero fit, emit the fillet tangent at the anchor, with its other joint at its foot on the other carrier. Do not keep the crossing's centre and move the joint onto the anchor. D3 (1)'s "within ε" relies on this.
