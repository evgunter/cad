#!/usr/bin/env bash
# Shared rustdoc gate — the SINGLE implementation, called whole by
# .github/workflows/nightly.yml's `rustdoc-roots` job, which runs
# `--selftest` first, and as `--workspace-pass` (pass 1 alone) by
# .github/workflows/ci.yml's `lint` job.
#
# WHY THIS GATE EXISTS (#465). `cargo check` and `cargo clippy -- -D
# warnings` are both SILENT about broken documentation: the relevant
# lints (rustdoc::broken_intra_doc_links and friends) are RUSTDOC lints,
# emitted only when rustdoc actually builds the docs. `cargo test --doc`
# is not a substitute — it executes doc EXAMPLES and says nothing about
# whether the prose renders. `missing_docs` is caught, because it is a
# rustc lint that clippy sees, which makes the coverage look better than
# it is.
#
# The failure that surfaced this (PR #463): reflowing a doc comment put
# `> 0` at the start of a line, markdown read the leading `>` as a
# blockquote, the enclosing code span terminated early, and `knots[span]`
# became an unresolved intra-doc link. The gate was green. In a codebase
# where the invariant argument lives in the doc comments, prose that
# quietly stops rendering is a real loss.
#
# --document-private-items is deliberate: much of the load-bearing prose
# sits on private functions (span_offset, span_indices,
# RigidMotion::from_aim), and without the flag those are never rendered and
# never checked.
#
# WHY private_intra_doc_links IS ALLOWED. That lint fires when a public
# doc comment links to a private item, warning that the link "resolves
# only because you passed --document-private-items". Here that condition
# is not an accident, it is the configuration: this gate ALWAYS passes
# the flag, so those links always resolve in the docs this repo actually
# builds. Leaving the lint on would mean 82 warnings (an undated count of
# one run's output, re-taken by nothing — like the 12 above it, the
# argument turns on the warnings existing at all and on what silencing
# them would cost, never on how many there were) whose only remedy is
# to stop linking public prose to the private functions it is about —
# exactly backwards for a codebase whose private helpers carry the
# argument. Whether to reinstate it (and render two doc sets, public and
# private) is banked as its own question: issue #519.
#
# COVERAGE: EVERY CARGO MANIFEST THE REPOSITORY TRACKS, IN TWO PASSES.
# `cargo doc --workspace` sees workspace MEMBERS, and the root manifest
# excludes `benches`, `demos`, `font-readers`, `tools` and
# `interval-transcendentals` — ten more cargo roots (`benches`,
# `demos/tour`, `demos/wild`, `font-readers/harfrust-0.12.0`,
# `font-readers/harfrust-0.16.2`, `font-readers/native-check`,
# `tools/k-lint`, `tools/tess-lint`, `tools/tess-meter`,
# `interval-transcendentals`) whose prose that pass cannot reach. So the
# gate runs the workspace pass and then one `--no-deps` pass per
# manifest the workspace pass did not cover. The two sets are
# complementary BY CONSTRUCTION: `cargo metadata` answers which
# manifests `--workspace` just documented, `git ls-files` answers which
# exist, and every manifest lands in exactly one pass. The ten is not
# load-bearing — the list is derived, and the success line reports the
# count the run actually saw — but a number written here that disagrees
# with the run is the drift this gate is about, so it is spelled out
# rather than summarised.
#
# A THIRD PASS re-documents a DERIVED SUBSET of those same roots under
# the one feature selection the two above cannot express; see the
# `not(feature)` section below. It adds no manifest to the coverage set.
#
# ONE MODE: ALL THREE PASSES, EVERY ROOT, EVERY CALLER. The nightly
# `rustdoc-roots` job and a developer at a prompt run the same thing.
# A reduced mode would be a second gate wearing this one's name — the
# caller that forgot to ask for the full form would get a subset reading
# as the whole — so the only flags here narrow WHAT IS DOCUMENTED for a
# stated reason (`--skip-viewer-toolkit`, Ev's viewer-CI-posture ruling)
# rather than HOW MUCH of the gate runs.
#
# WHY THE PASSES CANNOT BE SPLIT ACROSS CADENCES, which is the shape a
# reader reaches for when this job's wall clock is the question: passes 2
# and 3 carry this file's ABSENCE detectors — the two readers below,
# which refuse to report green over a tree they could not read, and the
# derived root list whose whole subject is a root falling silently out of
# coverage. A detector of absence reports the same green when it does not
# run at all, so it is worth nothing on a cadence. The gate's wall clock
# is not the run's anyway: `fmt` hangs off the change filter in parallel,
# beside the serial build -> test chain that sets the run's length.
#
# THE SELF-TEST IS WHAT MAKES ALL OF THAT A CHECKED CLAIM, in both
# directions: the script's `-D warnings`, its `--document-private-items`,
# its `--bins --examples` invocation, its per-root feature choice and
# each of its three passes can be dropped and leave it green over a
# broken tree.
#
# THE ROOT LIST IS DERIVED AND MUST STAY DERIVED. A literal list here
# would be a hand-written roster, and a hand-written roster drifts: a
# root added to `workspace.exclude` and forgotten here would be a tree
# nothing documents, reading as covered. Deriving it from MEMBERSHIP
# rather than from parsing `exclude` is the stronger of the two
# available derivations — it is a statement about what the workspace
# pass actually covered, so a root that is outside the workspace for
# some reason other than `exclude` (a nested `[workspace]` table nobody
# listed) is covered too, and a renamed or restructured field cannot
# make the gate go quiet.
#
# DERIVED FROM THE REPOSITORY, NOT FROM THE FILESYSTEM. The other half
# of the derivation — which manifests EXIST — is `git ls-files`, the
# same instrument scripts/gates/ uses to decide what is in scope. A
# `find` over the checkout answers a different question, and answers it
# wrong: a working checkout grows directories that are not this repo's
# source, and this one grows a whole checkout per agent lane under
# `.claude/worktrees/`. Measured while writing this: 23 tracked
# manifests, 115 on disk. Every one of those 92 is outside the outer
# `cargo metadata`, so pass 2 would `cargo doc --manifest-path
# .claude/worktrees/agent-X/Cargo.toml` under DEFAULT features — which
# is the exact misread the `Cargo.toml` skip in the loop below exists
# to prevent, wearing a path prefix, ninety-two times over. THOSE THREE
# NUMBERS ARE ONE BOX ON ONE DAY AND NOTHING RE-TAKES THEM: 115 is a
# count of whatever worktrees happened to be checked out, so it is not a
# property of this repository at all and there is nothing a guard could
# assert. What IS invariant is the direction — untracked trees can only
# add manifests, never remove one — and the argument below rests on that
# and not on the gap being 92. Pruning the
# offending directory names is the weaker answer: the prune list has to
# grow every time the checkout learns to grow a new directory, and the
# gate is wrong-and-quiet in the interval. `git ls-files` cannot be
# defeated by a directory someone adds later, because an untracked tree
# is never source. Hosted CI never saw this — clean checkout, and the
# job `rm -rf`s `.claude` — but the local half runs where the worktrees
# live, which is the half that matters for a gate a developer is meant
# to run before pushing.
#
# The excluded roots went uncovered, and the hole was patched one root
# at a time: #709 moved ~1,050 lines of prose (that count is #709's, a
# one-shot reading of a diff and re-taken by nothing — the argument is
# that a whole crate's prose changed coverage class by MOVING, which is
# true at any size) from
# `crates/mesh/src/budget.rs` into `tools/tess-meter` — prose that went
# from covered to uncovered BY MOVING — and answered it with a `cargo
# doc` step hand-copied into that crate's `k-lint` row; #738 copied the
# step again for `tools/tess-lint`. Both copies are gone: this gate
# covers those two roots along with the other three, so a third copy is
# never the answer to a fourth root.
#
# FEATURES: --all-features EVERYWHERE, WITH ONE NAMED EXCEPTION.
#
# --all-features on the WORKSPACE pass, UNLIKE the clippy job. Clippy
# avoids it because a second feature selection in one job mixes two
# graphs into one cache entry, and `clippy (--all-features)` owns that
# selection. That reason does not reach here: rustdoc builds no test
# targets, and there is no second doc job. What the flag buys is real —
# under default features alone, every doc link into
# `#[cfg(feature = "probe")]` code (and, until RING-4 deleted it, into
# code behind the `interval` feature) resolves to nothing, so rustdoc
# reported 12 CORRECT links as broken while the prose on those items
# went unchecked entirely. Documenting the full feature set is also what
# docs.rs does by default.
#
# THAT 12 IS AN UNDATED ONE-TIME READING and it is left standing as one
# rather than re-taken: it is the population that existed when the flag
# was adopted, nothing re-measures it, and no run would go red if it were
# wrong today. The flag's argument does not turn on the magnitude — one
# correct link reported broken is the whole case — so the honest bucket
# here is a written reason and not a number kept alive. The SAME
# population counted from the other side IS dated and re-taken by hand:
# see the pass-3 lint paragraph below, which carries its count, its date
# and the site names, and says at the count why it is dated.
#
# THE EXCEPTION IS ONE ROOT, AND IT IS NAMED. `interval-transcendentals`
# is documented under DEFAULT features, a ruling this repo has already
# made once: interval.yml's `interval backend crate` job is "deliberately the
# crate's DEFAULT feature set: without `oracle-inari` there is no
# inari/gmp-mpfr-sys and no C toolchain in the graph". That crate's ONLY
# feature is that test-only oracle (its manifest: `src/` must never
# reference `inari` or this feature), so --all-features there would
# document not one extra line of `src/` while dragging the LGPL C build
# back into a doc job — the exact thing the exclusion exists to prevent.
#
# EVERY OTHER ROOT GETS --all-features, and the exception list is the
# way round it is for a reason. The LGPL argument above justifies
# exactly one root; applying it to all six was one root's argument
# stretched over five others, and it cost coverage. Of the six, only two
# declare features at all, and the second is `demos/tour`, whose `probe`
# and `budget` gate the tour's OWN `src/probe.rs` and its dispatch — not
# only the kernel features they forward. Under default features that
# file's prose was documented by NOTHING. So the default here is the
# same flag pass 1 uses and docs.rs uses, and the exception carries its
# reason at the constant. A further root added tomorrow gets the
# covering treatment without anyone remembering to ask; the one root
# that must not is spelled out where a reader trips over it.
#
# WHAT --all-features CANNOT SEE: THE `not(feature)` HALF, AND PASS 3.
#
# Features are additive, so `--all-features` compiles the `feature = F`
# half of every paired module and NEVER the `not(feature = F)` half.
# Those halves are ordinary source carrying ordinary prose, and until
# pass 3 existed the only instrument that would report their doc errors
# was the one instrument that never compiled them: three live rustdoc
# errors sat in `crates/mesh/src/budget.rs`'s `mod inert` with every
# gate green. Widening the FLAG cannot reach them — there is no feature
# selection that compiles both halves of a `cfg`/`not(cfg)` pair — so
# the coverage has to come from a second SELECTION, which is a second
# pass.
#
# THIS IS AN INSTANCE OF *"what the instruments cannot see"* (`D41`,
# `D64`), and the lineage is written here because it is the reason the
# pass exists at all rather than a three-line prose fix: CORRECTING THE
# THREE LINKS ALONE WOULD HAVE HIDDEN THE BLIND SPOT RATHER THAN CLOSED
# IT — the next `not(feature)` module inherits it silently, and nothing
# in the tree would say so. A gate that cannot see a shape does not
# announce the shape; it announces nothing, which is why the closing
# work is the pass and the link fix is its consequence.
#
# PASS 3 IS `--no-default-features`, OVER THE ROOTS THAT NEED IT, AND
# THE ROOT LIST IS DERIVED. `inert_half_roots` greps the tracked Rust
# sources for the `cfg(not(feature` shape and reports the nearest
# tracked manifest above each hit — the same `git ls-files` oracle the
# rest of this gate derives from, for the same reason: a hand-written
# list of "crates with a paired module" is a roster, and this file
# already argues at length about what rosters do. A root with no such
# module is not documented a second time, which is what keeps the cost
# proportional to the shape rather than to the workspace.
#
# WHY `--no-default-features` AND NOT "ALL FEATURES BUT F". The precise
# complement — one pass per (root, F) pair, at every feature except F —
# is what a reader reaches for first, and it is both dearer (six passes
# here rather than five roots' worth) and no more honest, because the
# lint it would save is allowed below anyway. `--no-default-features` is
# also the maximal selection: it compiles the `not(F)` half of EVERY
# paired module in the root at once, including one whose F a crate later
# moves into its own `default` list, where "default features" would
# quietly stop compiling that half again.
#
# AND `rustdoc::broken_intra_doc_links` IS ALLOWED IN PASS 3 — ONLY
# THERE, AND THIS IS THE COST OF THE WIDENING RATHER THAN A TIDINESS
# FLAG. With F off, every link into F-gated code is unresolvable BY
# CONSTRUCTION. RE-MEASURED 2026-09-04, on the derived root set of that
# date (seven roots): a `-D warnings` pass 3 reddens 25 CORRECT link
# SITES over 15 identifiers, in FOUR roots. AN IDENTIFIER IS A LINK
# SPELLING (`Probe` and `crate::Probe` are two, which is how rustdoc
# reports them), and the enumeration below is COMPLETE, not
# illustrative: `geom-core` ×15 over eight (`Interval`, `DualInterval`,
# `Probe`, `start_recording`, `take_samples`, `crate::Interval`,
# `crate::Probe`, `crate::Interval::sign_within`, across `dual.rs`,
# `k_stats.rs`, `real.rs` and `sym.rs`), `editor-core` ×7 over five
# (`crate::clearance`, `crate::clearance::min_separation`,
# `crate::clearance::FaceScope`, `crate::report`, `geom_core::Interval`,
# across `measure.rs`, `eval/measure.rs` and `eval/mod.rs`), `topo` ×2
# over one (`SweepStrategy::Idealized`, `boolean/mod.rs` and
# `boolean/reduce.rs`) and `sweep` ×1 over one
# (`ring_clearance_for_tests`, `blend/surgery.rs`). Line numbers are
# deliberately NOT carried: they are the half of a citation that rots
# fastest, and the 2026-08-31 reading this supersedes had already
# drifted one (`boolean/mod.rs:27` is now `:31`) with nothing saying so.
#
# THE POPULATION GREW AND SPREAD, AND THE LIKE-FOR-LIKE PAIR IS SITES —
# 15 on 2026-08-31 and 25 now, two roots then and four now, both over
# the whole derived root set. The identifier figures are NOT comparable
# and nothing rests on them: the superseded "five" was `geom-core`'s
# share alone (its two-root total was six) and collapsed spellings this
# reading counts apart. What the growth is evidence of cuts both ways
# and both are said: it strengthens the case for ALLOWING the lint here,
# and it is a reading of how fast an UNWATCHED number rots — 67% in five
# days, into two roots it was not in, with nothing going red. The second
# is not an argument for a register; §Q6/#651 draws that line, and the
# lint's case does not turn on the magnitude.
#
# IT IS THE SAME FALSE-POSITIVE POPULATION the FEATURES paragraph above
# adopted --all-features to kill, arriving from the other side. Reds on
# prose that is correct under the gate's own primary selection are how a
# gate gets routed around, so the lint that cannot tell "this link is
# broken" from "this link's target is in the other half" is off in this
# pass. The count and the names are DATED because they are a reading of
# the tree and not a property of it: a number written here that
# disagrees with the run is the drift this gate is about, which is the
# same rule the root count above obeys.
#
# THE PER-ROOT DENY LIST, CONSIDERED AND REJECTED. Allowing the lint on
# the roots that carry cross-half prose today looks tighter and is
# worse: it makes the LINT SET a function of which crate currently
# happens to have such prose, so the first correct cross-half link
# written in `mesh` reds for being correct, and the remedy a reader
# reaches for at 2am is to delete the link. A blind spot that is uniform
# is one sentence; a blind spot that is per-root is a roster, and the
# paragraphs above are about rosters. THAT IS NOW MEASURED RATHER THAN
# PREDICTED: `geom-core, topo` when the list was rejected on 2026-08-31,
# `geom-core, topo, editor-core, sweep` today — the roster drifted
# inside five days, in a tree where nothing was trying to make it.
#
# THE BLIND SPOT THAT LEAVES, NAMED, AND ACCEPTED PERMANENTLY (issue
# #1317, answered 2026-09-04): a
# genuinely broken intra-doc link written INSIDE a `not(feature)` half
# is still reported by nothing. The lint is on in pass 1 and pass 2, so
# it covers the whole tree under --all-features and only this one shape
# escapes it. What pass 3 does catch there is every OTHER rustdoc lint —
# the live instance was three `rustdoc::redundant_explicit_links`, and
# malformed markdown, bare URLs, invalid HTML and unportable syntax are
# the rest — plus the thing no lint states: the half now COMPILES in a
# doc build, so prose on an item that stopped existing is a hard error
# rather than a silence.
#
# ACCEPTED, AND NOT DEFERRED, BECAUSE THE DIFFERENTIAL RUN BANKED AS
# THE ALTERNATIVE CANNOT WORK — derived here so the next reader does
# not re-reach for it. The idea was to document each root at BOTH
# selections and red only on a site both runs report. What kills it is
# that the two runs never see the same site: a link inside a `not(F)`
# half is reported at
# `--no-default-features`; at `--all-features` its ENCLOSING ITEM is not
# compiled, so rustdoc says nothing about it — not "resolved", nothing.
# The intersection therefore contains none of the sites the differential
# was for, and its difference is the whole 25-site false-positive
# population above. THAT ARGUMENT IS THE WHOLE OF IT and stands alone.
#
# A SECOND ARGUMENT STOOD HERE AND WAS FALSE; it is corrected rather
# than deleted, because a wrong reason removed without a trace is one
# the next reader re-derives. It read "features are additive, so no
# selection compiles the `not(F)` half while the `F` half's targets
# exist". Additivity constrains ONE crate's own feature set and not a
# DEPENDENCY's, which cargo lets you set independently: measured
# 2026-09-04, `cargo doc -p editor-core --no-default-features --features
# geom-core/interval` compiled editor-core with its own `interval` OFF
# while `geom_core::Interval` existed, 7 unresolved sites down to 6 — and
# that feature forwarding was the shape this workspace was built out of
# (`probe` and `budget` still are). Only the intra-crate claim survives, and
# the differential does not need it.
#
# A `--output-format json` census at --all-features could
# answer "does this NAME exist in the crate" but not "does this LINK
# resolve" — intra-doc resolution is scope-sensitive, so a name check
# both over- and under-approximates it, and it would buy the format
# instability that is its own open question. So the hole is one
# sentence, uniform, said here and once more where a contributor meets
# it (README's build block), rather than a second instrument. THE README
# DOES NOT RESTATE THIS COUNT: it carries its own reader's reading —
# default features, public items — which is a different population,
# dated there.
#
# THE SIBLING AXIS, ANSWERED AT THE SAME TIME AND BY MEASUREMENT:
# `#[cfg(not(debug_assertions))]`. Banked as a cost question — "covering
# it means a `--release` doc pass" — it is not one, because THAT PASS
# WOULD READ NOTHING. Measured on rustc (1.97.0,
# 2026-09-04): cargo passes no `-C debug-assertions` to rustdoc at all,
# so `cargo doc --release` skips the `not` half exactly as dev does; and
# rustdoc IGNORES the flag handed to it directly, where rustc under it
# compiles that half (probe: a `#[cfg(not(debug_assertions))]
# compile_error!`, firing for rustc and never for rustdoc). No rustdoc
# invocation reaches this axis, so no pass can be written that does. A
# SECOND, INDEPENDENT reason on THIS tree: the root `[profile.release]`
# sets `debug-assertions = true`.
#
# WHAT IT WOULD HAVE COST, since the point of measuring was to decide:
# +81.0 s cold / +40.1 s warm for a fourth pass over the workspace less
# `viewer`, +25.1 s / +3.3 s for the minimal derived selection
# (`-p geom-core -p topo`) — 4 vCPU / 15 GB, the public repo's
# standard-runner class, `doc_pass`'s two-invocation shape, cold being
# the first build at that profile's fingerprints. Free minutes make it
# affordable; it is still not worth a second, the coverage being zero.
#
# AND THE AXIS IS NOT UNCOVERED, WHICH IS THE OTHER HALF OF THE ANSWER.
# Swept 2026-09-04, same family matcher this file's `not(feature)`
# derivation uses: 14 `#[cfg(not(debug_assertions))]` ATTRIBUTES
# (`crates/geom-core/src/spline/knots.rs` ×1,
# `crates/topo/src/review_d18.rs` ×11,
# `crates/topo/src/review_m1_pr2/release_corruption.rs` ×2), plus two
# hits of the shape inside `//!` prose — the 2026-08-31 reading of "16"
# was the raw grep, attributes and prose together. THIRTEEN OF THE
# FOURTEEN ARE INSIDE `#[cfg(test)]` MODULES (`crates/topo/src/lib.rs`
# gates both), which no `cargo doc` compiles at ANY profile, so a
# working `--release` pass would not have read them either; the
# fourteenth is a bare expression block in a function body, which
# rustdoc does not document. ALL FOURTEEN ARE TYPE-CHECKED TODAY, by
# nightly.yml's `corrupt-input suites, release profile` job — it pins
# `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS: "false"` over the whole graph
# precisely so those halves compile.
#
# THAT IS ABOUT THESE FOURTEEN, NOT ABOUT THE AXIS. The job's reach is
# `-p topo --lib` plus topo's closure (`bvh`, `geom`, `geom-brep`,
# `geom-core`), and all fourteen happen to sit inside it today; a
# FIFTEENTH in `mesh`, `sweep`, `editor-core`, `viewer` or `step-*`
# would be compiled by no job at debug-assertions-off AND read by no doc
# pass, with nothing going red. So: owned by that job WHERE IT REACHES,
# owned by nothing outside topo's closure — today's tree, dated like the
# counts above.
#
# THE LATENCY IS NOT "no prose behind the cfg", which the earlier
# reading said: items behind this cfg DO carry prose, three of them with
# intra-doc links in it (`review_d18`'s `OPS`, `tear_landed`, `hammer`).
# It is latent because all of those sit inside `#[cfg(test)]`, unread
# for a SECOND reason, and the one site outside documents nothing. An
# item outside `cfg(test)` growing prose behind this cfg is what no gate
# would say anything about, and it does not exist today. The two
# selftest arms below pin the mechanism so this stays a decision rather
# than a forgetting.
#
# `#[cfg(test)]` MODULES ARE OUTSIDE THIS GATE'S POPULATION, at every
# pass: rustdoc builds at the host cfg, so no pass compiles a test
# module, and an intra-doc link written inside one is never resolved. A
# green here says every link OUTSIDE test modules resolves, not every
# link. The witness: a dangling name in `crates/pncad-py/src/tests.rs`
# sat two commits with the gate green (2026-09-16). A `--cfg test` pass
# is declined for pass 3's reason, priced below: it is a distinct feature
# unification sharing almost no artifacts with pass 1, which runs on
# every PR, and no incident has followed that one.
#
# WHAT PASS 3 COSTS, so the next reader prices it rather than
# rediscovers it. It is a DISTINCT FEATURE UNIFICATION, which is F6's
# own superseding note in docs/CI-MINUTES-2026-08.md one gate over: it
# shares almost no artifacts with the --all-features passes and no cache
# configuration collapses the two. Measured warm, gate plus selftest,
# base against head on one tree: +33.4 s (4 vCPU, 2026-08-30, three
# pass-3 self-test arms), +47.9 s (a second box, 2026-08-31, same
# arms), and +58.2 s (4 vCPU, 2026-08-31, after two more arms and a
# merge of main: 86.9 s -> 145.1 s, of which +35.7 s is the gate and
# +22.5 s the fixtures). THE NUMBER GREW EVERY TIME IT WAS RE-READ,
# which is the honest headline: plan against the largest and re-read it
# rather than quoting the first.
#
# THE PROFILE-AXIS PAIR BELOW IS PRICED TOO, since a pass this file
# DECLINES is priced to a tenth of a second and the arms it SHIPS would
# otherwise not be priced at all: 7.0-7.4 s standing alone, and
# `--selftest` end to end 85.0 -> 94.5 s, i.e. +9.5 s warm (2026-09-04,
# 4 vCPU / 15 GB, three paired runs). That lands on every run of
# nightly.yml's `rustdoc-roots` job, which is where this gate runs.
#
# HOSTED, WARM AGAINST WARM: pass 3 took the gate step 110 s -> 153 s,
# +43 s (runs 33342571322 and 33346546955, cache restore 14 s and 13 s;
# the step then ran in a per-PR job, and the cost per run is the same
# in the nightly one). UNMEASURED and stated:
# each root pass 3 touches now carries a SECOND fingerprint set in its
# cached target directory, so the hosted cache entry those roots share
# grows by an amount nobody has read — F6's +90 MB was for adding the
# roots at one selection, and this adds a selection to each of them.
#
# THE NAMED DEFAULT-FEATURES ROOT NEEDS NO EXCEPTION HERE, AND THE
# REASON IS BETTER THAN "the flag cannot turn the feature on" — though
# that is also true, `--no-default-features` being unable to enable
# `oracle-inari`. THAT ROOT NEVER HAD THE BLIND SPOT. It is documented
# at DEFAULT features by the exception above, so its `not(feature)`
# halves have always been compiled by pass 2; the very thing that keeps
# the inari graph out of a doc job is what buys this root the coverage
# the other two needed a third pass to get. Pass 3 will still run there
# if it grows a paired module, harmlessly and redundantly.
#
# BOTH HALVES CARRY AN ARM, because every other treatment this gate has
# does. `plant_doc_error_behind_not_a_feature_in_the_excepted_root` pins
# the coverage (and its comment records, from mutation, that PASS 2 is
# what catches it — skip this root in pass 3 and the case still fires).
# `plant_excepted_root_paired_module_plus_a_gated_break` pins the other
# direction and is the one that matters on a runner: once the root IS in
# pass 3's derived set, pass 3 must still not enable its feature.
#
# TARGETS, AND THE HALF-COVERED PACKAGE. `cargo doc`'s default target
# selection documents a package's library and SKIPS a binary that shares
# its name — silently, with no warning and a zero exit. `tools/k-lint`
# is exactly that arrangement, and a broken intra-doc link planted in
# its `src/main.rs` passed this gate green. So every pass here over a
# package with a binary runs a second `--bins --examples` invocation; see
# doc_pass_with below for why that spelling and not `--lib --bins`.
#
# `--examples` IS THE SAME ONE-FLAG FIX AS `--bins`, and it is here for
# the same reason. The claim that `examples/` is uncovered BY
# CONSTRUCTION was wrong: "rustdoc builds no test targets at all" holds
# for `tests/` and `benches/`, which have no `cargo doc` target filter,
# but `cargo doc --examples` exists. Five Rust example targets carry
# ~50 doc-comment lines no rustdoc lint had ever read
# (`crates/step-export/` ×2, `crates/step-import/`, `crates/stl/`,
# `interval-transcendentals/`); four of the five are in workspace
# members and are now covered by pass 1.
#
# WHAT IS STILL UNCOVERED, AND WHY, stated rather than left to be
# rediscovered:
#
#   * `tests/` and `benches/`. No `cargo doc` filter selects them —
#     rustdoc genuinely builds no test target — so an intra-doc link
#     written under `tests/` is inert on every tier. That is a decision
#     this gate cannot take on its own: banked as D113, census at S135.
#   * `interval-transcendentals/examples/bench.rs` (18 doc lines).
#     Its `[[example]]` declares `required-features = ["oracle-inari"]`,
#     and that root is the one documented under DEFAULT features, so
#     `--examples` selects nothing there and cargo says so only as a
#     no-op warning. This is the SAME SILENT-SKIP SHAPE as the k-lint
#     binary above — a target filter that matches nothing exits zero —
#     and it is accepted here because the alternative is the LGPL C
#     toolchain in a doc job, which is the whole reason that root is
#     excepted. Covering it means an `oracle-inari` doc pass with the
#     inari graph, which is a cost decision, not a spelling one.
#   * `build.rs`, and any future `[[bin]]` or `[[example]]` behind
#     `required-features` that the root's feature set does not turn on.
#     Cargo has no target filter for a build script at all; the
#     `required-features` case is the bullet above, generalised. A new
#     one arrives silently — nothing here will say so — which is the
#     price of the exception paragraph above and is named as such.
#
# THE OUTSIDE ROOTS ARE ALSO THE CACHE'S SCOPE, WHICH IS WHY
# `--print-roots` EXISTS. nightly.yml's `rustdoc-roots` job restores one
# `Swatinem/rust-cache` entry whose `workspaces:` is this script's
# printed list. A cache covering `./target` alone runs the workspace pass
# against a warm dependency graph while every outside root compiles from
# nothing, each into its own target directory that no cache carries.
# Measured on the runner (2 vCPU, run 32583370980, warm cache with one
# kernel doc comment changed): this script's real pass went from 67 s to
# 33 s once the cache was told about every root. The cache entry grows
# 155 MB to 245 MB compressed, paid only when the key rotates
# (docs/CI-MINUTES-2026-08.md, F6).
#
# THE LIST IS PRINTED, NOT COPIED. A `workspaces:` roster hand-written
# into ci.yml would be the second hand-kept root list in this repo, and
# the paragraph above is about why the first one must not exist: a root
# added to `workspace.exclude` and forgotten there would silently fall
# out of the cache, and nothing would say so — the same shape as a root
# falling out of COVERAGE, one currency down. So the workflow asks THIS
# script, which already derives the set, and gets `.` plus one directory
# per root. `cargo metadata --no-deps` needs no registry index (checked:
# it answers under an empty CARGO_HOME), so the step can run BEFORE
# rust-cache restores `~/.cargo` — which it must, since its output is
# that action's input.
#
# THE SELF-TEST, AND THE ONE THING NOT WATCHING IT. Every gate in
# scripts/gates/ runs `--selftest` first, on the standing rule that a
# guard never shown to fire is not a guard; this one had none, so
# dropping `-D warnings` from RUSTDOCFLAGS, `--document-private-items`
# from the invocation, or the second pass below would each have left it
# green over a broken tree with nothing saying so. The fixture lives
# here rather than in scripts/gates/ because ci.yml's `lint` job runs
# THAT WHOLE DIRECTORY in a loop, which is greps plus one
# `cargo metadata` — moving this script there would put a full
# `cargo doc --workspace --all-features` inside every PR's lint job.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/gates/lib.sh"

GATE_SCAN_NOUN="cargo root"
RUSTDOC_LINTS="-D warnings -A rustdoc::private_intra_doc_links"
# The lint set for the two passes that render a configuration in which a
# link's target may legitimately be absent: the same set, less the one
# lint neither can judge. Pass 3 (a `not(feature)` half, linking into the
# feature half) and the `--skip-viewer-toolkit` viewer pass (the
# renderer-free half, linking into the `app`-gated half) are the same
# shape in opposite directions. See the `not(feature)` section in the
# header for pass 3's measured false-positive population and the blind
# spot it leaves, and the viewer pass's own site for the viewer half.
RUSTDOC_LINTS_INERT="$RUSTDOC_LINTS -A rustdoc::broken_intra_doc_links"

# Physical path of a file, without depending on `realpath`: cargo
# reports canonical manifest paths and a `--root` under /tmp can be a
# symlink, so both sides of the membership comparison are normalised the
# same way.
abs_path() {
  (cd "$(dirname "$1")" && printf '%s/%s\n' "$(pwd -P)" "$(basename "$1")")
}

# Every manifest the REPOSITORY tracks under $PWD, newline-delimited,
# repo-relative. `git ls-files` and not `find`: see the derivation
# paragraph in the header for why a checkout is the wrong oracle for
# what this repo's source is. Run from $PWD, so it answers about the
# tree the gate was pointed at and nothing above it.
#
# A FAILED READER IS NOT AN EMPTY TREE. Without this branch a `git` that
# cannot answer — no repository, no git — would hand back an empty list,
# pass 2 would run zero times, and the gate would report a green
# "0 root(s) outside it" that is indistinguishable from a repo with no
# excluded roots. That is the shape S157 is about, so it is diagnosed
# and fatal.
tree_manifests() {
  local out
  if ! out=$(git ls-files -- '*Cargo.toml' 2>&1); then
    printf '%s\n' "$out" >&2
    gate_error "$(gate_name): git ls-files failed in $PWD, so the gate cannot tell which manifests this repository tracks — an empty list would silently skip every cargo root outside the workspace and still report green"
    return 1
  fi
  if [ -z "$out" ]; then
    gate_error "$(gate_name): git tracks no Cargo.toml under $PWD, yet the gate is standing on one — the manifests are untracked, or this is not the tree the repository thinks it is, and either way pass 2 would scan nothing and call it green"
    return 1
  fi
  printf '%s' "$out" | sort
}

# The manifests `cargo doc --workspace` just covered. `--no-deps` makes
# cargo report the workspace members and nothing else, which is exactly
# the set that pass documented.
workspace_manifests() {
  local meta
  if ! meta=$(cargo metadata --no-deps --format-version 1 2>&1); then
    printf '%s\n' "$meta" >&2
    gate_error "$(gate_name): cargo metadata failed in $PWD, so the gate cannot tell which manifests the workspace pass covered — it would document the members twice and the roots outside the workspace not at all"
    exit 1
  fi
  # MATERIALISED, THEN CHECKED. Through `gate_grep`, a matcher that
  # cannot search ends this reader loudly instead of as a bare failed
  # assignment; and because `gate_grep` folds "no match" to an empty
  # result, the emptiness is diagnosed here — a metadata reply naming no
  # manifest at all would otherwise hand the caller an empty member list
  # and pass 2 would cover nothing while reading as covered.
  local manifests
  manifests=$(printf '%s' "$meta" | gate_grep -o '"manifest_path":"[^"]*"' | cut -d'"' -f4) || return 1
  if [ -z "$manifests" ]; then
    gate_error "$(gate_name): cargo metadata succeeded but named no manifest_path — the member list is unreadable, so the outside-roots derivation cannot run"
    return 1
  fi
  printf '%s\n' "$manifests"
}

# WITH `--checked-by-clippy` THE WORKSPACE PASS TAKES CLIPPY'S CHECK OF
# THE MEMBERS. rustdoc reads each dependency's metadata, which `cargo
# clippy` has written already, but cargo keeps a unit per wrapper, so a
# plain `cargo doc` checks every member again, one after another, before
# it can document the last. Under clippy's own wrapper and arguments those
# units are the ones in the target directory. What rustdoc itself is given
# does not change. `CLIPPY_ARGS` and its separator are `cargo clippy`'s
# private spelling (the self-test holds it). A member whose arguments or
# features are not clippy's is checked again here, and LINTED: this pass is
# then slower, and a clippy error in one member stops the crates above it
# from being documented. It is red either way. Clippy's stored reports
# replay with the units, so what is printed is the errors.
doc_cargo() {
  local lints=$1; shift
  local -a doc=(cargo doc --no-deps --document-private-items --keep-going "$@")
  if [ -z "$CHECKED_BY_CLIPPY" ]; then
    RUSTDOCFLAGS="$lints" "${doc[@]}"
    return
  fi
  local -a clippy_args
  read -ra clippy_args <<<"$CHECKED_BY_CLIPPY"
  RUSTDOCFLAGS="$lints" RUSTC_WORKSPACE_WRAPPER="$(rustc --print sysroot)/bin/clippy-driver" \
    CLIPPY_ARGS="$(printf '%s__CLIPPY_HACKERY__' "${clippy_args[@]}")" \
    "${doc[@]}" --message-format=json \
    | jq -r 'select(.reason == "compiler-message" and (.message.level | startswith("error"))) | .message.rendered'
}

# One pass, its own diagnosis, and TWO cargo invocations — because
# `cargo doc`'s default target selection SILENTLY SKIPS a binary whose
# name matches its package's library, and selects no example at all.
# `tools/k-lint` is the live case for the first: lib.rs and main.rs, one
# crate name, and a planted broken link in main.rs left this gate green
# until `--bins` was added. The second invocation is a no-op warning
# ("target filters `bins`, `examples` specified, but no targets matched")
# for a package with neither, which is what makes it safe to run
# unconditionally; `--lib --bins` is NOT the shorter spelling, because
# `--lib` is a hard error on a bin-only package like `demos/wild`, while
# `--bins --examples` is not an error on any of them.
#
# THE LINT SET IS A PARAMETER, not a global read from in here, because
# pass 3 runs a different one and a pass that silently inherited the
# wrong set would be a gate reporting on lints it did not run.
#
# `--keep-going`: without it cargo schedules no new crate once rustdoc
# rejects one, so a red pass prints only the crates that happened to
# run first, and every crate downstream of the failing one goes
# unread.
#
# A WORKSPACE SELECTION TAKES ITS EXAMPLES WITH ITS LIBRARIES, every
# member having one. An example turns its package's dev-dependencies on,
# whose features change every member's build, so libraries in one
# invocation and examples in the next check the whole workspace twice.
# The binaries stay apart: one that shares its library's name writes the
# same directory, which cargo clears before each. That second invocation
# is made over the members that have a binary, and not at all when the
# selection holds none.
doc_pass_with() {
  local lints=$1 why=$2; shift 2
  local rc=0 members
  local -a first=(--lib --examples) binaries=("$@")
  case $1 in
    --manifest-path) first=() ;;
    --workspace)
      members=$(binary_members "$@") || return 1
      binaries=()
      [ -z "$members" ] || mapfile -t binaries <<<"$members"
      ;;
  esac
  doc_cargo "$lints" ${first[@]+"${first[@]}"} "$@" || rc=1
  [ "${#binaries[@]}" -eq 0 ] \
    || doc_cargo "$lints" --bins --examples "${binaries[@]}" || rc=1
  [ "$rc" -eq 0 ] || gate_error "$(gate_name): rustdoc rejected $why${CHECKED_BY_CLIPPY:+. A clippy lint above, if there is one, is a crate this pass had to check again}"
  return "$rc"
}

# binary_members --workspace ARG... — the cargo arguments, one per line,
# that select the members with a binary target out of the selection given;
# nothing when it holds none.
binary_members() {
  local meta names name found=false
  if ! meta=$(cargo metadata --no-deps --format-version 1 2>&1) \
      || ! names=$(jq -r '.packages[] | select(any(.targets[].kind[]; . == "bin")) | .name' <<<"$meta"); then
    printf '%s\n' "$meta" >&2
    gate_error "$(gate_name): cargo metadata did not say which members of $PWD have a binary, and the library pass reads no binary's prose"
    return 1
  fi
  for name in $names; do
    case " $* " in *" --exclude $name "*) continue ;; esac
    found=true
    printf '%s\n' -p "$name"
  done
  [ "$found" = false ] || case " $* " in *" --all-features "*) printf '%s\n' --all-features ;; esac
}

doc_pass() {
  local why=$1; shift
  doc_pass_with "$RUSTDOC_LINTS" "$why" "$@"
}

# THE ONE ROOT DOCUMENTED UNDER DEFAULT FEATURES, named here with its
# reason rather than derived, because there is nothing to derive it
# from: no manifest field says "this crate's optional feature drags an
# LGPL C toolchain into the graph". Matched on the repo-relative
# manifest path `git ls-files` reports. Renaming or moving the crate
# does not make the gate go quiet — it makes the root fall into the
# --all-features default, where the inari build is loud rather than
# silent. See the FEATURES paragraph in the header.
DEFAULT_FEATURES_ROOT=interval-transcendentals/Cargo.toml

# THE ROOTS OUTSIDE THE WORKSPACE, one repo-relative manifest path per
# line — the derivation the header argues for, in ONE place because it
# now has TWO readers. `gate` documents these; `--print-roots` hands the
# same set to the hosted job's cache (see the OUTSIDE ROOTS ARE THE
# CACHE'S SCOPE paragraph in the header).
outside_roots() {
  local m members manifests
  # `|| return 1` ON BOTH READERS, EXPLICITLY, AND NOT LEFT TO `set -e`.
  # Errexit does NOT survive this nesting: a function running inside a
  # command substitution whose value is assigned goes on past a failed
  # assignment of its own, so `members=$(workspace_manifests)` alone
  # would print the reader's diagnosis, carry on to the loop, and hand
  # the caller an EMPTY list — pass 2 running zero times and the gate
  # reporting green over a tree it never read, which is the exact shape
  # the two readers were written to prevent. The self-test below caught
  # it (`gate_selftest_without_tool git`) the first time this derivation
  # moved into a function; the fix is to say so rather than to depend on
  # a shell option that holds only at one nesting depth.
  members=$(workspace_manifests) || return 1
  # BOTH LISTS CAPTURED, NOT PIPED OR PROCESS-SUBSTITUTED. Each reader
  # can fail, and a failed reader must kill this derivation rather than
  # hand back an empty list: inside `< <(…)` a non-zero return is
  # invisible, so the loop would run zero times and the gate would report
  # green over a tree it never read. The reader writes its own
  # `gate_error` to STDERR before returning, which is why lib.sh puts
  # diagnoses there and not on stdout — this list IS stdout.
  manifests=$(tree_manifests) || return 1
  while IFS= read -r m; do
    # THE WORKSPACE'S OWN MANIFEST IS NOT A MEMBER OF IT. This one is
    # virtual (no root package), so `cargo metadata`'s package list
    # cannot contain it and the membership test below reads it as an
    # uncovered root — whereupon the caller documents every member a
    # SECOND time, one package at a time, for no coverage at all. It is
    # the manifest pass 1 was invoked on; it is covered.
    [ "$m" = Cargo.toml ] && continue
    # NEWLINE-DELIMITED ON BOTH SIDES, and the delimiters are added HERE
    # rather than stored on `$members`: a command substitution strips
    # trailing newlines, so a list built with one would leave its LAST
    # entry unterminated and that member alone would be documented a
    # second time. A bare substring match is the other wrong answer — it
    # reads one manifest path as present because it is a tail of
    # another's.
    case "
$members
" in
      *"
$(abs_path "$m")
"*) continue ;;
    esac
    printf '%s\n' "$m"
  done <<<"$manifests"
}

# THE ROOTS WITH A `not(feature)` HALF, one repo-relative manifest path
# per line — pass 3's subject, derived from the tree exactly as the
# outside-roots list is. See the `not(feature)` section in the header.
#
# THE PATTERN IS A FAMILY, NOT A SPELLING, and it deliberately
# OVER-matches. `cfg(not(feature` as a literal is a roster of one
# wearing a grep's clothes: it reads exactly one of the ways this tree
# can negate a feature and is silent on the rest —
# `#[cfg(all(not(feature = "a"), unix))]`, `#[cfg(any(not(feature =
# "a"), test))]`, `#[cfg(not(all(feature = "a", feature = "b")))]`,
# `#[cfg_attr(not(feature = "a"), ...)]` (live in
# `crates/mesh/src/nurbs_cert.rs`), and `#[cfg(not( feature = "a" ))]`
# with a space. Every one of those is a paired module the gate would
# have gone on not seeing while its derivation read as exhaustive. So
# the matcher is `not(`, an optional `all(`/`any(`, then `feature`,
# whitespace-tolerant — which also matches the string inside a COMMENT
# and pulls that root into pass 3 for nothing. That is the right way to
# be wrong: an over-match costs one compilation, an under-match costs
# coverage and says nothing. Checked 2026-08-31: widening it from the
# literal changes the derived root set by zero.
#
# WHAT IT STILL CANNOT MATCH, named rather than left implied: a
# negation assembled by a macro, or spelled through a `cfg` alias, so
# that no source line contains the shape at all.
#
# EVERY TRACKED `.rs`, WITH NO PATH FILTER. Excluding `tests/` and
# `benches/` — rustdoc builds no test target, so a paired module in one
# is prose this pass could not read anyway — was written and then
# removed: on this tree it changed the derived set by nothing, and it
# bought a blind spot, because a package whose `src/` holds an inline
# `tests/` directory would have been filtered out of a pass its own
# library needs. The filter's only prize was a compilation it might
# skip; the price was coverage decided by a path spelling.
inert_half_roots() {
  local manifests rs f d cand
  manifests=$(tree_manifests) || return 1
  if ! rs=$(git ls-files -- '*.rs' 2>&1); then
    printf '%s\n' "$rs" >&2
    gate_error "$(gate_name): git ls-files failed in $PWD, so the gate cannot tell which sources carry a not(feature) half — an empty answer would skip pass 3 over every one of them and still report green"
    return 1
  fi
  # NO SOURCES IS NOT A FINDING. A cargo root can be all manifest and
  # generated code, and pass 3 having nothing to do is a legitimate
  # green — unlike `tree_manifests`, where an empty answer means the
  # reader failed. So this returns empty rather than diagnosing.
  [ -n "$rs" ] || return 0
  local -a files=()
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    files+=("$f")
  done <<<"$rs"
  local hits
  # `gate_grep`, so a matcher that cannot search ends the gate instead
  # of handing back the empty list that means "no paired module here".
  hits=$(gate_grep -lE 'not\([[:space:]]*(all\(|any\()?[[:space:]]*feature' -- ${files[@]+"${files[@]}"}) || return 1
  [ -n "$hits" ] || return 0
  # ACCUMULATED IN A VARIABLE, NOT PRINTED INTO `| sort -u`. A pipeline
  # stage is a subshell, so the `return 1` below could not fail this
  # function from inside one — the caller would get a short list and a
  # zero status, which is the shape every other reader in this file is
  # written to avoid.
  local owners=
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    # The nearest TRACKED manifest above the hit owns it. Walking up
    # rather than splitting the path at `crates/<x>/`: a root can sit at
    # any depth (`demos/tour`, `interval-transcendentals`), and a nested
    # package under another root must resolve to itself.
    d=$(dirname "$f")
    while :; do
      if [ "$d" = "." ]; then cand=Cargo.toml; else cand="$d/Cargo.toml"; fi
      case "
$manifests
" in
        *"
$cand
"*) owners="$owners$cand
"; break ;;
      esac
      if [ "$d" = "." ]; then
        gate_error "$(gate_name): $f carries a not(feature) half and no tracked Cargo.toml stands above it, so pass 3 has no root to document it under — the source is outside every manifest this repository tracks, and skipping it quietly is the blind spot this pass exists to close"
        return 1
      fi
      d=$(dirname "$d")
    done
  done <<<"$hits"
  printf '%s' "$owners" | sort -u
}

# --print-roots. The DIRECTORY of every cargo root this gate documents:
# `.` for the workspace pass, then one line per root outside it. It is
# the same derivation `gate` runs, deliberately — see the header.
#
# PASS 3 ADDS NOTHING HERE, and that is a property rather than an
# oversight: its roots are a SUBSET of these, and it builds into the
# same target directory each of them already owns. Its artifacts are
# cached by this list because they are already inside it.
print_roots() {
  local m outside
  # CAPTURED INTO A VARIABLE, AND THE FAILURE CHECKED HERE TOO. Written
  # as `done <<<"$(outside_roots)"` a reader that could not answer would
  # print its diagnosis, hand back nothing, and this would print a bare
  # `.` — which the hosted job reads as "one cargo root", caches one, and
  # is quietly back to where it started with every gate green.
  outside=$(outside_roots) || exit 1
  printf '.\n'
  while IFS= read -r m; do
    [ -n "$m" ] || continue
    printf '%s\n' "$(dirname "$m")"
  done <<<"$outside"
}

# Its dependencies' features are not the workspace pass's, so clippy's
# check of them is not this pass's and it takes none.
viewer_pass() {
  local CHECKED_BY_CLIPPY=
  [ -z "$VIEWER_TARGET_DIR" ] || local -x CARGO_TARGET_DIR=$VIEWER_TARGET_DIR
  doc_pass_with "$RUSTDOC_LINTS_INERT" \
    "the viewer pass at DEFAULT features — its renderer-free modules are gated on every run; only the app-feature modules are skipped" \
    -p viewer
}

gate() {
  local rc=0 m outside n=0 viewer viewer_out=
  local -a roots=()
  if [ ! -f Cargo.toml ]; then
    gate_error "$(gate_name): no Cargo.toml under $PWD — the gate documented nothing, which is not a pass"
    exit 1
  fi

  if [ "$PRINT_ROOTS" = true ]; then
    print_roots
    return 0
  fi

  # PASS 1 — the workspace, at `--all-features`.
  #
  # `--skip-viewer-toolkit` is the ONE feature thing that changes here,
  # and it changes the FEATURES of one member rather than dropping it:
  # `viewer` comes out of the --all-features pass and goes back in under
  # DEFAULT features, so its renderer-free modules keep their rustdoc gate
  # and only the `app`-gated ones (which drag ~140 eframe/wgpu crates in)
  # are skipped. Ev's viewer-CI-posture ruling, 2026-08-27, recorded in the
  # closed GUI program's log, which left the tracker with that program's
  # directory and reads at
  # `git show f955ddc75cda454a268f9214d2a753ae1a9bbd0f:work/gui/log.md`;
  # the caller decides, this script only obeys, and the
  # hosted caller passes the flag off the change filter's seed-keyed
  # RUN_VIEWER_TOOLKIT.
  #
  # `--exclude viewer` IS SPELLED HERE BECAUSE THE SELECTION IS THE WHOLE
  # WORKSPACE, which is the only selection cargo accepts it on. There is
  # no other selection to write it for: this gate documents every root
  # whole, so the workspace pass is `--workspace` in both arms.
  if [ "$SKIP_VIEWER_TOOLKIT" = true ]; then
    # With `--viewer-target-dir` the viewer pass runs beside the workspace
    # pass, in that directory because cargo locks one, and prints after it.
    if [ -n "$VIEWER_TARGET_DIR" ]; then
      viewer_out=$(mktemp)
      viewer_pass > "$viewer_out" 2>&1 &
      viewer=$!
    fi
    doc_pass "the workspace pass (viewer at default features) — a doc comment above has stopped rendering (a link to a renamed, deleted, or test-only item is the usual cause), and clippy is blind to every one of these lints" \
      --workspace --exclude viewer --all-features || rc=1
    # THE LINK LINT IS INERT ON THIS PASS, AND ONLY ON THIS PASS.
    # Ev's ruling, in chat 2026-09-11: the renderer-free half MAY link
    # into the `app`-gated half. Those links resolve wherever `app` is
    # compiled and nowhere else, so at DEFAULT features every one of
    # them is an unresolved-link error about an item that is absent by
    # design rather than by mistake — the lint would be reporting the
    # feature, not a defect. `RUSTDOC_LINTS_INERT` is the same
    # instrument pass 3 uses for the same reason on the feature axis.
    #
    # WHAT THAT COSTS, stated rather than left to be found: a
    # genuinely broken link in this crate's renderer-free half — to a
    # renamed or deleted item — is no longer caught HERE. It is caught
    # by the --all-features viewer pass in the `else` arm below, which
    # is the arm any change filter seeding `viewer` takes, so the
    # author of such a link still reds. What is lost is the second
    # reading on a branch that reaches `viewer` through the closure
    # without touching it, and such a branch cannot write one. Every
    # other rustdoc lint still fires here, which is what the
    # `--selftest` arm on this pass now pins.
    if [ -n "$viewer_out" ]; then
      wait "$viewer" || rc=1
      cat "$viewer_out"
      rm -f "$viewer_out"
    else
      viewer_pass || rc=1
    fi
  else
    doc_pass "the workspace pass — a doc comment above has stopped rendering (a link to a renamed, deleted, or test-only item is the usual cause), and clippy is blind to every one of these lints" \
      --workspace --all-features || rc=1
  fi
  n=1

  if [ "$WORKSPACE_PASS" = true ]; then
    GATE_SCAN_FILES=$n
    [ "$rc" -eq 0 ] || exit 1
    gate_ok "the workspace pass alone renders (--workspace-pass, ci.yml's lint job), outside #[cfg(test)] modules: library, binary and example targets of every member at --all-features. NOT read here, and read only by the full gate in the nightly: the cargo roots outside the workspace and the not(feature) halves --all-features compiles out"
    return 0
  fi

  # PASS 2 — every manifest the workspace pass did not cover, one
  # `--no-deps` pass each, so a package in a nested workspace is
  # documented exactly once however those workspaces are arranged.
  #
  # CAPTURED INTO A VARIABLE AND CHECKED, NOT SUBSTITUTED INTO THE
  # REDIRECTION. `outside_roots` reads two tools that can fail, each of
  # which diagnoses and returns non-zero; inside `<<<"$(…)"` that status
  # is invisible, so pass 2 would run zero times over a tree nothing read
  # and the gate would report green for the wrong reason.
  outside=$(outside_roots) || exit 1
  while IFS= read -r m; do
    [ -n "$m" ] || continue
    roots+=("$m")
  done <<<"$outside"

  local -a feat
  local defaulted=0
  for m in ${roots[@]+"${roots[@]}"}; do
    n=$((n + 1))
    feat=(--all-features)
    if [ "$m" = "$DEFAULT_FEATURES_ROOT" ]; then
      feat=()
      defaulted=$((defaulted + 1))
    fi
    doc_pass "$m — this cargo root is outside the kernel workspace, so the workspace pass never reads its prose and this pass is the only thing that does" \
      --manifest-path "$m" ${feat[@]+"${feat[@]}"} || rc=1
  done

  # PASS 3 — the `not(feature)` halves the two passes above compile out.
  #
  # ITS ROOTS ARE A SUBSET OF THE TWO PASSES', so `n` is NOT advanced
  # here: the count this gate reports is manifests covered, and a root
  # documented twice under two selections is still one manifest. A pass
  # 3 that inflated it would be reporting coverage it did not add.
  #
  # CAPTURED AND CHECKED, for the reason pass 2's list is.
  local inert
  inert=$(inert_half_roots) || exit 1
  local -a inert_roots=()
  while IFS= read -r m; do
    [ -n "$m" ] || continue
    inert_roots+=("$m")
  done <<<"$inert"
  for m in ${inert_roots[@]+"${inert_roots[@]}"}; do
    doc_pass_with "$RUSTDOC_LINTS_INERT" \
      "$m at --no-default-features — this root has a #[cfg(not(feature = …))] half, which every pass above compiles OUT, so its prose is read here or by nothing" \
      --manifest-path "$m" --no-default-features || rc=1
  done

  GATE_SCAN_FILES=$n
  [ "$rc" -eq 0 ] || exit 1
  gate_ok "every cargo manifest this repository tracks renders, outside #[cfg(test)] modules — library, binary and example targets alike: the workspace pass plus ${#roots[@]} root(s) outside it, all under --all-features except $defaulted named exception(s), and ${#inert_roots[@]} of them re-read at --no-default-features for the not(feature) halves --all-features compiles out"
}

# THE FIXTURE. Dependency-free by design — the cases are about this
# script's control flow and its flags, not about the kernel, and a
# fixture that built the kernel would cost minutes to prove seconds of
# logic. THREE packages, one per distinct treatment the gate has: a
# workspace MEMBER (pass 1), a root the workspace EXCLUDES (pass 2 under
# --all-features), and the root named by DEFAULT_FEATURES_ROOT, planted
# at that exact path because the gate matches on it (pass 2 under
# default features). `edition = "2021"` rather than the repo's 2024: the
# fixture is built by whatever toolchain is default outside this tree,
# since rust-toolchain.toml does not reach a /tmp directory.
#
# Every package carries a lib, a SAME-NAMED bin and an EXAMPLE — the two
# arrangements `cargo doc`'s default target selection skips silently.
# The fixture has to contain both or the `--bins --examples` invocation
# above is unguarded.
#
# AND IT IS A GIT REPOSITORY, because the gate derives its root list
# from `git ls-files`. `git add` and no commit: `ls-files` reads the
# INDEX, so an added path is tracked and that is the whole requirement.
# The planters below append to files planted here, so they need no
# second `add`; a planter that writes a NEW path is writing something
# UNTRACKED, which is a case of its own.
gate_plant_clean() {
  local r=$1
  mkdir -p "$r/crates/clean/src" "$r/crates/clean/examples" \
    "$r/crates/viewer/src" \
    "$r/outside/src" "$r/outside/examples" \
    "$r/interval-transcendentals/src"
  {
    printf '[workspace]\nresolver = "2"\n'
    printf 'members = ["crates/clean", "crates/viewer"]\n'
    printf 'exclude = ["outside", "interval-transcendentals"]\n'
  } > "$r/Cargo.toml"
  {
    printf '[package]\nname = "clean"\nversion = "0.0.0"\nedition = "2021"\n\n'
    # A feature on the MEMBER too, so the `not(feature)` planters below
    # have a declared one to negate on both sides of the workspace
    # boundary. Undeclared, `cfg(not(feature = "probe"))` is a
    # `check-cfg` warning and the case would red for the wrong reason.
    printf '[features]\nprobe = []\n'
  } > "$r/crates/clean/Cargo.toml"
  {
    printf '//! A workspace member whose prose links to [`identity`].\n'
    printf 'pub fn identity(x: f64) -> f64 { x }\n'
  } > "$r/crates/clean/src/lib.rs"
  printf '//! The member bin, linking to [`main`].\nfn main() {}\n' \
    > "$r/crates/clean/src/main.rs"
  printf '//! The member example, linking to [`main`].\nfn main() {}\n' \
    > "$r/crates/clean/examples/demo.rs"
  # A SECOND MEMBER, NAMED `viewer` ON PURPOSE — the same reason
  # DEFAULT_FEATURES_ROOT's fixture package is planted at
  # `interval-transcendentals/`: the gate matches that literal name, so a
  # fixture that spelled it anything else would exercise the general path
  # and never the one the hosted caller takes. It buys two arms that had
  # none: `--skip-viewer-toolkit`, which takes viewer out of the
  # --all-features invocation and puts it back at DEFAULT features.
  {
    printf '[package]\nname = "viewer"\nversion = "0.0.0"\nedition = "2021"\n\n'
    printf '[features]\napp = []\n'
  } > "$r/crates/viewer/Cargo.toml"
  {
    printf '//! The second member, linking to [`identity`].\n'
    printf 'pub fn identity(x: f64) -> f64 { x }\n'
  } > "$r/crates/viewer/src/lib.rs"
  {
    printf '[workspace]\n\n'
    printf '[package]\nname = "outside"\nversion = "0.0.0"\nedition = "2021"\n\n'
    # A feature gating this root's OWN code, which is `demos/tour`'s
    # arrangement: under default features the item behind it is never
    # compiled and its prose is read by nothing.
    printf '[features]\nprobe = []\n'
  } > "$r/outside/Cargo.toml"
  {
    printf '//! A root outside the workspace, linking to [`identity`].\n'
    printf 'pub fn identity(x: f64) -> f64 { x }\n'
  } > "$r/outside/src/lib.rs"
  printf '//! The outside bin, linking to [`main`].\nfn main() {}\n' \
    > "$r/outside/src/main.rs"
  printf '//! The outside example, linking to [`main`].\nfn main() {}\n' \
    > "$r/outside/examples/demo.rs"
  {
    printf '[workspace]\n\n'
    printf '[package]\nname = "interval-transcendentals"\nversion = "0.0.0"\nedition = "2021"\n\n'
    printf '[features]\noracle-inari = []\n'
  } > "$r/interval-transcendentals/Cargo.toml"
  {
    printf '//! The feature-excepted root, linking to [`identity`].\n'
    printf 'pub fn identity(x: f64) -> f64 { x }\n'
  } > "$r/interval-transcendentals/src/lib.rs"
  git -C "$r" init -q >/dev/null 2>&1
  git -C "$r" add -A >/dev/null 2>&1
}

# The shape #740 and #744 arrived in, and the shape #755 arrived in: a
# link to an item that is not there.
plant_broken_link_in_member() {
  printf '\n/// Links to [`no_such_item`].\npub fn documented() {}\n' \
    >> "$1/crates/clean/src/lib.rs"
}

# THE CASE THE SECOND PASS EXISTS FOR, and the one it can silently fail
# open on: the same break, in a root `--workspace` cannot see. A gate
# that lost its excluded-root loop passes every other case here.
plant_broken_link_in_excluded_root() {
  printf '\n/// Links to [`no_such_item`].\npub fn documented() {}\n' \
    >> "$1/outside/src/lib.rs"
}

# THE SAME-NAMED BINARY, in each pass. `cargo doc` documents the lib and
# skips the bin that shares its name, so without the `--bins`
# invocation every one of these files is prose no rustdoc lint has ever
# read — which is how `tools/k-lint/src/main.rs` passed a planted break.
plant_broken_link_in_member_bin() {
  printf '\n/// Links to [`no_such_item`].\npub fn documented() {}\n' \
    >> "$1/crates/clean/src/main.rs"
}

plant_broken_link_in_excluded_root_bin() {
  printf '\n/// Links to [`no_such_item`].\npub fn documented() {}\n' \
    >> "$1/outside/src/main.rs"
}

# THE EXAMPLE, in each pass, and the reason `--examples` is not a
# tidiness flag: default target selection selects no example AT ALL, so
# before it was added the ~50 doc-comment lines under the repo's five
# `examples/` trees were read by nothing, silently and with a zero exit.
plant_broken_link_in_member_example() {
  printf '\n/// Links to [`no_such_item`].\npub fn documented() {}\n' \
    >> "$1/crates/clean/examples/demo.rs"
}

plant_broken_link_in_excluded_root_example() {
  printf '\n/// Links to [`no_such_item`].\npub fn documented() {}\n' \
    >> "$1/outside/examples/demo.rs"
}

# --all-features ON A ROOT OUTSIDE THE WORKSPACE. `demos/tour`'s live
# arrangement: a feature gating the root's OWN module. Under default
# features this item is not compiled and its prose is documented by
# nothing, which is what the gate used to do to every excluded root.
plant_broken_link_behind_a_feature_in_excluded_root() {
  {
    printf '\n#[cfg(feature = "probe")]\n'
    printf '/// Links to [`no_such_item`].\npub fn documented() {}\n'
  } >> "$1/outside/src/lib.rs"
}

# THE NAMED EXCEPTION, and the case that keeps it honest in the other
# direction: the same break behind the excepted root's own feature must
# NOT fire, because that root is documented under DEFAULT features on
# purpose. Delete DEFAULT_FEATURES_ROOT's branch and this reds — which
# is the LGPL C toolchain arriving in a doc job, caught here rather than
# on a runner.
plant_broken_link_behind_the_excepted_feature() {
  {
    printf '\n#[cfg(feature = "oracle-inari")]\n'
    printf '/// Links to [`no_such_item`].\npub fn documented() {}\n'
  } >> "$1/interval-transcendentals/src/lib.rs"
}

# THE `not(feature)` HALF — PASS 3's WHOLE SUBJECT, in each pass. This
# is `crates/mesh/src/budget.rs`'s live arrangement: a paired module
# whose disarmed half is the one every shipped build compiles, and which
# `--all-features` therefore never reads. The planted error is a
# REDUNDANT EXPLICIT LINK rather than a broken one on purpose — a broken
# link is the lint pass 3 allows, so a case built on one would pass with
# pass 3 deleted and prove nothing.
#
# THE `pub use` IS PART OF THE SHAPE, not decoration: it is how the
# paired module reaches its callers under either feature, and it is what
# puts the module's items in scope for a bare label — so it is also what
# makes the explicit target redundant. Drop it and the planted link is
# merely unresolved, i.e. the allowed lint, and the case would stop
# testing anything.
plant_doc_error_behind_not_a_feature() {
  {
    printf '\n/// The disarmed half.\n'
    printf '///\n'
    printf '/// [`stub`][off::stub] folds away.\n'
    printf '#[cfg(not(feature = "probe"))]\n'
    printf 'mod off {\n'
    printf '    /// A stub.\n'
    printf '    pub fn stub() {}\n'
    printf '}\n'
    printf '\n#[cfg(not(feature = "probe"))]\npub use off::*;\n'
  } >> "$1"
}

plant_doc_error_behind_not_a_feature_in_member() {
  plant_doc_error_behind_not_a_feature "$1/crates/clean/src/lib.rs"
}

plant_doc_error_behind_not_a_feature_in_excluded_root() {
  plant_doc_error_behind_not_a_feature "$1/outside/src/lib.rs"
}

# THE THIRD TREATMENT — the root named by DEFAULT_FEATURES_ROOT — AND
# THE ONE PLACE THE ANSWER IS NOT "pass 3". A doc error in a paired
# module planted there fires, and this arm pins that it does; but what
# catches it is PASS 2, not pass 3, because that root is documented at
# DEFAULT features and its disarmed halves were therefore never invisible
# in the first place. The exception that keeps the inari graph out of a
# doc job is the same thing that buys this root the coverage the other
# two needed a third pass for. Established by mutation, not by reading:
# make pass 3 skip this root and this case still fires.
#
# It is kept anyway, because the property is real and unpinned
# otherwise — a future change to pass 2's feature selection for this
# root would take the coverage away with nothing saying so.
plant_doc_error_behind_not_a_feature_in_the_excepted_root() {
  {
    printf '\n/// The disarmed half.\n'
    printf '///\n'
    printf '/// [`stub`][off::stub] folds away.\n'
    printf '#[cfg(not(feature = "oracle-inari"))]\n'
    printf 'mod off {\n'
    printf '    /// A stub.\n'
    printf '    pub fn stub() {}\n'
    printf '}\n'
    printf '\n#[cfg(not(feature = "oracle-inari"))]\npub use off::*;\n'
  } >> "$1/interval-transcendentals/src/lib.rs"
}

# AND THE ARM THAT IS ACTUALLY ABOUT PASS 3 HERE, which is the one that
# matters on a runner: pass 3 running on the excepted root must still
# not turn its feature ON. The fixture plants BOTH — a paired module, so
# the root is in pass 3's derived set at all, and a doc error behind
# `oracle-inari`, which no pass may compile. It must PASS.
#
# THE PLANTED ERROR IS A REDUNDANT EXPLICIT LINK, NOT A BROKEN ONE, and
# the first draft of this arm got that wrong: a broken link is the lint
# pass 3 ALLOWS, so the case passed under every mutation and proved
# nothing. Spell pass 3 as `--all-features` (for this root or for all of
# them) and this now reds — which is the LGPL C toolchain arriving in a
# doc job through the one door the exception above does not watch.
plant_excepted_root_paired_module_plus_a_gated_break() {
  {
    printf '\n#[cfg(not(feature = "oracle-inari"))]\n'
    printf '/// The disarmed half, which puts this root in pass 3.\n'
    printf 'pub fn disarmed() {}\n'
    printf '\n/// The armed half.\n'
    printf '///\n'
    printf '/// [`stub`][on::stub] is only here with the feature.\n'
    printf '#[cfg(feature = "oracle-inari")]\n'
    printf 'mod on {\n'
    printf '    /// A stub.\n'
    printf '    pub fn stub() {}\n'
    printf '}\n'
    printf '\n#[cfg(feature = "oracle-inari")]\npub use on::*;\n'
  } >> "$1/interval-transcendentals/src/lib.rs"
}

# THE COST OF PASS 3, PINNED IN THE DIRECTION THAT MATTERS: prose in the
# `not(feature)` half linking to an item the FEATURE half defines. That
# link is correct — it resolves in the docs --all-features builds — and
# it cannot resolve in a pass whose whole point is that the feature is
# off. Turn `rustdoc::broken_intra_doc_links` back on in pass 3 and this
# reds, which is the header's correct-link-site measurement arriving as a
# test rather than as a paragraph.
#
# THE COUNT IS NOT RESTATED HERE, and this line is the reason. It used to
# say "14"; the header re-took that reading on 2026-08-31 and recorded a
# different number, and only the copy that was re-taken moved. A restated
# measurement is a second copy of a figure that nothing keeps in step
# with the first — the drift is silent, because neither copy is a
# statement any run checks. The header owns the count, its date and the
# site names; this planted case is what makes the population a test
# rather than a paragraph, and it needs no number to do that.
plant_link_from_the_disarmed_half_into_the_gated_one() {
  {
    printf '\n#[cfg(feature = "probe")]\n'
    printf '/// The armed half.\npub fn armed() {}\n'
    printf '\n#[cfg(not(feature = "probe"))]\n'
    printf '/// The disarmed half; [`armed`] is what this replaces.\n'
    printf 'pub fn disarmed() {}\n'
  } >> "$1/crates/clean/src/lib.rs"
}

# THE DERIVATION ITSELF. A whole second checkout under `.claude/`, the
# way this repo's agent worktrees arrive — 92 of them on disk against 23
# tracked, when this case was written — carrying a break in a root the
# outer `cargo metadata` has never heard of. UNTRACKED, so `git
# ls-files` does not report it and the gate must PASS. Swap the
# derivation back to `find` and this case reds, which is the point: it
# is the only thing standing between a developer's checkout and a pass 2
# that documents every lane's worktree under the wrong feature set.
plant_untracked_worktree_with_broken_link() {
  mkdir -p "$1/.claude/worktrees/agent-x/src"
  {
    printf '[workspace]\n\n'
    printf '[package]\nname = "lane"\nversion = "0.0.0"\nedition = "2021"\n'
  } > "$1/.claude/worktrees/agent-x/Cargo.toml"
  {
    printf '//! A lane worktree.\n'
    printf '/// Links to [`no_such_item`].\npub fn documented() {}\n'
  } > "$1/.claude/worktrees/agent-x/src/lib.rs"
}

# THE PROFILE AXIS, PINNED IN BOTH DIRECTIONS — the pair that makes the
# `not(debug_assertions)` answer in the header a thing that runs rather
# than a paragraph someone re-derives in a year.
#
# ONE PLANTER, PARAMETERISED ON THE CFG, and two thin wrappers — the
# shape `plant_doc_error_behind_not_a_feature` above already uses. The
# pair differs in the cfg expression and in NOTHING else, and that is
# the whole content of the experiment: same break, same file, same
# invocation, one bit changed. Two copies of the body would let the
# bodies drift apart, which would make the pair prove less than it
# looks like it proves.
plant_broken_link_behind_cfg() {
  {
    printf '\n#[cfg(%s)]\n' "$2"
    printf '/// Links to [`no_such_item`].\npub fn documented() {}\n'
  } >> "$1/crates/clean/src/lib.rs"
}

# The FIRST plants the break behind `#[cfg(debug_assertions)]` and must
# FIRE. WHAT IT CONTROLS FOR IS NARROW, and narrower than it first
# looks: `plant_broken_link_in_member` already appends the
# byte-identical break to the byte-identical path and fires in every
# mode, so "the fixture reaches rustdoc at all" is pinned without this
# arm. What this one adds is that a `#[cfg(…)]` ATTRIBUTE standing over
# the item does not by itself suppress the lint — so the second arm's
# green is about WHICH cfg, not about there being one.
plant_broken_link_behind_debug_assertions() {
  plant_broken_link_behind_cfg "$1" 'debug_assertions'
}

# The SECOND plants the SAME break behind `#[cfg(not(debug_assertions))]`
# and must PASS — because rustdoc compiles that half in no invocation
# this repo can spell, which is the measured finding the header records.
# Note the lint here is the FULL set: this half is read (or not) by pass
# 1, not by pass 3, so `broken_intra_doc_links` is DENIED and the only
# thing standing between this fixture and a red is the cfg itself.
#
# IT IS A TRIPWIRE, AND SAYING SO IS THE POINT. A future rustdoc that
# honours `-C debug-assertions`, or a cargo that passes the profile's
# codegen options through to rustdoc, turns this arm RED. That is not a
# fixture to repair: it is the header's cost paragraph becoming
# answerable again, and the response is to re-price the fourth pass
# against whatever prose the axis carries by then — not to reach for
# `#[allow]`. THE PRICE IS NOT RESTATED HERE, for the reason
# `plant_link_from_the_disarmed_half_into_the_gated_one` gives above:
# the header owns that measurement and is one grep away.
plant_broken_link_behind_not_debug_assertions() {
  plant_broken_link_behind_cfg "$1" 'not(debug_assertions)'
}

# --document-private-items, pinned. Without the flag rustdoc never
# renders a private item and so never resolves its links, and this
# fixture goes green — which is precisely how the flag could be dropped
# from the invocation above with no test noticing.
plant_broken_link_on_private_item() {
  printf '\n/// Links to [`no_such_item`].\nfn private_helper() {}\n' \
    >> "$1/crates/clean/src/lib.rs"
}

# THE NEAR MISS, and it pins the `-A rustdoc::private_intra_doc_links`
# decision argued in the header: public prose linking to a private
# sibling is the house style here, not a defect, and a widened gate that
# reds on it would be telling this codebase to stop explaining itself.
plant_public_link_to_private_item() {
  {
    printf '\n/// Explained by [`private_helper`].\npub fn documented() {}\n'
    printf 'fn private_helper() {}\n'
  } >> "$1/crates/clean/src/lib.rs"
}

# THE PRINTER, against the fixture's three roots. `.` for the workspace
# pass, then the two roots outside it in manifest order — and the
# workspace MEMBER must NOT appear: it is covered by pass 1, and
# `crates/clean/target` is a directory cargo never writes, so caching it
# would be caching nothing while reading as a covered root.
# THE SECOND MEMBER'S BREAK. Read by pass 1, and by the skip-mode viewer
# pass at DEFAULT features — which is the boundary the arms below pin.
plant_broken_link_in_viewer_member() {
  printf '\n/// Links to [`no_such_item`].\npub fn documented() {}\n' \
    >> "$1/crates/viewer/src/lib.rs"
}

# THE SKIP-MODE VIEWER PASS'S REMAINING WORK, made visible. That pass
# runs `RUSTDOC_LINTS_INERT`, so the arm above no longer fires under
# `--skip-viewer-toolkit` — by Ev's 2026-09-11 ruling, and deliberately.
# Without this plant the pass would have NO arm that fires in skip mode
# at all, and a pass whose only evidence is a PASSES arm is exactly the
# "silently never fires" shape #2106 found: deleting the pass outright
# would then leave every case here green. A bare URL is the cheapest
# rustdoc lint that is not about a link target, so it fires identically
# at default features and at --all-features.
plant_bare_url_in_viewer_member() {
  printf '\n/// See https://example.invalid/spec.\npub fn documented() {}\n' \
    >> "$1/crates/viewer/src/lib.rs"
}

gate_selftest_prints_roots() {
  local tmp out want
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  if ! out=$("$0" --root "$tmp" --print-roots 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: --print-roots exited non-zero on a clean fixture\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
  # SORTED, because `tree_manifests` sorts: the printed order is the
  # manifest order, not the order this fixture plants them in.
  want='.
interval-transcendentals
outside'
  if [ "$out" != "$want" ]; then
    printf 'SELFTEST FAILED: --print-roots did not print the derived root set — the hosted cache scopes itself to this list, so a short one is every excluded cargo root compiling from nothing with every gate green.\nwanted:\n%s\ngot:\n%s\n' \
      "$want" "$out" >&2
    exit 1
  fi
}

SELFTEST_CLIPPY_ARGS="-D warnings --force-warn clippy::disallowed_methods"

# `--checked-by-clippy` buys time and nothing else, so nothing reds when it
# stops working. A member that depends on another, checked by `cargo
# clippy`, is documented with no `Checking` line; without the flag there is
# one, which is what shows the line is there to look for. The lint job must
# name the arguments its first pass has.
gate_selftest_takes_clippys_check() {
  local tmp out self ci
  self=$(abs_path "$0")
  ci=$(dirname "$self")/../.github/workflows/ci.yml
  if ! grep -qF -- "--all-targets --all-features --message-format=json -- $SELFTEST_CLIPPY_ARGS > " "$ci" \
    || ! grep -qF "CHECKED=\"$SELFTEST_CLIPPY_ARGS\"" "$ci"; then
    printf 'SELFTEST FAILED: the lint job'"'"'s first clippy pass and the arguments it hands this gate as CHECKED are not both "%s", so --checked-by-clippy saves nothing\n' "$SELFTEST_CLIPPY_ARGS" >&2
    exit 1
  fi
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  mkdir -p "$tmp/crates/user/src"
  sed -i 's|"crates/viewer"|"crates/viewer", "crates/user"|' "$tmp/Cargo.toml"
  printf '[package]\nname = "user"\nversion = "0.0.0"\nedition = "2021"\n\n[dependencies]\nclean = { path = "../clean" }\n' \
    > "$tmp/crates/user/Cargo.toml"
  printf '//! Links to [`clean::identity`].\npub use clean::identity;\n' > "$tmp/crates/user/src/lib.rs"
  # Plain text: the nightly sets CARGO_TERM_COLOR=always, and a colour code
  # after `Checking` hides the crate's name from the greps below.
  # shellcheck disable=SC2086 # a list of arguments
  out=$(export CARGO_TERM_COLOR=never; cd "$tmp" && cargo clippy --workspace --exclude viewer --lib --examples --all-features -- $SELFTEST_CLIPPY_ARGS 2>&1 \
    && "$self" --root "$tmp" "${GATE_SELFTEST_ARGS[@]}" 2>&1 | sed 's/^/reused: /' \
    && "$self" --root "$tmp" --workspace-pass --skip-viewer-toolkit 2>&1 | sed 's/^/plain: /') || true
  rm -rf "$tmp"
  if grep -q '^reused: .*Checking' <<<"$out" || ! grep -q '^plain: .*Checking clean' <<<"$out" || ! grep -q '^reused: .* OK' <<<"$out"; then
    printf 'SELFTEST FAILED: the workspace pass checked a member again that clippy had just checked, so --checked-by-clippy saves nothing: cargo clippy no longer spells its wrapper or CLIPPY_ARGS the way doc_cargo does\n%s\n' "$out" >&2
    exit 1
  fi
}

gate_selftest() {
  local want="rustdoc rejected"
  gate_selftest_clean
  gate_selftest_case "$want" plant_broken_link_in_member
  gate_selftest_case "$want" plant_broken_link_in_excluded_root
  gate_selftest_case "$want" plant_broken_link_in_member_bin
  gate_selftest_case "$want" plant_broken_link_in_excluded_root_bin
  gate_selftest_case "$want" plant_broken_link_in_member_example
  gate_selftest_case "$want" plant_broken_link_in_excluded_root_example
  gate_selftest_case "$want" plant_broken_link_behind_a_feature_in_excluded_root
  gate_selftest_case "$want" plant_broken_link_on_private_item
  # PASS 3, IN EACH PASS'S ROOTS. Delete the pass, or its derivation,
  # and both go green — which is the state this gate shipped in while
  # three rustdoc errors sat in a `not(feature)` module.
  gate_selftest_case "$want" plant_doc_error_behind_not_a_feature_in_member
  gate_selftest_case "$want" plant_doc_error_behind_not_a_feature_in_excluded_root
  gate_selftest_case "$want" plant_doc_error_behind_not_a_feature_in_the_excepted_root
  gate_selftest_passes "public prose linking to a private sibling" \
    plant_public_link_to_private_item
  gate_selftest_passes "a link from the disarmed half into the feature-gated one" \
    plant_link_from_the_disarmed_half_into_the_gated_one
  gate_selftest_passes "prose behind the named default-features root's own feature" \
    plant_broken_link_behind_the_excepted_feature
  gate_selftest_passes "prose behind the excepted root's feature when pass 3 also reads that root" \
    plant_excepted_root_paired_module_plus_a_gated_break
  gate_selftest_passes "a cargo root the repository does not track (an agent worktree under .claude/)" \
    plant_untracked_worktree_with_broken_link
  # THE PROFILE AXIS, BOTH DIRECTIONS. The FIRES arm is the positive
  # control that keeps the PASSES arm from being vacuous; the PASSES arm
  # is the tripwire on a rustdoc that starts reading the other half.
  gate_selftest_case "$want" plant_broken_link_behind_debug_assertions
  gate_selftest_passes "a broken link behind not(debug_assertions) — no rustdoc invocation compiles that half" \
    plant_broken_link_behind_not_debug_assertions
  # THE TWO READERS. Both decide whether pass 2 covers anything, and
  # neither had ever been shown to fail — S157's class, in the gate
  # whose subject is that a guard never shown to fire is not a guard.
  # Each stub also breaks the pass ABOVE the reader, so the wanted text
  # is the reader's own diagnosis and not merely a non-zero exit.
  gate_selftest_without_tool cargo "cargo metadata failed"
  gate_selftest_without_tool git "git ls-files failed"
  # --print-roots, ON THE SAME DERIVATION. The hosted cache's scope is
  # whatever this prints, so a mode that printed a bare `.` — a reader
  # that failed quietly, a `dirname` that lost the outside roots — would
  # put the `fmt` job back to compiling every excluded root from nothing on
  # every run, with every gate still green. Both directions are checked:
  # the exact set on a clean fixture, and a diagnosis rather than a short
  # list when a reader cannot answer.
  gate_selftest_prints_roots
  GATE_SELFTEST_ARGS=(--print-roots)
  gate_selftest_without_tool cargo "cargo metadata failed"
  gate_selftest_without_tool git "git ls-files failed"
  GATE_SELFTEST_ARGS=()

  # `--skip-viewer-toolkit` HAD NO ARM AT ALL until this fixture grew a
  # `viewer` member: the flag takes that member out of the --all-features
  # invocation and puts it back at DEFAULT features, and nothing had ever
  # shown the second half of that happening.
  #
  # BOTH DIRECTIONS ON THE LINK LINT, because skip mode is the one mode
  # where `viewer`'s links are not read: the PASSES arm is Ev's ruling
  # in the harness rather than in prose, and the FIRES arm beside it is
  # what keeps that from being a pass over a pass that never ran.
  GATE_SELFTEST_ARGS=(--skip-viewer-toolkit)
  gate_selftest_case "$want" plant_bare_url_in_viewer_member
  gate_selftest_passes "a link into the app-gated half, which the skip-mode viewer pass renders at DEFAULT features and is ruled not to judge" \
    plant_broken_link_in_viewer_member
  GATE_SELFTEST_ARGS=()
  # THE CONTROL FOR THE PASSES ARM ABOVE: the same planted link with the
  # skip off, which is what every run whose seeds buy the toolkit takes.
  # It fires there, so the link lint is dropped on one pass and not lost.
  gate_selftest_case "$want" plant_broken_link_in_viewer_member

  # --workspace-pass, ci.yml's lint mode: it fires on a member's lib,
  # bin and example, and it does not read a root outside the workspace,
  # which its OK line says it leaves to the full gate.
  GATE_SELFTEST_ARGS=(--workspace-pass)
  gate_selftest_case "$want" plant_broken_link_in_member
  gate_selftest_case "$want" plant_broken_link_in_member_bin
  gate_selftest_case "$want" plant_broken_link_in_member_example
  gate_selftest_passes "a broken link in a root outside the workspace, which --workspace-pass leaves to the full gate" \
    plant_broken_link_in_excluded_root
  GATE_SELFTEST_ARGS=()
  # THE LINT JOB'S OTHER TWO FLAGS, which change where the checks come
  # from and what runs at once, and nothing that is read. The same breaks
  # fire, in the workspace pass and in the viewer pass beside it.
  local beside
  beside=$(mktemp -d)
  GATE_SELFTEST_ARGS=(--workspace-pass --skip-viewer-toolkit --checked-by-clippy "$SELFTEST_CLIPPY_ARGS" --viewer-target-dir "$beside")
  gate_selftest_case --also "no_such_item" "$want" plant_broken_link_in_member
  gate_selftest_case "$want" plant_broken_link_in_member_bin
  gate_selftest_case "$want" plant_broken_link_in_member_example
  gate_selftest_case "$want" plant_broken_link_on_private_item
  gate_selftest_case "$want" plant_bare_url_in_viewer_member
  gate_selftest_takes_clippys_check
  GATE_SELFTEST_ARGS=()
  rm -rf "$beside"

  printf '%s selftest OK: passes a clean three-root fixture, a public link to a private sibling, a link from a not(feature) half into the gated one, prose behind the excepted root'"'"'s feature (whether or not pass 3 also reads that root), an untracked worktree checkout, and a broken link behind not(debug_assertions) — the profile axis no rustdoc invocation reaches; fires on a broken link in a workspace member and in a root outside the workspace — in each of their same-named binaries and examples — on a private item, on an excluded root'"'"'s feature-gated prose, on a doc error inside a not(feature) half in each of the gate'"'"'s three root treatments, behind cfg(debug_assertions) (the control for the arm above), and when either cargo or git cannot answer; prints the derived root set under --print-roots, and diagnoses rather than shortening it when a reader fails; documents `viewer` at DEFAULT features under --skip-viewer-toolkit — firing there on a lint that is not about a link target, and deliberately NOT on a link into the app-gated half, which the same planted link with the skip OFF still fires on; and under --workspace-pass fires on a member'"'"'s lib, bin and example and leaves a root outside the workspace unread; and under --checked-by-clippy and --viewer-target-dir fires on the same breaks, and checks no member that clippy has checked\n' \
    "$(gate_name)"
}

# The modes are pulled out of argv before lib.sh's parser sees it, the
# way scripts/gates/probe-suite-census.sh adds its modes: `gate_parse_args`
# knows `--selftest` and `--root` and rejects anything else.
#
# THE DEFAULT IS THE WHOLE GATE. The nightly `rustdoc-roots` job and a
# developer at a prompt run all three passes over every cargo root, and
# a caller that names no mode gets that.
#
# `--workspace-pass` IS THE ONE REDUCED MODE, and it says so. It runs
# pass 1 alone, the workspace members' libs, bins and examples at
# --all-features, which is ci.yml's `lint` job: the whole gate costs about
# 10 min on a hosted runner and would double that job, while pass 1 is
# where a PR's renamed item breaks a link. Its OK line names itself and
# what it left out (the roots outside the workspace, the not(feature)
# halves), so a subset never reads as the whole.
#
# `--checked-by-clippy ARGS` and `--viewer-target-dir DIR` are for a caller
# that has run `cargo clippy --all-features -- ARGS` in this target
# directory and has cores to spare: what is read is the same, and
# `doc_cargo` and `gate` say what each does.
PRINT_ROOTS=false
WORKSPACE_PASS=false
SKIP_VIEWER_TOOLKIT=false
CHECKED_BY_CLIPPY=
VIEWER_TARGET_DIR=
gate_args=()
while [ $# -gt 0 ]; do
  case "$1" in
    --print-roots) PRINT_ROOTS=true ;;
    --workspace-pass) WORKSPACE_PASS=true ;;
    --skip-viewer-toolkit) SKIP_VIEWER_TOOLKIT=true ;;
    --checked-by-clippy) CHECKED_BY_CLIPPY=$2; shift ;;
    --viewer-target-dir) VIEWER_TARGET_DIR=$2; shift ;;
    *) gate_args+=("$1") ;;
  esac
  shift
done
if { [ -n "$CHECKED_BY_CLIPPY" ] && [ "$WORKSPACE_PASS" != true ]; } \
  || { [ -n "$VIEWER_TARGET_DIR" ] && [ "$SKIP_VIEWER_TOOLKIT" != true ]; }; then
  gate_error "$(gate_name): --checked-by-clippy is for --workspace-pass, and --viewer-target-dir for --skip-viewer-toolkit"
  exit 1
fi
gate_parse_args ${gate_args[@]+"${gate_args[@]}"}

gate_main
