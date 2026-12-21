You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 9719 (`boxfinish/plate-past-the-junction`), at the FROZEN HEAD named in your dispatch message: check that commit out and review it, whatever the branch does later. Another reviewer reads the same head with the same brief, independently.

This is a FULL review: claims to falsify, and the style lane. The change sits on check 7, the at-rest gate that refuses a body whose volume is not certified positive, so spend most of your time on soundness.

**The setting.** The two-parameter plate (a square plate with a hole, over a box of radius and offset at `Sym<Interval>`) stopped short of certifying at three places. The PR lifts all three:
1. **Containment by a chosen ray.** A ray straddled the hole's centre over the box. Now a loop of arcs on one circle is read as its disc (`circle_side`, PROFILE's ground).
2. **A perfect square enclosed term by term.** `radial_sag`'s `select_le_zero(q₀·q₁)` took no arm. Now a straddling perfect square is read through its root (SYM's ground).
3. **Check 7's volume over a box.** The interval re-derivation bracketed each coordinate and dropped what the faces share: at one box it read `[−1.80, 4.72]` against a truth of `[1.29, 1.64]`. This was decided as a design fork, without Ev: at an enclosing scalar (`Interval`, `Sym<Interval>`), check 7 reads the role walk's own sum through the scalar's own sign read (at `Sym<Interval>`, the read door, E12). The re-derivation certifies only at rounding scalars (`f64`, `Sym<f64>`).
   - The choice is a policy constant, `AtRestPolicy::VOLUME_SIGN` (`OwnSum` / `Rederived` / `AtBase`), matched in `Round::certify`, `Round::interval_volume` and `deciding_walk`.
   - `walked_closed_form` is deleted.
   - The record keeps the name `positive_volume_exact` at every certifying scalar.
   - A quadrature bracket is read as one value, its hull (`SpanLocate::enclosure_hull`), at this read only.

**Reach lost, by ruling.** Check 7 now decides a tilted cut's subtract volume that used to be undecided. The drive then compares leaves it used to bisect, and they part at the Boolean's pair walk (ATTEMPTS' P1 row). Six tilted-cut rows lose certified leaves to `Parted` refusals and are re-pinned. The orchestrator ruled to land with that named.

## Read first, in full
- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding. Your report names which of its questions you exercised, and carries `sure` / `likely` / `unsure` on every finding.
- `memories/review-and-dependency-policy.md`, `memories/output-stability-as-justification.md`, `memories/refusal-text-is-not-cause.md`.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `docs/DESIGN.md` `[loud-failure]` and `[failure.taxonomy]`. `docs/ERROR-DESIGN.md` E6 and E12. `crates/geom-brep/README.md` `[geom-brep.face-anchored.plane]`.
- On branch `boxfinish/briefs`: the unit's brief `probe/briefs/unit-plate-past-the-junction.md`, and the decision `probe/briefs/plate-check-7-decided.md`.
- The PR: its body and its comments, and its diff against the merge base with `origin/main`. The body is the author's account and this brief is the dispatcher's: both are hypotheses to check against the tree, and correcting either is a finding.

## Claims to falsify
1. **Check 7's own-sum read is sound over a box.** Over every member of the box, the walk's own sum must enclose that member's volume. Then a sign the scalar's read certifies holds for every member.
   - Find a box and a body on which check 7 certifies a positive volume while some member's volume is at or below zero, or not what the walk encloses. That is a MAJOR; DEMONSTRATED if you build it.
   - Try bodies whose faces share terms across the box (the plate, a drum, a cut cylinder, a sphere cap), a box that straddles a degeneracy (the hole touching the plate's edge), and the quadrature faces.
2. **The hull is sound.** A quadrature `Bracket` read as `enclosure_hull(lo, hi)`: does the bracket enclose the quadrature's true error, so its hull encloses the flux? At `Sym`, a `Hull` node is read as the hull of its two kids' door readings. Is the correlation dropped there only where a sign read does not need it?
3. **The policy reaches every reader.**
   - Find a path that still re-derives at an enclosing scalar, or reads its own sum at a rounding scalar: `rederive`, `rederive_faces`, `outward_volume`, the relation steps (`AtMost`, `AtLeast`, `Contains`).
   - A dual is said to be unchanged. Check it.
4. **The record.**
   - `positive_volume_exact` is recorded once per check at every certifying scalar, so a witness and its point replay record alike. Re-run the parity rows (`witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents`).
   - Mutate: walk names back, the bracket read end by end. Say which row reds.
5. **The two lifted stops.**
   - `circle_side`: a loop of arcs on one circle read as its disc. Try arcs that wind twice, a loop that is not the whole circle, arcs on two coincident-but-distinct carriers, and a loop on a circle whose radius box straddles zero.
   - The perfect square read through its root: how is "perfect square" recognised? A misrecognised non-square read through a root would give a wrong sign. Try near-squares and squares of sums with shared terms.
   - Each is a soundness question in another program's territory, claimed on its log.
6. **Nothing honest is lost but what the body names.**
   - Re-take a slice on the merge base and the head and diff the verdicts: the tilted-cut rows, the plate, sweep's `volume_premises`, topo's tier-3 rows and an editor-core at-rest slice.
   - Every lost leaf must be `Parted` with no flip, and every other move explained. A certified leaf lost to anything but the pair walk's parting is a finding.
7. **The loosened row.** sweep's sphere row now asks that the box's bracket and each `f64` member's outward bracket *meet*, where it asked that one *hold* the other.
   - Meeting is necessary, not sufficient. Is there a stronger true assertion, for example the box's bracket holding each member's volume read tighter, or exactly?
   - If the walk sum is narrower than a member's outward re-derivation "by ulps", does the box's bracket still hold each member's true volume?
8. **Cost.** Check 7 at `Sym<Interval>` now reads through the read door on every at-rest check. Measure the plate's drive and one heavy at-rest fixture (a fillet or die row that fits in memory) for time and peak memory, on the base and the head. The author found four rows killed at 13.6 GB on both, so the cost is not claimed to move; check it.
9. **The text.**
   - `Round`, `certify_role`, `rederive`, `deciding_walk`, `PLUS_V_EXACT` and `VolumeSignRead`'s docs.
   - The README sentence: is it a re-wording that follows the code, or a new decision?
   - The re-pinned rows' docs and the filed GREEN row: does each say what is true?

## How to work
- Your checkout may be shallow: run `git fetch --unshallow origin` before any `git merge-base`.
- Use your own target directories outside the checkout (`CARGO_TARGET_DIR=/home/user/review-plate-target`, and a second for the merge-base tree). Set `CARGO_INCREMENTAL=0`. CI's profile is `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1` with `line-tables-only` debug. Some rows need `RUST_MIN_STACK=8388608`.
- Use your own scratch directory (`/home/user/review-plate-scratch`), never the shared session scratchpad.
- Launch any job that outlives a 600 s call `setsid`-detached, and poll it in the foreground. Never end a turn with a job or a wait pending.
- Mind memory and disk:
  - build ONE job at a time (`-j1` for the large crates), and run tests with `--test-threads 2` in editor-core;
  - several editor-core rows need more than this container's 13.6 GB, so skip them by name, and don't run that suite whole;
  - delete target directories you no longer need.
- GitHub: `gh api` REST only (`gh pr …` porcelain is refused here), for reading.
- Main's slow set is red today on `certified_endpoint_census` (GREEN-held drift in `sym.rs`, `along.rs` and `injective.rs`). A red you meet is the PR's only if it is green on the merge base.
- Execute: probes, mutants, a differential of your own. A claim you only read is reported as read.
- NO Co-Authored-By trailer in anything you commit. Do not name yourself, your model, any model or any lane, anywhere. No email addresses or personal identifiers.
- A reviewer's useful rows go into the suite as ordinary tests. Push yours to the branch named in your dispatch message, and name each with what it is red under.

## The report
- First, within ten minutes of reading this: one line to the orchestrator with your estimate of the time to the report.
- Then ONE message with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed; `session_id: session_013QoYWYDafoXFXBkoDoWM5w`), ≤150 lines:
  - the verdict first (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
  - MAJOR / MINOR / NOTE findings, each marked DEMONSTRATED or BY-INSPECTION, with its `file` and name;
  - spec deviations, reported vs silent;
  - the rubric: idiom/structure, test quality, doc/comment honesty, each 1–5 with one line of evidence;
  - a `## Style` section, per the style lane;
  - what you executed;
  - the rows you pushed.
- Then hold for a delta read.
