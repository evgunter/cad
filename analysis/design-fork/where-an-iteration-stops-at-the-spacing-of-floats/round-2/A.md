## For Ev

**Recommendation (likely).** Both loops stop on what they observe of their own progress. No site holds a count of float spacings. A refusal's cause is read from an enclosure or from which stop fired, never from a fitted factor. Point by point:

1. **March accept test.** Newton aims at 1% of ε. Wherever it stops short, one `Interval` reading of the residual is taken over the state's *float cell*: the box between the floats adjacent to each coordinate of the state, i.e. the finest place a state can be named.
 - **Zero outside the enclosure:** no locus here. The caller reads it as geometry, as today.
 - **Zero inside, enclosure within `SSI_SETTLE_MAX`·ε:** the state is kept, and carries that enclosure as its residual.
 - **Zero inside, enclosure past that:** `SettlingUnresolvable`. The enclosure and the cell travel as data, and it is an undecided arm, not a sign-certain one.

 `Readout`, both `NOISE_ULPS` constants and the refusal at mint go. `SSI_SETTLE_MAX` stays: it is the certificate's share of ε, like `SSI_STEP_DEVIATION`, and is about room, not rounding.
2. **The carrier net's width number.** `CarrierNet::rounding` and `NetSize.rounding` are deleted.
3. **Where limb 2's kernel-limit story comes from.** From the stop that ended the rounds, which `subdivide_until` returns instead of dropping it. Floor or stall gives the last-resort story; the work wall gives "ran out of work". A per-span floor stays: a span whose halving failed to halve its bound twice in a row is no longer halved. `ROUND_FLOOR_FACTOR`, `round_floored` and both `KERNEL_LIMIT_*` factors go.
4. **"Split the edge into shorter edges".** Deleted outright. Measured below: it is false on its own fixture.
5. **Re-posing the march's residual about a local frame** (and the far partner's stored form). A row of its own, recommended and next in order. It removes most in-box refusals at their cause. The stop design above is still needed for whatever floor remains.
6. **"Float rounding".** Two sentences (end of this section).

**What I measured.** On `origin/main`, ε = 1e-12, `geom-brep`'s whole test suite built in release.

- **The 12 km line from the "shorter edges" fixture, certified in pieces:**

| Piece | Result |
|---|---|
| [0, 12000] | kernel limit, bound 9.09e-12 |
| [6000, 12000] | kernel limit, **same bound 9.09e-12** |
| [0, 6000] | kernel limit, bound 4.09e-12 |
| [0, 3000] | kernel limit, bound 2.50e-12 |
| [0, 1000] | certifies |
| [11000, 12000], [11900, 12000] | escalate on the end's surface residual |

- The bound follows distance from the plane's frame origin, not the edge's length.
- The far half is told "split the edge" and gains nothing by it.
- (sure, for this fixture)
- **Without `round_floored`** (made to return false), across all 1284 tests:
- Identical pass, fail and ignore sets.
- Wall time 886 s → 1118 s (+26%). Another lane was building at the same time, so the time is noisy.
- So the floor stop changes no outcome and buys time. Some observed floor earns its place; whether mine (per span) or descent's stall is enough, I did not measure. (likely)
- **Not run:** which bodies settle under each march accept test. That needs the new Newton code.

**What moved me in the other reports:**
- **Newton failure has two meanings, and callers read it as geometry.** The slab bisection takes any `newton_refine` failure as "outside". I had only classified refusals. The three-way outcome must be the settle function's return type, so every caller (slab bisection, steps, boundary and corner crossings) sees "no locus" apart from "unreadable".
- **The float cell over a point reading.** "Settled as finely as floats can name it" is literally what an enclosure containing zero over the cell says. A point reading only says the residual is unreadable at one point.
- **Per-frame naming of the coarse coordinate.** For each frame the residual passes through (world, partner, chart), compare the coordinate's float spacing in metres, exactly. That names the refusal's lever without an estimate. I had left the chart lane naming two levers.
- **The fixtures sit outside the session box.** The far-reach march fixtures (2e6 m, 1e8 m) and the 12 km edge are outside the box or the admission rule. Their true story is the box's, not the iteration's.

**What did not move me:**
- **Deleting `SSI_SETTLE_MAX`.** Its doc measures states at 0.93ε escalating limb 2. Deleting it turns an accurate settling story into a vaguer certificate escalation, and the gate it is would just reappear downstream.
- **Keeping `rounding` renamed.** It is indeed an enclosure part, so the principle does not forbid it. But nothing reads it once the stop and the story change, and a mechanism nothing needs is a flaw. At a family scalar it is the data's spread, which its name does not say.
- **A distance read at one point of the worst span for the story.**
- Within the band, it ends at the last resort, the same as the stop story.
- Definitely past ε, it is the existing "break's value past the band" stop.
- Reaching zero, its only lever would be the surface's stored frame, which a user does not hold.
- So it adds a reading and no new outcome today. If span anchoring lands, it is a reasonable refinement.
- **Keeping "shorter edges" where the frame's origin follows the edge.** No limb-2 frame does today (`Limb2Net::of` uses the surface's stored chart frame), so that arm would be dead code. Once re-posing anchors spans, the floor itself moves and needs no lever.
- **Folding re-posing into this answer.** It acts on the cause and should be done, but it is a `[simple.conditioned]` row with its own fixtures. It is not a condition of the stop rule.

**Is my first argument answered?** Partly. My accept test was "f64 residual at most ε/2, and an `Interval` reading only on refusal". That is replaced by the cell reading on every short stop. Otherwise it stands: delete the numbers rather than rename them, take the story from the stop, and "shorter edges" is wrong (now measured).

**Final state, consequences:**
- No fitted rounding constant in either loop.
- A march refuses only at a state it actually tried, with an enclosure as evidence. A target finer than floats can no longer lose a branch.
- The kernel limit says why the rounds stopped. It never names a lever that does not move the bound.
- Reversible: local to `ssi/march.rs`, `pcurve_cache/projected.rs`, `ssi/certify.rs` and `recourse.rs`.
- Left open, and honest about it: the in-box refusals until re-posing lands, told as the last resort.

**Ratified text.** `[ev]`, binding text. Proposed for "Float rounding":
- "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates or at `Interval` over the cell its state can name, and its refusal says which stop ended it."
- "The spacing of adjacent floats at a coordinate is a fact about representable numbers, held and compared exactly; a count of it standing for a computation's error is an estimate, which no site holds."
- I would not add a sentence on enclosure builders. All three reports set `compensated.rs` aside, and the gate's existing "error-free transformation" reason covers it.
- `crates/geom-brep/README.md`'s limb-2 paragraph changes with the code. The kernel-limit story's shape there came from the fork on PR 5728, which you approved; the "shorter edges" arm is the design change to confirm.

**Confidence:**
- Points 1 and 2: likely.
- Point 3, the per-span floor's sufficiency: unsure; it needs a measured cut.
- Point 4: sure (measured).
- Point 5, as a separate row: likely.
- Point 6: your call.

## For the orchestrator

- **Measurement:**
- Detached worktree of `origin/main` under `~/.local/share/cad-work/iterstop-r2-<rand>`, its own target directory, built through `with-build-slot.sh` in release.
- Two changes, both in the scratch copy only: an env switch that made `round_floored` return false, and a probe test in `closed_form_limb2.rs`.
- Removed afterwards. `/home/user/cad` is untouched apart from worktree registration, which is pruned. Nothing is left running.
- I saw another lane's `designer-iterstop-c-*` files in `cad-work` and did not read them. Its concurrent build likely inflated my timing comparison.
- **Same three failures both ways at 1e-12, so pre-existing on main:**
- `recourse_roster::every_decided_name_is_read`: `WALL_FRAME` in `curve_face/carrier_distance.rs` is not declared a carrier.
- `review_r1_rational_probes::probe_scale_extremes`
- `review_r1_rational_probes::probe_sphere_octant`

Check whether they are already filed.
- **Your reading of the three reports** is right, except on point 4: my first report deleted the arm, and now I have measured it.
- **Defects to file** (`geom-brep` program):
- (a) `kernel_limit_end`'s "shorter edges" arm, with the probe numbers above. `closed_form_limb2.rs`'s 12 km fixture pins a false lever, outside admission.
- (b) The slab bisection reading Newton failure as "outside" (raised in the other reports, confirmed by reading).
- (c) `PARTNER_SCALE` offers a coarser tolerance beside other levers (raised in the other reports).
- **Suggested order:**
1. The limb-2 stop and story, deleting `rounding`; measure rounds and time on the 1e-12 refusing rows, including the sweep `review_4781` rows.
2. The march's cell reading and three-way settle.
3. The re-posing row.
