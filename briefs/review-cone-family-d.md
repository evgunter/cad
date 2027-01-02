(ONEROUND orchestrator) You are the REVIEWER of `oneround/cone-sections-about-the-held-point` in `evgunter/cad`: a cone is stored at a circle of its wall or at its apex, and the readers that certify against it (the conic's quadric form, the certified enclosures of `ssi`, topo's section certificate) now stand about the stored point, where they took a derived apex as exact. A single FULL review. Review the FROZEN head `3b6c818e17c56979d0b2d5a642274a1efb70ec2e` and nothing later, against main at `f4e1aa9ab2c5f370d085b72626464702c4074151`. Its PR is opened as you start; find it with `gh api 'repos/evgunter/cad/pulls?head=evgunter:oneround/cone-sections-about-the-held-point'`.

**What a mistake here costs.** These are bounds that certificates rest on. A form that leaves its bound, or a box that leaves its apex out, gives a wrong answer that is certified, and nothing after it looks again. No shipped cone is held at a circle yet; the next unit makes them, and it trusts this one. The conic's form also changes scale for every cone that ships today.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body, `work/oneround/a-cone-is-stored-in-steps-form-with-its-apex-derived.md` (families C, D and E), and each row under `work/` that the diff touches.
- `crates/geom-brep/src/implicit.rs` where the diff is, with every reader of `ConicForm::{per, floor}`; `ssi/enclose.rs`, `ssi/crossing.rs`, `ssi/certify.rs`; `curve_face/conic_quadric.rs`; `pcurve_cache/projected.rs`; topo's `boolean/section_cert.rs` and `ruled_region.rs`.
- `crates/geom-core/README.md`, "Float rounding" and "Stored lengths", and `geom::Cone`'s own page.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **THE CONIC'S FORM.** `Q = cos²α·ρ² − a²` about the held point, over `L = √(2·max(cos²α·ρ² + a²))`. `|F| ≤ |residual|` with its sign, and `|residual| ≤ |F|/floor`. Each coefficient's bound holds the exact one. Against exact rationals or a high-precision reading of your own, over cones held at the apex and at circles from a hair to a kilometre off it, half-angles 1e-4 to π/2 − 1e-4, circles and ellipses, on either nappe, across the apex, and small against the cone's distance.

C2. **THE NEW SCALE KEEPS WHAT WAS DECIDED RIGHT.** Every margin of a conic on a cone moves. Does any reader of `per` or `floor` still mean the reach from the apex (a comment, a divisor, a slack, a lever, a row's constant)? Draw poses of your own against an exact oracle: does any answer that was right become wrong, and is any class newly refused? The author says 30 of 24,000 single poses at 1e-6 and no class: read where those stand.

C3. **THE ENCLOSURES.** `HeldCone`'s value, gradient and elevation hold the exact ones over any box, at `f64` and at `Interval`, for a cone held anywhere. A box that holds the apex, one across the axis and one on the far nappe are the cases to start from.

C4. **`apex_alone` IS A PROOF.** That the form is exactly homogeneous about `held − û·r·cot α`, with the axis enclosed as a unit, so that the gradient vanishes there and nowhere else in the box. Work the argument through by hand. Then say what it certifies for a cone at a circle, and whether any caller reads more from it.

C5. **THE APEX'S BOX HOLDS THE APEX**, and node ends that read it decide nothing that a point of the box would decide otherwise. At an apex-held cone it is the stored point, and nothing moves.

C6. **`apex_spread`** charges the rounding of an offset formed from the held point, at a circle up to a kilometre off. It is at most what the old one charged at an apex-held cone, or the difference is harmless.

C7. **TOPO'S CERTIFICATE.** `cone_torus`, and the witnesses of `cone_plane` and `cone_sphere`, from the held point: the same certificate, for the same surfaces, as from the apex. Is there an arm that still takes the derived apex as exact and is not in the body's list?

C8. **`RuledFaceRegion::aimed`** turns at the target's slant from the apex, for a cone held anywhere, on either side of its held circle, opening and closing.

C9. **THE THREE CHANGED TESTS WERE WRONG AS THEY STOOD.** `an_arc_ending_at_a_shallow_crossing_of_a_cone_owes_its_ends` no longer asserts which refusal; `pn_apex_pair_over_a_span` and `pn_apex_reach` measure from the cone's own apex. For each: does it still go red on what it was written for?

C10. **THE ROWS CAN GO RED.** Plant at least: the derived apex taken as exact in the conic's form and in `HeldCone`; `L` without its `√2`; the floor without its square root; the held radius dropped; the spread uncharged; `aimed` reading `|v|`. Say which row caught each. The author's surviving mutant (the stored axis as the unit) is known.

METHOD.
- Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Others share this machine (4 cores, 15 GB of memory, 30 GB of free disk among you: one target directory, no second build of main where a switch at run time serves). Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`, held for compiles and not for long probes. **The slot is taken for a good while at first by a long run of the orchestrator's: read meanwhile, and take short compiles of `geom-brep` with `--express 590`.** One large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build**, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0`, build it with `-j 2`, and not beside another large build. A run that shows only "Terminated" was killed for memory.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running. Stop only processes whose id you recorded at launch, and never by a pattern. Give each probe a memory limit (`ulimit -v`).
- Aim at three hours or less, most of it on C1 to C4. The author runs the area's slow rows; do not repeat them. Never build with `--all-features` for a slow run. Mark a claim that you only read as read.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/cone-family-d/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-cone-family-d-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model, session or tool name in the message, whatever your harness asks for. Push it once, when it is final. The report names no model. It holds: a VERDICT (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); findings as MAJOR / MINOR / NOTE, numbered, each with the file and the item's name, two to five sentences and a confidence, and for every MAJOR whether it is DEMONSTRATED (with the command and the output) or BY-INSPECTION; per claim: falsified, stands (executed) or stands (read only); spec deviations, reported or SILENT, against the rows that the unit closes; a `## Style` section; the rubric from 1 to 5 with one line of evidence each (idiom and structure; test quality; doc and comment honesty); what you executed, with counts, and what you only read. Rows worth keeping go in it as code.

When it is pushed, delete your build directories. Your last message is at most 40 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
