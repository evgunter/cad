---
id: a-given-one-carrier-verdict-is-used-over-faces-it-was-not-read-over
kind: issue
title: A one-carrier verdict a fold step is given is restated with no reading and used over accumulation faces the deciding reading did not enclose
status: open
opened: 2026-11-30
---


Found by the unit `a-whole-face-verdict-is-minted-only-from-the-face`. Sent to the orchestrator as a design question on 2026-11-30 before the boolean lane was built; the unit built the least-committing answer and this row holds what is open.

**What the tree does.** `crates/topo/src/boolean/mod.rs`, `GivenDecision::{Rest, Continuation}`: "a one-carrier pair's is its class alone, since a step that glues one carrier reads nothing of the carriers". `given_verdicts` enters the pair in `VerifiedGlue::one_carrier` with no reading, and from there it reaches `GluedPairs::glued_relation` → `fan::meeting` → `Coincident::Glued` → `recl`'s lump, `vtxfac`'s lump, `tables::surviving_copy`, the shell witness and the one-record act, exactly as a pair the glue door decided does. Two sources:

- `GlueVerdict::decision()` (`mod.rs`): the n-ary door's pairwise judgement, built by `GlueVerdict::of_rows` from the deciding operation's coincidence rows, handed to each fold step "on each accumulation face whose lineage holds the judged face" (`boolean/nary.rs`, the fold's docs);
- `nary::tool_parts`: a carried face–face contact record between two solids of a tool (`contact::area_record`) is read as `GivenDecision::Rest`, "No step decides a carrier pair of its own".

**What the unit built.** `SameCarrier` has one reading that mints it (`boolean::carrier_pair::verdict::read`, over the two faces) and one restatement, `SameCarrier::carried(aligned)`, `pub(in crate::boolean)`, called only from `GluedPair::verdict` for a given pair. It is a second way to hold the type, kept to one call site and named for what it is.

**What is open.**

1. *The second constructor.* Viable answers: (a) the deciding operation's token is carried (`GlueVerdict` and `GivenDecision::{Rest, Continuation}` hold it; `tool_parts` then needs a token for a contact record, which carries none: a door read of the tool's two faces there, or a constructor from a record); (b) every fold step re-reads the pair through the face-pair door over the step's own faces (one mint, strictly; it changes the rule that a step decides nothing of the carriers and can newly refuse where the accumulation's faces read in band); (c) as built.
2. *The extent.* The deciding reading enclosed the JUDGED faces (and, for a glue, the faces it moved). A fold step uses the verdict over every accumulation face whose lineage holds a judged face; after a continuation merged that face with a neighbour, it is larger than what the verdict was read over. `crates/geom-core/README.md`, "Float rounding", the consumed extent: "A verdict used over more or less reads the extent it is used over." This reader uses a verdict over more than it was read over, and the page gives it no lever: each merge on the way was itself backed by a one-carrier verdict over what it merged, but Zeros do not add (two faces each in band of a third need not be in band of each other).

Not known wrong on any body; no row turns on it.
