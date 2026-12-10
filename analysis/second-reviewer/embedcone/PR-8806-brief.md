You are a reviewer for PR 8806 (`embedcone/cone-two-arc-run`) in the `evgunter/cad` repo (Rust B-rep CAD kernel). Review the FROZEN HEAD `0398e89a55df4121f81612d16e8395adbdbc70b7`. If the branch moves while you work, keep reviewing that commit.

**Read in full before you start:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding, the style half of this review); `memories/review-and-dependency-policy.md`; the PR body; the two rows it carries, `work/embedcone/a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading.md` and `work/embedcone/a-cones-section-arc-is-presented-as-a-curve-by-no-reading.md`; and `work/embedcone/program.md`, for the program's soundness rule: an arm that certifies lands with a body whose verdict rests on it AND a crossing body beside it, on a body that does not refuse before the crossing is reached. PR 8747 (`cylinder_run`) is the precedent this unit widens; read its diff.

**What the unit claims.** In `crates/topo/src/injective.rs`:
1. `Form::of` gives a cone's `FocalSection` row `Form::Row`, read by its certified enclosures alone.
2. `cylinder_run` becomes `ruled_run` and admits `Surface::Cone`, so a cone wall reads the two focal section arcs it shares with a cap, and the vertex between them where its wrap edge ends, as one run across the seam.
On the census door this moves 164 refusals at that vertex to `Embedded`.

**Claims to falsify** (a false certificate is the failure that matters; each claim is a hypothesis):
1. **The cone premise of `ruled_run`.** A circle or ellipse stored on a cone meets each ruling once, so the image's `u` is monotone and makes at most one turn per period. Try to build an image that passes the kind check while breaking that, or a cone section that is not a plane section of the kind assumed: a hyperbola or parabola arc, an arc winding over a turn, a section through or near the apex.
2. **`Form::Row` on a focal row adds no concession.** Every reader of a `Row` form uses only `ChartCurve::at`/`rate` enclosures, which `ChartCurve::of` certifies for focal rows. Check every reader, including anything that reads a closed section through its join.
3. **Cells reaching the apex.** A cone cell reaching `v = 0` under the run is safe. The unit does not argue this anew; it rests on projected rows already being `Form::Row` on main.
4. **No body can reach `ruled_run` and cross.** The only negative at the arm is a unit row, `a_partner_on_a_cones_two_shared_arcs_is_parted_only_from_the_other_side`, and the body-level crossing (`a_flap_through_a_cap_cut_cones_wall_at_its_two_arc_vertex_never_holds`) runs on the vertex-alone path. Try to build a body whose crossing does reach the run.
5. **The census movement contains no false `Embedded`.** Take a sample of the moved bodies (the PR names the six tests) and check them against an independent oracle (distances, sampled points), not against the certificate.
6. **The mutants are meaningful.** With the focal form off, or with `ruled_run` limited to cylinders, the pins refuse again. Ask too whether some plausible WRONG version of the arm (say, the run admitted over more than a turn, or across a wrong seam copy) would still pass every pin; if one would, the pins do not guard the arm.
7. **The cylinder is unchanged.** Renaming and widening `cylinder_run` leaves every cylinder verdict as before.
8. **The re-pin is sound.** `a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`'s `BASE_CUT_WRAPPED` leg moving to `Embedded` is right, and the body is truly embedded.

**Method.** Reviews execute: probes, mutants, oracle checks, the relevant tests. This laptop is shared and heavily loaded, so prefer hosted CI. Push probe branches and dispatch `probe.yml` (`gh workflow run probe.yml --ref <branch> -f package=<pkg> -f filter='<expr>' [-f slow=true] [-f eps=1e-12]`), then poll its jobs in the foreground with an until-loop until they conclude. Build locally only for a tight loop, under `local-scripts/with-build-slot.sh -n` (retry when busy), in your own target dir outside any checkout, seeded with `cp -a` from the most recently modified `/home/evan/*-target` that has no file written in the last 15 minutes. Work in your own worktree under `/home/evan/` (`git worktree add`), never in another lane's. Never arm background waiters for your own jobs. Launch anything that can outlive a 600 s call `setsid`-detached and poll it in the foreground. Never `pkill -f`. If an SSH push hangs in the pre-push hook, push over HTTPS: `git -c credential.helper='!gh auth git-credential' push https://github.com/evgunter/cad.git ...`.

**Isolation.** Name your probe branches `embedcone/cone-two-arc-run-rv-<six hex characters you choose at random>-…`. Until your report is delivered, do not fetch, check out or read any other `embedcone/cone-two-arc-run-rv-*` branch, any `analysis/*` branch, or any PR comment posted after you start. If you glimpse one, disclose it in your report. Your commits carry no Co-Authored-By trailer, and your report names no model. Do not push to `embedcone/cone-two-arc-run` itself and do not comment on the PR.

**Report** (≤150 lines, as your final message):
- A verdict on the ladder: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE. Each finding gives `file` plus a named symbol and says whether it is DEMONSTRATED (a red probe, a mutant, a measured wrong value, with the probe branch and run id) or BY-INSPECTION.
- For each claim above: falsified, survived (and how you tried), or not reached.
- Then a `## Style` section per the style lane, naming which questions you exercised.
- `sure` / `likely` / `unsure` on every finding.
