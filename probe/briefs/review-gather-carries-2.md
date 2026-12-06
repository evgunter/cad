# Re-review of PR 7723 (gather-carries) in its new shape

You reviewed this unit on 2026-11-28 and found, with
the other reviewer, one MAJOR: `FinishedBody::gathered` finished any
body it was handed. Since then two things happened, and what you
reviewed is mostly gone:

- the fix pass closed the MAJOR by construction (thirteen items);
- `main` gave a `⊔` a gate of its own (EMBED's `topo::Assembled`,
  `finish_assembled`, `validate_assembled`), which derived tier 3 over
  the whole graft and then ran the census. The unit's separate gather
  door answered the same question, so it was DELETED
  (`gather_finished`, `disjoint_union`, `GatherError`,
  `gather_as_leaf`/`gather_finishing`, `GatherRefusal`, the `Placed`
  move), and the carry now lives INSIDE main's gate.

This is a review of the unit as it now stands, at the FROZEN head
`fd79522365cc8c178eead9593ffb8ec1ed78fd9e` of `boxfinish/gather-carries`
(the code is `86b50730ad`; the head adds two slow-set entries). The
branch will gain a merge of main while you read (one conflict, in
`.config/nextest.toml`): review the frozen head and nothing after it.
Fetch deep enough for `merge-base` (`git fetch --unshallow origin` or
`--deepen=2000`); the unit's diff is the frozen head against its last
merge of main, `12746e1947`'s second parent `f56fb4e1ea`.

Everything in `review-gather-carries.md` (beside this file) still
binds: "Read first, in full", "How to work" and "The report", with the
same private target and scratch rules, your SAME review branch (cut a
new commit series on it from the frozen head), no trailer, and no
reading of the other reviewer's branch or report. The PR body was
rewritten for a reader who never saw the separate door; it is the
author's account and a hypothesis.

## What the change is now

`validate_assembled` (topo) decides per `⊔`, from its arrivals, whether
to CARRY or DERIVE. Where every arrival came by `graft_finished` (or by
`graft_leaf` under `BOX_SCALAR_LEAVES_ARE_FINISHED`), it assembles the
arrivals' kept sign runs, re-keyed, through `SignCertificate::assembled`,
and their `Tier3Facts`, re-keyed through the graft key bridge with tie
half-edges mapped by edge slot; otherwise it derives as main does.
Main's census, records and `Bar` are said to be untouched. The `⊔`
stays its scalar's leaf as on main; a box replay keeps its arrivals'
kept verdicts, unread, for its taker (`Replay::assembled`), so
`Replay`/`Assembled`/`CompletedAssembled` now take `T: AtRestPolicy`.

## Claims to falsify (FULL review: correctness, then style)

1. **Carry or derive is decided in one place, from the arrivals, and
   the carried arm runs only where every arrival came finished.** Find
   a `⊔` that carries with an arrival that was never finished at this
   scalar, or a second place that answers the same question.
2. **Carried equals derived.** At `f64`, for every `⊔` the suites
   build, the carried sign certificates and `Tier3Facts` are what the
   derive arm produces, key for key. The author says carried lengths
   are the arrival's own-frame ones and differ from a derivation off
   the moved data "in the last bits": find a reader of those numbers
   whose answer could differ between the two, or show there is none.
   At the box scalars the carry may certify where the derive refuses;
   find a `⊔` where both answer and disagree.
3. **Tier 3 is local, or the carry is unsound.** Name any tier-3 check
   (or anything main's derive arm ran on the graft) that reads two
   arrivals or the body as a whole and that the carried arm no longer
   asks. Between-arrival meetings are decided by the census and
   nothing else: is the census run wherever it was?
4. **The re-keying is right.** A turned member, a mirrored-looking
   placement, a member carried twice, a member with a cavity, a
   multi-solid member, a gather of gathers: construct one where the
   re-keyed runs or facts land on the wrong face, edge or half-edge,
   or where "all but the first arrival's runs dropped" yields a body.
5. **The forge is closed by construction.** No door, public or
   crate-visible, finishes a body it did not graft from what it was
   handed; a `KeptVerdict` cannot be supplied from outside (the
   `compile_fail,E0451` doctest); no input-reachable `unreachable!`,
   no silent zip. Your 11-28 forge probes: do they still compile?
6. **Main's gate is otherwise untouched**, and the gate is EMBED's
   ground: say what in `topo/validate.rs`, `lib.rs` and
   `session_box.rs` changed beyond the carried arm, and whether each
   change is sound and in its home. `editor-core`'s `eval/wire.rs`,
   `wire/distribute.rs` and `product.rs` are said to be main's,
   unchanged.
7. **The `⊔` stays a leaf, and the replay's kept verdicts are unread
   until its taker.** The author first finished the `⊔` at every lane
   and a row went red (`msolve14_run_scalar::a_part_instancing_
   document_is_admitted_to_the_range_search`, `FlipUnfounded`): at
   `Sym<Interval>` the product's census logs `chart_region_carrier_tilt`
   where `f64` does not. The author calls that main's census's own
   lane difference. Is it, and is the fix (stay a leaf) the right one
   or does it hide a parting this unit should not ship beside? Does
   every lane log the same at the `⊔` on this head?
8. **The bound change** (`T: Real` to `T: AtRestPolicy` on `Replay`,
   `Assembled`, `CompletedAssembled`): a signature is a claim; one
   sentence per scalar it admits and excludes, and whether any caller
   lost a scalar it had.
9. **Nothing certifies now that should refuse.** `corpus_finish_count`
   391 to 369, "22 documents one finish fewer each". Check the list
   against a run; take your own differential of the frozen head
   against `f56fb4e1ea` over `topo` and `editor-core` (the author
   reports no head-only red) and look for a document that refused or
   escalated on main and passes here.
10. **The rows can fail.** Sixteen rows and five mutants (derive
    forced; dropped runs; dropped facts; one lane only; the replay
    drops kept verdicts). Re-run at least three mutants.
11. **Docs.** The DESIGN `[one-way.places]` re-wording was withdrawn.
    Which sentences of DESIGN, `crates/topo/README.md`,
    `crates/editor-core/README.md` or doc comments are now false in a
    fact this change moved, and does any sentence in the diff change
    what a ratified clause DECIDES?
12. **Shared ground and filed rows.** `work/boxfinish/a-documents-
    registrations-do-not-reach-its-products-gather.md` sits on this
    ground: say what this head does to it. The author withdrew a GREEN
    row as a duplicate of `work/green/main-red-the-unminted-m7-8-cube-
    is-not-a-finished-body.md`: right?

Verdict on the dual-review ladder, MAJOR / MINOR / NOTE with each
MAJOR marked DEMONSTRATED or BY-INSPECTION, the rubric, and the
`## Style` section, as the first brief's "The report" says.
