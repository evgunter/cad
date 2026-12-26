---
id: a-census-edge-face-pair-leaves-its-attempts-under-each-sign-of-an-undecided-residual-on-the-record
kind: issue
title: The census's edge-face pair leaves the attempts it makes under each sign of an undecided residual on the node's record, at plain Interval
status: closed
opened: 2026-12-13
priority: P1
cost: M
branch: boxfinish/the-census-leaves-an-undecided-height-on-the-record-of-a-pair-that-holds-nothing
parent: the-census-leaves-an-undecided-height-on-the-record-of-a-pair-that-holds-nothing
closed: 2026-12-24
pr: 10922
---


Found by BOXFINISH's gather-taker-census lane (`boxfinish/gather-taker-census`), by running; it is not that unit's.

**The document.** A `⊔` of a union of two blocks, one copy turned about `z` by a driven angle at x = 3 cm and one at rest at x = −3 cm, taken by `Union{[gather]}`. Evaluated at plain `Interval` over `theta ∈ ±0.01` rad (no symbolic tier).

**What happens.** The census over the gather (`census::pair_edge_face`) reads an end's residual (`pm_census_ef_residual`) that `f64` decides `Zero`, and that `Sym<Interval>` also decides `Zero` (the expression is identically zero). Plain `Interval` leaves it undecided. `read_undecided` / `EfPair::on_signs` then read the pair under each sign the residual could take. Each attempt's decisions land on the node's record: `pm_census_ef_pierce_lever` (`Choice`) and `bool_contact_vertex` (`Choice`).
- At ±0.01, the union's record at plain `Interval` holds 80 `pm_census_ef_pierce_lever` and 60 `bool_contact_vertex` entries. The witness holds none.
- On main `35c989ba91` (with the census's double run there) the record was 685 entries against the witness's 293. With the double run gone (`boxfinish/gather-taker-census`) it is 343 against 293. The 50 extra are these attempts.

**Why it is a defect.** E6 (`docs/ERROR-DESIGN.md`): "a reader that tries sufficient readings in turn owns its attempts: an attempt, abandoned or answering, leaves no step and no escalation on the node, and the reader records its answer once."

**Why no drive sees it today.** A drive's leaves run at `Sym<Interval>`, which decides the residual. A plain-`Interval` drive, or a residual the symbolic tier cannot decide, would part there.

**Owed.** The reader records its answer once (the sign it settled on, or the reading under every sign agreeing), and the attempts stay off the record. A row: the document above at plain `Interval` holding the witness's census entries.

- 2026-12-24 — P2, cost M, where it had no band: it breaks a rule of `docs/ERROR-DESIGN.md` (E6) on the record that error propagation reads. No drive meets it today.

- 2026-12-24 — Closed by the parent unit: the attempts under each sign are
  one question of the reader door (`pair_under_signs`,
  `crates/topo/src/census.rs`). The document above was not run again; the
  rows are pairs and a driven document of another pose.
