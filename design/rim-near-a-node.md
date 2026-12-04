# A rim near a node: what the union owes

## For Ev

**Recommendation (likely).** Answer at the finished-body gate, which is where it is answered today, but
make the answer a typed refusal, so it is no longer a kernel fault, and make it refuse only the results
that hold the defect:
- `A ∪ B`, `B ∪ A` and `B ∖ A` refuse typed. `A ∩ B` and `A ∖ B` build. They already do, at their closed
  forms.
- Three changes:
  1. `ResultInvalid` takes its standing (fault or not) from its findings. A wholesale abort mislabels a
     reading in band.
  2. Tier 3's `HigherOrder` cause is renamed for what it reads, and gets its own standing.
  3. The row is re-pinned to answer alike per operation, not across all six.
- Do not move the refusal into the boolean's construction.

**The premise, corrected (sure: probed on main with an instrumented `settle`).**
- **The two tied edges are not two circles.** They are B's rim arc and a straight line, where B's cap
  plane cuts A's wall. Their curvatures differ by 1.
  - So neither Ev's ruling on PR 8208 (two edges along one carrier are a coincidence) nor its sibling
    row (`a-rim-shared-along-an-arc-…`) applies.
  - PR 8191 does not bear on this row either. It concerns the embedding reading at a tie tier 3 has
    already kept, and here tier 3 refuses first.
- **What the shape is.** B's cap stands `d` off A's axis. Its rim crosses A's wall twice, `2d` apart.
  Between those two crossings the rim arc bulges out past A's wall by `d²/2`.
  - So a union keeps a thin face of the cap, a **sliver**, with a rim arc on one side and a straight
    line on the other. It is `d²/2` wide and `2d` long.
  - At `d = 0` the rim is tangent to A's wall at the node. This pose is that tangency, slightly
    perturbed.
- **Every first-order decision is definite, but the sliver is not.** The crossings are `2d` apart, which
  is past the band for `d` above about 5·10⁻⁹. The sliver's width `d²/2` stays under K·ε = 10⁻⁸ until
  `d = √(2Kε) ≈ 1.4·10⁻⁴`.
  - Across those four and a half decades the boolean certifies everything it decides, and builds.
  - At rest, the cap's corner at each crossing has two edges that leave almost along one ray, and they
    stay within the band of each other along all of the shorter edge.
- **Measured at ε = 10⁻⁹:**
  - At 7 zeros, every cell escalates `VertexOnCurvedFace`.
  - From 15 to 60 000 zeros, `∪` in both orders and `B ∖ A` end `ResultInvalid`, while `A ∩ B` and
    `A ∖ B` build.
  - At 80 000 and 100 000 zeros, everything builds.
- **The two refusals are one reading, not two questions.** Tier 3 decides a tie by its parting's
  sagitta, ½·κ_rel·arm², where κ_rel is the difference in the two curvatures and arm is the shorter
  edge's length.
  - At 15 zeros that reads Zero (4.5·10⁻¹⁶), and tier 3 calls it `HigherOrder`.
  - At 30 000 zeros it reads in band (1.8·10⁻⁹), and tier 3 calls it `InBand`.
  - Same margin, same lever. What differs is only which side of ε it falls on.
- **`HigherOrder`'s sentence is false here.** It says "the two curve alike there". They do not:
  κ_rel = 1. At the only lever tier 3 has, the arm, a Zero sagitta cannot tell "curve alike" apart from
  "the shorter edge is too short to show the parting". Both mean one thing: *the shorter edge lies
  within the zero of the other along its whole length*.
- **The test's verdict rests on a label.**
  - `BooleanError::refusal` gives `ResultInvalid` the standing `Aborts`, whatever it holds. Its own doc
    says why: "its findings mix readings in band and kernel faults. The first ladder that reads one
    splits it by cause."
  - So the row's "kernel fault" is that unsplit label. Nothing certified at construction is
    contradicted: the construction never decided the sliver's width.
- **The test also asks too much.** It wants all six cells alike. But only the three results that keep
  the cap's outer sliver hold anything thinner than the band.
  - `A ∩ B` and `A ∖ B` are certifiable bodies, and the in-band question is moot for them. The kernel
    already has the idea of a moot decision (`Coincidence(…, Moot)`).
  - What "in either operand order" should require is that `A ∪ B` and `B ∪ A` agree, and `A ∩ B` and
    `B ∩ A` agree. They do.

**Ratified text.** `[coincidence]` already allows this layer: "in band refuses with the decision's own
lever …, at the reading or at the result's finished-body gate". Its provenance reads as agent-written
(it arrived through a merge on 2026-11-22). I would keep it; nothing here argues against it. I change no
ratified text.

**The answers, as final states.**

**(1) The gate refuses typed, per result. Recommended (likely).**
- **The finding's standing.** Each `ValidationError` states its own standing, as `[failure.taxonomy]`
  row 2 asks of every refusal type. `ResultInvalid` takes its standing from its findings:
  - it is a fault only if some finding is a definite contradiction;
  - otherwise it is the readings' class.
  - That gives one source of truth, and it does what `ResultInvalid`'s own doc already says the first
    ladder to read it must do.
- **Tier 3's causes.** The cause today called `HigherOrder` is named for what it reads: the two edges
  lie within the zero of each other along the shorter one.
  - Read at a boolean's result, that reading is a Zero the construction did not act on. Merging two
    edges on different carriers that sit within ε of each other is not built, so it is
    `Refusal::Unbuilt` (row 2).
  - `InBand` stays row 1, with the existing lever: the relative curvature's reciprocal, put to the user
    as "move the cap".
  - The 15-zero pose and the 30 000-zero pose then differ only in that row, which is honest: one is a
    Zero, the other is in band.
- **The row.**
  - From the band's edge to `√(2Kε)`: `∪` in both orders and `B ∖ A` refuse typed; `∩` in both orders
    and `A ∖ B` build at their closed forms.
  - Its doc's "all six alike" becomes "alike per operation in either order".
- **What it leaves possible.** The kernel still builds the sliver and then throws it away. That costs
  time, not correctness.
- **Reversible.** Yes.

**(2) The construction refuses all six at the section. Not recommended.**
- How it would work: the join would read the bulge of each section arc between two close crossings,
  ½·κ·(L/2)², against the band, and refuse that one structural act for every operation.
- Pros:
  - it refuses earlier;
  - the row's "all six alike" would stand as written.
- Cons:
  - it refuses `A ∩ B` and `A ∖ B`, valid results that hold nothing in band, on account of a decision
    that is moot for them;
  - it adds a second reading of the same quantity the gate reads.
- **Reversible.** Yes, but it widens what refuses.

**(3) The construction acts on the Zero (collapses the sliver into the line). Not buildable.**
- At `d ≲ √(2ε)` the doctrine's "Zero acts" would collapse the sliver into the line. That leaves an
  edge lying up to ε off B's wall, a tolerant edge, which `[tolerance]` rules out.
- So the Zero refuses Unbuilt, as in (1).

**Load-bearing claims.**
- The tie is between a rim arc and a line, with κ_rel = 1. **Sure** (probed).
- The 15-zero and 30 000-zero refusals are one margin read either side of ε. **Sure** (arithmetic and
  probe).
- `A ∩ B` and `A ∖ B` are certifiable in this range. **Likely**: they pass today's gate, and neither
  holds the sliver.
- Splitting `ResultInvalid` by finding is what its doc already anticipates. **Sure.**

## For the orchestrator

- **Errors in the brief and the row.**
  - "Two rim arcs" and "two circles, not one" are wrong. The edges are a rim arc (`straight false`,
    curvature 1) and the line where the cap plane cuts A's wall (`straight true`, curvature 0). The
    probe printed both, at vertices `9v1`/`11v1`/`15v1`/`17v1` and in both orders.
  - The row's question ("part one order down") misreads `HigherOrder` the same way.
- **Probe.** It instrumented `tied_vertex_errors` behind an environment variable and ran a test that
  builds the one-cap pose at a list of `k`. Results:

  | `k` (zeros of the band) | What happens |
  |---|---|
  | 7 | every cell escalates `VertexOnCurvedFace` (margin 9.9e-9) |
  | 15, 40, 3000 | `HigherOrder` |
  | 30 000, 45 000, 60 000 | `InBand(tied_vertex_parting)`, margin ½·arm² = 1.8e-9 at 30 000 |
  | 80 000, 1e5 | everything builds |

  `A ∩ B` and `A ∖ B` build throughout. I did not commit the probe.
- **Suspected defect, off-question (unsure, not measured; worth a row).** For two edges that share both
  ends, tier 3's tie reading over-reads the sliver's width 4×: ½·κ·(2d)² against the true ½·κ·d².
  - So at `d = 10⁻⁴` (the row's `1.0·√escalate` offset, which builds today) the union keeps a cap
    sliver 5·10⁻⁹ wide. That is inside the band, and the gate finishes it.
  - Whether the embedding question ought to refuse it, because the rim arc lies within the band of A's
    wall all along its interior, is not checked.
  - `a_single_cap_just_past_the_band_builds_as_the_parting_leaves_it` puts the honest edge at
    `√(2·c·Kε)`, `c > 1`, which agrees with the true width.
  - If it is confirmed, the re-pinned row's refusal range runs to `√(2Kε)` rather than to the tie's
    `√(Kε/2)`, and the `1.0·root` cells move from "build" to "refuse".
- **Not measured:**
  - when the row went red (PR 8097 is still the suspect, not bisected);
  - poses after the first failure, and other ε rows (the row stops at its first panic);
  - whether a `ValidationError` standing method exists beyond `ValidationError::Display`'s recourse
    text. I found none: `ResultInvalid` → `Err(Aborts)` in `BooleanError::refusal`
    (`crates/topo/src/boolean/mod.rs`).
- **Sequencing.** Change 1 (`ResultInvalid` standing by finding) is independent of this row and affects
  every gate refusal. It likely needs its own lane and its own sweep of rows that match `ResultInvalid`.
