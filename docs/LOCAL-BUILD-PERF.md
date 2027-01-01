# Local build performance — measured findings (2026-08-11)

Investigation of why ~10 concurrent agent lanes spend so much time waiting
on the `with-build-slot.sh` mutex. **Read this before tuning local build
config**: three knobs were tried, two were measured to be worthless or
harmful here and reverted, and the one thing that actually explains the
pain was not a compiler setting at all.

Companion to `~/.local/share/cad-work/bazel-verdict-report.md` (hosted-CI
compile cost) and PR #174 (which landed mold + line-tables-only on CI).
This document is about the LOCAL box.

**See also `docs/GENERICS-BUILD-COST.md` (2026-08-12)** — the other half
of the picture. This document is about *machine conditions*; that one is
about *what the compiler is actually spending time on* (answer: not the
`Real` generics; 62% of workspace LLVM IR is serde in one crate). It also
supersedes two numbers used here: the mold verdict below became the basis
for retiring mold from CI, and `test-fast.sh`'s 15× speedup is now 4.30×.

## 0. The machine

| | |
|---|---|
| CPU | Intel i7-1065G7 — **4 physical cores / 8 threads**, 15 W laptop part, sustaining ~1.5 GHz |
| RAM | 12.6 GB host, **10 GB** to WSL2 (`.wslconfig memory=10GB`) |
| Swap | 3 GB |
| Disk | single ext4-in-VHDX |
| gcc | 9.4 (Ubuntu 20.04) |
| Load | serves up to ~10 concurrent Claude agent lanes |

This is a 2019 ultrabook. **No configuration makes it serve ten agents
doing Rust compilation comfortably.** The width-1 build mutex is the
correct response to this hardware, not a workaround — see #230.

## 1. The headline: machine-condition variance dwarfs every config knob

The same cold `cargo build --workspace --all-targets`, **same config, same
tree**, 182–197 crates compiled, 30 test binaries, full DWARF both times:

| when | wall |
|---|---|
| 00:22:14 – 01:32:09 PDT | **4189 s (69m23s)** |
| ~08:00 PDT (control) | **189 s (3m08s)** |

**22x.** Both runs completed successfully (`cargo` printed its own
`Finished ... in 69m 23s`); neither hung.

Every compiler knob measured below moves single-digit percents or nothing.
**If build waits feel pathological, this is the term to investigate — not
flags.** The control run existed only because a 22x gap was far outside
#174's CI-measured -38%; without it the entire difference would have been
misattributed to the linker, and this document would be recommending mold.

### Leading hypothesis (UNVERIFIED — needs a #230-style measurement)

The slow window had **express-lane jobs running alongside the main-slot
build** (`clippy`, `cargo test`, the python suite, a `pncad-py` build). The
fast window did not.

#269 sized the express lane on #230's "concurrency costs ~40%". But #230
measured two *builds* on a box that was never memory-tight (min
MemAvailable 5.5 GB). At 10 GB with full-DWARF link jobs, the box can cross
into swap, where the penalty is nonlinear rather than a percentage. Swap
activity is real here: 854k pages out observed at session start.

**This is the highest-value open follow-up.** Design it like #230: express
job concurrent with a battery, memory sampled throughout, before the lane
is resized or kept.

## 2. What was measured, and what survived

All cold rows are `cargo build --workspace --all-targets` after
`cargo clean`; edit rows append a comment to one crate and rebuild.

| config | cold | edit geom-core | edit topo | `target/` |
|---|---|---|---|---|
| baseline (GNU ld, full DWARF, incremental) | 189 s | — | — | 4.7 GB |
| mold + line-tables-only + sccache, cold cache | 186 s | — | — | 1.5 GB |
| …same, warm cache | 96 s | 91 s, 89 s | 74 s, 88 s | 1.5 GB |
| incremental, no sccache | 156 s | **18 s, 19 s** | **10 s, 12 s** | 3.8 GB |

### KEPT: `debug = "line-tables-only"`

`target/` **4.7 GB → 1.5 GB (-68%)**. Buys **no measurable compile time**.
It is a SIZE knob, kept because ~10 lanes each carrying a `target/` on a
10 GB-RAM box is page cache and disk pressure. `debug-assertions` and
`overflow-checks` are unaffected — fail-loud postconditions keep their
teeth, backtraces keep file:line. Only debugger variable inspection is
lost, which no agent uses.

### REVERTED: mold

**189 s baseline vs 186 s with mold + thin debuginfo — noise.**

This does *not* contradict #174's -38%. That was measured across **261**
test binaries; after #179 and #387 this workspace has **14**, so the
per-binary link constant mold attacks is now a small share of the build.

Two notes for anyone tempted to re-adopt it from first principles:
* `-fuse-ld=mold` **does not work on this box** — it needs gcc 12.1+ and
  this is gcc 9.4. mold ships `libexec/mold/ld`; `-C link-arg=-B<that dir>`
  is what makes gcc resolve `ld` to it. This gcc gap is the most likely
  reason #174 read a local mold as a heavier lift than it is.
* Reverted rather than kept-as-harmless: Ubuntu 20.04 has no mold package,
  so it is a hand-installed dependency at a machine-specific path, and an
  unused dependency in the build path is a liability. **Revisit only if the
  test-target count grows back toward triple digits.**

### REVERTED: sccache — the instructive one

sccache is genuinely good at what it does. A new lane's cold build went
**156 s → 96 s** at a **99.4% hit rate**: the ~225 dependency crates are
byte-identical across lanes, content-addressed caching serves them, and
unlike a shared `CARGO_TARGET_DIR` it cannot ping-pong between branches.

**But sccache and incremental compilation are mutually exclusive.** sccache
hard-refuses to run with `CARGO_INCREMENTAL` set:

```
sccache: incremental compilation is prohibited: Unset CARGO_INCREMENTAL to continue.
```

There is no hybrid config. Adopting sccache forces `incremental = false`
machine-wide, and that costs:

| edit → rebuild | sccache, no incremental | incremental, no sccache |
|---|---|---|
| geom-core (invalidates 100% of test bins) | 91 s, 89 s | **18 s, 19 s** |
| topo (~71%) | 74 s, 88 s | **10 s, 12 s** |

**5–7x slower on the edit-rebuild loop.**

The trade is bad on *frequency*, which is the part that is easy to get
wrong: sccache saves ~60 s **once per lane creation**; incremental saves
~73 s on **every edit an agent makes**, dozens to hundreds of times a day
per agent. The rare operation was optimized at the expense of the constant
one.

**When sccache would be right:** if lane churn ever dominates — mass
lane creation, short-lived lanes that never reach a steady edit loop — it
is the correct tool for exactly that. It is wrong as a default.

**HOSTED CI IS A DIFFERENT QUESTION, AND IT WAS ANSWERED SEPARATELY.**
Nothing above transfers to the runner, and the 156 → 96 s figure must
not be quoted for it: the objection that decides it here (incremental
compilation) does not exist there, because `Swatinem/rust-cache` sets
`CARGO_INCREMENTAL=0` on every job it touches. Hosted CI ran its own
trial — `docs/CI-MINUTES-2026-08.md` finding F4, measured 2026-09-03 —
and came back negative for a reason that has nothing to do with the
local trade: **sccache does not cache `--crate-type bin`**, so every
test binary in the nextest archive is a miss by construction, and test
targets are 82 % of that job's compile time. The local numbers above
are about a lane's cold build of the LIBS, where sccache does work.
Two verdicts, two questions; neither is evidence for the other.

## 3. What actually helped: fewer test binaries

`crates/step-import` had no `autotests = false`, so its 26 `tests/*.rs`
files were 26 separate `[[test]]` targets — two thirds of every remaining
test target in the workspace. #179 collapsed the rest (249 → 12) on the
bazel-verdict finding that per-binary codegen+link was 96% of the CI build
job, and missed this crate.

Collapsing it (#387) took the workspace 39 → 14 test targets:

| | test targets | CI `build test binaries + archive` |
|---|---|---|
| before | 39 | 148 s |
| after | 14 | **108 s (-27%)** |

Single sample each and cache warmth may differ, so treat the percentage as
indicative — but the direction is consistent with the per-binary cost model.

**This is now gated.** `scripts/gates/test-aggregation.sh` asserts at most
one `[[test]]` target per workspace member, wired into `ci.yml`'s
discipline job and reached locally by the loop over `scripts/gates/`. It is the complement to
each crate's `every_suite_file_is_aggregated` test: that test catches a
crate that opted in but forgot a `#[path]` line, and **cannot fire for a
crate that never opted in** — which is exactly how step-import survived
#179. Both halves are needed.

Both halves proved themselves within hours of landing: the per-crate guard
caught `rw2_probes.rs`, which merged to main from another lane while #387
was open and would otherwise have silently stopped compiling and running.

### Consequence for agents

After aggregation, `cargo test -p <crate> --test <suite>` **no longer
works** — there is one binary named `all`, and suite names are module
prefixes. Use:

```
cargo test -p step-import --test all <suite>::      # e.g. wild::
```

### One build of each library, whatever the scope (2026-12-23)

Cargo unifies features over the selected packages, dev-dependencies
included, and hashes a crate with its whole dependency graph. The members'
dev-dependencies each named a different subset of the testing features, so
the 16 per-crate test scopes had 9 geom-core builds and 7 topo builds
between them, none of them the one `--workspace` makes (counted with
`--unit-graph`, no compile). Going from topo's tests to sweep's rebuilt the
kernel, and one edit was compiled once per scope used after it.

Now there is one build of each. `crates/dev-externals/Cargo.toml` says how,
and `scripts/check-gate-features.py --members` holds it in the lint job.
`cargo check -p sweep --tests` straight after topo's: 92 s to 50 s on a
4-vCPU cloud container. What is left is sweep and the crates topo's tests do
not use.

`check`, `clippy` and `test` still do not share builds of workspace members,
and neither does `--lib` with `--tests`, because `--lib` takes no
dev-dependencies. In an edit loop, stay with one of each.

### Hosted CI: no debuginfo, no examples (2026-12-23)

The gate compiled line tables into every crate, and
`CARGO_PROFILE_TEST_STRIP=debuginfo` took them out of every test binary at
the link. With `CARGO_PROFILE_{DEV,TEST}_DEBUG=0` topo's unit-test harness
compiles in 319 s against 361 s, its peak memory is 8.2 GB against 9.6 GB,
and the binary's size differs by 160 bytes in 160 MB. An earlier reading
(`work/ciw/the-test-jobs-build-time-candidates-measured.md`, row 8) could not
tell the two apart over its box's noise; this pair ran alone on an idle
4-vCPU container.

The nextest calls also take `--tests`, so cargo stops linking the examples
nextest never runs. Together, a cold build of the gate's topo scope goes from
550 s to 497 s.

The pin crates that held a gate scope to the `--workspace` feature set
(`gate-features`, `gate-features-app`) are gone, since every member's own
build has that set now. `cargo test --doc` compiled everything they pinned, so
a geom-brep PR built topo, sweep and profile for its doc-tests alone: 136 to
201 s of that step over 10 hosted runs, against 169 to 245 s for its whole
test build. A topo PR spent 28 to 47 s there, on sweep.

Local builds keep line tables (`.cargo/config.toml`), because
a local failure can be read by its backtrace.

### Unit-test harnesses at opt 0 (2026-12-23)

topo's unit-test harness recompiles topo and starts only when the library is
done, so it is the last thing a topo PR's test job waits for. At opt 1 it
took 327 s. `scripts/rustc-test-crates-opt0.sh` now builds topo's,
geom-brep's and editor-core's harnesses at opt 0, with every library still at
opt 1:

| opt 1 → opt 0 | topo | geom-brep | editor-core |
|---|---|---|---|
| harness compile | 327 s → about 120 s | 118 s → 46 s | 92 s → 42 s |
| fast set (all pass) | 4,584 tests | 2,208 tests | 483 tests |
| its wall time | 13.0 s → 20.5 s | 6.8 s → 10.2 s | 1.3 s → 1.6 s |
| slowest test | under 0.25 s → 0.54 s | 0.26 s → 0.66 s | under 0.25 s → 0.37 s |
| tests at 0.25 s or over | 0 → 26 | 1 → 18 | 0 → 2 |

The times are one 4-vCPU container's, with the tests run in parallel. The
2026-11-02 trial (`work/green/kernel-shard-long-pole-is-one-test-binary.md`)
put every crate's harness at opt 0, saw 14 tests cross 1 s, and was not taken;
none of these three harnesses has one over 0.7 s. The 0.25 s bar
applies to every fast test in a file that a PR edits, so a PR near one of
these tests can be red for a test it did not write.

The nightly's full-suite build takes this lever too since 2027-01-01, by name
(`CAD_OPT0_ONLY`), for seven test binaries that run for seconds. Its libraries
are at opt 2, so these times do not apply there; `work/perf/log.md` has its own.

Read again over 7,569 fast tests the same evening, each run alone and scaled
by the speed reference: about 40 cost 0.25 s or more, against about 5 at
opt 1. The time is in calls that opt 0 does not inline (`SlotMap::get`,
`Option::map`, `memcpy` of large frames), spread flat, so what a test can do
is move its own hot loop into `test-utils`, which builds at opt 1
(`test_utils::source::holds` took topo's `the_rungs_are_decided_in_one_place`
from 0.49 s to under 0.17 s here). Flags do not close the gap: on geom-brep's
48 slowest, MIR inlining at opt 0 took the sum from 10.4 s to 9.8 s, and opt 1
without LLVM's passes to 8.9 s for 89 s of compile against 54 s. Opt 1 is
6.0 s, for 119 s. sweep's harness compiles in 12 s at opt 1 and
is left there.

### mesh's two test crates at opt 0 (2026-12-26)

The root manifest builds `mesh` at opt 2 in the dev profile, for the suites
that tessellate through it, and cargo gives its unit-test harness and
`tests/all.rs` the same level. The wrapper now builds those two at opt 0. The
library stays at 2. The command is `test (app)`'s build, with its settings, on
one 4-vCPU container, the externals built already. The fast tests ran three
at a time and the slow ones four at a time:

| opt 2 → opt 0 | harness | `tests/all.rs` |
|---|---|---|
| compile | 210 s → 11 s | 226 s → 7 s |
| fast set (all pass) | 271 tests | 210 tests |
| its tests' times added up | 3.9 s → 5.2 s | 6.1 s → 5.9 s |
| slowest fast test | 0.22 s → 0.67 s | 0.26 s → 0.29 s |
| slow set (all pass) | 53 tests | 100 tests |
| its tests' times added up | 76 s → 114 s | 1,041 s → 1,071 s |

The whole build took 763 s and takes 673 s, one run each: what ends it is
`editor-core`'s `tests/all.rs`, before and after. Fast tests that take 0.25 s
or more, run so, go from 1 to 4. Read alone at opt 0,
`cert_cone_reads_the_axis_term_to_its_own_rounding` takes 0.39 s and
`a_strip_lattice_off_row_sliver_stays_inside_the_box_bound` 0.31 s, from 0.21 s
and 0.06 s, so, as above, a PR that edits `cert.rs` or `nurbs_cert.rs` can be red
for one of them. CI's machines run them in about half the time.
`in_the_development_a_nodes_box_is_its_sector` went from 0.21 s to 0.78 s, and
takes 0.21 s again now that it reads only the samples beside each node.

## 4. Operational traps found along the way

* **Killing a slot-wrapped build does NOT free the mutex.** Children
  inherit the flock fds, so an orphaned `cargo` reparented to init keeps
  the slot held. Kill the whole process tree. Diagnose with
  `fuser -v ~/.local/share/cad-work/locks/slot-1.lock`, which shows true fd
  holders (the `.holder` files are best-effort reporting and do lie).
* **A daemon spawned under a slot holds the lock forever.** If a compiler
  cache or watcher is ever added to the build path, pre-start it *before*
  `with-build-slot.sh` opens its lock fds. See the comment at that point in
  the script.
* **Unsetting `RUSTC_WRAPPER` does not bypass a config-file wrapper.** Once
  `rustc-wrapper` is in `~/.cargo/config.toml`, env `RUSTC_WRAPPER=""` is
  ignored; `CARGO_BUILD_RUSTC_WRAPPER=""` is the override that works.
* **GitHub check rows can hang "pending" on a completed run.** Two jobs on
  #387 reported `completed_at: null` and pending in `gh pr checks` while
  every step read `completed/success` and the run concluded `success`.
  Check the **run** conclusion, not the per-check rollup, or a monitor will
  wait forever.
* **Unquoted heredocs execute backticks in comments.** A generated config
  file's comment containing a backticked `cargo build --workspace
  --all-targets` was command-substituted and actually ran.

## 5. If you pick this up next

Ranked by expected value:

1. **Measure the express-lane cost model** (§1). The 22x term. Everything
   else is rounding error next to it.
2. **Leave the compiler flags alone** unless the test-target count grows
   substantially. mold and sccache are measured dead ends *at this size*;
   §2 records the conditions under which each becomes right again.
3. **Move builds off this box** if agent count grows. 4 cores at 1.5 GHz
   cannot serve 10 agents; the repo already has hosted CI and a hosted
   render lane (#323/#338), so the pattern exists.
4. **Reduce build frequency**, not build cost: `cargo clippy`/`check` over
   the whole workspace is ~36 s against minutes for a full build.

## 6. `scripts/` vs `local-scripts/` (2026-08-11)

Tooling is split by **who runs it**, because a change to a purely local
script was forcing the full hosted matrix (`ci-filter.py` is an allowlist
that fails closed, and `scripts/**` was unrecognised ⇒ `TIER=all`).

* `scripts/` — the things **hosted CI runs**, `scripts/gates/` included:
  `ci-filter.py`, `check_admesh.sh`, `check_step.sh`,
  `step_import_check.py`, `k_probe_sweep.sh`. Changes here still force
  `TIER=all`; they can move a hosted result.
* `local-scripts/` — everything else (`with-build-slot.sh`, `test-fast.sh`, `new-lane.sh`, `clean-lanes.sh`,
  `fmt-all.sh`, `render-hosted.sh`, `setup-build-env.sh`, `hooks/`,
  `monitors/`, `review-lily/`). Classified non-triggering, like docs.

**The split is enforced, not conventional**: every workflow job runs
`rm -rf local-scripts` immediately after checkout. A workflow that grows a
reference to a local script fails loudly on the next run rather than
silently coupling the hosted gate to a developer's machine — which is what
makes it safe for the filter to skip CI on those changes.

### The stranded-hook trap (self-healing since 2026-08-11)

`new-lane.sh` stores the hooks path in each clone's `.git/config`, so the
split stranded every EXISTING lane: git finds no hooks directory and runs no
hook **without saying anything**, so the pre-push `fmt-all --check` simply
stops. A silent failure, which the charter does not tolerate.

It bit this investigation's own lane first — its two pushes after the move
ran no hook at all, and only the CI `rustfmt` row (the backstop) would have
caught a violation.

`with-build-slot.sh` now repairs a dangling `core.hooksPath` on the spot and
says so, because it is the one script every lane runs constantly: a stranded
lane fixes itself on its next build instead of waiting for someone to
remember a one-liner. If the hooks directory is missing entirely it warns
loudly rather than proceeding quietly. The manual equivalent, if you want it
now: `git config core.hooksPath local-scripts/hooks`.

**The self-heal was a MIGRATION SHIM — RETIRED 2026-08-15 (due
2026-08-13; the expiry nag did its job).** Every lane had cycled, so the
repair block is deleted; what remains in with-build-slot.sh is the loud
WARNING on a dangling `core.hooksPath` (a permanent repair path would
hide the very misconfiguration it papers over — the warning names the
one-liner fix instead).

**General lesson, worth more than this instance**: a repo-relative path
cached in per-clone git config is invisible to any repo-side rename. Grep
for `git config` when moving directories.

## Reproducing

Scripts and their full logs are archived on the branch
**`scratch/build-perf-experiments-2026-08-11`** under
`experiments/build-perf-2026-08-11/` (116 KB). That branch is a scratch
archive and is NOT for merge; its README maps each script to the numbers it
produced, and records how to read them honestly — including which runs
FAILED and why each failure was itself a finding.

They take the exclusive build slot and block every other lane: a cold
workspace build here is minutes at best and over an hour at worst, so scope
deliberately and announce it before starting.
