# Designer report: what a file's solids are to each other

## Recommendation (sure on the rule, likely on the means)

**A file with several solids is the text of an assemble (`⊔`) of them, and its import is that `⊔` and nothing else.**
The file states its solids side by side and states nothing about how they meet, which is exactly what `⊔` means
(`[operations.operators]`: "keeps the pieces separate: records a touch, and reports an overlap as an interference
finding"). So the at-rest census is the import's door as it is every `⊔`'s (`[assertions]`): a touch is recorded and
is an `unproven-coincidence` finding, an overlap is an interference finding, a pair it has no lane for or reads in the
band is a could-not-look finding, **and none of them refuses**. What refuses is what is wrong with one solid taken
alone. The findings ride beside the body as a native `⊔`'s do, and are quieted the way a native `⊔`'s are.

The reason, in one line: `[tolerance.boundary]` promises both that import admits only states a native construction
reaches and that a finished body's file imports. A `⊔` with findings is a finished native body, so the present refusal
breaks the second promise and buys nothing for the first.

## Premise check

- The statement is right about what happens. `gate3` in `crates/step-import/src/lib.rs` calls the native door
  (`topo::finish_assembled(Assembled::of_solids(..))`, each solid an arrival), whose contract is "Nothing the census
  finds refuses", and then `gate3_findings` turns the returned `findings` into `StepImportError::TierInvalid`. (sure,
  read in source; nothing run)
- **What the issue is evidence of: nothing says which operator a multi-solid file is.** The importer reads it two ways
  at once: as a `⊔` (the census searches and records between solids, which `[topology.census]` allows only "between
  the operands of a `⊔`") and as one op's result (any finding is "that op's defect" and refuses). The file is not an
  op of ours and carries no lineage that could state a meeting, so the second reading has no meaning: there is no op
  whose defect it is. The question "which findings should refuse" is the symptom; the answer is to name the operator,
  after which no per-finding rule is left to write.
- **The refusal is import's own opinion of validity**, which the module says it must not have (`gate`'s doc: "If this
  function ever grows a condition, the gate has grown an opinion"; `gate3_findings` is that condition, and it also
  runs the flush-pair door by hand beside the census).
- **Correction to the table's implication.** Removing the refusal makes the rod-cut-by-rod and rod-on-block files
  *import*, but not with their touches *recorded*: `topo::record_at_rest` records nothing between two solids it cannot
  clear ("every touch stays a finding"). Those bodies come back with could-not-look findings and without those records
  until the census has the lane. That is census reach, a separate *Not yet*, and not the door's policy. (likely: read
  from `record_at_rest`'s docs and the rod row's refusal text, not run)

## Ratified text

- `[assertions]`, "nothing it finds refuses" and could-not-look as a finding: Ev's ruling in Ev's channel (PR 4320,
  "looks good!"), which retired the native at-rest gate. Import's twin of that gate was not retired with it. I found
  no ruling that asks import to differ: PRs 9881, 10783, 11360 and 4320 do not, and 10783's body restates that an
  overlap at a `⊔` is reported by checks and "the body carries nothing about it" (PR 7068). The checkout is shallow,
  so `git log -S` could not date the sentence "two solids that overlap, refuse" in the module docs; `tier_gate.rs`
  attributes the aggregate gate to milestone work (M9-2), not to Ev. (likely)
- `[import]` step 4 already says an imported assembly's touches are `unproven-coincidence` findings quieted by
  assertion. It is silent on an overlap and on a pair not looked at. **Change it** to state the rule (text below).
  This fills a gap; it changes no decision Ev made.
- `[tolerance.boundary]`'s converse ("imports ... to a body within ε of it") does not say what becomes of contact
  records. **Clarify it** (below).
- `[import]`: "No question between two parts reads [ε_in]: their contacts are decided at ε." Kept. Say its consequence
  in the PR: a foreign assembly whose seats miss by more than K·ε comes in apart, or with a thin interference finding.

## The recommended final state (A)

**What the result is.** One finished body (`topo::AtRestBody`) with one solid per file solid, the same value
`⊔(s₁,…,sₙ)` gives natively, holding a contact record for each touch the census decided. Beside it, the `⊔`'s whole
answer: the rows the records cite and the findings. Today's means: the import returns what `finish_assembled` returns
(`topo::Censused`) unopened, instead of two of its three fields, so no finding can be dropped by the type;
`gate3_findings` and the hand-run flush door go, and flush pairs are found where a native `⊔`'s are.

**What a person or a program is told.**
- At the kernel seat and in Python (`import_step`): the findings, each naming the file's entities through
  `CellOrigins` and `PlacedInstance`. Python today discards even the touches (`coincidences: _` in
  `crates/pncad-py/src/py/value.rs`); it should hand over both lists.
- In a document (`[import.document]`): the `Import` node *is* the `⊔` whose census decided them, so by `[assertions]`
  each finding "is reported once there". `run_checks` says a contact under the `unproven-coincidence` lint, and an
  overlap or could-not-look under `AtRest`, exactly as for `Node::Assemble` (`editor-core` `checks.rs`,
  `CarriedFindings`). The viewer keeps the body and badges it. Someone who wants a gate runs `enforce_checks` at
  `Error`, which is PR 4320's answer for native work.
- No "strict" import option: the list is the answer, and a flag would be a second door (`[one-way]`).

**What quiets a finding.** `[assertions.quiet]`, unchanged: `offset = 0` over the two cells of a contact, a negative
bound over an overlap. This needs selections on imported cells, which is the `[import.document]` row's naming unit. A
could-not-look finding stays loud; nothing quiets it.

**What later operations may rely on.** What they rely on after any `⊔` (`[topology.tiers]`, "An op answers only for
what it made"): each solid alone passes tiers 1 to 3; every record the body holds was confirmed by the gate; a meeting
between two solids that no record states is a finding on the import and is not read again by an op that carries those
cells unchanged. An op that must decide such a pair itself (a `∪` across a pair in the band) refuses there, at its own
door, with its own recourse.

**What a saved document may rely on.** It holds the file's bytes and nothing of the findings: they are derived at each
build, like the body (`[topology.body]`), so a kernel with a new census lane records the touch with no edit.

**What still refuses, and why.** Everything about one solid: syntax, interpretation, adoption, and the per-solid gate
(inside-out, tiers 1 to 3). A solid is the file's statement of one piece of material, import is the op that builds it,
and an op answers for what it made. Also the non-census tier-3 findings of the assembled body (the session box), as at
a native `⊔`. Nothing between two solids refuses.

**Worked example.** Our own press fit: a pin 0.02 mm proud of its hole, `pin ⊔ plate`, with `offset = -0.01 mm`-style
assertions quieting the overlap. Exported: two `MANIFOLD_SOLID_BREP`s. Today: the file refuses. Under A: two solids;
the checks of the importing document show one loud interference (the file carries no assertion); the author asserts it
again and it is quiet. Two blocks 3 ε apart: today refuses; under A a body of two solids, no record, one
could-not-look finding saying the pair reads in the band, with the file door's recourse (another ε for the run, or
state the meeting in the document). No reading is picked, so `[intrinsic.no-guess]` holds: nothing is built on the
undecided pair.

**The round-trip promise, restated.** A finished body's file imports to a body within ε of it: the same solids and
cells, and a contact record wherever two of its solids touch and the census has a lane. Not returned, because the file
cannot state it: *why* a touch holds. A touch that was structural in the source document (the two halves of a cut) is
decided from values by the import and is an `unproven-coincidence` finding there, which `[import]` step 4 already
says. A touch the census cannot read comes back as a could-not-look finding without its record: mark it *Not yet*
beside `[tolerance.boundary]` with the rod row.

**Proposed text.** `[import]` step 4, last sentence, becomes: "A file's solids are the operands of a `⊔`: the file
sets them side by side and says nothing of how they meet, so the at-rest census is this `⊔`'s door ([assertions]) and
nothing it finds between two solids refuses. Each touch is decided from values, since no imported cell is a
construction of the document's variables, so it is an `unproven-coincidence` finding ([coincidence]), quieted by
asserting the gap is zero at the site." `[tolerance.boundary]`, after the converse: "Its contact records come back as
the import's census decides them, since a file states none." Reversible: trivially (a caller checks the list).

## Alternatives, and why each lost

- **B. Leave it: any finding refuses.** Coherent only if a file is one op's result. Then our own `⊔` bodies, press
  fits, and five public assemblies refuse, with a recourse ("move the geometry") no importer can follow, and import
  holds a rule of validity the kernel dropped in PR 4320.
- **C. Findings for a touch and an overlap, refusal for could-not-look or in-band** ("a boundary must not pass what it
  could not judge"). The strongest rival. It lost because the state is native (a `⊔` of a rod on a block), so by
  `[tolerance.boundary]` it is not import's to exclude; because a gate is `enforce_checks`' job, where could-not-look
  already cannot be quieted; and because what imports would then track census reach, file by file.
- **D. Refuse an overlap only** (a file's overlap is probably a mistake). Guesses intent (`[assertions]`: "What a
  part is for is said by its author, and by nothing else"); bolts drawn with nominal threads overlap their nuts on purpose.
- **E. Import yields N separate bodies and no aggregate; the document writes the `⊔`** (import as an assembly
  document, ASSEMBLY A8's *Not yet*). Same findings at the same operator, so it is A split in two, and
  `[assemblies.split]` makes moving between them a pure refactor. I would not make the question wait on it: A is the
  flattened form A8 already ratifies ("Interchange flattens"), and E adds nodes and names.
- **F. Export writes the contact records into the file.** Import would then believe a file's statement of a meeting,
  against "no value the file printed becomes a cache"; foreign files have none, so two paths remain.
- **G. Heal between parts at ε_in** (seat a bolt the file leaves 1e-7 off). Contradicts the ratified "no question
  between two parts reads ε_in", moves parts, and turns noise into silence. If wanted, it is an act the author states
  (a mate), not a reading.

## For the orchestrator

- **Adjacent, same principle, not asked: a touch inside one solid.** The module refuses it. `(bolt ⊔ plate) ∪ bead` is
  a native solid that touches itself (`[topology.conventions]`), so its file should import too. Import is the op that
  made that solid, so by `[topology.records]` it is the one that may decide the Zero and record it (an unproven
  coincidence); an unreadable or in-band self-meeting must still refuse, since embedding is each solid's promise (PRs
  7068, 9881). NIST `batman.step` is likely this case. I found no row; it wants one, and probably its own question.
- **Not checked:** nothing was built or run. Whether the five third-party files then import, and with which findings,
  is unmeasured. Whether the native `⊔` door's flush pairs are produced inside `finish_assembled` or by
  `editor-core`'s check was not traced; the means above assumes one home.
- **Text to change with the build:** the module docs ("two solids that overlap, refuse"), `tests/tier_gate.rs`'s
  scope paragraph, `gate3`'s docs, and a finding's recourse at the file door (`a-gate-finding-does-not-name-the-files-entity`).
- **Off the question:** the module docs contradict themselves on caches ("Edges still carry the file's parsed carrier
  as their cache" in the opening, "No curve or point the file printed is a cache" in step 4): an IMPORTGATE doc fix.
- **Rows:** closes `a-pressed-assembly-we-export-is-refused-at-import`; moves `dm1s-touching-instances…` and the rod
  row to census lanes; the findings join the touches of `step-import-anchor-rows-are-recorded-and-not-linted`.
  Nothing here came from memory notes.
