# wedge-clears (PR 8359): fix pass 3, off the second delta round

Both reviewers read the frozen head `20c227cfeb`: APPROVE-WITH-FIXES. Neither could build a valid body that the head tells `Crosses`, by probe or by reading. The tour walked whole at 1e-9 reads the same 84 verdicts on the merge base and the head. What follows is the adjudicated union of the rest. Their probe branches are `origin/embed/wedge-clears-review-1a7fe8-delta2` (P1, `036576a4d5`: probes in `tongue_rows/rows.rs` and `revolved_notch_bodies/rows.rs`, every mutant's patch and run script under `probes/wedge-clears-review-delta2/`) and `origin/embed/wedge-clears-review-fa4ba3-delta2` (P2, `3dfb18fbea`: mutants as runtime switches `WC_MUT=<id>`, NOT for merge). Take rows by re-typing them or cherry-picking hunks. Merge neither branch.

`docs/prompts/implementer-discipline.md` binds as before, including both halves of the foreground rule. Put your target and scratch in lane-private paths, never the session scratchpad. Commit and push after each lettered item, and never rewrite history.

There is no further review round: I read your delta and the hosted run, then land the row and merge. So the report matters. Keep it to at most 80 lines, covering:
- per letter, what changed;
- the names of new rows;
- each mutant BUILT, red by name, with the tree diffed clean afterwards;
- the new head, and the hosted run on it as you read it (`gate ok`, and every red row by name with its `work/` row);
- the corrected PR body, PASTED whole.

Send it with `send_message` to `session_018u3gVFQSECnnYvnvggrF2a` at the end. Timebox the whole pass at about two and a half hours. Where a letter says "else file", file and move on.

## A. Merge main first

Main is 546 commits ahead. `git merge-tree` against `origin/main` reports no conflict, but read every hunk that touches `crates/topo/src/{injective,clearance}.rs`, `tongue_rows/`, `revolved_notch_bodies/`, editor-core's `clearance.rs`, pncad and pncad-py, so you know what moved under the change of side.

After the merge, re-run on the merged head:
- the tongue rows and the notch rows at both scalars;
- the censuses at 1e-6, 1e-9 and 1e-12;
- PR 9056's row (`the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`);
- the drum, the tipped base, the mitre and the seam cylinder, alone.

Any verdict or census that moved is reported by name, with its cause.

## B. The band on each side is pinned by nothing (test gap, taken)

Both reviewers built mutant b and found it red on no row. It accepts, in `passes`' `side`, a station decided on one sign but not past the band, as a side. They built it on the negative side only (b), on the positive side only (b2), and in your table's wording (either side loose, at least one past the band). Each leaves every row green at both scalars, the control tongue included, which your table names as red. c (both loose) is red only on the dip no deeper than the band, and that row reads no setting at ε 1e-6.

Build a body whose crossing has ONE side past the band and the other inside it, in both orientations: a dip, or a tongue, whose one station stands deep and whose other stays under the band. On the head it must read not-`Crosses`. Pin what it reads by name: `Embedded`, or the budget refusal. Under b and under b2 it must read `Crosses`. Prefer a fast-set row (under 0.25 s alone as the gate selects it); if the only body you can find walks the budget, it is a slow-set row, listed in `.config/nextest.toml` and checked by `check-slow-set-names.py`. Correct the mutant table in the PR body to what was read: b and b2 red on the new row, and c and d on the dip no deeper than the band, which reads no setting at 1e-6. Spend at most 45 minutes. Else file it (EMBED, P2: the band on the sides is unguarded), give the mutant's definition and what you tried, and correct the table to "none".

## C. Sentences that say more than the code (taken)

C1. **editor-core `crates/editor-core/src/clearance.rs:1352-1353`**, `self_intersection`'s doc: "A crossing between two faces that share an edge is refused, not told." It is told now. Correct it, and take it out of the body's list of docs made true until it is true.

C2. **The mitre witness in the PR body is not the one the head prints.** On the head (f64) it is faces (1v1, 3v1), path (4.31969, 0.90855) → (4.31969, 1.21140), sides +0.0583773 / −0.0289135. The body's figures are a true crossing of the same body (one reviewer recomputed them from the fixture), but not the head's output. Paste what the merged head prints, from a run, and say which run it was.

C3. **Mutant c's argument.** The sentence "an edge stored ε off at a shallow angle crosses only the other face's carrier, outside its trim" is false. A wedge with face B stored 0.8ε off its edge has B's carrier cross A's along a line 8e-7 to 8e-3 m inside both trims. Replace the argument with what was measured: no counterexample was found. That covers 102 shallow wedges stored ±0.8ε off, the notch with its cone stored ±0.8ε off in four poses, and nine twisted tongues, all `Embedded` or refused under c. What keeps c off them is that the certificate certifies the pair in one or two splits before any side inside the band is read. State it as unshown, not as shown.

C4. **"A body the certificate certifies pays nothing"**, in the body and at `clearance.rs:2721-2724`. It is true per pair that certifies. A pair that splits on the way to a certified body pays the nine stations at each split. Say that, and give the measured cost:
- drum 1.06× and 1.09× in the reviewers' side-by-side runs;
- tipped base 1.6× (head 18.7 s, merge base 11.8 s), which replaces the body's "[1.8]";
- your own side-by-side re-time on the merged head.

At the call, cut the comment to the invariant; the cost goes in the body.

C5. **What is left to the budget.** `passes` returns `None` unless the CROSSED face is a plane or a cylinder (`chart_placement`). So a crossing through a cone, sphere or torus face is shown only the other way round, and one between two such faces not at all. The same holds for a pair the certificate answers `Cusp` or `Refuse`: it is never asked. And only the shortest opposite pair of the nine stations is tried. Say all of this:
- in the PR body ("Not built");
- in the closed row `a-crossing-between-faces-that-share-an-edge-is-refused-without-a-witness`;
- in the title and opening of `a-crossing-between-free-form-faces-that-meet-has-no-side-to-read` (keep its id; re-title it to what is left).

At `passes`, move the plane-or-cylinder test ahead of `implicit_of`, so no side is read only to be discarded, and say there why the restriction is `chart_placement`'s.

C6. **An unsaid reliance**: `Region::Whole` answers `Inside` for any cell, one holding the face's boundary included (`RegionMemo::ask`, `clearance.rs:4082`). The meeting set's placement is sound only because the crossed face is a trimmed plane or cylinder, whose placement is strict. State it at `passes` (or `chart_placement`), where a future carrier would break it. Add a `debug_assert!` if it is cheap.

C7. **`where_it_meets`' three raw band comparisons** (`injective.rs:17716-17718`) only widen the hull. Say so in one line at the site. Its doc's clause comparing a width in metres with the band ("halving it moves the hull's end by less than a band's worth") argues a cost: cut it, or give it a site.

C8. **Stale names and docs**:
- the carvetail row `the_carvetail_fold_is_refused_at_its_seam_and_never_holds` (`sweep/tests/self_intersection_proves_injectivity.rs:~570-590`): below 1e-7 it is `Budget { Pairs }` on the walls; rename it to what it pins;
- `assert_the_dip_crosses`' doc (`tongue_rows/rows.rs:594`) says "refused" and asserts `Crosses(SideChange)`;
- editor-core's sentence prints the negative side as a negative number "on the other" side: give the distance on each side without a sign that contradicts the words.

## D. One concept, one noun (taken)

The type is `SideChange`, the field that holds it is `passage`, editor-core's witness is `PassageWitness { passage }`, and `Embedding::Crosses`' doc says "a change of side (a passage)". In `PassageWitness`, `sides` is the two bodies while `passage.sides` is the two signed distances. Choose one noun for the concept across topo and editor-core, and give `sides` one meaning: rename whichever field is cheaper, for example the distances. The goldens move with it; re-baseline them and say which moved. The trace engine's `Passage` keeps its name.

## E. The witness downstream (taken, timeboxed)

The clause says the body is told that it crosses, "and where". `pncad::ClearanceOutcome::Crosses { sides }` drops the faces, the path and `at`. `pncad-py/src/py/value.rs:~1491` maps `Crosses` to five `None`s. Carry the faces and where (`at`, with the path if it is cheap) through pncad and pncad-py, with a row each that reads them back, and a stub update if the `.pyi` changes (`PNCAD_TY` is set for the session). Spend at most 45 minutes. Else file it (EMBED, P2: the API-level witness drops where), and say so in the body.

## F. Filings and small items

- `a-planes-chart-image-of-a-point-is-written-at-five-sites`: this PR's `chart_placement` adds a copy, and the file now has eight. Either fold `chart_placement`'s copy into an existing helper, or correct the row's count and site list to the head's. Your call; say which.
- The c and d guard (the dip no deeper than the band) costs a full budget walk to say "not `Crosses`" and reads nothing at 1e-6. Say both in its doc. If B's new row pins c as well, say which row then guards c.
- `the_pair_read` names its skips by a panic message's substring. Say in one line that a reworded message turns a skip red, which is the safe direction.
- `inside: &mut dyn FnMut(bool, …)` threads which face as a bare `bool` (`x_is_b`). Name it, with a two-variant enum or a named argument, if that takes under 15 minutes. Else leave it.

## Not taken

- The longer opposite pairs among the nine stations: that is a refusal against `Crosses`, never truth. It is said in C5, not built.
- Separating the routing's cost from the change of side's.

## Last

Gates on the final head:
- `scripts/gates/` whole, including ci.yml's `payload-rung-sweep.py --check` step;
- rustfmt;
- `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`;
- the doc gate;
- the endpoint census (`--run-ignored all --ignore-default-filter`);
- `scripts/check-fast-set-times.py` (0.25 s file-level, 1.0 s ceiling);
- `check-slow-set-names.py`;
- `work.py lint`.

Push, confirm a hosted run started on the head by its jobs, and read it when it lands. If the hosted slow set dies to runner shutdown (exit 143, the known class), run the slow-set selection locally on the final head and list it in the body. The PR body's gates line names the final head.
