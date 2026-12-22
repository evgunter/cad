---
id: tier-3s-locality-the-carried-gate-rests-on-is-held-by-prose-and-a-row-that-sees-only-a-refusing-cross-solid-check
kind: issue
title: Tier 3's locality, which a ⊔ gate's carry rests on, is held by prose and one row that sees only a new cross-solid check that refuses
status: open
opened: 2026-12-06
---

Found by both re-reviews of PR 7723 (gather-carries), and filed by that
lane on the slate of the at-rest gate (`AtRestBody::validate_assembled`,
`crates/topo/src/validate.rs`, the `⊔`'s gate this program's rows read).

**The premise.** A `⊔` whose arrivals all came finished carries their
tier 3 instead of deriving it over the graft (`Arrivals::carries`,
`AtRestBody::carried`). That is sound only while every tier-3 check
reads one arrival: one face, edge, vertex, loop or solid, or two faces
across one edge. Read check by check on that PR's head:
- checks 1–6 and 8 read one face or edge;
- 7 reads one solid's sign runs;
- 9 reads one face's rings and its region arm;
- 10 reads one solid's own shells (`shell_winding_errors`);
- 11 reads one vertex;
- 12 reads one edge's two faces (`merge_faces::unmerged_pairs`).

Meetings between arrivals are the census's (`census_and_certify`), which
runs after either arm.

**What holds it today.** Prose: `validate_geometric`'s doc, "Tier 3 is
local", and a comment at the head of `tier3_local_checks_marked`. And
one row, `topo`'s
`a_gather_carries_its_finished_members_verdicts::at_f64_a_carried_gather_is_what_a_finish_derives`.
That row reaches only a new check that reads two solids AND refuses one
of its grafts: five shapes, each with a copy in one place, overlapping,
touching, apart, turned apart and turned over. Every carrying gate skips
such a check, so the row sees it through the derive arm's refusal.

**What nothing holds.** A check that reads two solids and passes on the
row's grafts goes unseen, and so does one that only records a fact
(`Tier3Facts`). A carrying gate never runs either, so a carried body
would lack a fact a derived one holds, and no row goes red.

**What would hold it by construction.** The battery's checks typed to
take one arrival's entities, so a check reading two solids cannot be
written into what the carried arm skips. That means re-typing
`tier3_local_checks_marked`'s readers; not small, and not done there.

**Cheaper guards, in order of cost:**
- a `test-support` cross-check that runs the derive arm beside every
  carry and compares sign certificate and facts. The gather-carries lane
  ran one, uncommitted: over the whole of `topo`'s and `editor-core`'s
  suites, 2,668 carries at `f64`, every one equal to its derivation, and
  24 at the box scalars the same shape where both answer.
  Committed behind a switch a nightly job sets, it would see the passing
  and the fact-only checks over every `⊔` the suites build.
- the matrix row extended with a pair the census decides but that a
  two-solid tier-3 check would also read (two arrivals touching along a
  face).

(gather-carries lane)
