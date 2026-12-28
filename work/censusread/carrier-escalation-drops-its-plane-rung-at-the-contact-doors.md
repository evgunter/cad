---
id: carrier-escalation-drops-its-plane-rung-at-the-contact-doors
kind: issue
title: contact_verify: ContactRefusal drops the plane rung of an escalation, and calls a stale face key uncertifiable
status: open
opened: 2026-09-30
priority: P4
cost: E
---


(TOPO, the §5 second pass of PR 3506: every door that wraps the plane
ladder's escalation.)

## What

PR 3506 made `CarrierEqError::Escalated` carry the rung that could not
decide (`boolean::PlaneRung`: parallelism, or orientation) and the
orientation rung's decided margin on its zero verdict. The Boolean's
plane-identity sites and the merge route by the rung
(`BooleanError::plane_identity`, `MergeDecision::DeclaredPlanes`): an
orientation refusal ends in its own lever ("turn one of the two faces
so they clearly face the same way or clearly opposite ways", valued),
with no declaration. Two doors drop the rung:

- `boolean::contact_verify`'s Rest ladder
  (`crates/topo/src/boolean/contact_verify.rs`, the `carrier_eq` match
  in the Rest verify) maps `Escalated { diag, .. }` to
  `ContactRefusal::Escalated`, which the census renders as
  `ValidationError::CensusEscalated` ("how two faces of the body lie
  against each other is undecided …"), a coincidence story, on a DECLARED
  contact whose orientation is what could not be read.
- `flush::pair_finding` (`crates/topo/src/flush.rs`, TOPO's ground) maps
  it to its bare `Indeterminate`, which `FlushRefusal::PairInBand`
  renders with "separate the geometry or widen the tolerance" (an
  unvalued loosening) and a `flush detection:` label; editor-core's
  `names::flush` forwards it as `SelectRefusal::PairInBand`.

## Repair shape

Carry the rung (or the routed decision) through `ContactRefusal` and
`FlushRefusal`, and end the orientation rung from
`boolean::plane_eq::PLANE_ORIENTATION` at the reading each door is
(`Reading::AtRest` at the census).

## Parked on the D10 hold (2026-10-08)

Both doors (the Rest verify in `contact_verify.rs`, the flush offer in `flush.rs`) retire with declared pairs. (CONTACT close-out triage; CONTACT's log (`docs/doc-ledger/contact-leaves-the-tracker.md` names the SHA it is read at).)

## Read against E's branch (2026-10-10)

Two halves with different fates. The flush half (`flush.rs::pair_finding`,
reached only from the `find_flush_candidates` declare protocol) is
deleted by F. The Rest-verify half survives: `contact_verify`'s Rest
reading lives on as the census's patch-record confirm. But it sits in
the one contact_verify.rs hunk that both E and B2 rewrite
(`rest_pair_verdict` → `rest_pair_reading`), so it stays parked; at F,
close the flush half and re-state this row as the Rest half alone.
(CONTACTHOLD orchestrator)

## Released by stage 4 F (2026-10-11)

Stage 4 F (`declared-pairs-retire`) retired every boolean declaration: no author can declare a pair, the glue is what the margins decide, and the declare offer, the flush detector and the carried declarations are gone. What this row waited on has fired; re-read it against that tree.

Moved from `work/contacthold/` to `work/censusread/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live. Narrowed to its Rest-verify half (`contact_verify.rs`): the flush detector it also named went with `flush.rs`. Re-banded P3 → P4: what remains is one refusal's wording and lever.

## Merged from `contact-not-certifiable-renders-a-stale-declared-face-as-uncertifiable`

The same file loses a second cause. `boolean/contact_verify.rs` raises `ContactRefusal::NotCertifiable` with "the A-side face does not resolve" (and the B-side twin), and `contact.rs` renders it as a contact that cannot be certified. A stale key is the caller's input, not a configuration beyond the certifier, so it wants a refusal of its own. Both are one change to what `ContactRefusal` carries out of `contact_verify`.
