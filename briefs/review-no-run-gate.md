**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/no-run-gate-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

Two stacked pull requests that land one right after the other, on top of the rest ask:

- **PR 8537**, `embed/no-run-gate`, at the frozen head `8aabd9489b5bfa5e1e0a7839bee9e00a14ffdba2`: whole. Read `git diff e0bf0052daed5e02f6d193ddfe98b9fad46f497f...8aabd9489b5bfa5e1e0a7839bee9e00a14ffdba2`. No review has read it.
- **PR 8634**, `embed/contact-depth`, at the frozen head `6e767eccfe37053c4033c2c37bdb4c4a090d900e`: only what is new since `1b22872a13`, which two reviews and two delta reviews have read: the horn's far end, `curving_on`, what the merges of main resolved, and the rows restated on the way.

Read both PR bodies; the rows `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question` and `beside-a-tangent-contact-the-certificate-reads-a-sign-and-a-depth` in `work/embed/`; `[topology.tiers]` in `docs/DESIGN.md`; `crates/topo/src/injective.rs` from `first_order` down, whole.

**Terms.**
- eps is the tolerance (1e-9 m by default); the **band** is eps to 10 eps.
- **The certificate** cuts two faces that meet into pairs of cells and proves of each pair that they meet only on what the faces share. A proof that is wrong is a silent wrong verdict.
- **The run**, or lever: a length kept for each face, by which main multiplies the sine at which the faces leave each other. The product had to pass the band before a pair was certified. These two take it out.
- **The asks** measure how far each part of a face's boundary stands from the other face. **The rest ask** is the one for an edge that meets what the two share: it comes back into the band, or it does not. **It is not in these two heads.** A branch that joins them with it, `embed/no-run-with-rests-scratch`, is being made and should be on the remote about an hour after you start. Ask your body probes of the rest there, and say of each result which tree it is from. Read that branch for nothing else: its merge is scratch and is not under review.

## What is settled

Ev ruled on PR 8452 that no length gates the certificate and that tier 3 keeps no run for the question, and on PR 8533 what is read beside a tangent contact. Review the work against those rulings, and not the rulings.

## What is at stake

**A body that crosses itself, or comes within the band of itself, reads `Embedded`.** On main the run refused some such bodies by accident of the lever. With it gone, each has to be refused by an ask, by name. A body that nothing refuses is a MAJOR; demonstrate it, with the body.

**A valid body that main holds is refused**: a MAJOR if a door of the kernel builds it, else a MINOR.

## Known already

- Both heads conflict with today's main in three files. One more merge follows the rest ask, and is read on its own.
- The rosters of `topo` and `editor-core` are red as on main. `briefs/main-red-1223.md` on `embed/w3-briefs` lists main's reds.
- 8537 alone refuses valid bodies that 8634 takes back, so the two land together. Ask a body of the pair of them, and of 8537 alone only for what its own argument says.
- The mutants of 8634's earlier rounds are defined in `notes/contact-depth-body-1b22872a13.md` on `embed/w3-briefs`.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The proof never needed the run.** For each arm of `first_order` that lost it, the sides alone put every common point on what the two cells share. State the argument for each yourself, with what "side" is decided from, before you read the module's.
2. **Whatever the run used to refuse and that is not valid, an ask refuses now**, naming it: a narrow arm, a taper, a wedge at any opening, a thin strip on its plate, an edge that leaves a shared vertex and comes back, a face with no edge in the band. Build families across the band's edge at several scales, turned, at both scalars. Look for the body that the lever caught and no ask is asked about: a curved face with no boundary part near is the first place to look.
3. **`OpensWithinBand` had no case left**: each body that it refused is refused otherwise if it is in the band, and is valid if not.
4. **At `f64` a side is decided at a rounding.** With no length to pass, how near zero may a sine be and still certify, and is it the true body's side? Say what stands behind it.
5. **The horn's far end** (PR 8634): the bound from below holds at every height, and a height not decided past the band claims nothing.
6. **The rows restated** say what is true: each one that pinned a refusal and now pins a certificate is of a body that is valid by closed form. Check them all.
7. **Cost**: a refused ask is held while the pair's walk goes on, and the walk ends later without the run. How much later, on bodies in the band that a door builds? The author has one row at 2.7 times.
8. **The rows can go red.** Re-run the author's mutants by their definitions. Your own: one arm's side read at no strict sign; the asks off, each alone; the horn read from its near end.
9. **The docs, the tracker rows and the PR bodies** say what is true on these heads.

## Runs

Reviewer runs are unique signal only: your probes and mutants, and the author's mutants re-run. One `CARGO_TARGET_DIR` outside the checkout; `CARGO_BUILD_JOBS=3` for sweep; one build at a time. Do not run the slow sets whole, and dispatch no hosted run. Launch a run longer than ten minutes detached and poll it. Push probes to your own branch only.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `NO RUN GATE REVIEW` and nothing else identifying.
