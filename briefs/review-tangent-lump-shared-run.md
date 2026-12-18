# FULL review: PR 9565 (heldrecords/tangent-lump-shared-run), head d659a47150

Follow `docs/prompts/reviewer-style-lane.md` and `briefs/common.md`. The implementer's brief is `briefs/tangent-lump-shared-run.md`. Rows:
- `two-rods-touching-along-a-short-strip-refuse-or-build-by-their-seam-phase` (P1);
- `the-tangent-lump-levers-its-second-order-at-a-bounds-own-reach`.

## The ratified rule

The rule is `[ev]` PR 9384, the three-arm rule, in `crates/topo/README.md` tier 3′. The arm of a face–face touch's second order is the shared run off the locus, `geom_brep::shared_run` (PR 9314):
- **Zero** means the second order is NOT read, and the pair holds on its first order;
- **in the sliver band** means refuse (F6);
- a definite **Arm** means lever there.

## Check

1. **The Zero-run arm: the key question.** Commit 0d0cf79aaa says "a Zero run reads the other carrier at the bound's own reach, holding in band; a pair with no kept locus reads as before". Answer precisely:
   - In the Zero-run case, what does the code read, and what verdicts can it return?
   - If it can only HOLD, or refuse, it is safe, and the departure from the rule's letter is a NOTE.
   - If it can DECIDE a side (Plus or Minus, or a definite outcome that drops or keeps material) from a reading levered at the bound's own reach, that is a MAJOR. Then say whether it needs Ev's ruling, as a departure from 9384.
   - The same questions apply to "a pair with no kept locus reads as before": is the old over-long lever still live there? When is there no kept locus? Build a probe for whichever case looks weakest.
2. **The inner/outer lesson (9314):** every reading that GRANTS a decision must rest on an inner bound. A longer lever reads a sagitta definite sooner, so it is the permissive direction. Find any lever in this diff that can be longer than where both faces are.
3. **Every caller of tangent_lump** (recl.rs ×2, vtxfac.rs): which locus and which faces each passes, and whether each is right.
4. **The pins:**
   - h = 3e-5 at phases (0,0) and (0,π/2) builds;
   - the row's witness (a bound far longer than the other face) reads the sliver escalation, red on the old code. Check that it is.
5. **Evidence:** the PR body's verdict diffs at default ε and at 1e-12 over topo, sweep and editor-core. Check every built→refused, and every refused→built (a refused→built is the gluing direction: check each is a truthful build).
6. **Rows filed** (the pierce-lane residue), and whether the closing sections are honest.
7. **Style**, per reviewer-style-lane.md.

Lead with a verdict: MERGEABLE, or NOT MERGEABLE with MAJORs. A MAJOR needs a probe or a precise argument. Push probes to `heldrecords/review-tangent-lump-shared-run-probes`, not to the PR branch. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message.
