# Review brief — the edge join's iso reading holds only the class gates' Zero (PR 9136)

**PR** 9136, branch `scalar/iso-reading-class-zero`, base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c`; the FROZEN HEAD is named in your prompt.
**Row** `work/scalar/the-edge-joins-iso-reading-records-the-incidence-reads-measured-margin.md`.
**Implementer brief** `briefs/iso-reading-class-zero.md` on branch `scalar/briefs` (`git show origin/scalar/briefs:briefs/iso-reading-class-zero.md`).
**Ratified text** `crates/geom-core/README.md` DL5.3: "What a certificate measured is read only by certification: a construction or a decision that needs an allowance from a check takes the bound the check decides against (the band), never the number it measured." Ev's ruling on `[ev]` PR 8100 names this site as a break (the `topo` README's maximal-edges paragraph cites it).
**Tier** SINGLE, FULL (claims and style).

## Claims to falsify

1. **No decision moves; only what a row records moves.** Nothing branches on `ClassZero::margin`'s value, or on whether a join hands back a `ClassZero` at all. The join's verdicts, the boolean's topology and every body built are bit-identical before and after; what changes is the set of `CarrierJoin` coincidence rows and their margins. Test this on real bodies: run the boolean rows that join iso edges (sphere parallels, cylinder rims and rulings, cone rims, torus parallels and meridians) at base and head, and compare the bodies, not only the rows.
2. **A class gate's Zero claims no more than the gate decided.** `Discharge::of(margin)` (`topo/src/coincidence.rs`) stamps `Proven` where the margin is `proven()`. Where the class gate decided Zero symbolically, the row now reads `Proven` where it used to read `Numeric` (the incidence margin). That is honest only if the gate's proof covers what the row asserts: that the two edges lie on one carrier. Read what a `CarrierJoin` row asserts to its readers (`editor-core` `coincide`, `prove`'s `MarginIdentity` rung, the `unproven-coincidence` lint) and say whether a `Proven` from the class gate overclaims. Measure on one body which lint or `prove` verdicts move between base and head.
3. **No reading stands on a Positive gate alone except the cylinder's cross-section.** The PR says every iso family has a class gate deciding Zero except the cylinder's `v` family, which `pcurve_chart_radial_moving` reads as Positive. Check every arm of `derive_class_zero` (plane, cylinder, cone, sphere, torus) and every family each arm returns. A second family with no Zero gate means a second kind of join that now records no row, which the PR does not list.
4. **A join that records no row loses nothing a reader needed.** Where neither reading decided a Zero, the join hands back no `ClassZero` and the boolean records no `CarrierJoin` row. Check that no reader needed that row:
   - census or recourse counts, `pncad-py` tags, an editor history, a golden;
   - anything that pairs one row per join, or reads the absence of a row as "not joined".
5. **The incidence margin was dead everywhere.** `Incident` became `Incident(())` and `Incidence::On` lost its payload. Check for any other reader: certification's own checks, a `Debug` or `Display` a test pins, demos, `tools/`, `pncad-py`, benches, doc tests, and the excluded workspace roots (`benches`, `demos/*`, `tools/*`). These roots are outside the main workspace's clippy, and the PR did not run demo clippies.
6. **"Worst of the readings' class Zeros" is the right combination.** In `edge_join.rs` the two readings' Zeros combine as an `Option` maximum. Where one reading decided Zero and the other decided nothing, the combination records the one. Say whether that is the same quantity a one-sided read would record, or whether the join should record nothing unless both decided.
7. **The rows pin the change.** Mutate the head so that `derive_class_zero` notes the incidence margin again in one arm (sphere). Check whether `class_zero_rows`'s parallels test goes red. Then mutate the cross-section case to hand back a Zero, and check whether `a_cross_section_joins_and_hands_back_no_zero` goes red. Also check whether the `Interval` arm of the new test reads anything the `f64` arm does not.

## Context the PR does not carry

- Unit lanes running now: `scalar/edge-door-folds-into-the-bridge` and BOXFINISH's open PR 9108, both in `pcurve_cache.rs`. A conflict with them is not a finding of this review. A shared hunk that changes meaning is one.
