# Confirming read of PR 9607 (U15), fix pass 2: frozen head `0208495e30`

Brief: `march-state-confirm-2.md` on `oneround/briefs` @ `968a903091`. I read
`0208495e301a35d1d6dcc2dc8be0918f006d7444` detached, in my own worktree, with
`CARGO_TARGET_DIR=/home/user/review-target` ("Compiling geom-brep" and
"Compiling topo" were seen). I applied my earlier reads' runtime switches
(`REVIEW_MUT`) and planted new ones for this read:
- `keep-1.1eps`;
- `door-no-partner-{ssi,system,chart,boundary,pair}`, one per `Anchor::of_net`
  call that passes a partner;
- `r-slab-certain-inside`.

I left the main merge `70def9a087` unreviewed, as the brief asks. The style
pass is scoped to `d13de378e8..0208495e30`.

## VERDICT: APPROVE

Each of the seven claims is confirmed by a run that could have refuted it.
Nothing newly refuses, and I found no rounding bound held at `f64`. Three
NITs remain, none blocking.

## MAJOR

None.

## MINOR

None.

## NIT

1. **`unit_ctx`'s doc line now sits on `run_band`.**
   `crates/geom-brep/src/ssi/march.rs`, tests module (≈ l. 2775). The pass
   put `run_band` between "The context every row below marches in." and
   `unit_ctx`, so `run_band` carries two doc lines and the first describes
   `unit_ctx`, which now has none. Move the line back. Sure.
2. **The arm row takes the run's K but still writes K = 10.**
   `the_refusals_arm_turns_at_k_eps` now reads `Band::linear(Tol::witness())`,
   whose escalation is the run's `CAD_AMBIGUITY_K`. Its probes `9.5ε` and
   `10.5ε`, and its doc's "(K = 10)", assume the default K. Under any other
   admitted K the row tests the wrong boundary or fails. No workflow sets
   `CAD_AMBIGUITY_K` (`git grep` over `.github`, `scripts`, `.config`), so
   nothing is red today. Writing `0.95 · K` and `1.05 · K` from
   `band.escalate() / band.zero()` would close it. Likely.
3. **The strip rows write their band as `Band::new(eps, 10.0 * eps)`.**
   `implicit_chart_section.rs`, `a_far_plane_across_the_folded_strip_…` and
   my probes copied from it. The other far rows use `band_at` (the run's
   K). `Band::linear_at`'s doc names this as the door for a suite that fixes
   its own ε. Unsure whether it is worth a change.

## The seven claims

**1. Both delta reads' fixtures are rows, and each is red under
`world-coordinates` at the least admitted ε: CONFIRMED.** Unmutated, both
rows pass at the default ε, 1e-12 and 1e-6. Under `world-coordinates` each
fails at its first case, 1.4e-12:
- the grazing row in 25.1 s;
- the strip row in 4.6 s.

I also ran each row's 2e-12 case on its own, as a probe copied from the row
(`review_confirm_probe_grazing_2e12_alone`,
`review_confirm_probe_strip_2e12_alone`). Under the switch, grazing at
990 m fails in 22.8 s and the strip fails in 4.6 s.

**2. Item 8's disclosure is true: CONFIRMED.** Re-running my 50-case grazing
battery on this head gives the delta read's result case for case:
- unmutated: 50 of 50 certify;
- under `world-coordinates`: the same 17 far cases refuse `TubeNotOneArc
  { cause: Undecided }` after 8–31 s. That is both tilted normals at every
  far offset and both ε, plus the steep plane at (990, 990, 990) at 1.4e-12.

With claim 1's strip result, "a far plane that grazes the wall, or cuts a
folded wall, refuses its tube in world coordinates at the least admitted ε"
holds.

**3. The slab cliff is off the midpoint, and `r-slab-certain-inside` is red:
CONFIRMED.** The cliff is at 0.3. Over lib `^ssi::` (261 rows), each slab
mutant is red only on the slab row:

| Mutant | Default ε | 1e-12 | 1e-6 |
|---|---|---|---|
| `r-slab-certain-inside` | red | red | red |
| `r-slab-undecided-outside` | red | red | red |
| `r-slab-certain-refuses` | red | red | red |

(My first matrix showed `r-slab-certain-inside` passing. That was my error:
the switch was missing from this worktree's hook patch. Re-run with it
planted, it is red.)

**4. The partner is checked at the doors: CONFIRMED.**
- `Anchor::partner` asserts by two-sum, axis by axis, that the origin
  re-poses exactly.
- `a_far_planes_origin_is_re_posed_with_its_wall_at_every_door` fails at
  default ε, 1e-12 and 1e-6 under `r-anchor-no-partner` (all five doors at
  once) and under each of the five one-door switches. Every failure is the
  new assert (`pose.rs:325`):
  - `ssi`, `chart`, `pair` and the all-doors switch: "[-400.3, -520.7, 700.65]
    about [298.1, -520.2, 700.4]";
  - `system` and `boundary`: "[-400.3, -0.5, 0.25] about [298.1, 0.0, 0.0]",
    the posed origin one door further in.

**Doors the row does not reach.** The row uses a plane. I put a sphere and a
cylinder, each with its frame origin at x = −400.3 (700 m across zero from
the far strip), through three readings: `ImplicitSection::of` read whole
(which reaches `system` and `boundary`), `read_about` (`chart`) and
`pair_section` (`pair`). The assert does not fire, and each reading
certifies one arc.

Not reached and not tried: `boundary.rs:456` re-poses its side curve with
the unchecked `about`. It is not a partner, so the assert does not apply.
I read it but did not probe it.

**5. The keep probe sits at 1.05ε, and the three march rows take the run's
band: CONFIRMED.** Each mutant is red only on its intended row, at all three
ε:
- `keep-1.1eps`: `a_state_just_past_eps_is_not_kept`;
- `r-keep-1.5`: `a_state_just_past_eps_is_not_kept`;
- `r-arm-1.9`: `the_refusals_arm_turns_at_k_eps`.

These are now three separate runs, one per `CAD_TOLERANCE_EPS`, not one
result printed three times. See NIT 2 for K.

**6. Nothing newly refuses, and nothing at `f64` holds a rounding bound:
CONFIRMED.**
- **Unmutated:** 271 rows (lib `^ssi::` plus every far, strip, grazing,
  partner, wall and seven-row test and topo's two) pass at the default ε,
  1e-12 and 1e-6.
- **Mutants:** 14 mutants from my earlier battery over the 261 lib
  `^ssi::` rows at three ε (`r-slab-certain-inside` re-run once planted)
  reproduce the delta read's kill pattern exactly. Every mutant is red on
  its row at every ε. I did not re-run `r-carrier-snap-skip` (killed only by
  the far rows in the earlier reads).
- **Rounding bound:** the one new production line is a two-sum exactness
  check, an error-free transformation and not a bound. By construction it
  can only fire for a door that leaves the origin out of `of_net`. The
  curved-partner probe and the 271 rows meet no panic.

**7. The seven-row list has one home: CONFIRMED.** `tests/shared/tol.rs`
`FAR_ROWS` is read by `m5_pr7_ssi.rs` (`SEVEN_ROWS = FAR_ROWS`) and by
`nurbs_nurbs_section.rs`. topo's `ROWS` is a copy, and its header names
`FAR_ROWS` and the reason (a test in another crate cannot reach it).

## Style (`d13de378e8..0208495e30`)

I exercised Q1, Q2, Q3, Q4, Q5, Q7 and Q8 (all of the pass's diff, 9 files).
- **Q1:** the far-row list is now one home, with a disclosed copy (sure).
- **Q3:** every new row is red under its mutant (above); the grazing row's
  second case was shown red separately (sure).
- **Q4:** the unit row, `SEVEN_ROWS`, topo's header and `.config/nextest.toml`
  now quote measurements taken at the admitted ε (sure).
- **Q5:** NIT 1 and NIT 2 (sure, likely).
- **Q7:** NIT 3 (unsure).

The wall row now matches each refusal to its ε, which closes my earlier
NOTE 2 (sure).

## What I executed and what I only read

Executed, all release at `0208495e30`:
- 271 rows × 3 ε, unmutated;
- 14 mutants × 261 rows × 3 ε;
- 6 partner switches × 3 ε over the partner row and the pose rows, plus each
  panic message;
- 4 `world-coordinates` runs (both new rows, and both 2e-12 cases alone);
- the 50-case grazing battery, unmutated and under `world-coordinates`;
- the curved-partner probe.

Only read:
- the `.config/nextest.toml` timings;
- `boundary.rs:456`;
- the PR body's fix-pass-2 section.

Not run:
- the whole doc gate, clippy, and the ci profile;
- other crates;
- the main merge `70def9a087`.
