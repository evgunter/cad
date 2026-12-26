You review a pull request in evgunter/cad, a B-rep CAD kernel in Rust. You are its only reviewer. Write no fix to the unit's branch, and post nothing on GitHub.

THE UNIT. PR 10461, "shell: a split cuts a cone along its parabola or hyperbola". Branch shell/open-conic-split, frozen head 1aa829e5640700ac023a064faf1bd1bcc12e86eb. Review exactly that head: `git fetch origin shell/open-conic-split`, then check out the commit. Read the PR body, its comments, the diff (against its merge base with main, 968a62e49e), and as much of the surrounding files as you need. Letter M, a single full review: claims and style. crates/topo/src/splitting/join.rs (`open_conic_pairs`), crates/topo/src/chord_join.rs (`open_conic_arc`) and crates/geom-brep/src/intersect/conic_arc.rs are its heart.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md (the second half of this brief), docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), the parts of crates/geom-brep/README.md on C1 to C3 and of crates/topo/README.md on the split, and the tracker rows that the diff touches.

BACKGROUND. A plane that cuts a cone parallel to its axis, or to a generator, meets it in a hyperbola or a parabola, which are open curves. The Boolean builds those cuts since PR 10418; the split refused them. This PR lets the split join the points where the curve enters and leaves each face by the exact arc, and pairs the points along the curve where a face has more than two.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. Both halves are right. For cones, frusta and turned bodies of your own choice (narrow to nearly flat cones, both nappes, a cone cut to its apex, wedges of a cone, cones with holes, pockets, bosses and drilled walls, a cone united with other solids), cut by planes steeper than a generator and parallel to one, each half's volume agrees with a slice integral that does not come from the code under review, the two add up to the whole, and both pass every validity tier. Test points for membership near the arc too: a volume alone has passed wrong bodies in this repo.
2. `open_conic_pairs` pairs crossings rightly: by height along the branch, first with second, third with fourth. Attack: a face that the branch enters and leaves two, three and four times; a face with holes beside the arc; a face whose boundary runs along the arc for a stretch; a crossing at a vertex, at a seam, at a corner of three faces; two crossings at one point or within the band of each other.
3. Two crossings at one point are ordered by the one before them. No body here shows that the order matters. Find one, or show why none can. What happens where the pair at one point is the first?
4. The arc that touches a face from outside at one point only: the author has no body for it. Make one (a pocket or a boss tangent to the arc), on both sides of the plane. It must build right or refuse with a true sentence.
5. "An open curve has one arc between two of its points, so no departure picks it." Where the two points stand on two branches of one hyperbola, a pairing across the branches must be impossible or refuse. A plane that cuts both nappes of one body is the test.
6. `JoinError::OpenConicChord` now means that the arc could not be made. Each reader of it, and of `ApexSectionReading`, still says what is true: search for whoever relied on the old meaning, in prose too (tests, docs, the GUIDE, the Python binding, the viewer).
7. The halves can be used: split again across, beside and along the arc; unite, cut, offset a face, shell, tessellate, take the mass, move by 10 m and turn. Each works or refuses with a true sentence.
8. **Bodies read back from STEP.** Two of this repo's recent changes failed there only. Take each kind of body that you try natively, write it to STEP, read it back and split it; write the halves and read those back. The body says that a hyperbola's upper half refuses at import: is that the only loss, and is the row that it names the right one?
9. Near the parabola's tilt, and with the plane near the axis or the apex, at eps 1e-9, 1e-6 and 1.37e-12: each pose builds the right halves or refuses, and none switches between conics to a wrong body.
10. Nothing that main splits is lost or changed. Compare main (968a62e49e) and head on a random survey of your own that includes cuts in ellipses, circles and rulings.
11. The rows go red when the code is wrong. Mutate the height's sign, the pairing's parity, the branch that an arc is taken on, the arc's direction and the refusal's cause, and report which rows catch each.
12. The changed row `a_plane_grazing_a_short_ruling_at_an_apex_reads_the_ruling` now accepts another refusal at a finer eps. Is that refusal true, or does it hide a defect?

METHOD. Execute: write probes and mutants, and measure. Check volumes against references that do not come from the code under review. Use your own CARGO_TARGET_DIR outside the checkout, and build only the crates that you need. Do not repeat the whole battery that the body lists: spend the time on what it did not try. Put probes on a branch of your own, which your prompt names, and push it. Your commits carry no Co-Authored-By trailer. About one and a half to two hours is a normal length. Send what you have by then, and say what you did not reach.

ISOLATION. Until you have sent your report, do not fetch, open or read any `shell/review-*` branch, anything under `analysis/`, `docs/opus-first-log/`, `docs/dual-review-log/` or `docs/OPUS-FIRST-LOG.md`, or another session's transcript. If you glimpse any of it, say so in the report. Do not name your own model anywhere, and do not speculate about who or what wrote the code.

THE REPORT, at most 250 lines, sent as one message with the claude-code-remote `send_message` tool to session session_01VyvYnLKk5qkbVKjPSsczhp (load it with ToolSearch if needed), and also committed to your branch as REPORT.md:
- Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT.
- MAJOR, MINOR and NOTE findings, each with file and function, the failing input or the argument, DEMONSTRATED (say what you ran and what it gave) or BY-INSPECTION, and a confidence (sure, likely, unsure). A MAJOR is a defect that should block the merge.
- For each claim above: held, fell or not settled, and by what.
- Deviations from what the PR and its tracker rows say: reported or silent.
- The rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- A `## Style` section, as the style brief asks, naming the questions you exercised and the few findings that matter most.
- What you executed, what you did not, start and end time in UTC, and your token totals (input, output, cache write, cache read) summed from your own session transcript under ~/.claude/projects, counting each message id once. Write "missing" if you cannot read them.

Your branch is the one your prompt names.
