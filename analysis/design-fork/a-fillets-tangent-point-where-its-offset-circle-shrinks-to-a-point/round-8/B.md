## For Ev

**Signed.** I found nothing in D1, D2 or D3 that would make the text false.

- **The angle range in D3 (2): the merge is right and my "6° to 12°" was wrong.**
  - One offset curve's rounding δ moves the centre, and the arc's middle with it, by δ/sin θ.
  - Both curves' roundings together move it by up to 2δ/sin θ.
  - Holding that within the headroom needs sin θ ≥ box/reach for one curve and 2·box/reach for both. That is asin(box/reach) to about twice that, not half. At 1e-12 that gives 11.5° to 23.6°; at 1e-9, 0.011° to 0.023°.
  - I had halved the factor. I withdraw it.
- **D3 (1)'s "its arc is within ε of the asked one" is true, and the dropped run is within ε too.**
  - On a Zero fit the dropped run stands at most ε²R/(2r|ρ|) off the circle.
  - A small |ρ| on a nested leg means r ≈ R, so at |ρ| ≥ Kε this is about ε/(2K) at worst. A larger |ρ| makes it smaller. The review measured a worst of 0.041ε.
  - So the arc-only wording is true. Moving the 3.78ε figure into the PR body loses nothing: it describes refused bodies.
- **D1: true as merged.**
  - Its first sentence covers the joints. Its second covers the half-turn centre.
  - The small-sweep centre is not named. It is held by 9181's sentence just before D1, together with D1's "what is built from a place is not decided from it". So D1 implies no band there, and leaves nothing false.

## For the orchestrator

- Nothing run, and nothing touched in `/home/user/cad`.
