# What import does with what it finds between a file's solids

## Recommendation
**Import a file of several solids as the assembly (`⊔`) of its solids. Each solid must pass the kernel's gate by
itself or the file refuses. Whatever is found *between* two solids (a touch, an overlap, "could not tell") is
reported beside the body and refuses nothing, exactly as when the same solids are assembled natively.** (`sure`)

The reason: a refusal protects a decision that the result depends on, and nothing here depends on one. A `⊔` keeps its
pieces separate whatever they do to each other, so the solids, faces and edges are the same whether two parts touch,
overlap or read in the band. Only the contact records and the report differ. Refusing discards solids that are all
sound because of a question whose answer would not have changed them.

Two things follow, each worth its own numbered question:
1. **The round-trip promise is about solids, not records** (`sure`). A body we export comes back with the same solids,
   within ε. A file states no touches, so import decides them again from the values. A record comes back where it can be
   decided; otherwise the pair is reported, and never dropped in silence.
2. **Inside one solid, import still refuses what it cannot settle, but should record a clear touch** (`likely`). There
   import is the operation that made the solid, so it owes the statement of where that solid touches itself. Today it
   refuses every such touch. This is off the question as asked, but it breaks the same promise.

## Premise check
- **The design already says most of this; the code is stricter than the design.** `[import]` step 4 asks for "the tiers
  a native body passes". `[assertions]` says of the census at a `⊔` that "nothing it finds refuses". Import already
  calls the `⊔`'s own door (`topo::finish_assembled`), which returns body, touches and findings. Then
  `step_import::gate3_findings` turns any finding into `TierInvalid`. Its caller's doc claims a "no-opinion contract";
  that function is the opinion. No clause in DESIGN asks for it: the sentence "two solids that overlap refuse" is only
  in the crate's module docs, and I found no ruling behind it (the checkout is shallow, so its first commit is not visible).
- **Earlier evidence, in passing only.** Both designers' folded texts in PR 7068's body define "`⊔`: assemble, product or
  import … nothing it finds refuses". Ev approved that PR's decisions, not that definition, so do not cite it as a ruling.
- **"Comes back as it was, records included" cannot be kept by reading geometry** (`sure`). A recorded touch is a
  distance of at most ε. Import may move each side by up to ε, so the same touch may read up to 3ε, which is in the band
  (ε to 10ε), where the kernel may not call it a touch. Hence also: refusing the 3ε row of the table contradicts
  `[tolerance.boundary]` as it stands, while reporting keeps it.
- **Teaching the census more surface pairs does not answer the question.** It turns many "could not tell" into touches
  (the rods among them), but overlaps and in-band pairs remain for good.
- **There are two kinds of finding.** Those *within* one solid say it may not be a solid; those *between* two say nothing
  against either. The code already tells them apart (`topo::census_finding_solids`).

## The design as a final state
**The result.** Import finishes each solid alone, then hands the finished solids to the kernel's `⊔`, each as one operand.
It keeps no check of its own between solids.

| The file | Result |
|---|---|
| blocks sharing an edge or corner | body; touch recorded (as today) |
| rod halves touching at two points; rods side by side; rod on a block | body; pair reported "could not tell" until the kernel has a reading for it, then recorded |
| blocks 3ε apart | body; pair reported "could not tell: in the band", permanently |
| blocks that overlap, a press fit, one part listed twice in one place | body; overlap reported |
| any solid that fails alone (open, inside out, crosses itself, undecided) | refuses, naming that solid's record |

**What the importer is told.** The result carries, beside the body, the recorded touches and the findings. Each finding
names its two solids by their entries in the import's instance list, and its faces by the file's own entity numbers
(`CellOrigins` holds that map; row `a-gate-finding-does-not-name-the-files-entity`). Findings are grouped by pair of
solids: `dm1` gives 266 raw verdicts for seven parts. In Python, `ImportReport` gains both lists and its `repr` counts
them; today `import_step` drops even the touches.

**In a document.** The import node's value carries touches and findings as an assemble node's does, and the existing
at-rest check reports them. Nothing new is needed to quiet one: `offset = 0` states a touch, a negative `offset ≤ b` a
press fit. "Could not tell" is quieted by nothing, as natively. Seen from an assembly that uses the part, the findings are
the part's, said once.

**What later operations may rely on.**
- Every solid is valid by itself, and every record on the body is true.
- The absence of a record does *not* mean two solids are apart. The body's bar says whether every pair was settled
  (`Bar::Tier3Prime`) or not (`Bar::Tier3`). This is the state native assemblies are already in, not a new one.
- Operations act piece by piece and do not judge old meetings again (`[topology.tiers]`, PR 7068). Volume and area add
  over solids, so an overlap counts twice (PR 10783).
- What is *Not yet* for native assemblies (a Boolean over a `⊔` decides its pieces' overlaps again) is not yet for
  imports, by the same rows. Import adds no gap, but makes those rows easier to reach.

**What a saved document may rely on.** It holds the file, not the findings (`[import.document]`), which are worked out
at each build. A later kernel that reads more pairs may add records and change findings. It may not change a solid, a face
or a name because of them.

**Worked example.** Rod minus a rod of its own radius, exported. Natively: two solids, two recorded points. Today the file
refuses with "move the geometry", which cannot help. Under the proposal: the same two solids, and one report that the pair
could not be settled. Drill one half: by the piece-by-piece rule, the drill does not ask about the pair. When point
touches on round faces can be read, the same file gives the two records with no edit.

## Why it is right
- **`[tolerance.boundary]`, both directions.** Every state admitted is one that `a ⊔ b` reaches natively, and every
  assembly we can finish and export no longer refuses for what lies between its solids.
- **`[one-way]`.** "How do these two solids meet?" gets one reader and one consequence. An assembly file read flat, and
  the same file later opened as an assembly document (ASSEMBLY A8, unbuilt), agree. Under today's rule they would not.
- **`[intrinsic.no-guess]` holds.** It forbids picking an answer in the band. Nothing is picked: no record is written,
  and the doubt is said. `[import]`'s "ambiguous data fails typed" is about what a part's data *means*, at the file's
  tolerance; no question between parts reads that tolerance.
- **`[loud-failure]` holds.** A finding is not an absorbed failure. The cost is real, though: a caller who takes the body
  and ignores the report is not told. The same is true of every native `⊔`, and of PR 10783's double-counted volume.
- **Foreign files especially.** Parts written to 1e-6 m are compared at 1e-9 m, so parts meant to touch can read as a
  sliver of overlap or gap. Refusing would reject an assembly for its writer's rounding.

## Alternatives
- **Refuse, as now.** Coherent only if a native `⊔` refused too, which `[assertions]` rules out. It is the simplest
  guarantee for a caller who reads no report. It loses because our own bodies do not come back, and because the
  recourse it prints (move the geometry) is not open to someone holding a supplier's file.
- **Report "could not tell", refuse overlaps.** The closest rival: an overlap is definite, and in a file of one part it
  is probably a mistake. It loses because a press fit is legitimate, the file does not say which it is (our exporter
  writes no assembly structure, ASSEMBLY A8), and only the author can.
- **Return the solids as separate bodies and examine nothing.** Honest, and the caller would write the `⊔`. It loses
  because one exported body would come back as several, and what lies between them would go unsaid until someone asks.
  The recommendation is this plus the `⊔`.
- **Write our touches into the file.** The only way to bring records back exactly. It loses because STEP readers would
  ignore a private note, a rewritten file would lose it, and import would either check the claim (needing the reading it
  lacks) or believe it, so a file could assert a touch where parts overlap. It can be added later without undoing this.
- **Hold a touch as a record while its pair is unsettled.** The rods would get their records now. It loses because the
  census withholds these on purpose: a later reading may show the "touch" to be the edge of an overlap.

Reversible: going back to refusing is one condition, and documents store no findings.

## Text to change (all need Ev, since they change ratified pages)
- **`[import]` step 4**, principle first: *"Each solid is held to the gate by itself, and a file with a solid that fails it
  refuses. Several solids are then the operands of a `⊔`, so what lies between two of them is found and reported as
  there, and refuses nothing. Import has no rule of its own for it."* Keep the sentence on `unproven-coincidence`.
- **`[tolerance.boundary]`**, after "a body within ε of it": *"with the same solids. A file states no touches, so what the
  solids do to each other is decided again from the values: a record comes back where that decides it, and is otherwise
  reported."* Provenance: the "Conversely" sentence shows up here only from the DESIGN prose pass (PR 9918).
- **`[assertions]`**: "each `⊔`'s door" also names an import's solids, and the "could not look" row should add "or the
  pair reads in the band". ASSEMBLY A5's "undecided" row already covers it; DESIGN's says only "has no lane".
- `[topology.census]`: "one in the sliver band refuses" needs "except between the operands of a `⊔`", to agree with it.

## The second follow-on: a touch inside one solid
`[topology.conventions]` allows a solid that touches itself, and `[topology.tiers]` says "Only the op that made a meeting
can state it". For an imported solid no other op exists. `record_at_rest` records nothing inside one group, so import refuses any such
touch it finds, our own exports included. Proposed: import records one where the census decides both the touch and that
the material stands apart beside it; a crossing or an undecided pair refuses. *Not yet* where the readings are missing
(for areas, `the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid`). PR 7068 decision 4 left the
long run open. If Ev prefers, settle the rest alone and list this as a *Not yet* under `[tolerance.boundary]`.

## For the orchestrator
- **Rule for the split** (`likely`): report a finding only if it names cells of two different solids; refuse everything else,
  including a finding that names no pair. Include the flush-pair findings, which come from a separate call.
- **Simplification that falls out:** grafting finished solids (`Assembled::graft_finished`) in place of `Assembled::of_solids`
  carries each solid's verdict, so `the-per-instance-tier-3-gate-reads-every-assembly-face-twice` closes, and copies of one
  part are read once. `of_solids` has no other non-test caller that I found.
- **Known roughness:** a two-solid part placed 50 times reports its own meeting 50 times. Grouping by the file's
  representation (`PlacedInstance::component`) fixes it; an easy follow-up, not a question.
- **Rows:** this answers `a-pressed-assembly-we-export-…` (P2) and the refusal in `dm1s-…` and the rod row. The rod row's
  "contacts recorded, or the export says that it cannot" should become "or the import reports the pair"; its record waits on
  `census-cross-solid-curved-pairs-undecidable-on-shell-results`. `a-document-cannot-hold-an-imported-body` limits its first
  unit to one solid; this removes the census half of that limit. `step-import-anchor-rows-…` still needs the node.
- **To file** (I filed nothing): a self-touching solid of ours does not re-import; and no operator merges two overlapping
  pieces *inside* one operand, so a user who wants an overlapping import as one solid has no door until pieces can be read apart.
- **Not checked:** I ran nothing. The table's outcomes are the brief's; "native accepts it" and the self-touch refusal are read
  from code. NIST `batman.step` is one solid with 24 undecided contacts, so it should still refuse. Whether the five public
  assemblies then import needs every finding to lie between solids: `dm1`'s sample does, I did not look at the others, and
  the row says `abstract_pca.step` already imports.
