# Review of PR 11784 at b9526bdd3f

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no wrong side certified by a road the unit missed. There are two MINORs: a leaf that now splits to its budget where the ladder's own rule could answer, and a false sentence in the body.

Probes are at `review/open-face-search`, 2ec5cc435d. It carries a mutant switch, `OFS_MUTANT`; 9 is meant to read as main does. "Main" below is that switch, not a build of main.

## MINOR

**1. A search left open only by terminal slivers is split for ever, where every member answers alike.** DEMONSTRATED at the ladder, not on a document. Confidence: sure of the readings, likely on the drive's side.
- `agree_cells` makes every open search `Rung::Unsettled(None)`, which `Run::passed` never passes over a box. `climb_agreeing` does pass a rung kept `InBand` whose escalations are all terminal slivers, because then no member decides it.
- Row `ofs_a_search_in_band_throughout_beside_a_face_that_answers`: a strip 1.2 times the band's top wide, every candidate in band at every member, beside a wall that reads a side.

| | `f64` | `Interval` ±0, ±1e-13, ±1e-11 |
|---|---|---|
| head | Side, 0 escalations | Undecided, 10 escalations, **0 terminal** |
| main | Side, 10 escalations | Side, 10 escalations, **10 terminal** |

- By reading `drive`, main refuses such a leaf at once as `SliverTerminal`. The head bisects it to its budget, since `a_split_may_decide` clears the flag. Neither certifies, so no certificate is lost. By the ladder's own rule it could answer.
- The body's cost section covers only the search with no margin (the spline). It does not mention this one.
- The `f64` column is an unstated gain: main leaves 10 escalations beside the answer, and the head leaves none.

**2. The body's reason for "no cost" is false over a box.** DEMONSTRATED, sure.
- It says "The ladder reads faces only where every vertex and edge of a shell lies on another shell." Over a box the ladder also goes on to the faces wherever the vertex or edge rung is left open, as the comment in `agree_cells` says.
- `validate::shell_member_rows::a_box_across_the_turn_of_a_cavity_through_a_wall_is_not_certified` gets there through `validate_geometric`: 36 face searches, all with a point and none open.
- I expect no cost there, because the open rung has already left the leaf undecided. The sentence still needs correcting.

## NOTE

**3. A zero-width box records what its witness does not, where a face was left open on no margin.** By inspection, likely. `f64` answers past the open search with no mark. `Interval` at width 0 stays undecided and names it. ERROR-DESIGN E6 says a zero-width replay records what the witness recorded. This is `climb_agreeing`'s general behaviour for any kept rung, and the unit extends it to one more kind.

**4. Claim 3, where the witness has the same mark.** By inspection, sure.
- `witness_insides_everywhere` gives `EveryInside::Unread`, and `shell_winding_errors` does `continue`. Equal records certify, so the leaf certifies with that shell's winding unmade.
- Main did the same without the mark, so it is no regression. It is the row `two-ladders-in-a-row-certify-past-…`.
- The new paragraph on `ladder_agreeing` and the closing note in the tracker row say "not answered past" without that *Not yet*. Only the comment inside `agree_cells` carries it.
- Where the witness lacks the mark, the drive bisects (`Comparison::unread`). The name is pushed before the rung's verdicts, so a longer search is not read as `Parted`.

**5. `across_edges` passes a meeting that is not finite without setting `open`** (`if !is_finite_length(s) { continue }`). By inspection, unsure that it can be reached. For a line, an undecided sine sets `open` first. A conic has no such guard. I tried to reach it with a one-vertex disc turned by up to ±1.5 rad over `Sym<Interval>`, and the search said open at every width where it lost its point. The code is older than this PR.

**6. Nothing pins `open |= across.open` in `face_interior_point`.** DEMONSTRATED, sure for the rows I ran. Dropping it leaves all 57 green. `a_line_parallel_at_some_members_alone…` tests `across_edges` alone. The line is older than this PR, but the ladder's answer now rests on it.

## The claims

1. **Holds in what I tried.** A curved face, a pending face, an uncertified edge, and a spline or spiric carrier with no meeting end with `open` false; each is true of every member. In 1,351 boxed prisms (three seeds) no face closed over the box differed at a member, but no face there was closed with no point, so that half was not exercised. The remaining doubt is note 5.
2. **The safe direction holds**: I found no road on which the box closes past an open search. The other direction is finding 1, beside the spline case that the body discloses.
3. Note 4.
4. **I found no second instance.** By inspection, likely.
   - `region.aim()` is `None` only for a region with no edge, and `PartialWall`/`PartialCone` depend on the edge's kind.
   - Each `Err` that `face_outward_normal_at(..).ok()` drops is either definite over the box or has left its escalation in the attempt's frame, which the reader door reads ahead of a claim of `Unread`.
5. **Holds.** All 4,680 sequences of one to four faces over eight kinds of offer, at `f64` and `Interval`: no answer and no count of names moves with the order.
6. **Holds, by reading.** Vertices and edges give an empty `Look`, and the abort is the same. Rung indices double alike in both runs, so names still match.
7. **The brief's shape does not reach the changed ladder.** A plug and a pocket are read by the boolean's first-answer ladder (`climb_cells`). `ladder_agreeing` has one production caller, check 10, inside one solid. I built no document that reaches an agreeing face, so its cost on a document is **not measured**.

| document, ±1 mm, at most 2 leaves | result | agreeing faces | aim searches |
|---|---|---|---|
| plug flush at both ends, 3 arcs, head | 0 certified, 2 refused on budget, 99.6 s | 0 | 0 |
| the same, main | same leaves, same node, 95.9 s | 0 | 0 |
| plug in a pocket, head | 0 certified, 2 refused on budget, 94 s | 0 | 0 |
| slanted rod cut by a block | timed out at 170 s; at ±1e-10 both timed out at 280 s | 0 | 1 or 2, none open |

   - The times are single runs of a build with editor-core unoptimised, the main run beside three others. They show no difference and measure none.
   - The slanted rod is a document whose ellipse cap **does** search for an aim, which none in the body's table does.
   - An extruded ellipse outline refuses to build, so I used arcs.
   - An earlier run with more arcs and 64 leaves timed out or ran out of memory. I had started four at once.
8. **Mutants**, over 57 rows of `stands`, `side_reader` and their neighbours:

| mutant | outcome |
|---|---|
| `open` dropped in `Look` | red |
| `Read` before `Look` | red |
| `found` not taken | **survives**, and is equivalent: every `Look` overwrites `found` |
| kept rungs not passed at a point | red |
| limits passed over a box | red |
| aim always `Unread` | red |
| aim's `none` swapped | red |
| `across.open` dropped | **survives** (note 6) |

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Most worth attention: S1 and S2.

- **S1 (Q7), sure.** `agree_cells` hands `found` from `Look` to `Read` through a captured variable, and only the order of a `flat_map` pairs them. `take()` looks like the guard and guards nothing, as the surviving mutant shows. `Read` names no cell, so a wrong pairing would type-check.
- **S2 (Q1), likely.** `climb_cells` and `agree_cells` now each unpack `Offered` and each decide what an open search is. One splits the record by hand with `detached`, `said` and `FACE_POINTS`; the other uses a second rung. The same event gets two names on the record, `face_points` and `agreeing_rungs`. The three-arm match on the offer was one place before this PR.
- **S3 (Q5), likely.** `aim_at`'s doc says a smaller box "may find the aim". The body says it found no such case with no margin on the record.
- **S4 (Q3), likely.** `an_agreeing_ladder_keeps_a_face…` hands `agree_cells` synthetic offers. No row takes a real open search through `ladder_agreeing`. The box half is not vacuous: the last assertion shows a box that answers. No offer is left open in band, which is finding 1's gap.
- **S5 (Q2), unsure.** The aim row uses 202 passes and `to_and_fro`'s doc says two hundred. Nothing says why they differ.
- **S6, sure.** `side_reader.rs:416` is one unwrapped line in a wrapped doc comment.
- **S7 (Q4), sure.** The body's sentence in finding 2 disagrees with the comment in `agree_cells`.

## Ran, and only read

**Ran:** the probes above; the 57 rows at default ε and under each of nine switch settings; 309 `topo` rows (`validate::`, `pieces`, and names with `nest` or `flush`), all green; six documents, of which a scalloped prism and one inside a block as a cavity certify in one leaf.

**Only read:** `drive`'s handling of marks and slivers, the reader door, and `aim_at`'s other endings. I ran no other ε, no slow set, and no build of main itself. origin/main has since changed `k_stats.rs`; it merges with this head without conflict, and I did not test the merge.

# Decisions of the orchestrator

- **1: taken.** A search all of whose refused candidates are in band at every member is `Rung::InBand`, so the ladder's own rule passes it. The search says which it was, since `open` alone does not: a candidate refused with nothing on the record keeps the rung `Unsettled`, and so does a mix of the two. Your word for it is a type in place of the `bool` in `Offered` (nothing left, left in band, left unshown). Row: the reviewer's strip beside a wall that reads a side, at `f64` and at the three widths, red where the kinds are told apart by nothing. And one row where a silent refusal stands beside an in-band one, which stays undecided. If the search cannot say it without a second bookkeeping of its candidates, stop and tell me what it would take.
- **2: taken.** The sentence goes. The body also says that `f64` leaves nothing beside the answer where main left the search's escalations, and it names the slanted rod cut by a block as the document whose cap does search for an aim, its cost not measured.
- **3: a row, P2 M**, on this branch, in `work/boxfinish/`: a node whose inputs do not vary is read over a box of no width, and a search open on no margin there is on the box's record and not on the witness's, so no split can settle it. Name what might cure it: the drive's rule that such a node is one build at every member (the lane on `open_question`, session_013QoYWVfoAtnazCoWjXtA5C, builds that rule for open questions). Say whether that rule, once in, would cover it.
- **4: taken.** `ladder_agreeing`'s doc and the closing note carry the *Not yet* and its link.
- **5: taken.** A meeting that is not finite sets `open`. It is the safe side, and one line. Say on the PR that no draw reaches it.
- **6: taken.** One row through `face_interior_point`, red where `across.open` is dropped.
- **S1: taken.** `take()` guards nothing, so it does not look like a guard. The best form is one in which `Read` cannot be paired with another cell's point; if there is none that is no larger than this, a plain read and one sentence that says the order pairs them.
- **S2: taken as far as it is one function**: what an offer's search leaves (which rung kind) is decided in one place and both ladders read it. The two names on the record stay: they are two searches.
- **S3: taken**: the doc says what is known. **S4: taken**: one row sends a real open search through `ladder_agreeing` (the spline that runs to and fro has one). **S5, S6: taken.**
- **Mine, on `face_outward_normal_at(..).ok().flatten()`**: the reviewer's claim 4 answers it (each dropped refusal is definite, or its escalation is ahead of the claim). One sentence at the line says so.

No second review: I read the delta.
