---
id: plate-ceiling-is-now-the-scaffold-pushforward
kind: issue
title: The link, the filleted bracket and the rounded pad still certify only over boxes a few hundred ε wide, and what bounds them has not been measured since lowest terms
status: open
opened: 2026-09-06
priority: P2
cost: M
---

On the measured documents, a certified box is bounded either by a real
margin or by an identity that the symbolic tier does not prove. The plate
and the annulus are done: the plate certifies up to its real flip, 0.625 of
its study (`m10_10_the_plates_ceiling_is_the_flip`,
`crates/editor-core/tests/m10_10_pins_interval.rs`), and neither stops
below its top scale in `m10_9_pins_interval`'s table.

**Three documents are still bounded in multiples of ε:** the link, the
filleted bracket and the rounded pad. That is ERROR-DESIGN E12's "an
identity the algebra does not yet reach".

What bounds each today is not known. The last named answers (the link and
the bracket by `CertifyRead::MappedSource`, whose squared components
overran the term budget; the pad by `line_span`, and later by `arc_span`)
predate lowest terms (PR 8960), the root substitution (PR 8985), the
fillet's recorded radials (PR 9119) and the read door (PR 8459). At the
nominal every `MappedSource` and `OnSurface` margin of the link and the
bracket is now a theorem (`decide_3_split_rows_interval.rs`).

## What is owed

1. Measure the three ceilings again with the drive
   (`m10_9_evidence_interval::m10_9_ceilings_with_and_without_the_door`)
   at the three ε rows, and name what is over the band at each.
2. Store the new brackets (below), and correct `m10_10_pins_interval`'s
   header, which still gives the plate's old ceiling (0.2631) and three
   ε-relative documents. The same old plate figure stands in
   `crates/geom-core/src/sym.rs`'s module header (its M10-10 table and the
   paragraphs under it), in `crates/geom-core/src/k_stats.rs`'s account of
   that walk, as "the plate certifies 0.24–0.26" in `sym.rs`'s table of
   mechanisms (the row for rule D with A/B per node), and as `plate_s` in `decide_6_read_cost_interval.rs`. The drive
   puts it at 0.625, between 0.625008 and 0.625009 at the default ε (DEMOS,
   2026-12-26).
3. If an identity still bounds one, file that identity by name. If none
   does, close this and the clause in ERROR-DESIGN E12.

**2026-12-24 (tracker clean-up):** Cut to what remains. The staged walk, the reasons a per-identity door could not finish, and M10-10's table are in this file's history.

## Merged from `the-pads-and-the-brackets-stored-ceilings-are-stale`

`m10_9_pins_interval`'s `measured_studies` stores `certifies_at` / `refuses_at` for the pad (3.151e3 / 3.152e3) and the bracket (3.870e2 / 7.624e2) that the drive does not agree with: measured 2026-11, the pad's ceiling was 1.114e3 and the bracket's 6.02e2. No row caught it because the gating rows ask a replay for its refusal, and a replay settles by recourse what a drive refuses. Store the re-measured brackets, and make one gating row drive each study in one leaf: certified at `certifies_at`, not certified at `refuses_at`.

## Read 2026-12-26 (nothing run)

- `m10_9_pins_interval`'s `measured_studies` now names a bound beside each stored end: the link by `CertifyRead::MappedSource` (4.395e2; see the next section), the bracket and the pad both by `profile::Gate::ArcSpan`, in the profile's validation. These are comments and were not checked against a drive.
- If they hold, the bracket and the pad share one bound. That gate is decided in `profile`'s `seg.rs`, on the `ArcSpan::Chord { apex, span_chord }` arm, so a re-measure can start there for both.
- Items 2 and 3 are still owed: the stored ends are unchanged (link 3.029e2 / 4.395e2, bracket 3.870e2 / 7.624e2, pad 3.151e3 / 3.152e3), and `m10_10_pins_interval`'s header still gives 0.2631.
- That header also cites `m10_10_the_plates_ceiling_is_dependency_widening_not_a_flip`, while the file's test is `m10_10_the_plates_ceiling_is_the_flip`.

## The link's stored end is stale (2026-12-26)

The drive certifies the link's study whole at 1e6·ε, the widest tried, at ε 1e-9:
with the shipped rules alone and with the drive's own dials, with the tangent arc's
split read as main reads it and on its decided side (PR 11301). So
`refuses_at: 4.395e2` is no bound, and its comment in `measured_studies` names none
now. Item 1 asks for its ceiling past 1e6·ε, if it has one.
