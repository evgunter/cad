gather-carries, PR 7723: merged head pushed. Head fd79522365 (merge of main f56fb4e1ea is 12746e1947; the code the comparison ran is 86b50730ad, and fd79522365 adds only two slow-set entries). Holding.

WHAT MAIN'S FINISH REWORK MEANT (as in my 12-05 note, one thing changed since)
- Main's ⊔ gate (Assembled, finish_assembled -> validate_assembled) derived tier 3 over the whole graft, then ran the census. My separate gather door answered the same question, so it is gone: gather_finished, disjoint_union, GatherError, gather_as_leaf/gather_finishing, GatherRefusal, the Placed move.
- The carry now lives INSIDE main's gate. Where every arrival came by graft_finished (or by graft_leaf under BOX_SCALAR_LEAVES_ARE_FINISHED), validate_assembled assembles the arrivals' kept sign runs, re-keyed, through SignCertificate::assembled, plus their Tier3Facts (new on main since my base), re-keyed through the graft key bridge, with tie half-edges mapped by edge slot. Main's census, records and Bar are untouched.
- What changed since the note: I first ended wire_assemble in finish_assembled, so the ⊔ was finished at every lane. The comparison caught a head-only red: editor-core msolve14_run_scalar::a_part_instancing_document_is_admitted_to_the_range_search, with the range search refused as FlipUnfounded.
  - Traced: the verdict vectors differ at the product's ⊔ node, inside its census. At Sym<Interval> the census logs chart_region_carrier_tilt; at f64 it does not.
  - On main nothing takes that ⊔'s leaf, so its census is held at f64 and never runs at the box lane. Finishing the ⊔ exposed a lane difference that is main's census's own.
  - Fix: the ⊔ stays its scalar's leaf exactly as on main (wire.rs is main's, and no editor-core src changes). The gate carries wherever main runs it: inside the f64 leaf, and at the box lanes' taker. For that, the box replay now keeps its arrivals' kept verdicts, unread, for its taker (Replay::assembled).
  - Consequence: Replay/Assembled/CompletedAssembled take T: AtRestPolicy instead of T: Real. That broke one generic test impl in sweep's test enclosure, now fixed.
- The DESIGN [one-way.places] rewording is WITHDRAWN: the ⊔ is a leaf as the clause states. No DESIGN change remains.
- The NaN fix is dropped: main's box-region rework already refuses a moved image whose points are no finite number. The NaN row stays and passes.

CONFLICTS (10), each resolution in a line
- topo/validate.rs: main's validate_assembled with a carried arm (Self::carried) where every arrival came finished; the derive arm counts a finish as before; AtRestBody::kept_verdict; the locality text and the constructor doc re-applied.
- topo/session_box.rs: main's (my NaN fix dropped, above).
- topo/lib.rs: main's exports plus BOX_SCALAR_LEAVES_ARE_FINISHED and KeptVerdict.
- editor-core eval/wire.rs: main's, unchanged.
- editor-core wire/distribute.rs: main's, unchanged.
- editor-core product.rs: main's, unchanged.
- tests/product_finishes_once.rs: main's.
- tests/corpus_finish_count.rs: main's history, re-pinned 391 -> 369.
- .config/nextest.toml: main's, plus my two rows that take ≥ 0.25 s alone: box-joint product 0.52 s, matrix 0.31 s (opt-level 1, one thread).
- scripts/gates/bare-rounding-sites.tsv: main's, plus the two row files' oracles.
- Also: a GREEN row I had filed duplicated main's 12-01 row (work/green/main-red-the-unminted-m7-8-cube-is-not-a-finished-body.md), so I withdrew mine.

ROWS
- topo, 8 rows. The matrix and gather-of-gather rows now also compare tier-3 facts carried against derived, key for key and numbers to rounding: carried lengths are the arrival's own-frame ones and differ from a derivation off the moved data in the last bits.
- New topo row: the_gate_carries_only_where_every_arrival_came_finished. A carried ⊔ runs 0 finishes; an of_solids start runs 1.
- editor-core, 7 rows. Two now take the ⊔ through its taker, since the ⊔ is a leaf.
- KeptVerdict has a compile_fail,E0451 forge doctest.

MUTANTS (16 rows: the two files plus msolve14)
- derive: 6 red.
- dropped runs: 13 red.
- dropped facts: 2 red (matrix, gather of gather).
- lane: 1 red (product of sweeps).
- replay drops kept verdicts: 2 red (box-joint product, one vector at every lane).

RE-TAKEN DIFFERENTIAL (main f56fb4e1ea vs 86b50730ad)
- Setup: opt-level 1, default eps, --ignore-default-filter, 2 test threads per tree, run concurrently. Local caps: 600 s for topo and editor-core, 300 s for sweep. Corpus pin set to 0 on both trees, and my editor-core row file copied into the main tree.
- topo + editor-core: main 8,947 run / 33 F / 1 TO; head 8,955 / 29 F / 0 TO. Five rows differ, all on main's side:
  - my 4 editor-core rows, red on main;
  - the cone_pair_search general-pose row, a timeout on main only (load, as last pass).
  - NO HEAD-ONLY RED.
- sweep (--lib --test all, fast set plus slow rows under the 300 s cap): main 4,251 / 30 F / 13 TO; head 4,251 / 30 F / 12 TO. One row differs: cylinder_sphere_frame::a_ball_across_a_cylinder_wall_in_two_loops, a timeout on main only (the P0 family). NO HEAD-ONLY RED.
- Corpus 391 -> 369: 22 documents one finish fewer each, the same documents as last pass; per document in the body.
- 71 rows red on both trees are listed in the body. Only the m7_8 pair (GREEN) and the sweep timeouts (P0) are mapped to rows; the rest are unmapped this pass.

RAN
- The lint job's steps as ci.yml spells them, all ok: work.py lint, dual-review log, slow_set.py --selftest and the other slow/fast-set self-tests, ci-filter self-test, ruff, run-gates.sh plus payload-rung-sweep --check, fmt (with benches), clippy --workspace --exclude viewer --all-targets --all-features with both census checks, doc-gate --workspace-pass.
- Clippy re-run after the Replay bound change: clean.
- topo finish.rs doctests.
- My rows plus product_finishes_once plus corpus_finish_count plus msolve14, at default, 1e-6 and 1e-12: 32/32 green at each.
- The mutants and the differential above.

NOT RUN
- actionlint/shellcheck (no workflow change).
- The nightly's other eps over whole suites.
- demos/tour suite and clippy (booleans.rs bounds Replay<S> by AtRestPolicy already).
- The box-arm-off acceptance (waits on PR 7716).
- Hosted CI, not polled.
- probe.yml was not needed.

STATE
- Main has moved 721 commits since the merge. A dry merge conflicts only in .config/nextest.toml (the slow-set list); I have not merged again.
- PR body rewritten (merge base, conflicts, differential, why the ⊔ stays a leaf). The write path itself appends a "Generated by Claude Code" footer to the body on every PATCH (gh api, raw and JSON both). I could not remove it from here.

Holding.
