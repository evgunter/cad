(ONEROUND orchestrator) You are the REVIEWER of `oneround/cone-held-at-its-circle` in `evgunter/cad`: step 1 of a cone stored at a circle beside its wall, with its apex derived. A FULL review. Review the FROZEN head `62aa88ccd5fe2d6684d83907e81674decb28f247` and nothing later, against `origin/main` at its merge base `465e6dda5c2` (`git diff 465e6dda5c2 62aa88ccd5f`). Its draft PR is being opened under that branch's name; find it with `gh api 'repos/evgunter/cad/pulls?state=open&head=evgunter:oneround/cone-held-at-its-circle'`.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body and comments, and the row `work/oneround/a-cone-is-stored-in-steps-form-with-its-apex-derived.md` at the frozen head.
- `crates/geom-core/README.md`, "Where a carrier is held", with "Float rounding".
- `crates/geom/src/surfaces/cone.rs` whole, and `Surface::Cone`'s old form on main.
- The implementer's brief: `briefs/cone-held-at-its-circle.md` on `oneround/briefs`.

THE CHANGE, SHORTLY. A cone was its apex, its axis and its slope. It is now a private-field `geom::Cone`: a frame at a held point, how it is held there (`ConeHold`: at the apex, a radius of exactly zero, or at a circle of a radius decided positive), and its slope. One formula covers both. Every mint still holds a cone at its apex, so **nothing is meant to change today**. The diff is 394 files, most of them a change of spelling. The steps after this one move the readers, and then the mints.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **No behaviour changes.** Do not take this from reading. Drive main and the head over one corpus of your own with cones in it (revolved, imported, drafted or lofted, offset, moved, mirrored, cut, unioned, meshed, exported), at 1e-9, 1e-6 and `test_utils::least_eps()`, and compare outcomes, refusals, digests, STEP bytes and mesh vertices bit for bit. The body names one place that may move by a last place: `mesh::join`'s `v`. Is it the only one? Does it change a mesh?

C2. **An added exact zero changes nothing but the sign of a zero**, and no reader turns on that sign. Follow it to `atan2`, `copysign`, a comparison of bits, a hash and a memo key. For `Interval`, `Dual` and `Sym`: what does `x + 0` do to the enclosure, the tangent and the form? The added nodes were not timed: time a symbolic row that is heavy in cones.

C3. **The formula is right for a cone held at a circle**, which no mint makes today, so no body shows it. For each method of `Cone` (point, jet, normal, foot, inverse chart, cover, meridian, elevation, gradient, image, bound, `above_apex`, `apex`, `apex_v`), check one cone held at its apex and at several circles against each other and against an oracle of your OWN, with walls from steep to nearly parallel to the axis, on either side of the apex, and with the held radius small against the reach.

C4. **`ConeHold` cannot lie.** Nothing outside its module makes a circle of radius zero or of a negative or undecided radius, or an apex with a radius. Look at serde, `Default`, the lifts to other scalars, `Clone` with a field changed, the public surface of `pncad` and the Python bindings.

C5. **The hold is not a second kind of cone.** Two records of one cone, held at different points, have to be one carrier wherever carriers are compared (`one_record`, coaxial and coincident cones, digests and memo keys, `Surface::data()`). Today nothing makes the second kind. Say which comparisons would fail when something does, and whether the row lists them.

C6. **The row's families A to E are complete**, E above all: readers that take `v` or a height as measured from the apex and name no apex. The next steps are cut from this list, and a reader missing from it would answer wrongly and say nothing. Search in ways that the row does not name: `v` compared with zero, `v` or `|v|` as a size, a chart rectangle of a cone, `sin`/`cos` of the half angle beside a parameter, tests and demos. One way is a build in which every revolved cone is held at a circle of its wall: run the fast sets of `geom-brep`, `topo` and `mesh` on it and sort what goes red by family.

C7. **The nappe** is one verdict wherever the cone is held, and today's margin where it is held at the apex.

C8. **The mutants**: the body says that 27 were each caught, before two merges of main. Take a sample at the head, and make five of your own where you would expect no row to look.

METHOD.
- Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout; the same for main at `465e6dda5c2`. Keep scripts, logs and notes in a directory of your own. Another agent may use this machine: every cargo command takes a slot, `local-scripts/with-build-slot.sh -- <command>`, and there is one large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build**: set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0` and build it with `-j 2`. A run that shows only "Terminated" was killed for memory.
- Confirm a `Compiling <crate>` line before you trust a run. What can outlive 600 s runs under `setsid`, its output in a file, polled in the foreground. Never end your turn with work running.
- The implementer reports the fast sets of geom (958) and geom-brep (4,577) green at this head; those of topo, sweep, mesh, step-import, step-export, verbs, editor-core and pncad, and the slow cone rows, are running on their machine. Do not repeat them on the head as it is. Spend your time on C1, C3 and C6.
- Never build with `--all-features` for a slow run.
- Mark a claim that you only read as read. Rows worth keeping go in your report as code that the fix pass can lift.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, post nothing.

THE REPORT. Write `review/cone-held-step-1/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-cone-held-step-1-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it once, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Deviations from the implementer's brief: reported, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected. For the spelling changes, judge the pattern and not each site.
- What you executed, with counts, and what you only read.

When it is pushed, delete your build directories. Your last message is at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
