---
id: arc-carrier-fillets-register-no-tangency
kind: issue
title: the arc-carrier fillets register no tangency: the circle side's theorem holds, but no node the consumer reads is held where it is decided
status: deferred
opened: 2026-12-10
priority: P3
cost: M
refs: [declared-tangency-needs-the-registered-identity-door]
---

Measured by DECIDE's tangency lane (2026-12-10), read from code, not run:
the line×line fillet registers its incoming tangency
(`register_incoming_tangency`, `crates/profile/src/path.rs`); the
arc-carrier fillets (`Core::fit_arc_fillet`, `ArcFilletTrims::fillet` in
`crates/profile/src/path/arc_fillet.rs`) register none.

- **Line side: nothing to register.** `Leg::tangent_point` (`sugar.rs`)
  spells the foot `t = C − n̂·σr` from the centre `C`, so `C ≡ t + n̂σr`
  already holds by spelling, and `Sym::register_equal` would refuse it
  as cyclic (a `registrations_refused` count, which reds
  `m10_9_no_registrant_lies_on_any_measured_document`).
- **Circle side: the theorem holds, but the consumer's node isn't there.**
  The theorem is `|C − Ca| = R − σ·τ·r`: external when στ = −1,
  internal when +1, and ρ > 0 is decided by `fillet_enclosing_carrier` on
  the crossing branch. The consumer (`seg.rs` `carrier_pair` →
  `Circles2::new`) reads the leg segment's stored radius. That radius is
  minted after the resolution, at each emission site, under different
  spellings (`family.rs` `side_arc`, `resolve_arc_close`), and the
  resolution's `ArcCarrier.radius` is a different node. Since the door
  aliases nodes, the registrant either sits at each emission site
  holding both nodes, or the resolution is handed the leg's radius node.
  That is a data-flow choice with more than one viable answer.

## Deferred under ERROR-DESIGN E6

The no-machinery-for-zero-certificate-content rule, as M10-8 applied it
to this door. No measured document is bounded by a tangency predicate.
- The rounded pad: `arc_span`, then `within_band_constant` and
  `collinear_overlap`.
- Three arc-carrier documents built to look for one (quarter, boss,
  lens; hosted run 48496631342): `carrier_matches_mapped_source` and
  `pcurve_envelope`.

On every document, every count is the same with the door open or shut.
**What would bring it back:** a document whose ceiling is bounded by
`carrier_circles_*` or `carrier_line_circle` at an arc-carrier joint.
The cheap first look is to split the boss's and lens's numeric
tangency decisions into Zero versus definite. The instrument is
`crates/editor-core/tests/decide_tangency_probe.rs` on branch
`decide/declared-tangency-probe-arc` (head a31a3c30a3).
