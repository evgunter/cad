# Review: approx-slot (PR 9197)

This is a single FULL review: claims to falsify, plus the style lane. **First read `docs/prompts/reviewer-style-lane.md` in full.**

**The unit.** It closes `work/boxfinish/an-approximating-faces-certificate-sits-on-its-slot-and-is-read-by-its-support.md`; the row's "final state" is the spec. Read that row, then:
- DESIGN `[surfaces]`;
- O2 and O5 in `crates/geom-brep/README.md`, as ratified by `[ev]` PR 9095;
- `docs/DUAL-DESIGN.md` DL3;
- the PR body (`gh api repos/evgunter/cad/pulls/9197 --jq .body`).

The precedent is the edge-and-locus rule (PR 7193: a certificate is read by its support).

- **The change.** `Surface` is geometry in every variant.
  - The approximating face's certificate sits on its face's surface slot (`topo/src/geometry.rs`, `SurfaceSlot`) as `T::Carries<…>`, so it is empty at a dual by type.
  - The slot's cases are private, behind three constructors: certify (a spec and a certifier), carry (a slot under an isometry) and plain (refuses the approximating kind).
  - The finish (`topo::validate`'s approximating-face arm) reads the slot's certificate where the face's support is bit-identical, derives it where a door replaced the surface, and reads each member's in a gather.
  - Gone: `SurfaceImage`, `ApproxSurface::map_scalar`, `OffsetCertificate::rounds`/`carrying_rounds`, and `transform::map_approx`'s constant certifier.
- **The door census** (in the PR body): the offset mint (certify), `copy_out`'s `approx_earned` (certify at the base), `transform::map_approx` (carry), the `⊔` graft and gather (identity carry), `chord_join`'s partner copy (identity carry), `one_record` Across (identity carry), the Euler inserts and the BoolPlanar wall copy (plain; an Approx refused as `EulerOpError::ApproxUncertified`), and `Body::clone`/revert (identity carry; revert restates analytic charts through plain).
- **Deviations disclosed**, eight of them. The load-bearing one is #1: the certificate's support includes its classification (target and band), and the finish reads only at the run's own. Also #2: "plain refuses Approx" is a runtime refusal, not a compile-fail pin, since `Surface` stays one enum.

**Head:** `d766e9574c` on `boxfinish/approx-slot`. Review it against its merge base with `origin/main`. Bare-fields (PR 9108) will be merged in after it lands; that merge is a later delta, not yours.

## Claims to falsify

1. **No certificate is read where its support moved: there is no forged read.**
   - Find any path from a door to the finish where the slot carries a certificate whose surface, frame, target or band differs from the face's at the run, and the finish reads it instead of deriving.
   - Try a carry under a non-identity isometry, a carry of a carry, a revert after a move, a clone then a move, a gather whose members moved differently, and a copy-out of a moved face.
   - The lane's M2 mutant (support compare set true) reds seven rows. Look for a moved support the comparison calls identical: bit patterns of signed zeros, a frame differing only in a derived field, a classification that compares by value where it should by bits.
2. **No certificate is re-derived where the support is identical, and nothing is dropped.** The finish reads exactly where O5 says. M1 reds four rows. Check `Body::clone`, the `⊔` graft and `one_record` carry the slot unchanged, so a read follows.
3. **The three constructors are the only writers.**
   - No public path builds a `SurfaceSlot` case, or an `ApproxSurface` with a certificate, except certify, carry and plain.
   - The lane's second sweep covers `add_slot`, `surfaces.insert`, `SurfaceSlot::`, `FaceSurface::New`, `ChartSurface::New` and `Rechart::new`. Find a writer it could not match: a `Default`, a `Clone` of a body that was then edited, `serde`/persist load, a test-support door reachable from non-test code, a macro.
   - The compile-fail pins: `HeldOffset` at a dual is E0308; `SurfaceSlot` has no `From` (E0277) and no public case (E0599). Are they pinning the right thing?
4. **Plain refuses the approximating kind at every door that uses it.** Every Euler insert, the BoolPlanar wall copy and revert. Find a door that takes plain and can be handed an Approx without the refusal, or a refusal that is swallowed (becomes a panic, or a different error).
5. **The dual carries nothing, by type.** At `Dual64` and `Dual<Interval>` the slot's certificate is empty by `T::Carries`, and no door re-derives or reads one at a dual. Check DL3: the finish at a dual does not read a certificate it does not hold.
6. **Deviation #1 is an improvement, and the classification is compared exactly.** A cap certified at a chosen target through the `_at` instrument must derive, not read, at the run's ε. Check that `classified` is part of what "identical support" means at every read site, and that no reader compares the surface alone.
7. **The deleted things are gone, and nothing re-grew them.** `SurfaceImage`, `ApproxSurface::map_scalar`, `rounds`/`carrying_rounds`, and the constant certifier. Grep for re-spellings under new names. Check that the "recomputed … on EVERY call" comment is gone and the O2 README re-wording says what the code does.
8. **The rows can fail.** Re-run M1, M2 and M3 or sharper ones, and add any you think the lane missed:
   - a carry that drops the isometry;
   - a plain that admits Approx;
   - a gather that reads one member's certificate for all.
   Say which rows red. Rows that only pass when the certify door trusts its certifier (deviation #3) are fine; rows that would pass with the certificate absent are not.
9. **Coupled lanes.** Two-doors (PR 9104, held) meets this diff in `scalar_lift.rs`, `approx.rs`, `copy_out` and several fixtures; the PR body names the hunks. Say whether any meeting hunk is a semantic coupling, not just a text conflict.
10. **Hosted run** 49158629517 at the step level. The slow-set red is `euler::tests::a_fan_mev_rebases…`, filed red on main. Say whether it is main's red and nothing else in the slow set moved.

## Rules

- **Verdict** on the ladder: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- **Findings** are MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION, plus a `## Style` section with sure / likely / unsure.
- **Rubric:** rate 1–5, with one line each, for idiom/structure, test quality and doc/comment honesty.
- **Length:** ≤150 lines.
- **Rows:** a row worth keeping is pushed to `boxfinish/review-approx-slot`, with a doc line saying what it pins and which mutant reds it.
- **Working space:** a private `CARGO_TARGET_DIR` outside the checkout, and a private scratch directory; never the session scratchpad.
- **Long jobs:** launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end a turn with a build, a test or a wait still running.
- **Reporting:** send one line with your time estimate within ten minutes, then ONE report. Both go through the `send_message` tool of the claude-code-remote MCP server, to session_id `session_013QoYWYDafoXFXBkoDoWM5w`. Load the tool with ToolSearch if it is not listed.
- **GitHub** is `gh api` REST only, for reading.
- **Commits:** no Co-Authored-By trailer, no model names, no email addresses or personal identifiers anywhere.
