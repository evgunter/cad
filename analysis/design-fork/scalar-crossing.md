# Design fork: moving a record between scalars (the three spellings)

- Row: `work/boxfinish/a-scalar-crossing-has-three-spellings-and-method-syntax-picks-the-one-that-carries.md` (filed by PR 8523's fix pass; P1, M, design).
- Protocol: `01b2fbcb3f4`.
- Drawn 2026-12-13T01:32Z, two `/dev/urandom` bytes: **154, 156**.
  - First byte 154 (not below 86) → two designers.
  - Second byte 156 (even) → Opus is **A**, Fable is **B**.
- Brief: `probe/briefs/designer-scalar-crossing.md` @ `a1a27d7cc0b` on `boxfinish/briefs`, the same for both, the problem only.
- Dispatched concurrently 2026-12-13T01:32Z, the same prompt but for the title's suffix:
  - **A**: `session_013QoYWYkwKLaGGn6doTmXkQ`, configured `claude-opus-5-5`.
  - **B**: `session_013QoYWYFQ4RLe18XdhXeG77`, configured `claude-fable-5-2`.
  - Served models to be read from `get_session` when each reports.

## First reports (recorded before any reconciliation)

- **A**, 2026-12-13T01:39:53Z (7 min after dispatch), `round-1/A.md`. `get_session` at 01:41Z: last served `claude-opus-5-5`; the harness reports no usage figures yet (the session's turn had not closed).
  - Answer: a crossing is two operations, each with one door: the projection to the value channel (a dual to its base; the derive with its lift parameter removed; the value view and the copy-out are both it) and the inclusion of f64 into a lane scalar (sealed by a list of targets, no closure). No door carries a certificate across scalars, by type: the approximating surface's offset certificate becomes `T::Carries` like every other. The inherent `map_scalar` stops being a public door; pointwise rewrites get their own names.
  - One line of argument: "three spellings" mixes direction (forget against include) with carry against re-earn, and the second is not a property of a crossing at all (the carrying doors are same-scalar isometries).
  - Confidence: likely. Rejected the framing: yes (two distinctions, not three names). Ratified text: none changed; DL3's "the one scalar map" kept and sharpened.
- **B**, 2026-12-13T01:40:35Z (8 min after dispatch), `round-1/B.md`. Served model and figures to be read at the round's end.
  - Answer: one crossing, never carrying a certificate: one walk (the derived `MapScalar`) over the closed list of sealed lifts, the value view and the inherent enum doors becoming that walk; the offset certificate moves off `Surface::Approx` onto the body's surface slot, so no crossing type holds a certificate and `SurfaceImage` goes; the closure-taking maps on `UnitVec3`, `RigidMotion` and `Frame` go, and a pair of scalars with no sentence is excluded by the bound.
  - One line of argument: the walk (apply a map to every number) is conflated with the map (which one, and what it preserves), and `Surface` means two things (seven variants are geometry, `Approx` is a record).
  - Confidence: likely. Rejected the framing: yes (one walk and one disagreement, plus two things that are not crossings). Ratified text: yes, OFFSET-DESIGN's representation of an approximating surface; and the `RigidMotion` crossing text's run-time arm against `[unrepresentable]`.
- **Agreement on the final state: partial.** Both: no certificate crosses a scalar; the same-scalar carries are not crossings; the closure-taking doors go; the value view and the inherent enum doors are one function. They differ on (1) one walk over a sealed list of lifts (B) against two doors, a projection with no lift parameter and a sealed inclusion (A, which names B's shape as its alternative and rejects it); (2) where the offset certificate lives: typed `T::Carries` on the surface (A, no ratified change) against on the body's surface slot (B, changing OFFSET-DESIGN). They also state one fact differently: whether an edge's certificate field exists at a dual.

## Round 2

- Dispatched 2026-12-13T01:42Z to both, the same message but for which file is "yours": `probe/briefs/fork-crossing/round-2.md` @ `f9275fd253f` on `boxfinish/briefs`, with both first reports beside it (labels only). Asked: what moved; the sentence per (record, pair) each shape admits; who holds and who reads the offset certificate under each state; the edge-certificate fact settled against the tree; an agreed state or a split Ev can rule on.
- Replies: **A** 2026-12-13T01:43:59Z, **B** 01:44:55Z (`round-2/A.md`, `round-2/B.md`). Both moved, and the positions crossed:
  - **A moved to B on the offset certificate**: not inside `Surface` (sure). It adds a third state it leans to: nothing stored (the certifying door returns the certificate as its finding and a finish derives it again), with the slot as where it goes the day a finish reads it.
  - **B moved to A on the doors**: two operations with one door each, the map fixed by the door's type. Its own shape could not exclude a (record, lift) pair by the bound, since the trait takes any lift.
  - **Not moved**: A on a constant embedding into a dual (no door; DL5.2), B admits it through the inclusion's target list. A has the proof types derive the projection; B keeps their private view. B's table still sets the slot against "on the surface, typed `T::Carries`", which A no longer holds.
  - **The fact, settled by both against PR 8523's head**: an edge's `certificate` is `T::Carries` (`Uncertified` at a dual); its `turn` and `locus`, a row's `certificate` and `support`, and the offset certificate are bare. Each first report was partly wrong.
  - Readers of a stored `OffsetCertificate` through a surface, by both readings: `topo::transform::map_approx` (a same-scalar carry) and `topo::copy_out` (reads `rounds` only, off the dual source); nothing reads a bound.
  - Neither recommendation waits on a build.

## Round 3

- Dispatched 2026-12-13T01:52Z to both (an earlier version of this line said 01:58Z, a guess; the machine clock read 01:53 just after), the same message but for which file is "yours": `probe/briefs/fork-crossing/round-3.md` @ `fcd364be6e5` on `boxfinish/briefs`, with both second reports beside it. Asked: agreement or not on four points (slot against nowhere; a constant embedding into a dual; the proof types under the projection; the other bare fields), the holders of a bare `&Surface` that rely on "approximating implies certified", and which decisions are left for Ev.
- Replies: **A** 2026-12-13T01:54:35Z, **B** 01:55:14Z (`round-3/A.md`, `round-3/B.md`). Each says the two now agree, and they have swapped sides again on two points:
  - **The offset certificate**: A moved to the slot (the gather-finish row's agreed state reads every certificate a member carries, which gives the stored copy a reader; `[one-way.places]`). B moved to stored nowhere (`topo::validate` recomputes the bound on every call and does not read the stored copy; `[surfaces]` "never trusted from storage"; no holder of a bare surface relies on certification).
  - **The proof types**: A moved to "working state, derive nothing, keep the private view"; B moved to "they derive the projection and the hand-written views go".
  - **Agreed now**: no door embeds `f64` geometry into a dual (DL5.2; import's two sites are at `Interval`, a skin's path is built at `T`); a row's certificate with its support and an edge's locus become empty at a dual by type; an edge's `turn` is a selection and stays, renamed (A: unless no door at a dual reads it).
  - Both read the holders of a bare `&Surface`: none relies on "approximating implies certified" (a filtered search, not compiled).

## Round 4

- Dispatched 2026-12-13T02:00Z to both, the same message but for which file is "yours": `probe/briefs/fork-crossing/round-4.md` @ `da0fe5848e2` on `boxfinish/briefs`, with both third reports beside it. The orchestrator's reading put to both: beneath "slot or nowhere" is whether an approximating face's bound is a certificate in `[one-way.places]`' sense or the one bound the finish derives on every call (`[surfaces]`, O5), two ratified sentences that answer differently. Asked: the provenance of both, O5 against `validate`'s comment, the two final states whole, and a recommendation or a plain split. On the proof types, one fact supplied (the review's pin was written against the trait that took any lift) and one answer asked of each. Told not to move because the position is the other's.
- Replies: **A** 2026-12-13T02:00:48Z, **B** 02:01:18Z (`round-4/A.md`, `round-4/B.md`). **Both at the slot, and both at "the proof types derive the projection": agreed on every point.**
  - What moved B (from "nowhere"): the provenance. PR 7182 (2026-11-20, an `[ev]` PR; Ev: "if just saved in memory, yes certainly we can trust our own caches") rewrote OFFSET-DESIGN O5 in commit `308ad0814b5` to "the validator reads a certificate by its support, per face as per edge". DESIGN `[surfaces]`' "never trusted from storage" and `topo::validate`'s "recomputed on EVERY call" are what that redesign left behind (the unit that built it, PR 7193, covered edges and loci). B says the reason is Ev's ruling, not A's position.
  - What moved A (back to "derive the projection"): the fact supplied (the review's pin was against the trait that took any lift), not B's position.
  - B found a defect for the implementing unit: O5 as ratified reads an approximating face's certificate by its support; `validate` derives it on every call.
- A last question to both, 02:04Z, the same words: what the slot's type promises in place of O2's "an uncertified approximating surface is unrepresentable", and which doors put an approximating surface on a slot.
- Replies to the last question: **A** and **B** within two minutes (`round-5/A.md`, `round-5/B.md`). Both: the slot takes over O2's promise by privacy, with three private cases (pending; a surface of any other kind; an approximating surface with `T::Carries<OffsetCertificate>`) and constructors that certify, carry, or refuse the approximating kind. They differed on one thing: A had `Described`'s payload a surface type with no approximating variant (splitting `Surface` into seven exact kinds plus the approximating one); B kept the closed eight-kind enum with a refusing constructor. Each was sent the other's reply (02:05Z); A withdrew the split (it costs every reader of a surface a second enum, and the private slot gives the same promise), B held. **Agreed: the closed enum and the private three-case slot.** The PR body's closing paragraph states it.

## To Ev

- `[ev]` PR **9095**, opened 2026-12-13T02:06Z: "[ev] An approximating surface's certificate sits on the body's face record, not in the surface". One decision (the ratified wording of DESIGN `[surfaces]` and the at-rest validity row; O2's sentence changes with the implementing unit). Both round-4 `For Ev` sections verbatim, labels only. Row half committed on the PR's branch at `334cfec0feb` (two-designers table).
- The rest of the agreed state is not Ev's (no ratified text changes): the two doors, no certificate over a scalar, the closure doors going, no embedding into a dual, the bare fields becoming `T::Carries`, the proof types deriving the projection. Rows: `a-scalar-crossing-has-three-spellings…` (on the map's branch; updated when PR 8523 lands), `a-chart-rows-certificate-and-an-edges-locus-are-held-bare-at-a-dual` (P1 M, open), `an-approximating-faces-certificate-sits-on-its-slot-and-is-read-by-its-support` (P1 H, parked on 9095).

## The designers, as the harness reports them (read 2026-12-13T02:08Z, both idle, after their last reply)

| label | session | served model | output | cache read | cache write | input | cost USD |
|---|---|---|---|---|---|---|---|
| A | `session_013QoYWYkwKLaGGn6doTmXkQ` | `claude-opus-5-5` (Opus 5.5) | 79,143 | 17,910,217 | 238,319 | 1,779 | 7.08 |
| B | `session_013QoYWYFQ4RLe18XdhXeG77` | `claude-fable-5-2` (Fable 5.2) | 80,680 | 15,301,477 | 231,997 | 2,295 | 10.02 |

Both created 2026-12-13T01:32Z; last turns ended 02:05Z (A) and 02:06Z (B). First-report figures were not read separately (the first reports arrived within the same turn window); missing, not zero.
