## For Ev

**One sentence, as asked:** this reverses an earlier "not in the first version" decision (ERROR-DESIGN E4 and E11 item 4: one derivative per run and one run per parameter, with several derivatives in one number listed as a speed-up only), because carrying them in one number is now what lets a single build be both the checked body and the source of every derivative.

## For the orchestrator

Round 26 is already answered (signed as it stands). This is round 27 only. The measured cost (about 2 times today's with a plain build in hand, 1.2 plain builds against 0.54) is inside what Ev was told and does not change my position on reuse.

**1. Your reading is right.** The state reverses E11 item 4's "no vector-forward duals" and E4's "one seed per parameter … n independent passes".
- E11.4's reason, "performance additions, not semantic ones", was true while the base was gated in another build: a slot more or fewer changed only how many runs there were. It is not true of the state. Several slots are what lets one build carry every parameter, so the base that is gated is the one the derivatives were made beside.
- The only state that leaves E4 true is one slot and n builds, each gated in full. That is coherent, but a request then yields n certified bases of one document, equal to each other only by determinism, and the gate runs n times. Neither of us holds it.

**2. Replacement words.**

*E4, heading:* "Sensitivity semantics: forward Dual<f64>, one seed per parameter, chamber-local and marked as such" →
> Sensitivity semantics: forward duals with a derivative slot per parameter in one gated build, chamber-local and marked as such

*E4, Mechanism:* the whole paragraph →
> **Mechanism**: ∂m/∂pᵢ is read off one build of the recipe at a dual whose numbers carry a derivative slot per toleranced parameter, each parameter seeded in its own slot; a document with more parameters n than the largest compiled slot count K is built ⌈n/K⌉ times (DUAL-DESIGN DL3). Every decision reads the value channel alone, so the topology is the value's; and every verdict is the base scalar's, made in that same build on the base body each finish copies out. The sensitivity is of the body that build gated.

*E4, "Not in v1":* →
> **Not in v1**: reverse mode, a performance additive (E11.4). Several derivative slots per number are not one: they are what lets one build carry every parameter (DUAL-DESIGN DL3).

*E11, item 4:* →
> 4. **No reverse-mode AD** (E4) — a performance addition, not a semantic one.

*DUAL-DESIGN DL2, the rejected alternative:* "and wrong under multi-seeded vectors later (E11.4's door)." →
> and wrong where one number carries several seeded slots (DL3).

Checks, sentence by sentence:
- "a derivative slot per toleranced parameter, each parameter seeded in its own slot": the signed DL3 ("numbers carry the derivatives along the document's toleranced parameters"; "which parameter each derivative slot carries"). Built state. Today: `editor-core/src/stackup.rs`, one pass per `toleranced_params(doc)`; `geom-core/src/dual.rs`, `Dual { value, deriv }`, one slot.
- "built ⌈n/K⌉ times": the signed rule and DL2 sentence.
- "Every decision reads the value channel alone": DESIGN `[scalars]`, "`Dual<Interval>` semantics" ("`Decide` classifies the value only, the derivative never influences a branch"); `store.rs`'s dual side decides its slope sign on the value view (read in round 26). I have not read `Decide for Dual`'s body.
- "every verdict is the base scalar's, made in that same build on the base body each finish copies out": the signed DL3. It replaces "is the f64 build's", which names the separate build.
- I dropped "The dual value channel is bit-identical to the f64 run (THE Dual contract)" from the paragraph. It stays true (DL1 keeps it) but is no longer what the guarantee rests on. Leaving it in E4 as the reason would be the old argument.
- I dropped "(pure model; parallel under D9 idiom 1)". It described the n passes. Whether the ⌈n/K⌉ builds run in parallel is the unit's.
- DL2's clause: the rejection it belongs to (an explicit seed identifier in the memo key) still stands for the reason DL2 gives. The key holds the tangent bits (`editor-core/src/eval/memo.rs`, `ContentBits for Dual`, read in round 24), and with several slots an identifier would have to be a list restating them.

**3. The rest of E4, and E5.** Read `docs/ERROR-DESIGN.md`, E4 whole and E5 whole.
- *E4, "Semantics honesty":* nothing made false. It is about the fixed-topology derivative, the chamber certificate and the `local_only` marking; none of it names a pass or a separate build.
- *E4, "Certified tier":* "`Dual<Interval>` over a leaf yields derivative *enclosures* … never for refusal decisions (E9)" stays true as written. Under the state such a build's base is an `Interval` body put through the `Interval` scalar's own finish or leaf (the signed DL3). No production code evaluates there (probe Q4).
- *E5: one phrase is false by reference.* The report's field "`nominal: f64 value (the f64 build's)`" names a separate `f64` build. Under the state the nominal is read from the request's own build. Replacement: "`nominal: f64 value (the base value of the request's build)`". The signed DL3 says the measure "reads its value and its derivatives off one number".
- *E5, the rest* (`worst_case`, `rss`, `coverage`): nothing made false. They rest on interval evaluations over E6's leaves and on the per-parameter sensitivities as numbers, not on how those are produced.
- *Not read:* E2, E3, E6 to E8, E10 beyond its heading, E12, and the open-questions list beyond the entry you quoted. E6 and E7 are the likeliest places for another "pass" or "f64 build" to be named, since the driver and the pruning consume duals. I would grep those two for "pass", "f64 build" and "base build" before the diff is cut.
- One code-side consequence, for the unit's row: `stackup.rs`'s header describes "the chamber verdict tied to the build" by replaying a certified leaf against the `f64` evaluation. That tie is to a build the state no longer has separately. I have not read how it would re-bind.
