# What a selection means — designer report (first round, from `main` alone)

## Recommendation

**A name should say where an entity came into being, and nothing about the operations it merely passed through. A selection should denote whatever cells of its body lie within what was picked.** (`likely`)

Two decisions, separable:

1. **Origin names** (`likely`, close to `sure` on the diagnosis). An operation that carries a cell, whole or trimmed, leaves its name exactly as the operand had it. Only three things write a name: making a cell, dividing or merging one, and copying a body.
2. **A divided selection denotes its pieces** (`likely`, a lean; Ev's stated stance points the other way). A selected edge or face that a later edit cuts in two denotes both pieces. A selection whose cell has merged into something larger, or is gone, still says so.

Decision 1 turns every "breaks" row of the first table into "holds". It is also the only state I found in which naming costs what the operation changes.

## Premise check

The problem statement is right about what happens, but it is a symptom of one rule, not of "derivation paths" as such.

- **The cause.** Every operation except the pass-through set wraps each carried cell's name in `From { read, of }` (`names/role.rs`, `RoleSeg::From`; REFERENCES DM4, "A name records the read, not the depth"). So a name spells every operation the cell survived, not only where it was born.
- **Why the table splits as it does.** Editing a tool list stays inside one node, so it adds no wrap and the selection holds. Inserting an operation adds one wrap to every name downstream, so every selection breaks.
- **It contradicts the naming page's own principle.** N0 says a name is decided "by what matters to the entity, never by how the operation happened to compute it". NS3's stated check is "a feature added elsewhere renames nothing that survives". Five rows of the table fail that check as worded.
- **It contradicts `[operations.local]`.** "A result is its operand except where the operation changed it" should hold for the name table too. Today every operation rewrites every row.
- **Three modules exist to compensate.**
  - `take_over.rs` writes a `Rebind` for each carried name: "Resolution does not follow descent on its own".
  - `continuation.rs` (`carried_back`) unwraps names on delete.
  - `appearance.rs` records that "operand paint does not follow the face through a boolean… silent-by-design".

**On Ev's commutation worry.** An origin name does not need to know that operations commute, and predicts nothing. After the edit the kernel evaluates, and the records of that run say whether the cell is whole, trimmed, divided, merged or gone. If the inserted operation does interfere, that is observed, not assumed. The remaining risk is that a selection holds while its surroundings changed; a radius edit carries that risk today.

## The states

Terms: a cell is *carried* when the result holds one input cell whole or trimmed; *made* when the operation builds it (a cap, a blend face); *met* when it arises where input cells meet (a seam, a crossing); a *copy* is a placement, instance, mirror image or family member.

**S1 — Origin names (recommended).**
- A made cell is named by its node and role. A met or merged cell is named by the set of names it is made of. A carried cell keeps its name.
- A copy-maker adds one segment saying which copy, as `Member { at, of }` already does for families.
- An operation with several outputs says in the roles it makes or divides which output holds them (a split's section face says its half).
- Names are unique in the document, not per variable. `NameTable::insert` still refuses a duplicate, so a collision is a loud kernel defect and never an alias.
- A selection stays `Select { body, names }`: "this origin, as body X holds it".

**S2 — No table: a selection is a stored query** (in the manner of Onshape's FeatureScript). This drops N4's eager, total table and "every cell has exactly one name".
- The selection stores a predicate over history and geometry ("cells made by node N in role r", "edges bounding face f", "the face nearest p").
- It is evaluated on demand, so naming costs nothing per operation.
- What fails: a geometric query lands silently on a different cell, which breaks the must-stay-true. A merged face answers a history query with more than was picked. With no totality there is no tie detection.
- Its sound part, history queries, is exactly S1's names. S1 should take two things from it: set-valued denotation (decision 2) and a table that is not rebuilt.

**S3 — Today's path names, with edits that rewrite selections.** Insert, swap and pin-move gestures emit `Rebind`s, as `take_over` and `continuation::splice` already do.
- It mutates stored selections automatically, which Ev resists.
- It works only through gestures, so an API client writing raw edits still breaks.
- Across documents it needs both versions evaluated.
- The same solid written two ways still names differently, and naming stays whole-body per operation.

**S4 — Today, unchanged.** The honest case: a path name can never alias, and the contract is one sentence ("any structural change upstream is loud"). It loses because it is loud exactly where nothing was touched, and it needs S3's compensators already.

**S5 — Dress-up features attach to origins and leave the run** (drops order: a fillet is a statement about an edge, applied at a finish). Rejected: order is physical (fillet-then-cut differs from cut-then-fillet), and authors use it.

Author-given tags are sugar over S1, a nickname for an origin name. Alone they cannot name a seam.

### The first table (edits that do not touch the selected cell)

| Edit | S1 | S2 | S3 | S4 |
|---|---|---|---|---|
| hole radius | holds | holds | holds | holds |
| tool list add/drop/swap | holds | holds | holds | holds |
| boss added to a union's list | holds | holds | holds | holds |
| hole inserted as its own cut | holds | holds | holds by rewrite; raw edit breaks | breaks |
| fillet of another edge inserted | holds | holds | by rewrite | breaks |
| two cuts swapped | holds | holds | by rewrite of both | breaks |
| union with a boss inserted | holds | holds | by rewrite | breaks |
| part edited, assembly moved to it | mates and fillets hold | holds | breaks unless the pin move rewrites | breaks |

### The second table (edits that touch it)

| Edit | S1 | S2 | S3 / S4 |
|---|---|---|---|
| hole cuts the selected edge in two | decision 2: both pieces, quietly. Without it: breaks, one repair offering "all pieces" | both pieces | breaks |
| face trimmed, one piece | holds, quiet | holds | holds, quiet |

### Where order matters, and across documents (S1)

- **Insert.** A fillet `F(e)` follows a cut inserted before it. If the tool misses `e`, nothing changes. If it crosses `e`, decision 2 applies. If a boss's flush face merges with a selected face, the selection is loud with the merged face offered, because that would land on more than was picked.
- **Remove.** Removing an operation that only carried the cell changes nothing, so `carried_back` has no work. Removing the one that made it strands the name, reported by the edit as DM7 does today. Removing the one that divided it: a selection of the whole resumes the whole, and a selection of one piece is loud with the parent offered.
- **Swap.** Two cuts name alike in either order. A fillet swapped with a cut that crosses its edge is the insert case.
- **Another document.** A mate side holds (instance read, name in the part's product). After a part edit and a pin move, untouched names are identical, so it holds. Because names compare across versions, the pin-move door can report what it strands, which it cannot do today.

## Decision 2 in full

**The rule.** A selection holds while at least one cell of its body descends from the picked cell and every such cell lies wholly inside it. A piece is inside it, and a merge is not.

**Why.**
- A face trimmed and left in one piece, and an edge trimmed and left in two, are the same fact about what the author picked. Today the first is silent and the second breaks.
- Nothing stored changes, so this is denotation and not an automatic re-point.
- The kernel already reads a name cited inside another name this way: N5, "a cited line… is read as every row of the table lying on it, and is present while any does". It refuses that reading only to the author's own selection.
- It also covers an edge that a neighbouring fillet trims and re-qualifies by its new ends (unverified whether this renames the neighbour today).

**The catch.** A fillet can silently reach a piece the author would have left out. A selection made of one piece after the division still means that piece alone.

**If Ev prefers loud.** Keep the break, with one offer of all pieces, and have the evaluation list every such selection at once.

## What would change for S1 to be consistent everywhere

- **Operations (`names/emit*.rs`).**
  - A carried cell's row is the operand's row. `From` and the fold keys `FOLD_A`/`FOLD_B` go.
  - Placement, instance and mirror add a copy segment. A split's made and divided roles carry the half.
  - A met name needs no minting node (`likely`). With that, one cut with two tools and two cuts name alike.
  - A cell reaching a body by two routes is one cell, as DM5 already rules for `Union([A, A])`.
- **Table (`table.rs`).** A result's table shares the operand's and holds only changed rows. `check_total` runs over what changed, with the full check kept in tests.
- **Document.**
  - `Select` keeps its shape, and `Rebind` stays the only repair.
  - `take_over` drops its rebinds. `continuation` drops `carried_back`. `successor.rs` shrinks to divided and merged cells.
  - Appearance keys follow the face through a boolean.
- **Stored forms.** `StableName` loses `From` and gains the copy segment. Every persisted name changes; nothing is released.
- **Readers.**
  - `resolve`: lookup, then the pieces reading. The ladder's rungs stay.
  - `verbatim_edge` loses its meaning, since everything passes names on.
  - N6's walk to a cell's construction, the mate member walk and `take_over::chains` read the copy segment in place of the read in `From`.
- **Ratified text.**
  - Names README: N1 "the scope" (all three bullets), NS1's "reads" item, N4 "names every boundary entity of every body it outputs", N5's line paragraph.
  - REFERENCES: DM3 ("the index is said once"), DM4 ("Why not a chain of pairs"), DM6's names sentence.
  - DESIGN `[operations]`, Selections: state the denotation.
  - DESIGN `[identity]`: add that a carried entity keeps its name.
  - DESIGN `[assemblies.split]`: "name-resolution identity" becomes identity up to the instance's copy segment, or inline strips it. This is the one place S1 costs something, and it needs its own look.

S1 is reversible in the sense that a path name is derivable from an origin name plus the recipe; the reverse is not true.

## What I could not check, and what is off the question

- **Not run.** I built nothing and reproduced no row of either table. The diagnosis rests on reading `role.rs`, the two design pages and the module docs of `take_over`, `continuation` and `appearance`. I did not read the emitters line by line.
- **Provenance not traced.** The `From { read }` rule and NS3 last changed in `c1862dfff0e` (2026-12-23, a restating of the pages). I did not find whether Ev asked for "the key is the read" in Ev's own words; searching history by phrase timed out. DM4's stated reason (two placements carry identical tables) is the choice S1 reverses by giving a copy its own segment.
- **Assumed.** A persistent map makes the shared table cost what changed.
- **The brief's "birth records in `crates/topo/README.md`"** are not on that page under that word. They are `crates/topo/src/provenance.rs`, and they are at Euler-operator level, so names are built from the operations' naming records, not from these directly.
- **Defect to file under the naming program.** NS3's check ("a feature added elsewhere renames nothing that survives") is stated as holding, and the five "breaks" rows contradict it.
- **Not designed.** "Each repair uncovers the next" also comes from a failed node hiding the selections downstream of it. S1 removes most occasions but not the mechanism.
