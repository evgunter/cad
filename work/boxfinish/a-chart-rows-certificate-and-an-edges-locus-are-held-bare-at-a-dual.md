---
id: a-chart-rows-certificate-and-an-edges-locus-are-held-bare-at-a-dual
kind: issue
title: a chart row's certificate and an edge's locus are held bare at a dual, where the edge's own certificate is empty by type
status: dispatched
opened: 2026-12-13
priority: P1
cost: M
branch: boxfinish/bare-fields
---


## The finding

DUAL-DESIGN DL3 says a dual never passes a gate and holds no
certificate made at a dual: each finish copies the base out and the
base earns its own. The type states that for one certificate-kind
field of six.

- `EdgeCurve::certificate` is `T::Carries<Certificate<T>>`
  (`crates/geom-brep/src/certify.rs`), and `Dual`'s `Carries` is
  `Uncertified` (`crates/geom-core/src/dual.rs`): empty at a dual, by
  type.
- `EdgeCurve::locus` is a bare `Option<LocusCertificate<T>>`. It is
  `None` at a dual only by how the dual's constructor is written
  (`EdgeCurve::uncertified` writes `None`).
- `PcurveCache::certificate` is a bare `PcurveCertificate<T>`, and
  `PcurveCache::support` a bare `Option<Arc<RowSupport<T>>>`
  (`crates/geom-brep/src/pcurve_cache.rs`). `PcurveCache::certify` and
  `certify_stated_image` are bounded `T: Decide`, which `Dual<T>`
  implements, so a row certificate CAN be minted at a dual.
- `EdgeCurve::turn` is a bare `Option<CertifiedTurn<T>>`. It is a
  selection (how the edge's interval sits against one period), which a
  dual takes on its value channel (DL5.3); the base decides it again
  at its own mint. It is not a bound. Its name says "certified".
- The approximating surface's `OffsetCertificate` is bare too; where
  it lives is the scalar-crossing fork's question
  (`a-scalar-crossing-has-three-spellings-and-method-syntax-picks-the-one-that-carries`),
  not this row's.

So "no certificate at a dual" is a convention for five fields, and the
copy-out's dropping of a row's certificate is a choice the code makes
where it should be forced.

Found by the two designers weighing the scalar-crossing fork
(2026-12-13), both reading the struct definitions at PR 8523's head;
the field types above are the same on main.

## The final state both designers reached

- A row's `certificate` is `T::Carries<…>`, with its `support` inside
  the same type (the support is what the certificate is read against
  and is never held without it).
- An edge's `locus` is `T::Carries<…>`.
- An edge's `turn` stays, renamed off "Certified", unless no door at a
  dual reads it (a reading of every caller of `EdgeCurve::turn()`
  reached at a dual settles which).

## Measurement owed before the build

Over the dual corpus: how many rows hold a certificate at a dual, and
how many edges hold `Some(turn)` or `Some(locus)` there. It says
whether this closes a live breach of DL3 or a hole nothing walks
through; the type change stands either way.
