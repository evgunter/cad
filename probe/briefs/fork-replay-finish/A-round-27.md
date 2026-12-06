Round 26 was answered (signed). Round 27:

**1. The reading is half right: the reversal is a performance one, not a semantic one.**
- Under the signed text the state holds at any compiled slot count, K = 1 included. Each of the ⌈n/K⌉ builds copies out and gates its own base, so each tangent is bundled with the base its own build certified. At K = 1 that is "one seed per parameter … n independent passes", each now gated.
- So E4's "one seed per parameter" can stand semantically, and so can E11.4's "performance additions, not semantic ones".
- What reverses E11.4 is compiling K > 1. The reason is cost, not soundness. At K = 1 a request gates n times, about n × (1.0–1.1) plain builds, using the gate's measured 55 % of an `f64` build and a dual run ≈ an ungated `f64` build (probe, interim item 4). At n = 3 that is ≈ 3.3 builds, beyond the 1.1 to 1.5 Ev was told and accepted.
- So the state reverses a performance non-goal, to stay inside what Ev agreed to. "Adopted for a semantic reason" in the brief is the part I would not put to Ev.

**2. Exact words.**
- **E4 heading:** "E4 — Sensitivity semantics: forward Dual<f64>, each parameter seeded in a slot of a gated build, chamber-local and marked as such"
- **E4 Mechanism:**
  > ∂m/∂pᵢ is read off a build of the recipe at `Dual<f64>` in which pᵢ is seeded in one derivative slot and every other number is constant along it; each build carries up to the compiled slot count K, so n parameters take ⌈n/K⌉ builds (pure model; parallel under D9 idiom 1). Every decision reads the value channel, and every verdict is the base scalar's, made in the same build on the base each finish copies out (DUAL-DESIGN DL3), so the topology is that build's and the sensitivity is of the as-built body, guaranteed.

  Checked: "every decision reads the value channel" is `dual.rs`, `impl Decide for Dual`, where `sign_within` delegates to `self.value`. "Every verdict is the base scalar's … copies out" is the signed DL3, built state. "Parallel under D9 idiom 1" is unchanged from the ratified sentence.
- **E4 "Not in v1":** "**Not in v1**: reverse mode — a performance additive (E11.4)."
- **E11 item 4:**
  > **No reverse-mode AD** (E4) — a performance addition, not a semantic one. Vector-forward duals, several derivative slots per number, are adopted (E4, DUAL-DESIGN DL3) as a performance addition: one gated build serves up to K parameters, where one-slot builds would each run the gate.

  Checked: the gate's share is the probe's measurement (55 % of an `f64` build, corpus), in the unit's row and not the text.
- **DUAL-DESIGN DL2:** "and wrong under multi-seeded vectors later (E11.4's door)" → "and wrong under multi-seeded vectors (DL3's slots)". Read on `origin/main`, DL2's second rejected alternative.
- **E5's `nominal`:** "f64 value (the f64 build's)" → "f64 value (the certified base's, in the request's build)". Under the state no separate `f64` build exists, so "the f64 build's" names one that is not there.

**3. The rest of E4 and E5.** Read on `origin/main`: E4 whole; E5's struct and its four bullets.
- **E4 "Semantics honesty":** true unchanged. The derivative is still of the fixed-topology program, with a chamber certificate or `local_only`.
- **E4 "Certified tier":** true unchanged. A `Dual<Interval>` build still yields derivative enclosures. Its base is an `Interval` body gated at `Interval` under DL3, and its enclosures are never used for refusal (E9).
- **E5:** only `nominal` changes (above). `worst_case` is interval evaluation over E6's leaves, not a dual, so it is untouched. `rss` and `coverage` are untouched.
- **Not read:** E6–E8 and E10 for sentences about dual passes. I grepped ERROR-DESIGN for "pass" and "Dual" only around E1, E4, E5, E9 and E11.

**4. For Ev, one sentence:** "This reverses an earlier 'not in the first version' (ERROR-DESIGN: no derivative vectors, one build per parameter): each build now carries several parameters' derivatives, because each build is now checked, and checking one build per parameter would cost about one plain build per parameter, more than the 1.1 to 1.5 you accepted."

The measured cost (≈ 2× today with a plain build in hand, ≤ 0.78 without) does not change my position on reuse.
