---
id: an-edge-whose-certificate-names-neither-record-of-its-class-refuses-it
kind: issue
title: A spline class refuses where an edge's certificate names neither the kept record nor its face's, and the face has no pcurve for it
status: closed
opened: 2026-12-24
closed: 2026-12-28
priority: P1
cost: M
---


`one_record::spline_cells_hold` (`crates/topo/src/one_record.rs`) reads how
far an edge of a moved face is from the kept spline record. It takes that
from the edge's certificate, which names the kept record or the face's own,
or else from the pcurve stored for the edge on the face. An edge with none
of these reads nothing (`ClassUnread::EdgeUnread`), and the class refuses.

What happens is a refusal, and never a wrong body. The row
`an_edge_that_names_the_kept_record_is_read_by_its_certificate` holds it as
its fourth case.

## When it can happen

A class of three records or more: an edge between the faces of two records
that are given up is certified on one of them, and the other's face has to
have a pcurve for it.

No operation was seen to reach it. A union in steps leaves two records in
each class, since each step's merge leaves one record behind. The normal body
to ask is a loft cut twice and joined again. On 2026-12-24 that stopped
earlier, at the interior-loop guard (`CurvedPairUnsupported`), both in steps
and as one n-ary union, so its class was not read.

## Done when

A loft cut twice unites, in steps and as one n-ary union, and either no class
refuses here or this one is read. The certificate on one record given up,
plus that record's distance from the kept one, bounds such an edge.

## Closed (`sectarms/a-cut-loft-unites-again`)

Read as *Done when* says. An n-ary union of a loft cut twice reaches it where
its ends are united before the middle. The third record is held against the
kept one directly, by the bound over both whole surfaces that a moved face is
held by, and the edge's certificate on it is added. The rows
`an_edge_that_names_a_third_record_is_read_through_it` and
`a_key_equal_to_the_kept_ones_in_another_body_names_nothing`
(`crates/topo/src/one_record_rows.rs`) hold both sides.
