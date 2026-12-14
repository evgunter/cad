REVIEW 9152 — conic/chart-image @ d8d7dc3e4e (frozen head, detached). Probes: branch `<own rows branch>` @ `<sha>` (crates/geom-brep/tests/`<own probe file>`.rs; one row, `mixed_channels`, is RED on the head by design).

## Verdict: APPROVE-WITH-FIXES
The design holds. The plane image of an arc-held ellipse is right at every size, and the new check-4 envelope never certified an off image in my runs (f64 and Interval). It is not mergeable as-is, for two reasons:
- a public certify door now panics on a type-valid image (MINOR-1);
- the head is red in hosted CI. The python suite fails on clippy large_enum_variant in step-import, because Pcurve is ≥1265 B. That is the known ConicPoly size, which you said is to be swapped. I did not verify a green: lint and test (kernel) were still queued when I checked.

## Findings
**MINOR-1** `crates/geom-brep/src/pcurve_cache.rs:7447` (with `:310`). `run_harmonic_checks` refuses a `Channel::Along` only on non-plane charts.
- On a plane, any image other than (Along, Along, conic carrier) falls to the `_` arm. `stated_form_of` then hits `unreachable!("a conic's channel is minted on a plane chart only")`, and that message is false here.
- DEMONSTRATED: `PcurveCache::certify(Harmonic{u: Along(from chart_pcurve), v: Free(v.coefficients())}, …)` on the ellipse's own plane PANICS (probe `mixed_channels`). On the base the same call certifies.
- At an enclosure scalar, Along/Along with a Line carrier skips check 3 and should reach the same arm (BY-INSPECTION). At f64 check 3 refuses it with ResidualExceeded (run).
- The door's contract is "the first failing check, as a typed PcurveCertifyError". Confidence: sure.

**MINOR-2** Hosted CI on d8d7dc3e4: job 150980863498 (python suite) failed with `error: large size difference between variants`, `crates/step-import/src/build.rs:79` (`Description::Iso { image: Pcurve<f64> }`, 1265 B). Every other job was queued when I looked. This is the HeightAlong size and should disappear with the compact form. Until then the head is red. sure.

**MINOR-3** `pcurve_cache.rs:285` (`Channel::coefficients`, Along arm `[f.at(0) − p, p, q, 0]`). The gated door now derives the constant for centre-held conics too, and rounds it at the radius scale. Before, it was the stored centre's projection.
- DEMONSTRATED (probe `centre_held_constant`): a circle with stored centre (0.1, 0.2) on z=0, radius r, gives c_u − 0.1 = 2.3e-14 at r=1e3 and −2.3e-11 at r=1e6. The base gives exactly 0.1.
- `ConicPoly` holds h exactly for `Held::Centre`.
- Both deciding consumers read this constant: `topo::injective::ChartCurve::harmonic` and `closed_bound::read`. So every circle's plane image now reaches them derived.
- This is within the PR's "rounding level on centre-held" line. The door's doc (:274-281: "derived … where the conic is held on its arc") understates it.
- Verdict effect unmeasured. likely.

**NOTE-1** (Interval). At an enclosure scalar the plane lane refuses the arc-held fixture at a ≥ 1e6 on incidence (`Undecided`). Run at both ε:

| a | enclosure hi, base | enclosure hi, head |
|---|---|---|
| 1e6 | 6.1e-9 | 4.2e-9 |
| 1e9 | 6.1e-6 | 4.2e-6 |

- That is pre-existing and not this PR's code.
- But the PR's tables and "at every size" are f64-only.
- No suite row runs `plane_along_envelope` at Interval. My IV probe does at a=1e2: 0.3ε passes, 5ε escalates (Envelope), 30ε is refused (Envelope).
- The suite rows that lift images to Interval now convert Along to Free first (Style S3). sure.

**NOTE-2** Census (`cargo clippy -p geom -p geom-brep -p topo -p mesh --all-targets --all-features -- -D warnings --force-warn clippy::disallowed_methods`, then `conic_centre_census.py --check`):
- The centre-read pins all hold, with no other diagnostics: no unfulfilled `#[expect]`, nothing denied.
- The frame-mint half is red at `topo/src/region.rs` (Curve3::circle) and `topo/src/revolved_notch_bodies/rows.rs` (Curve3::circle, Frame::new). The PR does not touch either file, so this is inherited; I did not trace its origin.
- I did not run the census over the whole workspace, so files outside those four crates are unchecked.

**NOTE-3** The PR's new rows cannot catch a broken envelope.
- I replaced `plane_along_envelope`'s bound with 0. Over 1161 filtered geom-brep tests, `a_far_sections_*` still passes, because f64 check 3 refuses 30ε at sample 0 first. Only `harmonic_sup_rows::plane_a_radius_offset_reads_once` went red.
- Dropping just the `D′·sin` term (M2) or just the `D″·(1−cos)` term (M3): both killed by the same row plus `tests::conic_in_a_plane_chart_is_exact`.
- So the envelope is guarded, by older rows. sure.

## Claims
1. **HOLDS.**
   - `derive_class_zero`'s plane arm returns `Along(position.height(origin, u_ref/v_ref))` for every `carrier.conic()`. Every production plane image of a conic goes through it; the other `free_harmonic` and `Channel::Free` builders are cfg(test).
   - Run: own plane, ±10 m about the anchor. At a=1e9, ε 1e-12, the sampled max residual is 1.6e-14 m (fat) and 2e-15 m (thin).
2. **HOLDS** (f64 and Interval).
   - The identity checks out algebraically. The bound uses sin(min(w, π/2)) and 2·sin²(min(w, π)/2), and the norm of the per-coordinate bounds.
   - The rounding of the combination `cu·ju + cv·jv − g` itself is not charged (`:6888`), the same as the old arm (BY-INSPECTION; about u·chord).
   - The image translated in-chart by d·ε (a=1e2…1e9, fat and thin, both ε):

     | d | f64 | Interval (a=1e2) |
     |---|---|---|
     | 0.3ε | certifies, envelope ≥ true distance on every row | passes |
     | 0.9ε | certifies at ε 1e-9; escalates (Envelope) at ε 1e-12 on some rows | — |
     | 2ε | escalates, MapResidual = true distance | — |
     | 5ε | escalates, MapResidual = true distance | escalates (Envelope) |
     | 30ε | refused | refused |

   - An image of a different ellipse (b + δ) behaves the same.
   - Lift 5ε escalates (Incidence or MapResidual ≈ 4.999e-9 / 4.999e-12); 30ε is refused at every size.
   - No wrong certificate anywhere.
3. **HOLDS** for the named verdicts. Merge-base 1abf2e3 against head, same probe:

   | case | base | head |
   |---|---|---|
   | own plane, ε 1e-9 | certifies to 1e6 (thin) / 1e7 (fat); escalates at 1e7 thin and 1e8; ResidualExceeded at 1e9 | certifies at every size 1e2…1e9 |
   | own plane, ε 1e-12 | certifies to 1e3; escalates at 1e4–1e5; ResidualExceeded from 1e6 | certifies at every size 1e2…1e9 |
   | cone ellipse, ε 1e-12 | escalates at a=4.2e4; definite OffSurface at 4.2e5, 4.2e6, 4.2e7 | ChartLoopOpen (passes) at every a from 0.5 to 4.2e7 |
   | cone ellipse, ε 1e-9 | escalates at 4.2e7 | passes at every size |

   - I did not re-take the 60-digit oracle; I relied on the PR's, and my f64 residuals agree (1e-14 level).
   - "No other verdict moves": UNTESTED, since CI has not run. MINOR-3 is one place a move can come from.
4. **HOLDS.**
   - All three doors are in `clippy.toml` (:40-42), and the counts check passes.
   - grep over `crates/`: the only production door uses are `injective.rs:9382` and `closed_bound.rs:549` (both `#[expect]` naming filed rows). The other hits are cfg(test): chart_region:5394, revert:885/895, replace_face:5604, pcurve_cache:6924.
   - cover, chord_join, quad_lane and memo are converted. Checked by reading:
     - cover:1460, a variant test: equivalent.
     - cover:1852, `harmonic_rates`: equivalent.
     - quad_lane: `stated_form`; it is a revolution-chart lane only.
     - chord_join:3773: it refuses Along on a cylinder, which is never minted.
     - memo: a new tag 2 (jet values at 0), no collision.
5. **HOLDS.** `anchored` (`:14482`) takes k from `stored_point` (Anchor or Center via `data()`), and moves by `Circle::placed`, `Ellipse::mapped` and the spiric's frame. There is no `centred_at`. Lifts at 1e6–1e9 pass incidence on the own plane and read 5ε as 4.99e-9.
6. **HOLDS** for the census and the expect hygiene (NOTE-2). The re-pointed reasons name the right rows, and every row file exists (checked); `work.py lint` is ok.
7. **Code HOLDS.** The FocalSection arm and its `#[expect]` are unchanged.
   - **Brief correction:** "the PR claims nothing about it" is false. The PR body and the narrowed pcert row assert measured FocalSection false refusals: check 3 from 4.2e4 at ε 1e-12, from 4.2e7 at ε 1e-9. I did not verify those numbers.

## Style (exercised Q1, Q2, Q3, Q4, Q5, Q7; Q8 partly)
- **S1 Q1/Q5, sure.** A conic's no-period coordinate has two spellings:
  - `Along` on a plane;
  - `Free` about the derived centre on the cylinder's axial channel (`pcurve_cache.rs:12580`, `:12633`; `c = w·axis`).
  The Channel doc (`:214-218`: "A conic's coordinate on a chart with no period is a Channel::Along") is false for the cylinder. chord_join:3773 makes the split explicit by refusing Along there. Free still holds a conic only because the periodic row is open.
- **S2 Q1, likely.** There are three parallel reader families:
  - `coefficients` / `stated` / `stated_coefficients` / `rates`;
  - `harmonic_form` / `stated_form` / `harmonic_rates`;
  - `harmonic_form_of` / `stated_form_of` / `harmonic_rates_of`.
  The Point2/Vec2 packing is written out three times (`:1207`, `:1229`, `:1457`). chord_join:3773 assembles it a fourth time by hand from the Free fields plus `rates()`. Where else to look: every `(p0, pa, pb, pl)` tuple consumer.
- **S3 Q3, "the fix mints the defect", likely.** `free_restated()` (`:359`, test-only, `#[allow(disallowed_methods)]`) restates Along as Free through the datum door. Eight test helpers call it, each with an `unreachable!` arm:
  - closed_image_rows `lift` and `nudged`;
  - envelope_lemma_fuzz `lift_harmonic`, `jittered` and `restated`;
  - harmonic_sup_rows `lift_pcurve`;
  - pcurve_cache tests `bump` and `lift_channel`.
  The Interval and perturbation rows that used to run the production plane image now run a Free image production never mints, through the old coefficient-difference arm. Tests read the gated door to avoid the new one.
- **S4 Q3, sure.** Under envelope→0 the new row file stays green (NOTE-3). Its 30ε rows are refused by check 3 or incidence, so the file cannot go red on a degraded envelope.
- **S5 Q4/Q7, sure.** `stated_coefficients`' `unreachable!` relies on "checked before its readers run", and that is enforced only for periodic charts (MINOR-1). The same premise is cited at `channels_span_box` and the `fidelity`/`periodic_envelope_shown` sites; those are safe today behind the non-plane check.
- **S6 Q5, sure.** The `coefficients` / `harmonic_form_of` / `Pcurve::harmonic_form` docs say the constant is derived "where the conic is held on its arc". It is derived (F(0) − p) for every conic (MINOR-3).
- **S7 Q7, unsure.** `mesh/src/memo.rs:1168` keys Along by `jet_at(0)` values, computed with sin/cos. One function keys apart by rounding depending on placement, and the key now depends on the trig path, not stored numbers.
- **S8 Q7, sure.** `HeightAlong = ConicPoly` (~630 B) is why `Channel` and `Pcurve` grew to ≥1265 B (MINOR-2). Judged as design, the alias is the right seam for the swap.
- **S9 Q6, unsure.** The periodic row's "No production arc-held ellipse meets a cylinder, sphere or torus chart today" is a measurement-shaped claim with no guard and no stated reason it cannot have one.
- **S10 Q2, unsure.** In `cone_conic_incidence` (`:15078`), `z_min = max(lo, −hi)` from `extremes()` (unbounded values) changes the magnitude in the crossing case relative to `|w_z| − amp`. The sign agrees, and the in-band sliver reads the magnitude. Not measured.
- **Q8:** not done for the whole file; `pcurve_cache.rs` is about 16k lines. I read 205–460, 1140–1480, the check-4 plane arm and `anchored` in full. The file gains a third reader family here (S2).

## Ran
- Build of geom-brep tests at the head.
- Probes (branch above): f64 lift ladder 1e2–1e9 × fat/thin × ε {1e-9, 1e-12} × lift {0, 5, 30}ε; in-chart offset ladder; other-ellipse ladder; Interval ladder; mixed-channel; centre-held constant; cone-ellipse ladder δ 1…1e-8 at both ε.
- The same probes on the merge base 1abf2e3, in a separate worktree.
- Three mutants of `plane_along_envelope`, via nextest: 1161 tests and 2 × 391.
- Census clippy over four crates, and `work.py lint`.

## Not checked
- The full suites; the hosted CI rows (queued).
- A whole-workspace census.
- The 60-digit oracles.
- The FocalSection numbers in the pcert row.
- `ellipse_pcurve_on_plane`, `require_cone_ellipse` and `run_iso_arc_checks` were re-derived algebraically and all three are correct, but I ran none of their rows directly beyond the cone ladder.
- `polynomial.rs` additions:
  - `map_scalar` lifts each coefficient's error with `lift.of` (BY-INSPECTION).
  - `shifted` and `scaled` enter k exact; not probed.

No glimpse of the other review lane.
