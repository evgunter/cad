## For Ev

**Recommendation (likely).** A verdict is a fact about what it was read over: two surface records and a region. It may be carried anywhere. Every use must show it lies inside the fact, and the fold reads, at the ordinary door, whatever no carried fact covers. This changes one paragraph of DM4 and one sentence of PR 7634. One other answer is defensible (2 below); I lean against it.

**Terms.**
- *Record*: a surface description stored once and worn by faces. A glue leaves two faces on one record, the *kept* one; the faces that change record are *moved*.
- *The pass*: DM4's judgement of each member pair, before the fold. *Step*: the fold joining one member to the *accumulation* (the union so far).
- *Given verdict*: a pass verdict handed to a step, which acts on it and reads nothing.
- *Band*: at ε = 1e-9 a stand-off up to ε is Zero, and one between ε and 10ε is undecided and refuses.

**The premise is right, and understated (sure; read and run).**
- The flow is as described. A step is given "one carrier" for an accumulation face and a member face whenever the face's lineage lists the judged member face (`nary::given_pairs`). It then moves faces onto the kept record with no reading (`ops::OneRecordTokens::of_result`).
- A face that grew is not needed. After a glue, a face of member A wears member C's record. The pass read A's record against B's; the step acts on C's record against B's. No one read that pair.
- DM4's argument rests on "the accumulation's boundary is made of member faces". That is true of area and false of records.
- The same step does read carriers elsewhere (a vertex-on-face read, each pair's extent), so "a step reads nothing of the carriers" is not true of the code either.

**Worked case, run on this branch.** Three slabs in a row with flush tops: C on x ∈ [-1, 0.5], its top tilted 0.5ε per unit; A on [0, 1], level; B on [1, 1 + L], level. C overlaps A; B and C do not meet. The right union exists: the top on A's record, C's corners 0.5ε off.

| order | L = 15 | L = 100 |
|---|---|---|
| A, C, B | builds, right | **panics** (debug build): "a point held on its face's carrier reads Negative" |
| A, B, C | refuses, undecided at 8ε | builds, right |
| B, A, C | refuses, undecided at 8ε | builds, right |
| C, A, B | refuses, undecided at 8ε | refuses `OneRecordUncertified`, which the README names a kernel defect |

- In C, A, B the top wears C's tilted record when B joins. A's verdict against B is acted on, and B's far edge stands 50ε off the record it is moved to.
- **No wrong body came out** in 20 runs. Two checks stand in the way: a vertex-on-face read, and the write gate of the act that moves a face between records. Both are accidents of the plane case, not the design (likely). A curved pair, and a given tangency (which moves nothing, so meets no gate), were not run (unsure).
- What does come out on valid members: a kernel-defect refusal, a panic, and refusals that depend on order and are not monotone in L.

**What this is evidence of.** A verdict has no identity of its own. It is routed by which member faces a face's area came from, and stored as a bare class (`GivenDecision::Rest`, `Continuation`). So nothing can ask "is this the pair that was read, over where it was read?". "A whole-face type with one mint that takes the face" does not fix that alone: the fold would need a second mint.

**The final states.**

1. **A verdict holds what it was read over; a use is checked; the fold reads the misses. (Recommended.)**
   - The one-carrier verdict is one type with private fields: its two records, its region, its relation, its margin. Its one mint is the carrier-pair door. A verdict proven structurally holds everywhere.
   - Whatever keeps one of two faces, merges, lumps, moves a face between records, or holds a point on a carrier takes a *use*: the verdict, checked against the records the faces wear now and the faces that change record. A corner's neighbourhood Zero stays a different type, as planned.
   - The fold has no given mode. A step runs the ordinary glue door, which asks the pass first, by the records its faces wear. A covering verdict is taken unread, so a pair the pass decided is never decided again and a piece is never judged at its own extent. A pair of records the pass never read together, or faces moved past what it read, is read by the step. That verdict is the step's row, spelled by member cells, as DM4 already spells a coincidence among three members.
   - *Makes true:* DESIGN `[coincidence.door]`, "a verdict decided from values moves only the faces it was read over", across steps as well as inside one. *Leaves possible:* a step's own reading depends on fold order, which DM4 already accepts for three-member coincidences.
   - *Consequences:* three flush bricks listed A, B, C build as today with one more row (A's record against C's, which the pass cannot read: their boxes do not meet). The tilted cases refuse with the coincidence's own lever, or keep two faces, where today they reach a kernel defect or a panic. Not measured.
   - *Reversible:* yes. Answer 2 can be built on top of it later.

2. **The pass reads each glued class in member space.** Before the fold, the door closes the pairwise verdicts into classes of member faces, picks each class's kept record (the earliest listed member's), and reads every other face of the class against it.
   - *For:* every decision stays over members; the fold reads nothing; refusals come before the fold.
   - *Against:* it has to predict which faces the fold will move, which depends on what survives and what the merge joins. That is two descriptions of one thing, so each step needs answer 1's check anyway. It reads whole member faces where the fold keeps a piece, the over-refusal you questioned on PR 5737. It replaces the kept rule for the fold.

3. **The fold refuses whatever is not covered, and reads nothing.** Three flush bricks in a row then refuse. Not viable.

4. **Leave the fold exempt.** The whole-face type gets a second mint that takes no face, and `[coincidence.door]` stays false for unions. No.

A plain fold with no pass was weighed at your question on PR 5737 and the n-ary door kept; nothing here reopens it.

**Ratified text I would change.**
- **DM4, "One verdict per carrier pair"** (`crates/editor-core/REFERENCES.md`). Its "decides no pair again" and "the fold mints no carrier-pair verdict of its own" are agent-written (commit `8b6bcfc148`, 2026-10-11), from a designer's third-round addition on PR 4323 that you approved with "sounds good!". They are not your words. `[coincidence.door]`'s sentence is later (2026-11-10, commit `749de8f932`, "per Ev's review"; I did not read that thread). The two conflict: one forbids the fold a reading, the other forbids the move without one. I would keep the later and rewrite the paragraph:
  > **One verdict per carrier pair.** A verdict of the pass is about two members' surface records, over the faces it was read over. A fold step takes it wherever its two faces wear those two records and the faces it moves lie within what was read, and decides that pair no other way, so a piece is never judged at its own extent. A glue leaves one member's face on another member's record, so a step can meet two records the pass never read together, or move faces past what it read. That pair the step reads, at the pair verb's door, over what it moves, and the verdict is that step's row, spelled by member cells.

  The sentence "Every contact the fold meets is between two members … mints no carrier-pair verdict of its own" goes: its premise is false.
- **PR 7634, sentence 2, the middle clause** ("A verdict used over more or less reads the extent it is used over"). Read literally it forbids DM4's own sound case, a Zero read over a whole face and used over a piece of it. I would replace it with:
  > A Zero stands over any part of the extent it was read over, and a definite sign over any extent that holds the one it was read over; a verdict used otherwise reads the extent it is used over.
- **Sentences 1 and 3 stand.** Sentence 3 already says a record whose verdicts are used over different extents holds its region. A given verdict is such a record and today holds neither a region nor a lever.
- `[coincidence.door]` and `[topo.one-record]` stand, and become true of the fold.

**Does the shape recur?**
- *A contact record read as a verdict* (`nary::tool_parts`, from `contact::area_record`): yes (sure; read). The record becomes "one carrier, opposed" on reading only that both faces are planar, and enters the same channel.
- *What a face holds* (`overlap::place`): yes (sure; run). It holds a point on a member face's carrier "by the verdict that put both faces on one carrier", at a point that verdict never reached. This is the panic above.
- *The token that moves faces between records* (`OneRecord::minted`): yes (sure; read). It takes a bare set of faces, and for a given pair nothing was read over them.
- *A given tangency* (the deciding step's margin and line, placed against a later step's faces): the same shape by reading; not run (unsure).
- *The editor's replay, the split's rule at each vertex, the census*: not checked.

**Confidence.** Recommendation: likely. The flow, and the refusals and the panic: sure. No wrong body on planes: likely. Curved pairs and tangencies: unsure. The DM4 provenance: sure for the commit and the fork log; the PR thread itself was not read.

## For the orchestrator

**Framing.** Corrected, not rejected. The statement says the face grew; the sharper fact is that the accumulation face wears another member's record, with or without growth. The unit's point 1 ("a given pair has no verdict of the whole-face type") dissolves once carrying a verdict is distinguished from minting one: the step holds the pass's value and derives a use from it.

**The probe.** A scratch crate outside the checkout, path-dependent on this worktree's `topo` (feature `test-support`) and `geom-core`, built into the target directory the brief assigned, in the foreground, `--offline` with the worktree's `Cargo.lock`. Its path is in the reply that came with this report (`src/main.rs`; run as `gvprobe <L> <slope in ε per unit> <order, C=0 A=1 B=2>`).
- Slabs are `test_support::mapped_cube` through an affine map, finished at `Tol::witness()`, united by `topo::nary_boolean(NaryOp::Union, …)`. Debug profile.
- L = 1 behaves as L = 15 with the undecided read at 1.0ε. Slope 0.05, L = 100, order C, A, B refuses undecided at 5.05ε. Slope 0.005 builds in both orders tried, the top on C's record in C, A, B, corners 0.51ε off.
- A first probe, a staircase of unit bricks each 0.6ε lower than the last, refuses at the step joining the third brick (`Escalated`, `VertexOnFace`, `Spent(Continuation)`, margin 1.2ε) for 3, 4, 6 and 12 bricks.
- The panic is a `debug_assert!` in `held.rs` reached from `nary::lift` → `overlap::overlap_as` → `overlap::place`. A release build would carry on with the false premise; I did not run one.
- Slabs 1000 long panicked inside `finished` in my own fixture; not investigated, and no claim rests on it.

**Errors and gaps in the brief.**
- `merge_faces.rs` and `contact.rs` are under `crates/topo/src/`, not `boolean/`.
- `decided_over`'s extent is the two faces' covers and every moved face (`carrier_pair::glue_extent`), not the two covers alone.
- I traced the entry (`given_verdicts` into `VerifiedGlue::one_carrier`) and the act (`OneRecordTokens`). I did not trace each consumer the statement lists (`fan::meeting`, `tables`, `recl`, `vtxfac`, `shell_witness`).
- I did not read PR threads on GitHub; provenance is from `git log -S` and `docs/DESIGN-FORK-LOG.md` rows 94 and 199.

**For the unit in flight** (`a-whole-face-verdict-is-minted-only-from-the-face`). A type whose only content is "minted from a face" cannot be satisfied by the fold. If this is adopted, the type carries its two records and its region, and the actors take a use. Which region a keep-one or merge verdict needs is itself open: the faces that change record are what is used, while the door reads the ball of both decided faces plus the moved ones (fork log row 199, Ev's `[tolerance.epsilon]` ruling). I left the door's own extent alone and would check coverage against what is moved; with coverage against both decided faces, order A, B, C at L = 100 would turn from a right body into a refusal.

**Needed and not designed here.** A lineage of records (which member's record each accumulation record is; a function, since an act keeps one record whole) beside today's lineage of area. How a subtract's turned members and the rim junction's no-reversed-reading rule read through it. The same rule for a given tangency (records, and the span along its line).

**Defects off the question** (none filed: this lane commits nothing; they belong in `work/oneround/` or `work/borders/`).
1. `bool_vertex_face_side` under `Spent(Continuation)` reads an accumulation vertex against the joining face's carrier far past that face (B's far corner against C's plane, 8ε away at x = 16, where C's face ends at x = 0.5). It refuses three of four orders at L = 15 for a union the fourth builds right.
2. The holdings read's debug panic above (`overlap::place`, `Held::in_band`).
3. `OneRecordUncertified` is reachable on a values case, so `[topo.one-record.act]`'s "a kernel defect" is not true of the fold today.
4. `nary::MemberLineage`'s doc says a superset of lineage "is harmless" because the face "wears the carrier of a member face it lists". It need not.
5. `work/borders/union-pairwise-verdicts-that-disagree-through-lineage-refuse-as-a-kernel-defect.md` asks for "the argument that the merge … forces agreement". There is none; it is this same root and should close with it.

**Text that follows without a decision.** The docs of `GivenDecision`, `given_verdicts`, `Verdicts`, `nary`'s module header and `tool_parts`, and `[topo.one-record.boolean]`'s account of the glue door, re-worded with the code.
