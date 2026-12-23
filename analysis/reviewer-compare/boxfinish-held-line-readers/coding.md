# Blind coding of reviews A and B, PR 10137 at d476e6996

**Headline.** The two agree closely: both say APPROVE-WITH-FIXES with no MAJOR, no contact decided wrongly at head, and share 16 defects (10 of them MINOR to at least one reviewer); alone, A found 3 MINORs (the miss overcharged at ends that owe none, box rows that pin less than they say, a "rounding" bound that turned bodies exceed), and B found 3 MINORs (`miss/s` does not bound how far the reaches part, the miss row that cannot see that, F60's tie rule unpinned) and 3 style items.

Counts, by the highest label a defect appears under in either review (a point made inside a MINOR's text counts as MINOR):

| | MAJOR | MINOR | NOTE | style | total |
|---|---|---|---|---|---|
| Bilateral | 0 | 10 | 4 | 2 | 16 |
| Unilateral A | 0 | 3 | 0 | 0 | 3 |
| Unilateral B | 0 | 3 | 0 | 3 | 6 |

Demonstrated: `exec` is by execution, `insp` is by inspection.

| # | Defect | A | B | Class | Demonstrated A / B | Bi / uni |
|---|---|---|---|---|---|---|
| 1 | Claim 1 false as worded: crossings the base decides go undecided at head | 3 MINOR | M1 MINOR | doc-or-claim | exec / exec | bilateral |
| 2 | All-straight loop still walked on chords (`containment.rs:1813`, `:729`); "only caller left" false | 1 MINOR | M3 MINOR | code | exec (r5 red) / insp | bilateral |
| 3 | Tracker and README say the readers are done; they are not | 2 MINOR | M3 MINOR (last sentences) | doc-or-claim | insp / insp | bilateral |
| 4 | `one_line.rs:187` and `HELD_TILT`'s doc: `D·θ²/2` holds only on the axis, `h·θ` off it | 7 MINOR | M5 MINOR | doc-or-claim | exec / exec | bilateral |
| 5 | `HELD_TILT` cap unpinned | 9 NOTE | M4 MINOR | test-gap | exec / exec (mutants) | bilateral, severity diverges |
| 6 | The rounding bound is pinned loosely (A: ×100 survives. B: ×1e6 survives `topo`, dies on the certify row only; its miss assertion looks always true) | 9 NOTE | M4 MINOR, style 5 | test-gap | exec / exec | bilateral, severity diverges |
| 7 | `span_reach`'s share of the miss unpinned (the body discloses it) | 9 NOTE, claim 10 | M4 MINOR (table row, "as the body says") | test-gap | exec / exec | bilateral, severity diverges |
| 8 | New site rounding charge against "No site holds a rounding bound", missing from the owed list | 8 MINOR | N7 NOTE, style 9 | contract-API | insp / insp | bilateral, severity diverges |
| 9 | `line_edge_hit` needs `t0 ≤ t1`, unstated | 10 NOTE, claim 8 | N3 NOTE | contract-API | insp / insp | bilateral |
| 10 | `shared_segments` now reads an edge with unresolved sides; comment "as `line_edges` skips it" not exact | claim 7 | N2 NOTE | doc-or-claim | insp / insp | bilateral, A gives no severity |
| 11 | Two readings of a stored straight edge in the census (`edge_geo`, `on_its_line`); `line_passes` discards the line it computes | style Q1 (its top item) | style 1, N1 NOTE | code | insp / insp | bilateral |
| 12 | The chord arm is built twice; its home is `census`, borrowed by `containment` | style Q1 | style 3 | code | insp / insp | bilateral |
| 13 | New row's last paragraph stale ("Also not moved: … `on_edge`") | 2 MINOR (a bullet) | style 8 | doc-or-claim | insp / insp | bilateral, severity diverges |
| 14 | Prose still says chord (`cell_region.rs:584` and others); `LoopEdge::Chord` misnamed | style Q4, Q7 | style 8 | doc-or-claim | insp / insp | bilateral |
| 15 | `line_through`'s doc longer than its code; "Nothing rests on that constant" wrong | style Q2 | M1 MINOR (its last sentences), style 4 | doc-or-claim | insp / insp (M1's effect by exec) | bilateral, severity diverges |
| 16 | Corpus counts (F60, row) have no register | style Q6 | N6 NOTE, style 9 | doc-or-claim | insp / insp | bilateral, severity diverges |
| 17 | `ee_lines_closest` charges both edges' miss to all four pairs of ends, `p0` included | 4 MINOR | none | code | exec / - | unilateral A |
| 18 | Box rows pin less than they say: a wide first vertex is undecided, and at `Sym<Interval>` the chord decides too | 5 MINOR | none | test-gap | exec / - | unilateral A |
| 19 | `16u·(\|a\|+\|b\|)` is not a moved vertex's rounding, so the chord fallback is not rare for turned bodies | 6 MINOR, claim 9 | none (N6: "not measured") | doc-or-claim | exec / - | unilateral A |
| 20 | `miss/s` does not bound how far held and chord reaches part (`g·θ/s²` uncharged; 7,220 disjoint enclosures) | none (claims 3, 4 say the opposite) | M2 MINOR | code | - / exec | unilateral B |
| 21 | F60's rule that a tie takes the chord is unpinned; no box across the edge is tried | none (claim 2 "holds, by reading") | M4 MINOR, style 6 | test-gap | - / exec (mutant) | unilateral B |
| 22 | The miss row (`census.rs:25524`) asserts only non-empty enclosures, so too small a charge passes | none | M2 MINOR (last sentence), style 7 | test-gap | - / insp | unilateral B |
| 23 | `shared_segments` re-derives `edge_geo`'s vertex resolution by hand | none | style 2 | code | - / insp | unilateral B |
| 24 | `on_segment_margin`: nothing ties the closure to the segment `a, b` | none | style 10 | contract-API | - / insp | unilateral B |
| 25 | `EdgeGeo.miss` must be remembered by each new reader | none | style 11 | contract-API | - / insp | unilateral B |

## Tally candidates

**None.** Neither review raises a MAJOR. The unilateral MINORs shown by execution in a tallied class (17, 18, 20, 21) miss the bar on severity alone.

## Pairings I was unsure of

- **3.** A also names sites that B never does (`validate.rs:11575`, `:11866`, `link.rs:3697`). I kept one row, since the defect is the false record. Split, those sites would be a unilateral A MINOR by inspection.
- **6.** A's ×100 and B's ×1e6 are different mutants and B counts the certify row as killing its own. I paired them because both show that the constant's size is held only coarsely.
- **7.** B only confirms what the body discloses, inside a MINOR's table. Its MINOR is the finding's label, not a judgment of this line.
- **11.** B's N1 counts three readings (held, chord, stored line over its own params) and is a framing correction to claim 5. I folded it here because its third reading is A's `on_its_line`. Alone it would be a unilateral B NOTE.
- **17 and 20.** Both concern the size of the miss charge in `ee_lines_closest`, in opposite directions: A says too much is charged, B says a term is missing. The mechanisms differ, so they are two defects. A's claim answers ("nothing missing from the table", "`miss/s` … right") contradict B's M2.
- **20 and 22.** B raises the row's blindness inside M2 and again as a style item. I kept it apart as the test-gap beside the code defect; merged, B has 2 unilateral MINORs.
- **18 and 21.** Both say that the two box rows are narrow. A's gaps are the wide first vertex and the leaf's scalar; B's is a box across the edge, which is the tie rule's case. Coded apart.
- **19.** B's N6 answers the same claim (9) and lists expected sources of the fallback, but neither turned bodies nor the bound's size, so I did not count it as raising this.
- **Not coded as findings:** B's N4 and N5, and A's claims 2 and 6, which report that a claim holds.
