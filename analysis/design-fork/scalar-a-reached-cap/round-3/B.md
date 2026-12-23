ROUND 3 B: a-reached-cap

Read at origin/main ab88b5d90. Nothing was run. I move to A on question 1, and part-way on question 3.

**1. The factor is an argument. I withdraw the scope.** (`sure`)
- **A function whose refusal depends on the factor depends on it, in the ε ruling's sense.** The refusal is part of what the function returns. The same arguments giving `Err` at 1 and `Ok` at 4 is hidden state. I had said that ε is named because *answers* depend on it, but the ruling says "everything that depends on it". `Tol`'s docs add that the *absence* of the parameter carries information, and a scope would destroy that.
- **`k_stats` is no precedent**, by your second fact: its scopes change what is recorded, not what is returned.
- **The offset fit: 24 signatures**, by my count, plus three fields (`OffsetFitLane`'s and `ShellDoor`'s function pointers, and `OpEnv`). Test-only doors and call sites are extra.

| Crate | Which |
|---|---|
| `geom-brep`, 9 | `refine_rounds_at` (takes the counter), `fit_offset_at`, `fit_offset`, `fit_offset_spec`, `approx_offset_surface`, `OffsetFitLane::fit_spec`, and `OffsetFitLaneOf::fit_spec` with its two impls |
| `topo`, 13 | `mint_offset`, `offset_charts_staged`, `replace_faces_offset_staged`, `offset_surfaces_together_staged`, `shell_open_at`, `ShellDoorOf::open` with its two impls; public: `replace_face_offset`, `replace_faces_offset`, `offset_surfaces_together`, `shell`, `shell_open` |
| the shell verb and the editor, 2 | `run_shell`, `wire_shell` |

- **All the caps: several hundred, perhaps 300 to 1,000** (`unsure`). That is from matching function names back from the counters, which both misses and over-counts. My "thousands" in round 2 counted every `Band` parameter, and was too high.
- The cost is real but arrives a site at a time, and each signature gained says something true: "this may refuse for want of work". It stays its own type, never inside `Band` or `Tol`.

**2. Limb 2's bound is a setting, and so is limb 3's cover. Unit 1 is the offset fit alone.** (paths `sure`)
- *Limb 2*: a refusal of its bound starts a refit in `refine.rs`, or the march in `ends.rs`. Scaling it could change which carrier is built. The chain's own bound, `SSI_MAX_STEPS`, is where a cap can end it.
- *Limb 3's cover is a fifth site, which neither of us had.* `limb_three` tries radii from wide to narrow and keeps the first that proves. A cover that ends on `CoverStop::Work` is passed over for the next radius. So more work can put a wider `radius` in the certificate, and the accounting reads that radius.
- Limb 2 is also read at rest, where nothing is rebuilt. It keeps the same fixed bound there, so that a certificate is judged as it was made.
- Both keep today's kernel-limit words. Neither gets *allow more work*, because the factor does not reach them.
- The offset fit has no such switch: its rounds continue unchanged, and the shell door only wraps its refusal.

**3. A loop with no floor: two types, one from each of us.** (`likely`)
- *A's makes it impossible* to lose the fact. Every spent counter leaves its token in the refusal, so any door can ask which bound ran out.
- *Mine makes it impossible* to claim without grounds. No floorless loop can offer *allow more work*. Under A only a marker and a review prevent that.
- **Both hold if the token and the standing are separate.** Any spent counter mints the token, `Spent`. `Refusal::Capped` is built only from the stop rule's cap ending, which takes a floor or a stall and lets it speak first. A floorless loop has a `Spent` and no way to make a `Capped`, so its kernel-limit refusal carries the `Spent`. I give up "a floorless loop mints nothing".
- A setting's spent bound does the same. **So a script retries on the standing, never on the token.** The token's docs must say so.

**4. They are not one rule. Each has a hole that the other fills.** (`sure`)
- *A's* allows the refit: limb 2's cut-short bound is only "decided on", and that decision then starts another construction.
- *Mine* allows a weaker value to enter a result directly, with no second construction started.

The one sentence for `[failure]`:
> A cap decides only whether there is an answer: nothing is built from what a capped search had reached, and nothing is built differently because it was capped. A bound that does either is part of the construction, and the run's factor leaves it alone.

It replaces "It never changes an answer or takes one away, so a number that does either is part of the construction and not a cap" in my round-2 text. A verdict that another rung also reaches is untouched, since nothing is built differently.

| Site | What the sentence asks |
|---|---|
| `carrier_image` | Take the breaks whenever the path lands on a side. The switch goes, and the bound is a true cap |
| `ssi/refine.rs` on `HullStop::Work` | Limb 2's bound is a setting. No code change but its docs |
| `ssi/ends.rs::branches` | The same setting, so the same answer |
| `spline_implicit.rs` on `Declined::Budget` | The sweep's cell bound is a setting. It shares `SSI_MAX_CELLS` with other readers, so it needs a constant of its own before that one is scaled |
| limb 3's cover (new) | A setting. Docs only |

**The plan changes in two ways.** Unit 1 loses the scope and gains the argument on the 24 signatures, and it converts only the offset fit. The unit on the switching sites is now one code fix, one split constant, and docs. If Ev rules for no factor yet, the argument comes out of the 24 signatures and the recourse line goes; the class stays.

**What would move me back.** On 1, Ev ruling that the signature rule covers ε alone. On 2, evidence that the tube's radius reaches no result, which would make limb 3's cover a cap.

**Left for Ev:** my three questions from round 2, unchanged. A's question 1 (a search that cannot yet tell) is settled between us as a kernel limit, so I would log it and not ask.
