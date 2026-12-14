# contact-depth (PR 8634): the last fix pass

Both reviewers read the fix pass at `1a793f283f`. One verdict is NOT-MERGEABLE-AS-IS on one demonstrated MAJOR the pass introduced (D1, below), and says it is APPROVE-WITH-FIXES once that is fixed. The other is APPROVE-WITH-FIXES with no MAJOR. Both say every first-round soundness item is fixed and pinned. They could not make `hair` or the guard-free `opening` certify a crossing, and they agree the held refusal cannot be broken. What follows is the adjudicated union. Their probe branches are `origin/embed/contact-depth-review-a95759-delta` (P1: `crates/topo/src/injective/review_probe_delta.rs`, mutants as `CD_MUTANT` run-time switches) and `origin/embed/contact-depth-review-375fb9` (P2). Take rows by re-typing or cherry-picking hunks; merge neither branch.

`docs/prompts/implementer-discipline.md` binds as before. Commit and push after each lettered item; no history rewrite; do not merge main (the stack takes it through its base). There is no further review round: I read your delta and the hosted run, and then the experiment row lands and the PR merges once its base allows. So the report matters. Keep it to at most 80 lines:
- per letter, what changed and the row names;
- each mutant BUILT and red by name, with the tree diffed clean after;
- the new head and the gates on it;
- the corrected PR body, PASTED whole.

Send it with `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`. Timebox the pass at about two and a half hours. Where a letter says "else file", file and move on.

## A. D1: a spline corner on its chart's own boundary refuses at once (MAJOR, DEMONSTRATED, new in the pass)

`corner_depth` builds a point `Presented` (`x: (x, x)`, `y: (y, y)`, `injective.rs:1920-1928`) and reads `cornered` and `corner_within` on it. Through `jet()` → `jet_on` → `hair(t, within)`, `within` is then the point's own range with no extent, so `hair` widens both ways. Where the corner sits on the knot domain's edge, that box leaves the domain, `NurbsSurface::rect_jet` returns `None`, `rect_jet` substitutes the whole space, and the point read fails: `Refuse(∞)` on a valid, exactly tangent contact. P1's probe `review_a_spline_corner_at_the_charts_own_corner` shows this for a bowl `z = (Δu² + Δv²)/2` against `z = 0` at the chart's corners (0,0) and (1,1) (`Refuse(inf)` ×4), with the interior (½,½) as the control (`Split`, then `Within`).

- **Fix at the cause, not the symptom.** Read the corner's point inside the cell's own presentation so `hair` widens inward, as `G` already is (P1: "G is read on the cell's presentation, so its hair box goes inward"), or have `cornered` take the box as `curving_on` does. Do not clamp a box that already left the domain. Say which in the body.
- **Sweep the class.** Find every other place a `Presented` (or a jet read) is built with a degenerate range. For each, say whether it can leave the domain and what it now does.
- **Rows.** Port the probe as a row at both corners and the interior control, `Within` at the small cells. Make it red under a mutant that restores the both-ways widening.

## B. Tests that cannot tell the point from the cell (both, DEMONSTRATED)

Mutant `k3` / `kc`, "the corner's at-once refusal read off the cell's `L` and `S` (or its whole read over the cell), not the point's", survives all ~720 topo rows. P2 also ran it on six sweep rows: the end-body probe, the kiss, the brick row, `a_box_over_the_cusp_line_answers_every_op` and both tangent-hole rows. That is the over-refusal direction, the "no body main certifies may refuse" risk. Add a corner row with a small non-zero rate whose point is within and whose first cell is not: it splits, then reads `Within`. `a_corner_leaving_its_separator_at_a_rate_is_read_by_its_depth` has only β = 0 and β = 1e-2; a β between them that does this is the candidate. It must be red under `kc` and stay under the fast-set bar.

## C. The refusal's words (both)

`say()` and the shell's cavity sentence read a finite radius as "could cross beside it deeper than ε". The tie also refuses with a finite radius when its bend is decided against tier 3's parting (`tied_parted`, `injective.rs:2251`), where no depth was read. `crease_rows::a_creases_curve_is_read_by_its_bend_and_its_depth`'s `away` case and `s1` on the brick row (radius 1.0) both print that sentence for a sign failure. The infinite-radius sentence also covers an uncertified κ, where no sign was read.

Make the refusal say which reading failed: the sign, the depth, or no certified curvature. The preferred way is a field on `EngineRefusal::TangentContact` that the sentences read. Pin each case with a row asserting its sentence.

## D. The count, the census and the body's numbers (both)

- `CONTACT_PIECES`' doc (`:1730-1739`) and the body: at 1, **three** rows move, each a `Within` control turned `Split`:
  - `a_posed_torus_on_its_top_circle_is_read_along_the_contact`;
  - `tied_rows::a_plane_leaving_a_seam_ruling_is_parted_by_the_cylinders_carrier`;
  - `tied_rows::a_side_along_a_seam_and_a_crease_is_not_read_at_second_order`.

  The same three moved on `39f4dd1b99`. Strike "on the frozen head no row moved, which both reviews measured".
- The census sentence: most of the reads that left were folded into helpers, not removed with readers. Only `Psi::lipschitz`'s two left with a reader. Say that.
- The base count: both reviewers count 720–721 rows for the five module filters where the body says 754. Re-count and give the command.
- `contact_depth`'s doc (`:1763`) writes the offset as `[−w/2, w/2]`; the code reads `iv(t) − [m, m]`. Make the doc say what the code does.

## E. One spelling, applied everywhere (both)

- `one_sign` is not used at every site that decides a sign. `opening` (`:2289`) and `lens_parts`' `past·n` test (`:14034`) still spell `definite_as(site, Margin::sign_of(x), Band::enclosure_sign())` in full. `departing`, `turn_read` and `graph_slope` are the same class. Route them all through it, or name at each site why not.
- `within_beside` calls `curves_off` and then `least_curvature`, which decides the same sign again. At the tie and the lens it is decided a third time before the call. Decide it once.
- `hair` widens with `few_ulps`, whose doc says every grant of it is an ε concession listed in the module docs. `hair` is a sound widening, not a concession. Give the widening its own name, or change the doc so it is true of both uses.

## F. The held refusal is plumbing for a case that cannot occur (both)

Both reviewers agree, by reading, that a tie is read only under `vertex_alone` (no shared edge near). They also agree that every later arm needs a shared edge near: the notch, the cusp, the seam and the vertex-alone planes. So no cell holds both a deep tie and another arm that parts it. `e1` is equivalent, `notch_apart`'s `held` arm (`:17762`) is dead, and `first_order`'s `held.or` (`:17596`) is unreachable.

Remove the plumbing. Return the tie's refusal at once, and state the invariant at the site: a tie is read only where no later arm can run, and the reason. If a cheap `debug_assert!` can hold that invariant, add one. Say in the body that this replaces item 5's mechanism, and why.

## G. Words and rows

- **The tie's bound in `the-contact-depth-has-no-must-refuse-body-on-the-live-path.md`** (P2's N-5). The bound Kε/4 does not depend on scale. "An angle of about 10⁻⁸ against a radius of about 5·10⁷ m at a 1 m arm" is the same case as 10⁻⁵ at a 1 mm arm with a relative radius of 50 m, for example two tangent arcs of 10 mm and 10.002 mm. Spend at most 45 minutes trying to build that must-refuse body on the live path:
  - if it builds and refuses `TangentContact`, land it as a row and close the filing's tie half;
  - else, rewrite the sentence to say the case is physical, and record what you tried.
- **`work/embed/a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3.md`** (P2, open) cites `self_intersection_spans`, which this unit removed. Close it as moot, or note it, with the reason.
- **Tier 3 still computes and keeps every face's edge runs and fan vertex runs** (`rest_facts.rs:170-171`, `:253`, `:590-593`; `validate.rs:8649`, `:8720`). Their only readers on the head are two test meters. `keep_fan_runs`' doc (`:250-252`) says a vertex without a run "reads no extent and is not certified", which is no longer true of anything. Correct the doc now. Then remove the computation with its test meters, if that is mechanical. Else file it (EMBED, P4) with the sites.
- **`.config/nextest.toml`**: wrap the new comment lines.

## H. The crescent tip is not a live wrong answer: re-band it

A trace lane read `a-sound-crescent-tip-body-carries-two-coincident-unshared-edges` on main (report: `embed/w3-briefs` `notes/crescent-tip-trace.md` @ `9125494a81`; read it in full).
- **What main reads.** Main reads all 24 Built unions `Refused(Budget(Pairs))` at the hole's shallow 3e-5 rad wedge (12v1,13v1 or 9v3,12v1), not `Crosses`.
- **The tip is a recorded tie.** The two edges at the tip are a confirmed `EdgeEdge` contact record, which tier 3′ and the gate confirm (Tier3Prime). That is the representation `[topology.tiers]` tier 3′ chose ("touch through distinct entities … any other touch is its contact record").
- **Why your probe read `Crosses`.** A records-free re-read reads every recorded tie as a meeting, by construction.
- **The row's two remedies.** Joining the edges, or refusing the op, would each revise ratified text. The gate that reads a confirmed record as a tie is EMBEDGATE's (PR 8650, merged; the at-rest gate's embedding question, in flight).

Close the row as not a defect, keeping its measurements and adding the trace's findings: the record, the census, the gate's tier. Say there that the two rows are witnesses for EMBEDGATE's gate. Correct the body's "Filed" line to match.

## Not taken

- **Folding `EndRead` / `EndExit` / `Depth` into one ladder.** Both reviewers note three enums for one ladder ("likely"). Not taken here. If F removes `Depth`'s held arm and that makes the fold mechanical, do it and say so.
- **The radius from the enclosure's largest magnitude** (first-round N1): unchanged, the reason holds.
- **The cusp's two points:** unchanged, the reason holds.

## Gates, on the final head

- `scripts/gates/` whole, `GATE_BASE=72682e4ba2`, including `payload-rung-sweep.py --check` (`StrangerPart` inherited);
- rustfmt;
- `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`;
- the doc gate;
- `python3 scripts/work.py lint`;
- the endpoint census (`--run-ignored all --ignore-default-filter`), repinned if a read moves;
- the fast-set bars: `scripts/check-fast-set-times.py`, 0.25 s file-level and 1.0 s ceiling, read by hand at your runner factor if the script refuses the box, and say so;
- `check-slow-set-names`;
- topo at ε default, 1e-6 and 1e-12;
- sweep's embedding modules with the slow set;
- the tour at default and 1e-12.

Then freeze and report.
