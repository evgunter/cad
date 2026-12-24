---
id: material-jet-readings-take-plus-minus-order
kind: issue
title: tier 3, rim_wedge and contact_verify read the tangent jet in (plus, minus) order, a third order beside the certificate's key order
status: open
opened: 2026-10-06
priority: P3
cost: M
---



## Finding

- **Where**: `crates/topo/src/validate.rs`, tier 3's must-carry and
  material arm (`tangent_jet(s_plus, s_minus, ..)`,
  `folded_lever_arm(s_plus, s_minus, ..)`);
  `crates/topo/src/rim_wedge.rs`
  (`tangent_second_order(s_plus, s_minus, ..)`); and
  `crates/topo/src/boolean/contact_verify.rs`
  (`tangent_jet(s1, s2, ..)` over a declared contact's A and B faces).
- **Raised by**: the review of PR 4189 (`SurfacePair`), 2026-10-06.

PR 4189 put the certificate and every constructor on one order for the
tangent reading: the surface pair's key order. These three readers take
a third order instead, (plus, minus). It is not a mechanical change,
because they feed the jet's **signed** κ_rel to
`material_kappa_rel(jet.kappa_rel, sense_plus)`, so the order there
carries the material side. `contact_verify`'s two surfaces belong to two
different bodies, so no surface pair exists for it at all.

Off exact tangency, κ_rel depends on argument order
(`geom_brep::tangent`'s docs). So tier 3's second-order margin
`|κ_rel|` can, in principle, read a different verdict from the
certificate's at the same station.
`contact_edge_must_carry::the_rule_reads_every_corpus_contact_the_same_in_both_orders_at_interval`
measured no difference on the carving corpus.

Re-read on main 2026-10-26 (tracker sweep): the finding stands, now
through one walk. Tier 3 and `rim_wedge` both hand
`geom_brep::second_order_walk` (`crates/geom-brep/src/dihedral.rs:656`)
the pair as `(s_plus, s_minus)`, at `crates/topo/src/validate.rs:7323`
and `crates/topo/src/rim_wedge.rs:1117`. The walk reads
`tangent_jet(s1, s2, ..)` and `folded_lever_arm(s1, s2, ..)` in that
order, and the material sign is read off `sense_plus`
(`validate.rs:6226`). `contact_verify.rs:612` still reads
`tangent_jet(s1, s2, ..)`, now for the glue door's undeclared tangency
as well (its module doc).

## The question

Should the must-carry margin read the jet in key order, with the
material sign read separately in (plus, minus)? Or is the (plus, minus)
order right, with the certificate taking it from the topology? The
second answer is what the weighed design rejected for the
description, since the description holds no topology.

Moved from `work/carverest/` on 2026-12-24, when CARVEREST merged into LOFTMATCH; id and body unchanged.
