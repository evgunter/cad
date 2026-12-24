# Unit: a search that stops says whether it met its floor or its cap

Row (P1): `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`, units 5 and 6. Read the row whole, "The sweep for a fifth" and "Unit 4: a floor is not a cap" twice. Text: `docs/DESIGN.md` `[failure]`, "A cap decides whether there is an answer, never which", `[failure.taxonomy]`, `[tolerance.recourse]`. Common brief: `briefs/implementer-common.md`. Read PR 10672's body and its review's findings for the form: this unit does the same at the sites that it left.

**The rule.** A search stops because what is left is too small to matter (its *floor*: more work would not help, and a finer tolerance or another shape might), or because it was allowed no more work (its *cap*: more work might answer). Whoever reads the refusal has to know which. Today the sites below say one for both.

**Three lanes, by crate**, so that they run side by side. Your prompt says which part is yours. Branches from `origin/main`:

| part | branch | sites |
|---|---|---|
| G, `geom-brep` | `scalar/a-stop-says-which-it-was-geom-brep` | `pair_section/gap.rs` (`GAP_FINEST` with the width; `GAP_CELLS`, asked before the floor); `curve_face/line_patch.rs` (`CELL_DEPTH` with the extent at `Unsettled::Floor`; `narrowed`, `CLOSE_DEPTH`); `chart_singularity.rs` (`SAMPLED_DEPTH`); `edge_wedge.rs` (`SPAN_HALVINGS`, `SPAN_STATIONS`); `SsiError::CellBudget` under `whole_reading_refused`, told as `Unaccounted`, which aborts |
| T, `topo` | `scalar/a-stop-says-which-it-was-topo` | `chain_parity.rs` (`PIECE_DEPTH`); `spline_region.rs` (`CELL_DEPTH`); `injective.rs` (`LEAVES` twice, and a pair at its depth budget, `Uncertified`); `cell_region.rs` (`NEAR_CUTS`); `cover/stretches.rs` (`area_sense`, `STRETCHES`); `spline_arc.rs` (`short_of_as`); the clearance's bracket `least_distance`, an exhausted depth told as `BandGap`; its docs' "depth floor" |
| S, `sweep` and `editor-core` | `scalar/a-stop-says-which-it-was-sweep` | `blend/reach.rs` (`CELL_BUDGET`, `EDGE_PIECES`); `editor-core` `range.rs`, `Unproven::Floor` holding a `Depth` budget |

## At each site

1. **Say why it is as it is, first.** `git log -S` on the name, and the tracker. A stop that was made one on purpose, with a reason that still holds, stays one: write the reason beside it.
2. **Say the floor where it refuses.** A search that ends at both says the floor where what stands at its floor refuses whatever the rest would say, else the cap. The test is what more work could change. A search with a cap and no floor gets one only where there is a width below which no answer can change what is decided: say what that is and why. Where there is none, leave it a cap, and say so.
3. **Two stops by type**, as unit 4 made them: the floor keeps the margin that it read; the cap holds the token (`geom_core::work`, `Allowed::fixed`, `RanOut`). No factor reaches these, so a spent cap stands as the kernel's limit and never as `Refusal::Capped`.
4. **An answer does not change.** Whatever is answered today is answered so after your change. A refusal may change its class and its words, and only from the wrong one to the right one. **An input that builds today and refuses afterwards, or the other way round, is a stop: tell me first.** The row says that mending the clearance's bracket or the injectivity pair can move a verdict: if it does, leave it, and write on the row what moves.
5. **Every consumer.** A new variant falls into each `Err(e) =>`, `_ =>` and `matches!` below it. Follow it to the word that a person reads, those that swallow it included. PR 10672 missed such ones four times; its review found them.
6. A stop that hands back an *enclosure* at either end needs nothing, unless a refusal made from it later says which: then the enclosure says whether it ran out.

A bound that turns out to pick a value, a route or a construction is no cap: its docs say so in the one phrase ("**Part of the construction, and no cap**"), as PR 10765 (merged) did for about thirty others. `pcurve_cache.rs`'s touch rounds stay out of this unit too.

## What the other two parts met (PRs 10833 and 10835, both reviewed)

Read their reviews before you write: `briefs/reports/review-pr-10833.md`, `review-pr-10835.md`.

- **A search made only to pick the word costs.** Part S looks for a floor below a walk that ran out, and its first form made a refusal eight times dearer, in a sort that read as it compared. If your site needs such a look, count what it reads, and time the refusal beside main.
- **Such a look may miss a floor.** Then the cap's word means "the kernel's count ran out, and nothing showed that more would be in vain", and the public docs say that. The floor's word is the one that is proved.
- The walk and whatever reads a piece again read it through one closure.
- A refusal that leaves early with the first thing it met may say a cap where a later piece stands at its floor: follow who asks after you.
- Look at every `?` between your site and the reader: a stop that leaves by it skips the ones that sum up.

**Other lanes in `topo`.** PR 10675 (`loop_winding`, `chord_join`, `boolean/join.rs`) is about to merge, and PR 10817 (`spline_trim`, `clear_point`, `loop_winding`, `validate.rs`'s check 6) is in its fix pass. Leave their files to them. `gh api "repos/evgunter/cad/pulls?state=open&per_page=100"` lists the rest; some touch `spline_region.rs` and the clearance. Look at theirs before you move a type that they use, and keep the change at each site small.

## Checks

- For each site, a row that ends at the floor, one that ends at the cap, and one that ends at both and says the floor. Where no input reaches one of them, a unit row on the loop itself, and say that no body is known.
- A mutant for each: the cap asked first; the spent arm taken out of each consumer that you changed.
- A finding or a refusal that is added or renamed reds the rows that list a body's whole refusals, mostly slow ones, and the payload-rung sweep: name them in the body.
- Put a table on the row, "Units 5 and 6: …", with a line for each site: the floor, the cap, what is said now. Take the sites that you did out of "The sweep for a fifth".

Letter M, tier SINGLE. If a site needs a design, leave it, write on the row what you found, and go on with the others. The lanes of the other two parts write in the same row: put your table under a heading of your own part, so that the merges are easy.
