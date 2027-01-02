#!/usr/bin/env python3
"""Shared CI change filter — the SINGLE implementation of change
classification, used by .github/workflows/ci.yml (its `filter` job is a thin
YAML wrapper). There is no second copy of these rules anywhere, and the
synthetic-diff tests exercise the one script CI calls.

Three tiers (Ev's ask: "changing a core crate runs everything, adding a
new crate only runs that new crate's tests" — dependency-AWARE, not naive
per-crate):

  TIER=docs     only NON-TRIGGERING paths changed — *.md anywhere,
                memories/, local-scripts/, .claude/, a .gitkeep under docs/
                (the full list is
                `_is_docs`, and the two trees past memories/ are ones
                hosted CI structurally cannot read). Nothing builds; the
                `docs-only ok` marker job is the whole gate. (Floor
                convention: floors apply to CODE PRs.)
  TIER=all      a workspace-level file changed — the change can move any
                crate's build, so everything runs, unscoped.
  TIER=closure  only crate sources changed — counting a page outside the
                members that members read (it seeds its readers) and an
                exact-name slow-set edit to .config/nextest.toml (it seeds the
                crates its names belong to, as a changed cost comment beside it
                seeds the crate it names), and a script under scripts/ whose
                every reader is accounted for (it seeds the members whose
                suites read it). PKGS is the DEPENDENT CLOSURE: the changed
                members (SEEDS) and every member that transitively depends on
                them (dev-dependencies INCLUDED — a dev-dep edge is a real
                build edge for `cargo test`). A tree-wide guard runs when its
                own crate is in it, and nightly (NO READ REACH, in `classify`);
                `REACHED` stays empty. The PR GATE tests the SEEDS alone
                (`GATE_SHARDS`); `.github/workflows/closure.yml` tests the
                rest of the closure (`CLOSURE_SCOPE`) outside the gate, and
                clippy checks the whole closure inside it.

Classification is an ALLOWLIST, so it fails CLOSED by construction: a path
is scopable only if `_is_docs` recognises it as non-triggering or it lives
inside a known workspace member's directory. Anything unrecognised — a new
top-level file, a new excluded workspace, a renamed crate dir — is TIER=all.
Every error path (git failure, cargo-metadata failure, empty diff, a
crates/ subdirectory that is not a member) also lands in TIER=all.

Why no third-party tool. `determinator` (guppy) is the obvious ecosystem
answer and was evaluated: it is a LIBRARY with no binary (0.12.0, published
2023-06-26, no `bin_names`), so adopting it means writing and compiling a
bespoke Rust CLI here; it also wants `cargo metadata` for BOTH the base and
head revisions (it diffs package graphs), i.e. a second checkout; and its
headline feature — rules for mapping non-Cargo files onto packages — is
exactly the part this repo has to spell out by hand anyway (tier `all`
below). `cargo-nextest`'s `rdeps(pkg)` filterset expresses the closure
natively — and nextest WAS later adopted as the test runner (2026-08-03,
the build-once/archive restructure; its doc-test gap is covered by
explicit `cargo test --doc` rows). The filter still does not use
`rdeps()`: this script must also classify NON-test rows (clippy scope,
per-job roots, the docs/all tiers), so the ~40-line graph walk over
`cargo metadata --no-deps` remains the single implementation rather than
splitting the closure logic between two tools.

Usage:
  ci-filter.py --base <ref>        classify `git diff --name-only <ref>...HEAD`
  ci-filter.py --files <path|->    classify an explicit newline-separated list
  ci-filter.py --selftest          run the fixture battery below and exit
  ci-filter.py ... --config eps=least klint=dev-probe
                                   NARROW the run to those points (below)
  ci-filter.py ... --config-from-message <file>
                                   read that same request out of a commit message
  ci-filter.py ... --notices <file>
                                   also write the human notices (the
                                   gated-suite skips) to <file>,
                                   for a caller that relays them verbatim
  ci-filter.py --force-all         take no diff at all; return the `all` tier
  ci-filter.py --gated-set         print ONE nextest filterset expression
                                   selecting every gated suite in the tree
                                   (the nightly's ungated re-take), or
                                   `none()`; not the KEY=value stream

Output: KEY=value lines on stdout, one per line, safe to append to
$GITHUB_OUTPUT and to parse with `while IFS='=' read -r k v`.

  TIER=docs|all|closure
  PKGS=<comma-separated members, empty for docs, all members for `all`>
  REACHED=<the members PKGS holds for what they READ rather than for what they
                depend on — the read reach's addition to the dependent closure,
                empty on tiers docs and all and on a closure that already held
                them. `decorate` subtracts it again before keying JOB_ROOTS, so
                pinning a guard cannot silently switch a named job row on>
  CARGO_SCOPE=--workspace | -p a -p b ...
  TEST_SCOPE=<clippy's scope: CARGO_SCOPE, plus test-utils on a closure>
  TEST_SHARDS=<JSON list of {"shard": "kernel"|"sweep"|"app", "scope": ...},
                TEST_SCOPE split in three; `[]` when nothing builds. See
                `test_shards`>
  GATE_SCOPE=<the gate's packages as -p flags: TEST_SCOPE off the closure tier>
  GATE_SHARDS=<the same split over what the PR gate tests: SEEDS plus test-utils
                on a closure, TEST_SHARDS on every other tier. ci.yml's test
                matrix. See `gate_shards`>
  CLOSURE_SCOPE=<-p flags for the closure less the gate's packages; empty on
                every tier but closure and when the seeds are the whole
                closure. closure.yml's scope>
  SLOW_PARTS=<JSON list of {"part", "expr", "scope", "targets", "slice"}>
                                with `--slow-tokens FILE` only: the slow-set
                                tests the diff adds or edits in a SEED (the
                                tokens are `check-fast-set-times.py
                                --new-since`'s), in one part or several, a
                                runner each. A part is a nextest filterset, the
                                packages owning its tests (-p flags), the test
                                targets holding them (--lib / --test flags),
                                and the slice of them it runs. ci.yml's `slow
                                set` job builds and runs exactly these; `[]`
                                when the diff selects none. See `slow_parts`
  RUN_BUILD=true|false          any cargo/grep row at all (false only for docs)
  RUN_EDITOR_CORE=true|false    the editor-core rows (see JOB_ROOTS)
  RUN_STL=true|false            watertight (admesh) row
  RUN_STEP_EXPORT=true|false    step export fixtures (freecad) row
  RUN_PNCAD_PY=true|false       whether this diff's SEEDS reach the members a
                                BUILD OF THE WHEEL compiles (pncad-py's non-dev
                                dependency closure; see `pncad_py_seeds`).
                                REPORTED, GATES NOTHING — the python suite runs
                                on every code-tier run in both halves
  RUN_INTERVAL_BACKEND=true|false   interval-transcendentals' own workspace
  RUN_INTERVAL_ORACLE=true|false    its oracle-inari certification tier
  RUN_TOPO_RELEASE=true|false   corrupt input (release profile) row
  RUN_K_LINT=true|false         k-lint (gate) row
  EPS=default|<value>|all       which tolerance row(s) this run gates. `all`
                                unless a request narrows it
  KLINT_ROW=<unification>|all   which of `k-lint (gate)`'s five feature
                                unifications this run gates. `all` unless a
                                request narrows it, and ci.yml fans `all` out
                                as five matrix legs the way it fans `EPS=all`
                                out as three
  ALL_REASON=<why TIER is all: a requested whole run, a diff that could
                not be read (an unresolvable base, an empty diff), or the
                workspace-level change and its path; empty on other tiers>
  SEEDS=<comma-separated members whose OWN non-docs files changed, on
                                every code tier; empty when none did (docs,
                                aux, a workspace-level file alone) and when
                                no diff was read (--force-all)>
  CONFIG_SOURCE=eps:<src> klint:<src>
                                where each of the two values above came
                                from: `unsampled` (the whole dimension runs,
                                which is now every dimension's default) or
                                `requested` (--config, which is where ci.yml's
                                `workflow_dispatch` inputs land). There is no
                                third source: the vocabulary names what can
                                happen and nothing else
  TEST_FILTER=<nextest filterset expression>|<empty>
                                the GATED SUITES this run does not execute,
                                as one `-E` expression EXCLUDING them
                                (`not (A | B | ...)`), or empty for the
                                ordinary whole-suite run. Both run legs
                                append it; see THE PER-FILE TEST GATE below
  RUN_VIEWER_TOOLKIT=true|false the eframe/wgpu rows (`clippy -p viewer
                                --features app`, the doc gate's
                                --all-features pass over viewer) — keyed on
                                SEEDS, not on the closure; see
                                `VIEWER_TOOLKIT_SEEDS`

CONFIGURATION COVERAGE. NOTHING HERE IS SAMPLED (2026-09-04, two
authorisations from Ev in chat: "feel free to reinstate full runs instead of
sampling" for the lane and the eps row, then "you can un-sample k-lint" for the
row that was left).

THE LANE AND THE EPS ROW ARE NOT SAMPLED.

THE LANE AXIS IS GONE (RING-4, H5 ruling 1 cut (iii)). There were two COMPILE
MODES, default features and `--features interval`; the feature is deleted and
the certified code compiles in every build, so there is one archive, one build
and one lane, and the eps row is the only runtime dimension a test leg has.
What the paragraphs below say about "the lane" describes the axis as it was;
where they state the present, they have been re-taken for one compile mode.

WHAT THAT UNDOES. From 2026-08-22 to 2026-09-04 a run drew ONE of those six
points from the head SHA and let repetition cover the rest. The premise was a
scarce billed resource — `docs/CI-MINUTES-2026-08.md` opens with the Actions
allowance being consumed faster than the work justified — and that premise
died when the repository went public on 2026-09-03: standard-runner minutes
are free and the runner is 4 vCPU / 16 GB (was 2 / 7). The sampling argument
was sound and it was never free: each point gated about one run in six, so a
break confined to one of them merged green and surfaced later, on a branch
belonging to whoever next drew it. Nothing about the soundness argument
changed; the thing it bought stopped having a price.

WHY THIS IS AFFORDABLE, AND IT IS NOT A 6x MULTIPLIER. The nextest archive is
built once per COMPILE MODE, and eps is RUNTIME env (CAD_TOLERANCE_EPS) read
by bit-identical binaries — so six points were TWO builds and TWELVE test jobs,
not six builds, and with one compile mode left the three eps rows are ONE build
and SIX test jobs. Builds dominate; test legs are the cheap half. Measured on the
4-vCPU runner, over the 72 code-tier runs of one 3.9-hour window: the whole
matrix costs about **+15 job-minutes on a TIER=closure run and +19 on a
TIER=all one**, against medians of 22 and 31.

WALL CLOCK IS NOT FREE AND THE FIRST VERSION OF THIS NOTE SAID IT WAS. The eps
legs do start together behind an archive that was already being built, but a
run's wall follows their MAXIMUM, and the maximum of six legs is larger than
the maximum of two. THE SIZE OF THAT WAS FIRST WRITTEN AS ~+20 s OF CRITICAL
PATH on a run that would have drawn `interval` anyway, and the 2026-09-12
shard measurement falsifies it: the eps rows' cost on that lane is the
ε = 1e-12 leg, which runs several times the ε = default leg beside it, so the
term is hundreds of seconds and not tens. The "+96 s in expectation on a
TIER=all run" that was composed from it — with the ~+172 s the interval
archive adds to a run that would have drawn `default`, which nothing here
re-took — goes with it. Neither figure is re-derived here.

THE LAST JOB ON THAT PATH IS THE eps = 1e-12 LEG — the interval lane's until
that lane became the only one — AND IT USED TO BE NAMED AS
`test (interval, eps = default, 1/2)` HERE (corrected 2026-09-12).
That naming was right when every interval leg cost about the same; it is not
now. On the runs measured the ε = 1e-12 row carried one editor-core
tolerance-study row (`r2_m10_6_probes_interval`, deleted in the 2026-09-28
CI-latency cut) that was most of its leg at that ε and a rounding error at the
other two, so the leg holding it finished last on EVERY code-tier run measured — 30 of them,
18 at the live count of 2 and 12 more across counts 2, 3, 4 and 6. THE
DURATIONS ARE NOT RESTATED HERE, because this note would be their fifth home
and three of the four disagreed on the day they were written.
WHICH shard of that row holds the test is not fixed: the count partition reads
no timings, so it moves with the test list. Separately, and unchanged, the two
editor-core steps ride on shard 1 of the FIRST eps row — that is where they
are wired, not where the wall is.

THE JOB-MINUTE FIGURES ARE FLOORS, NOT FORECASTS: three un-sampled runs came in
at 54.0 / 44.4 / 49.7 job-minutes against a 30.6-minute TIER=all median. The
population, the arithmetic and both corrections are in
`docs/CI-MINUTES-2026-08.md`, under the 2026-08-22 sampling section this
supersedes.

THE K-LINT ROW IS NOT SAMPLED EITHER, AND IT WAS THE LAST ONE (2026-09-04,
Ev in chat: "you can un-sample k-lint"). `k-lint (gate)`'s five FEATURE
UNIFICATIONS (see `KLINT_ROWS`) were drawn one per run under a salt of their
own. This script now prints `KLINT_ROW=all` on every run and ci.yml fans that
out as FIVE MATRIX LEGS, one per unification, exactly as it fans `EPS=all` out
into three.

THE COST SHAPE ARGUMENT WAS RIGHT AND IS NOT WHY THIS STAYED SAMPLED. Three eps
rows are ONE nextest archive replayed under a different env var; five
unifications are five COMPILES of demos/tour and the kernel crates that share
almost no artifacts, because `--release` and dev are different profiles and
`budget` and `probe` are opt-in features gated at a module boundary, so each is
its own fingerprint for every crate that sees it. That is a real difference and
it is why this dimension was scoped out of the lane/eps unit. What it never
was, until 2026-09-04, is a cost with something on the other side of it.

WHAT PUT SOMETHING ON THE OTHER SIDE: `#1756` -> `#1775`. On run 33834607784,
`k-lint (gate)` concluded SUCCESS with `demos tour fmt + clippy` SKIPPED — the
run drew `release-budget`, and 12 of that job's 14 row steps did not execute.
(14 is the row-gated set; 19 was the highest step NUMBER in that job's step
list, which also counts checkout, the prune, the toolchain and the cache.)
The clippy break that step would have caught reached main and stayed there
until a separate PR repaired it, and three lanes read the identical green in
three different ways, one of them concluding main had been fixed when it had
not. `demos/tour` and `demos/wild` are EXCLUDED workspaces, so no
`--workspace` check reaches them and the drawn row was their only gate.
A green job name over a skipped step is what the draw actually cost.

FIVE LEGS, NOT ONE JOB FIVE TIMES OVER. ci.yml's own header used to argue
against a matrix here on the grounds that it "would pay this job's setup and
cache restore five times to run one row's worth of work". That argument dies
with the draw and not before it: un-sampled, the work IS five rows' worth, so
five setups buy parallelism rather than paying for nothing. The rows are
self-contained — the two that consume a CSV consume one the step above them in
the SAME row wrote — which is what makes the row the matrix axis. The two cache
lanes survive and get sharper: the key is still the row's first token, so each
leg restores its own profile's lane instead of one lane thrashing between
profiles.

THE PATH PIN WENT WITH THE DRAW, the way `_forces_interval` went with the
lane's. `_forces_klint` substituted the row that RUNS a changed `tools/` crate's
own suite ahead of the seeded draw (Ev's ruling, 2026-08-29), and failed closed
into `all` when the file list could not be resolved. A run that gates every row
has nothing left to pin: the pin could only re-state the default or narrow it,
and narrowing on a path is the one thing this file will not do. So
`KLINT_PATH_ROWS`, `KLINT_PIN_ROOTS` and `KLINT_PIN_FALLBACK` are deleted with
it. The ruling's subject — a tool crate's guard living in that crate's own test
suite, reached by exactly one row — is now satisfied on every run rather than
on the runs a mapping remembered to cover.

NOTHING READS A SEED. `--seed` and `_sample` are gone: the lane and the eps row
stopped reading the seed on 2026-09-04 and the k-lint row was the only caller
left. A `--seed` on the command line is now an unrecognised option and reds,
which is this file's standing answer to an input it cannot make sense of. Both
properties the seeding bought — a re-run of the same commit picks the same row,
and the row is recoverable from the SHA alone — are answered instead by there
being no row to pick.

A NOTICE IS NOT A MATRIX POINT AND MUST NOT ENTER THE KEY=value STREAM. What is
left to announce here is the gated-suite skips, and
they go to STDERR and into `--notices` when a caller asks for it — never to
stdout, where both halves append to $GITHUB_OUTPUT or read with
`IFS='=' read -r k v` and one extra line would be one bogus output key. THE
WORDING LIVES HERE AND ONLY HERE. ci.yml used to restate the notices in its own
prose so it could print them where a reader looks, and the two copies drifted
twice — one claimed a pin's reason always names a file (the fail-closed arm
named none), the other said "DEFAULT LANE DRAWN" over a lane that had been
requested. `--notices` is the relay that removed the second copy.

THE LANE WAS NEITHER DRAWN NOR PINNED from 2026-09-04, and since RING-4 there
is no lane to draw or pin. `#1122`'s ruling — a filename is not evidence about
semantics — outlived `_forces_interval` as `_advises_interval`, a notice for a
run a REQUEST narrowed to the default lane over `*interval*` files; with no
default lane left to narrow to, the advisory went with the axis.

NARROWING A RUN TO ONE POINT (2026-08-28, Ev's ask; repurposed 2026-09-04 when
the draws went, and reduced to ONE SPELLING on 2026-09-04). While the draws
existed, this was how someone ASKED for the point a draw kept missing. There is
now exactly one way to say it:

  --config eps=least klint=dev-probe   THE INVOCATION says it,
      and it MAY NARROW. ci.yml's `workflow_dispatch` inputs land here, so a
      run can be aimed at a configuration with no commit and no push — typed
      by whoever is standing there now, which is what a deliberate narrowing
      is.

THERE WAS A SECOND SPELLING AND IT IS DELETED (2026-09-04, Ev: *"i see in 1855
it's still talking about the ci config trailer; that code should be deleted
since it's no longer live"*). `--config-from-message` read a `CI-Config:`
trailer out of the head commit's message and was ADDITIVE-ONLY: it could not
gate less than an unmarked run, because a trailer is COPIED rather than typed
and rides one push with nobody standing over it. Once un-sampling reached the
last dimension, "additive-only" and "every dimension already runs whole" met:
the only values a trailer could legally name were `lane=both`, `eps=all` and
`klint=all`, each of which changed nothing, and every other value red the
classify step. NO INPUT MADE IT USEFUL — it could restate the default or fail —
so the path is gone rather than kept as a spelling whose entire legal
vocabulary is a no-op. What it was for survives in the dispatch input, which
is the deliberate act it was never a good shape for.

The request does nothing but replace a value before it is printed — no job
condition, no matrix and no cache key reads anything but the EPS /
KLINT_ROW lines, so a narrowed run runs the identical gate that point runs
inside a full one. A NARROWED RUN ANNOUNCES ITSELF ON THE RUN PAGE: ci.yml's
`the configuration this run gates` step emits a `::warning::` annotation
whenever EPS or KLINT_ROW is not the whole dimension, which is the one
channel that reaches a reader who never opens a job log.

WHICH CONFIGURATION GATED THIS COMMIT is recoverable from CONFIG_SOURCE, which
ci.yml prints in a step that always runs. A dispatch's answer lives in one
run's inputs and not in the commit, and that is now the only answer there is;
the trailer's one advantage over it died with the values that made it a no-op.

PRECEDENCE is the invocation over the default, PER DIMENSION. A dimension
nobody names keeps its default, and every default is now the WHOLE dimension —
every eps row and every k-lint unification — so `--config
eps=least` narrows one axis and leaves the rest whole.

A REQUEST THAT NAMES NO REAL POINT IS A HARD FAILURE, not a fallback to the
default: an unknown key, an unknown value, a repeated key, a token that is not
`key=value`. This is the one place in this script that does not fail into
more work, and the asymmetry is the point — every other failure here is an
inability to classify, where running everything is the safe answer, while
this one is an INPUT ERROR whose author is standing there reading the result.
Failing open would hand them a green run over a configuration they did not
ask for, which is exactly the question they were asking.

`eps=all` IS A LEGAL REQUEST, AND WAS NOT BEFORE 2026-09-04. It used to mean
"every row" to the local half, which loops over them, while the hosted eps
rows put the value straight into CAD_TOLERANCE_EPS, where `all` is a parse
error by design. The hosted half now expands `all` into three matrix legs
before any value reaches that variable, and `all` is what this script prints
when nobody narrows the dimension — so refusing it as a request while emitting
it as the default would be incoherent. `klint=all` is legal on the same
terms; both spell "every row of that dimension".

THE PER-FILE TEST GATE (2026-09-02, S-TCOST lever 3; work/tcost/TCOST-1.md).
A suite that exercises the logic of a few named source files runs on a
pull-request gate only when one of those files, or the suite's own file, is
in the diff — rather than whenever any crate in its dependency closure moved,
which is what TIER=closure alone says. The suite names those paths ITSELF, in
a `test_utils::gated_to!` marker at the top of its file, and `TEST_FILTER`
above is the nextest expression that subtracts the untouched ones.

WHY A SUITE MAY BE SKIPPED AT ALL, since a skipped detector is normally the
thing this file refuses. `docs/CI-MINUTES-2026-08.md` §*What is NOT sampled*
draws the line at PERSISTENCE: skipping is sound for a detector whose subject
persists in the tree, and unsound for a detector of ABSENCE, which leaves no
future red behind. A gated suite's break persists — the code it was written
against is still wrong tomorrow — and the nightly's `--gated-set` row runs the
WHOLE gated set ungated on any day main moved, so the longest a break confined
to an unnamed path can hide is a day. This is the same argument the k-lint
draw rests on, at a longer period, and implementer-discipline §8
already RULED the case for the first users: a fuzzer must be *"MARKED to run
only on changes to the code it was written to test"*, and one that is not
gated is a defect in the fuzzer.

RECORDED, NEVER SILENT, like every other skip here: one notice line per
skipped suite naming the suite and the paths that were not in the diff,
relayed by ci.yml's `the configuration this run gates` step, and both run legs
echo `TEST_FILTER` before invoking nextest.

The derivation, the marker's spelling and every fail-open arm are at THE
PER-FILE TEST GATE section further down this file, beside the code.

`--force-all` TAKES NO DIFF AT ALL and returns the `all` tier: everything
runs, unscoped. It is for the dispatch aimed at a ref whose diff against a
base is not the question — main after a merge, most often — where classifying
against the default branch comes back empty. It is not a workaround for a
base that is hard to name: with no file list the path-keyed signals fail
CLOSED, so such a run certifies the oracle. The k-lint row is not among those
signals any more — every run gates all five unifications, and there is one
compile mode — so there is nothing left for an unresolvable file list to fail
closed INTO.
"""

from __future__ import annotations

import argparse
import collections
import itertools
import json
import os
import re
import subprocess
import sys
import tomllib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import slow_set

# Files that cannot move a hosted CI result.
#
# Documentation: deliberately narrow — only Markdown (anywhere) and the
# memories/ tree.
#
# EXCEPT THE MARKDOWN A CRATE COMPILES IN, and that exception is DERIVED, not
# listed. `crates/pncad/src/guide.rs` pulls `docs/GUIDE.md` and four pages
# under `docs/guide/` into rustdoc with `#![doc = include_str!(...)]`, which
# makes every Rust block in them a doctest, and `crates/pncad-py/tests/`
# executes the python blocks out of those same pages and out of that crate's
# README. An edit to any of them can turn a build red — so they are not docs.
#
# THE SET IS READ OFF THE SOURCES ON EVERY RUN (`_compiled_markdown_readers`
# and `_markdown_python_readers` below) and must stay that way. A sentence
# here naming today's pages would be a second roster, and this one is the file
# that decides whether anything runs: the last such sentence said `include_str!` was
# unused, went on saying it after five pages started being compiled in, and
# nothing could contradict it.
#
# local-scripts/: the LOCAL half of the tooling split (2026-08-11). No
# hosted job whose result is a build, a lint or a test may depend on
# anything in there, and that is enforced STRUCTURALLY rather than by
# convention — every workflow job that checks the repo out deletes the
# directory right after, so a workflow that grew a reference to it fails
# immediately and loudly instead of silently coupling the hosted gate to a
# developer's machine. Scripts hosted CI DOES run stay in scripts/, out of
# this tier, because a change to any of them can move a result.
#
# .claude/: agent session config (2026-08-15) — the SessionStart hook that
# provisions a Claude Code on the web container, and the settings.json that
# registers it. It is local-only tooling in exactly the sense above, just
# for an agent's container rather than a developer's laptop: it runs when a
# SESSION opens, never when a workflow does. It rides the SAME structural
# guard, and deliberately so — the prune step that deletes local-scripts/
# deletes this too, so the claim "hosted CI does not read .claude/" is
# checked on every run rather than trusted. Before that guard existed, a
# one-line hook edit cost a full 20-row gate including both render lanes.
#
# The distinction to keep hold of if this list grows again: a path belongs
# here only when hosted CI CANNOT read it (proven by the prune), not merely
# when it looks developer-ish. Anything hosted CI does read — scripts/,
# .github/, .cargo/ — stays out of the docs tier.
#
# Still an allowlist, still fails closed: a new top-level directory is
# unrecognised and lands in TIER=all, and so does a new file directly under
# scripts/ unless its readers are derived (`_script_reader_members`).
def _is_docs(path: str, consumed: frozenset[str] = frozenset()) -> bool:
    if path in consumed:
        return False
    return (
        path.startswith("memories/")
        or path.endswith(".md")
        or path.startswith("local-scripts/")
        or path.startswith(".claude/")
        # Git's placeholder for an empty directory: it has no content to read.
        or (path.startswith("docs/") and path.endswith("/.gitkeep"))
    )


# `include_str!("x")` / `include_bytes!` / `include!`, capturing the literal
# when there is one. A mention in prose (`\`include_str!\`ing the two lane
# files`) carries no `(` and is not a match.
_INCLUDE_RE = re.compile(r"\binclude(?:_str|_bytes)?!\s*\(\s*(\"[^\"\n]*\")?")
_INCLUDE_HEAD_RE = re.compile(r"include(?:_str|_bytes)?!")
# Every Rust tree in the repo, workspace members and excluded workspaces
# alike: a page compiled into demos/tour's docs is compiled in just the same.
_RUST_TREES = ("crates", "demos", "tools", "interval-transcendentals", "font-readers")


def _compiled_markdown_readers(root: str) -> dict[str, set[str]]:
    """Each `.md` some Rust source compiles in -> the repo-relative sources
    that compile it.

    FAILS CLOSED, twice over. An `include!` whose argument is not a plain
    string literal could name a `.md` and cannot be resolved by reading, so it
    raises `Bail` — TIER=all — rather than being skipped; and an unreadable
    source does the same. The scan reads every `.rs` file outside `target/`
    on every classification, and every other job of the run waits for it, so
    only a file whose raw text spells one of the macros is lexed: a view
    blanks characters and adds none, so no other file can hold a match.
    """
    out: dict[str, set[str]] = {}
    for tree in _RUST_TREES:
        base_dir = os.path.join(root, tree)
        if not os.path.isdir(base_dir):
            continue
        for base, dirs, names in os.walk(base_dir):
            dirs[:] = [d for d in dirs if d != "target"]
            for name in names:
                if not name.endswith(".rs"):
                    continue
                src = os.path.join(base, name)
                try:
                    with open(src, encoding="utf-8") as fh:
                        text = fh.read()
                except OSError as exc:
                    raise Bail(f"cannot read {src}: {exc}") from exc
                if not _INCLUDE_HEAD_RE.search(text):
                    continue
                # Located in code alone — a comment or a string that spells
                # `include!(` is not one — and read where literals are kept.
                code = _rust_code_view(text)
                bare = _rust_code_view(text, blank_literals=True)
                for found in _INCLUDE_RE.finditer(bare):
                    m = _INCLUDE_RE.match(code, found.start())
                    lit = m.group(1) if m else None
                    if lit is None:
                        raise Bail(
                            f"{os.path.relpath(src, root)} has an `include!` whose argument is not a "
                            "string literal, so whether it compiles a .md into the build cannot be read "
                            "here — and that is what decides the docs tier"
                        )
                    target = lit[1:-1]
                    if not target.endswith(".md"):
                        continue
                    resolved = os.path.normpath(os.path.join(base, target))
                    page = os.path.relpath(resolved, root).replace(os.sep, "/")
                    out.setdefault(page, set()).add(
                        os.path.relpath(src, root).replace(os.sep, "/")
                    )
    return out


# `--no-renames` IS LOAD-BEARING, not a style flag. With rename detection on
# — git's default since 2.9 — `git diff --name-only` prints a rename as its
# DESTINATION PATH ONLY. So a source file moved out of a crate and into a
# `.md` arrives here as one path that `_is_docs` accepts, the whole change set
# classifies TIER=docs, and every build row is skipped over a deletion from a
# crate. Turning rename detection off makes the pair arrive as a delete and an
# add, and the delete side is unscopable, which is the answer the allowlist
# already knows how to give. The cost is that a pure rename inside one crate
# names two paths instead of one; both land in the same closure.
_DIFF_FLAGS = ("--name-only", "--no-renames")


def _py_path_chain(node: "object") -> list[str] | None:
    """The string parts of a `/`-chain of string constants, rooted at a bare
    `Name` (`ROOT / "docs" / "x.md"` -> ["docs", "x.md"]); None for any other
    expression."""
    import ast

    if isinstance(node, ast.Constant) and isinstance(node.value, str):
        return [node.value]
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Div):
        left, right = _py_path_chain(node.left), _py_path_chain(node.right)
        if left is None and isinstance(node.left, ast.Name):
            left = []
        if left is None or right is None:
            return None
        return left + right
    return None


def _markdown_python_readers(root: str) -> dict[str, set[str]]:
    """Each `.md` a python test under `crates/` reads -> the repo-relative
    test files that read it.

    The other half of the same fact. `crates/pncad-py/tests/test_guide.py`
    executes the python code blocks out of the guide pages and out of
    `crates/pncad-py/README.md`, so an edit to one of those can turn that
    suite red exactly as a Rust `include_str!` can turn a doctest red — and
    `_compiled_markdown_readers` cannot see it, because there is no `include!`
    to match.

    The paths are built as `ROOT / "docs" / "guide" / "examples.md"`, so they
    are read the way they are written: an `ast` walk over `/`-chains of string
    constants, joined. Nor is the leading `Name` checked to BE the repo root: a
    chain rooted at a test directory resolves to a path that exists nowhere and
    simply matches no diff. The shape in use is the shape checked.

    FAILS CLOSED ON EVERY MENTION IT CAN SEE, which is the posture
    `_compiled_markdown_readers` gets for free and this half has to buy. A
    `.md` STRING LITERAL anywhere in one of these sources that no resolved
    chain accounts for raises `Bail` — TIER=all — exactly as an unresolvable
    `include!` does on the Rust side. That is the guard against the failure
    mode that has no other tell: a page re-spelled some way this walk does not
    parse (`Path(__file__).parents[1] / "README.md"`), which does not error,
    does not shrink anything visibly, and simply drops that page into the docs
    tier where its suite stops running. The literal is still there to be seen, so it is
    read as uncertainty rather than as absence.

    THE RESIDUE, said plainly because a disclosed blind spot is a work order: a
    page whose name never appears as a literal at all — assembled from parts, a
    glob, an f-string, a name read from a fixture file. Nothing in the source
    ends in `.md`, so there is nothing to fail closed ON, and such a page stays
    in the docs tier with its suite skippable. Widening a mention this DOES see
    into a resolved path is a two-line change to `parts`; a page with no literal
    needs a different instrument.
    """
    import ast

    out: dict[str, set[str]] = {}
    parts = _py_path_chain

    base_dir = os.path.join(root, "crates")
    if not os.path.isdir(base_dir):
        return out
    for base, dirs, names in os.walk(base_dir):
        dirs[:] = [d for d in dirs if d != "target"]
        for name in sorted(names):
            if not name.endswith(".py"):
                continue
            src = os.path.join(base, name)
            try:
                with open(src, encoding="utf-8") as fh:
                    tree = ast.parse(fh.read(), filename=src)
            except (OSError, SyntaxError) as exc:
                raise Bail(f"cannot read {src}: {exc}") from exc
            resolved: set[str] = set()
            for node in ast.walk(tree):
                if not isinstance(node, ast.BinOp) or not isinstance(node.op, ast.Div):
                    continue
                chain = parts(node)
                if chain and chain[-1].endswith(".md"):
                    resolved.add("/".join(chain))
            # Every `.md` literal in the file must be accounted for by one of
            # the chains above. A mention that is visible and unresolved is
            # uncertainty, and uncertainty is TIER=all.
            seen = {
                n.value
                for n in ast.walk(tree)
                if isinstance(n, ast.Constant)
                and isinstance(n.value, str)
                and n.value.endswith(".md")
            }
            for lit in sorted(seen):
                if any(r == lit or r.endswith("/" + lit) for r in resolved):
                    continue
                raise Bail(
                    f"{os.path.relpath(src, root)} names `{lit}` in a way this scan cannot "
                    "resolve to a repo path, so whether that page is executed by a suite "
                    "cannot be read here — and that is what decides the docs tier"
                )
            for page in resolved:
                out.setdefault(page, set()).add(
                    os.path.relpath(src, root).replace(os.sep, "/")
                )
    return out


# ------------------------------------------------------------------ THE READ
# REACH: a guard whose subject is the TREE, reached because of what it reads.
#
# WHAT THIS IS FOR (Ev, 2026-09-05: *"the closure should reach tree wide
# guards"*). TIER=closure's `PKGS` is the DEPENDENT closure, so a crate enters
# a run's scope only when it is touched or something it depends on is. That is
# the right answer for a suite whose subject is its own crate and the WRONG one
# for a suite whose subject is the repository: `crates/test-utils/Cargo.toml`
# says the leaf has *"ZERO dependencies, deliberately"*, which is exactly right
# for the layering and puts the tree's most tree-wide guard —
# `reader_census.rs`'s `every_site_that_reads_rust_source_is_in_the_ledger` —
# in scope for 1 of 18 members. It reddened `main` twice on 2026-09-04, both
# times from a PR that was fully green because the guard was never built in it.
#
# THE RULE, AND IT IS DERIVED RATHER THAN LISTED. A source file that reads a
# path outside its own crate has a BUILD EDGE ITS MANIFEST DOES NOT DECLARE,
# and this resolves those edges by reading them:
#
#   lands at the repository root, or at `crates/` itself
#       -> the file reads EVERY member, so its crate is pinned into every
#          non-docs closure. That is a tree-wide guard.
#   lands inside another MEMBER
#       -> a read edge: the reader's crate joins the closure when that
#          member's own files change (SEEDS, not the closure — the subject is
#          the other crate's TEXT, which only its own seeds move).
#   lands anywhere else that is tracked (`docs/`, `demos/`, a root file)
#       -> a path edge, checked against the diff. A `.md` reached this way is
#          also a page a SUITE CONSUMES, so `_consumed_markdown` takes it and
#          it leaves the docs tier — the same disposition an `include_str!`ed
#          page already gets, for the same reason.
#   lands under `target/`
#       -> nothing is tracked there, so no diff can name it. Ignored.
#
# A HAND-MAINTAINED ROSTER WAS THE ALTERNATIVE AND IS THE ONE SHAPE THE RULING
# EXISTS TO REMOVE. The five guards this was written for were found by a sweep,
# a sixth (`crates/bvh/tests/aggregator_headers.rs`, whose own header says
# *"its subject is workspace-wide, so no crate owns it and any home is
# arbitrary"*) was found by this scanner and not by the sweep, and a seventh
# written next week would be found by neither. Nothing here names a guard.
#
# WHAT IT READS, AND WHAT IT CANNOT. Resolution follows `join`/`push` with a
# string literal, `parent`/`pop`, `ancestors`, the `concat!` and array
# spellings, and ONE level of `let`/`fn` binding — every spelling in this tree,
# which spells the same ascent five different ways across six files. It FAILS
# CLOSED on the rest: a chain it cannot resolve, and any `..`-bearing literal
# in an anchor-carrying file that no resolved chain consumed, are measured from
# the crate directory, so an unfollowable ascent lands at the root and pins the
# crate rather than going missing. What it does not see is an ascent whose base
# is an expression it cannot follow AND whose literal climbs no further than a
# sibling; that residue is what the empty-set check below is the floor under.
_ANCHOR_RE = re.compile(
    r'env!\s*\(\s*"CARGO_MANIFEST_DIR"\s*\)'
    r'|env!\s*\(\s*"CARGO_(?:WORKSPACE_DIR|RUSTC_CURRENT_DIR)"\s*\)'
    r"|env::current_dir\s*\(\s*\)"
)
# The two that name the WORKSPACE root rather than the crate's own directory.
_ROOT_ANCHOR_RE = re.compile(r"CARGO_(?:WORKSPACE_DIR|RUSTC_CURRENT_DIR)")
_METHOD_RE = re.compile(r"\.\s*([A-Za-z_][A-Za-z0-9_]*)\s*\(")
_STR_LIT_RE = re.compile(r'"((?:[^"\\\n]|\\.)*)"')
_BIND_RE = re.compile(
    r"(?:let\s+(?:mut\s+)?([A-Za-z_][A-Za-z0-9_]*)|fn\s+([A-Za-z_][A-Za-z0-9_]*))"
)
# The macros and literals whose elements are PATH FRAGMENTS rather than
# arguments. `assert!(p.join(x), "…")` must not read its message as a fragment,
# which is what a comma-blind scan does.
_GROUP_HEAD_RE = re.compile(r"(concat|format|vec)!\s*$")
# A char or byte literal, which a lifetime (`'a`, no closing quote) is not; and
# a raw string's opening, whose close is a quote and as many hashes.
_CHAR_LIT_RE = re.compile(r"'(?:\\(?:u\{[0-9A-Fa-f_]+\}|x[0-9A-Fa-f]{2}|.)|[^\\'\n])'")
_RAW_STR_RE = re.compile(r'(?<![A-Za-z0-9_])(?:b|c)?r(#*)"')
# Where `_rust_code_view` has something to decide: a quote, a comment or a
# raw string's opening. Everything between two of these is copied whole.
_VIEW_STOP_RE = re.compile(r"""['"]|//|/\*|""" + _RAW_STR_RE.pattern)


def _rust_code_view(text: str, blank_literals: bool = False) -> str:
    """Comments blanked, string literals kept — the same view this tree's own
    source-text guards read through `test_utils::source::code_and_literals`.
    A path spelled in a doc comment is prose, not a read.

    With `blank_literals`, a string literal's contents are blanked too (its
    quotes kept), the view of `test_utils::source::code_only`: a macro call
    spelled inside a string is text, not code. Every view blanks in place,
    so an offset into one indexes the others.

    A quote in a char literal is blanked in every view: `'"'` opens no
    string, and a reader of the view that pairs quotes would take it for one."""
    out: list[str] = []
    i, n = 0, len(text)
    while stop := _VIEW_STOP_RE.search(text, i):
        out.append(text[i : stop.start()])
        i = stop.start()
        c = text[i]
        if c == "'" and (m := _CHAR_LIT_RE.match(text, i)):
            out.append(m.group(0).replace('"', " "))
            i = m.end()
            continue
        if c in "bcr" and (m := _RAW_STR_RE.match(text, i)):
            j = text.find('"' + m.group(1), m.end())
            j = n if j < 0 else j
            end = min(n, j + 1 + len(m.group(1)))
            inner = text[m.end() : j]
            if blank_literals:
                inner = "".join(ch if ch == "\n" else " " for ch in inner)
            out.append(text[i : m.end()] + inner + text[j:end])
            i = end
            continue
        if c == '"':
            j = i + 1
            while j < n:
                if text[j] == "\\":
                    j += 2
                    continue
                if text[j] == '"':
                    j += 1
                    break
                j += 1
            if blank_literals and j - i >= 2:
                inner = "".join(ch if ch == "\n" else " " for ch in text[i + 1 : j - 1])
                out.append('"' + inner + '"')
            else:
                out.append(text[i:j])
            i = j
            continue
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            out.append(" " * (j - i))
            i = j
            continue
        if text.startswith("/*", i):
            depth, j = 0, i
            while j < n:
                if text.startswith("/*", j):
                    depth += 1
                    j += 2
                    continue
                if text.startswith("*/", j):
                    depth -= 1
                    j += 2
                    if depth == 0:
                        break
                    continue
                j += 1
            out.append(" " * (j - i))
            i = j
            continue
        # A lifetime's quote.
        out.append(c)
        i += 1
    out.append(text[i:])
    return "".join(out)


def _skip_space(s: str, i: int) -> int:
    while i < len(s) and s[i].isspace():
        i += 1
    return i


_BRACKETS = {"(": ")", "[": "]", "{": "}"}


def _past_close(s: str, i: int) -> int:
    """`s[i]` is an opening bracket; the index just past its match."""
    stack = [_BRACKETS[s[i]]]
    i += 1
    while i < len(s) and stack:
        c = s[i]
        if c == '"':
            i += 1
            while i < len(s):
                if s[i] == "\\":
                    i += 2
                    continue
                if s[i] == '"':
                    break
                i += 1
        elif c in _BRACKETS:
            stack.append(_BRACKETS[c])
        elif c == stack[-1]:
            stack.pop()
        i += 1
    return i


# The verdict of a resolution: a list of repo-relative components, or None for
# "this climbed somewhere I cannot name", which is the tree.
_UNRESOLVED = None


def _walk_fragment(comps: list[str] | None, lit: str) -> list[str] | None:
    if comps is _UNRESOLVED:
        return _UNRESOLVED
    out = list(comps)
    for part in lit.split("/"):
        if part in ("", "."):
            continue
        if part == "..":
            if not out:
                # Above the repository root: unnameable, so the tree.
                return _UNRESOLVED
            out.pop()
        elif "{" in part or "}" in part:
            # A `format!` placeholder. It is ONE component and it cannot be an
            # ascent — `..` is spelled literally — so it goes down, unnamed.
            out.append("*")
        else:
            out.append(part)
    return out


def _group_is_path_list(code: str, pos: int) -> bool:
    """Is the expression at `pos` an element of a `concat!`/array path list?

    Scanning backwards for the innermost unclosed opener is what tells
    `concat!(MANIFEST_DIR, "/../x")` — where the neighbour IS a fragment —
    from `assert!(p.join(x), "message")`, where it is prose.
    """
    depth = 0
    i = pos - 1
    while i >= 0:
        c = code[i]
        if c in ")]}":
            depth += 1
        elif c in "([{":
            if depth == 0:
                if c == "[":
                    return True
                return bool(_GROUP_HEAD_RE.search(code[max(0, i - 12):i]))
            depth -= 1
        i -= 1
    return False


def _resolve_chain(
    code: str, i: int, comps: list[str] | None, consumed: list[tuple[int, int]]
) -> list[str] | None:
    """Follow the path-building chain at `code[i:]`, recording the spans of the
    ascent tokens it accounted for."""
    in_group = _group_is_path_list(code, i)
    while True:
        i = _skip_space(code, i)
        if i >= len(code):
            return comps
        c = code[i]
        if c in ")]":
            # Closing a wrapper the anchor sits inside — `Path::new(…)`,
            # `PathBuf::from(…)`, `test_utils::source::crate_dir(…)`. The chain
            # continues on the far side of it.
            in_group = False
            i += 1
            continue
        if c == "," and in_group:
            i += 1
            while True:
                i = _skip_space(code, i)
                m = _STR_LIT_RE.match(code, i)
                if m:
                    if ".." in m.group(1):
                        consumed.append((m.start(), m.end()))
                    comps = _walk_fragment(comps, m.group(1))
                    i = m.end()
                else:
                    j = i
                    while j < len(code):
                        ch = code[j]
                        if ch in "([{":
                            j = _past_close(code, j)
                            continue
                        if ch in ",)]":
                            break
                        j += 1
                    if j == i:
                        break
                    comps = _walk_fragment(comps, "{}")
                    i = j
                i = _skip_space(code, i)
                if i < len(code) and code[i] == ",":
                    i += 1
                    continue
                break
            continue
        if c == ".":
            m = _METHOD_RE.match(code, i)
            if not m:
                return comps
            name = m.group(1)
            opener = m.end() - 1
            end = _past_close(code, opener)
            arg = code[opener + 1 : end - 1]
            if name in ("join", "push"):
                lits = _STR_LIT_RE.findall(arg)
                if lits:
                    for lit in lits:
                        if ".." in lit:
                            consumed.append((opener, end))
                        comps = _walk_fragment(comps, lit)
                elif arg.strip():
                    comps = _walk_fragment(comps, "{}")
            elif name in ("parent", "pop"):
                consumed.append((i, end))
                comps = (
                    _UNRESOLVED
                    if comps is _UNRESOLVED or not comps
                    else comps[:-1]
                )
            elif name == "ancestors":
                consumed.append((i, end))
                return _UNRESOLVED
            i = end
            continue
        return comps


def _file_destinations(text: str, crate_dir: str) -> set[str]:
    """Every place outside its own crate that this file's crate-anchored path
    expressions reach, `/`-joined and repo-relative; `""` for the root."""
    # THE CHEAP REFUSAL FIRST, AND IT IS A LATENCY DECISION, NOT A STYLE ONE.
    # This runs over every `.rs` file in `crates/` on every classification —
    # including a docs-tier one, because `_consumed_markdown` reads it — and
    # about 95 % of those files never name a crate root at all. Building the
    # comment-blanked view for them cost 3.4 s of a job whose whole fixed cost
    # is 21-27 s; a substring test over the raw text costs nothing and cannot
    # be wrong in the dangerous direction, since the anchors below are spelled
    # with these tokens and a file without them has no chain to follow. (A
    # mention inside a COMMENT survives this test and is dropped by the view.)
    if "CARGO_MANIFEST_DIR" not in text and "current_dir" not in text and (
        "CARGO_WORKSPACE_DIR" not in text and "CARGO_RUSTC_CURRENT_DIR" not in text
    ):
        return set()
    code = _rust_code_view(text)
    if not _ANCHOR_RE.search(code):
        return set()
    here = ["crates", crate_dir]
    dests: set[str] = set()
    consumed: list[tuple[int, int]] = []
    bindings: dict[str, list[str] | None] = {}
    for _ in range(4):
        before = dict(bindings)
        starts: list[tuple[int, int, list[str] | None]] = []
        for m in _ANCHOR_RE.finditer(code):
            starts.append(
                (m.start(), m.end(), [] if _ROOT_ANCHOR_RE.search(m.group(0)) else here)
            )
        for name, bound in bindings.items():
            for m in re.finditer(r"\b" + re.escape(name) + r"\b\s*(?:\(\s*\))?", code):
                if m.start() and code[m.start() - 1] == ".":
                    continue
                starts.append((m.start(), m.end(), bound))
        for at, after, start in starts:
            comps = _resolve_chain(
                code, after, _UNRESOLVED if start is _UNRESOLVED else list(start), consumed
            )
            dests.add("" if comps is _UNRESOLVED else "/".join(comps))
            stop = max(
                code.rfind(";", 0, at) + 1,
                code.rfind("{", 0, at) + 1,
                code.rfind("}", 0, at) + 1,
            )
            b = _BIND_RE.search(code, stop, at)
            if b:
                nm = b.group(1) or b.group(2)
                cur = _UNRESOLVED if comps is _UNRESOLVED else list(comps)
                if nm not in bindings or (
                    bindings[nm] is not _UNRESOLVED and cur is _UNRESOLVED
                ):
                    bindings[nm] = cur
        if bindings == before:
            break
    # AN `include!` ARGUMENT IS NOT A RUNTIME READ and is accounted for
    # elsewhere. It resolves against the FILE's directory rather than against
    # any path expression here, `_compiled_markdown_readers` already reads the
    # whole family for the docs tier, and what it names is compiled in rather than
    # opened — so leaving it in the sweep below would measure a
    # `include_str!("../../../docs/guide/north-star-audit.md")` from the crate
    # root and pin `pncad` for a page rustdoc pulls in.
    for m in _INCLUDE_RE.finditer(code):
        end = _past_close(code, code.index("(", m.start()))
        consumed.append((m.start(), end))
    # THE FAIL-CLOSED HALF. Every `..`-bearing literal no chain above accounted
    # for is measured FROM THE CRATE DIRECTORY, which is the most it could be
    # anchored at. A spelling this cannot follow therefore lands somewhere real
    # — at a sibling crate, or at the root, where it pins — rather than being
    # skipped for being unreadable.
    for m in _STR_LIT_RE.finditer(code):
        body = m.group(1)
        if ".." not in body.split("/"):
            continue
        if any(a <= m.start() and m.end() <= b for a, b in consumed):
            continue
        comps = _walk_fragment(list(here), body)
        dests.add("" if comps is _UNRESOLVED else "/".join(comps))
    # WITHIN ITS OWN CRATE IS NOT A DESTINATION, compared by PATH COMPONENT
    # and not by string prefix: `crates/geom` is a prefix of
    # `crates/geom-core/src/lib.rs` and this workspace has both, so a prefix
    # test would silently drop a real cross-crate read from `geom` into
    # `geom-core`.
    mine = ("crates", crate_dir)
    return {d for d in dests if tuple(d.split("/")[:2]) != mine}


class Reach:
    """What each crate DIRECTORY reads outside itself.

    Directory names, not package names: the mapping between them needs
    `cargo metadata`, and the docs tier must not start depending on cargo to
    decide whether anything builds.
    """

    def __init__(self) -> None:
        self.tree: set[str] = set()
        self.crates: dict[str, set[str]] = {}
        self.paths: dict[str, set[str]] = {}


_REACH_CACHE: dict[str, Reach] = {}


def _read_reach(root: str) -> Reach:
    if root in _REACH_CACHE:
        return _REACH_CACHE[root]
    reach = Reach()
    crates_dir = os.path.join(root, "crates")
    if not os.path.isdir(crates_dir):
        raise Bail("no crates/ directory to read the tree-wide guards out of")
    for member in sorted(os.listdir(crates_dir)):
        here = os.path.join(crates_dir, member)
        if not os.path.isdir(here):
            continue
        for base, dirs, names in os.walk(here):
            dirs[:] = [d for d in dirs if d != "target"]
            for name in sorted(names):
                if not name.endswith(".rs"):
                    continue
                src = os.path.join(base, name)
                try:
                    with open(src, encoding="utf-8") as fh:
                        text = fh.read()
                except OSError as exc:
                    raise Bail(f"cannot read {src}: {exc}") from exc
                for dest in _file_destinations(text, member):
                    if dest in ("", "crates"):
                        reach.tree.add(member)
                    elif "*" in dest or any(c.isspace() for c in dest):
                        # A family rather than a path: it names no file a diff
                        # can name either.
                        continue
                    elif dest.startswith("target/") or dest == "target":
                        continue
                    elif dest.startswith("crates/"):
                        other = dest.split("/")[1]
                        # A directory that is not there is not a member. The
                        # fail-closed sweep measures every unattributed ascent
                        # from the crate root, so it manufactures plausible
                        # non-paths (`crates/src/lib.rs` out of a
                        # `"../src/lib.rs"` that was relative to `tests/`);
                        # those name nothing a diff can name either.
                        if other != member and os.path.isdir(
                            os.path.join(crates_dir, other)
                        ):
                            reach.crates.setdefault(member, set()).add(other)
                    else:
                        reach.paths.setdefault(member, set()).add(dest)
    _REACH_CACHE[root] = reach
    return reach


def _suite_markdown_readers(root: str) -> dict[str, set[str]]:
    """Each `.md` a RUST SUITE opens at run time -> the crate directories
    that open it.

    The third half of `_consumed_markdown`, and the same argument as the other
    two one language over: `crates/geom-core/tests/flagged_census.rs` reads
    `docs/predicate-dimension-audit.md` and fails when a shipped
    `decide_flagged` site has no row in it, so an edit to that page can turn a
    suite red exactly as an edit to an `include_str!`ed page can turn a doctest
    red. Neither of the other two halves can see it: there is no `include!` to
    match and it is not python.
    """
    out: dict[str, set[str]] = {}
    for member, dests in _read_reach(root).paths.items():
        for dest in dests:
            if dest.endswith(".md"):
                out.setdefault(dest, set()).add(member)
    return out


def _consumed_markdown(root: str) -> frozenset[str]:
    """Markdown a BUILD OR A SUITE consumes, from both directions.

    THREE HALVES NOW, and the third arrived with the read reach above
    (2026-09-05): a `.md` a RUST SUITE opens at run time is consumed exactly as
    one an `include_str!` compiles in is. `crates/geom-core/tests/flagged_census.rs`
    reads `docs/predicate-dimension-audit.md` and reds when a shipped site has
    no row in it — a page that classified as documentation, on a tier that
    builds nothing, so the one edit that could break that guard was the one
    edit guaranteed not to run it. **THIS MOVES A PAGE OUT OF THE DOCS TIER**,
    which is the same disposition `docs/GUIDE.md` already has and is reached by
    the same rule: what a build or a suite reads is not prose.

    Every half fails closed on every consumption it can see, which is what
    makes the union safe to take: an `include!` that cannot be resolved and a
    `.md` literal that cannot be resolved each raise `Bail`, and a path
    expression the reach cannot follow is measured from the crate directory
    rather than dropped — so a consumer re-spelled out of one parser's reach
    becomes TIER=all rather than becoming a page in the docs tier. No half can
    see a page whose name is never written down; that residue is
    `_markdown_python_readers`'s to state and it does.
    """
    return frozenset(_markdown_readers(root))


# Keyed by root, like `_REACH_CACHE`: one process classifies one tree, which
# does not change under it, and the selftest's fixtures each get their own
# root (a fresh tempdir, read by a fresh subprocess).
_READERS_CACHE: dict[str, dict[str, frozenset[str | None]]] = {}


def _markdown_readers(root: str) -> dict[str, frozenset[str | None]]:
    """Each consumed `.md` -> the crate DIRECTORIES whose sources read it,
    `None` standing for a reader outside `crates/` (an excluded workspace).

    The same three halves `_consumed_markdown` unions, kept per reader, so a
    consumed page outside every member seeds the members that read it instead
    of forcing TIER=all. A page with a `None` reader is still unscopable."""
    if root in _READERS_CACHE:
        return _READERS_CACHE[root]

    def crate_dir(src: str) -> str | None:
        parts = src.split("/")
        return parts[1] if len(parts) >= 3 and parts[0] == "crates" else None

    out: dict[str, set[str | None]] = {}
    for half in (_compiled_markdown_readers(root), _markdown_python_readers(root)):
        for page, srcs in half.items():
            out.setdefault(page, set()).update(crate_dir(s) for s in srcs)
    for page, dirs in _suite_markdown_readers(root).items():
        out.setdefault(page, set()).update(dirs)
    _READERS_CACHE[root] = {page: frozenset(r) for page, r in out.items()}
    return _READERS_CACHE[root]


def _run(cmd: list[str], cwd: str) -> str:
    return subprocess.run(
        cmd, cwd=cwd, check=True, capture_output=True, text=True
    ).stdout


class Bail(Exception):
    """Any uncertainty. Caught at top level and turned into TIER=all."""


def _repo_root() -> str:
    return os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


_MEMBERS_CACHE: dict[
    str, tuple[dict[str, str], dict[str, set[str]], dict[str, set[str]]]
] = {}


def _member_graph(
    root: str,
) -> tuple[dict[str, str], dict[str, set[str]], dict[str, set[str]]]:
    """Return (dir-name -> package name, every member dep, the non-dev ones).

    MEMOISED PER ROOT. Three callers now want the member map in one process —
    the change closure, the gated-suite terms' binary ids, and the python
    suite's seed set — and `cargo metadata` is a subprocess. The cache is keyed
    on the root and holds for the life of the process, which is one
    classification.

    `--no-deps` reads the workspace manifests only: no registry resolution,
    no network, no lockfile update.

    TWO EDGE SETS, BECAUSE THE TWO DIRECTIONS DISAGREE ABOUT DEV EDGES.
    `_closure` walks UPWARD, from a changed crate to what a TEST of the
    workspace rebuilds, and there every kind counts — `cargo test -p X` builds
    X's dev-dependencies, so a dev-dep edge propagates a change just as a
    normal one does. `_dependency_closure` walks DOWNWARD, from one crate to
    what a BUILD of that crate compiles, and `maturin build` compiles no
    dev-dependency at all — so a dev edge followed downward names a crate the
    thing being built never sees.
    """
    if root in _MEMBERS_CACHE:
        return _MEMBERS_CACHE[root]
    meta = json.loads(
        _run(["cargo", "metadata", "--no-deps", "--format-version", "1"], root)
    )
    names = {p["name"] for p in meta["packages"]}
    dir_of: dict[str, str] = {}
    deps: dict[str, set[str]] = {}
    normal: dict[str, set[str]] = {}
    for pkg in meta["packages"]:
        manifest = os.path.abspath(pkg["manifest_path"])
        rel = os.path.relpath(os.path.dirname(manifest), root)
        parts = rel.split(os.sep)
        if len(parts) != 2 or parts[0] != "crates":
            # A member outside crates/<name>/ breaks the path mapping below.
            raise Bail(f"member {pkg['name']} lives at {rel}, not crates/<name>")
        dir_of[parts[1]] = pkg["name"]
        member_deps = [d for d in pkg["dependencies"] if d["name"] in names]
        deps[pkg["name"]] = {d["name"] for d in member_deps}
        # `cargo metadata` spells a normal dependency's kind as null and names
        # the others ("dev", "build"); the fixture stub spells it "normal".
        normal[pkg["name"]] = {d["name"] for d in member_deps if d.get("kind") != "dev"}
    if not dir_of:
        raise Bail("no workspace members found")
    _MEMBERS_CACHE[root] = (dir_of, deps, normal)
    return dir_of, deps, normal


def _members(root: str) -> tuple[dict[str, str], dict[str, set[str]]]:
    """(dir-name -> package name, package -> every member dep). See `_member_graph`."""
    dir_of, deps, _ = _member_graph(root)
    return dir_of, deps


def _dependency_closure(root_pkg: str, deps: dict[str, set[str]]) -> frozenset[str]:
    """One member + everything it transitively DEPENDS ON — the other direction.

    `_closure` answers "what does this change reach"; this answers "what does
    building this crate compile". Pass the non-dev edge set for a build that
    compiles no test targets."""
    if root_pkg not in deps:
        raise Bail(f"{root_pkg} is not a workspace member")
    out = {root_pkg}
    stack = [root_pkg]
    while stack:
        for dep in sorted(deps.get(stack.pop(), ())):
            if dep not in out:
                out.add(dep)
                stack.append(dep)
    return frozenset(out)


def _closure(seeds: set[str], deps: dict[str, set[str]]) -> list[str]:
    """Changed members + everything that transitively DEPENDS on them."""
    rdeps: dict[str, set[str]] = {p: set() for p in deps}
    for pkg, ds in deps.items():
        for d in ds:
            rdeps[d].add(pkg)
    out = set(seeds)
    stack = list(seeds)
    while stack:
        cur = stack.pop()
        for dependent in sorted(rdeps.get(cur, ())):
            if dependent not in out:
                out.add(dependent)
                stack.append(dependent)
    return sorted(out)


def _own_member(f: str, dir_of: dict[str, str]) -> str | None:
    """The member whose own directory holds `f`, or None."""
    parts = f.split("/")
    if len(parts) >= 3 and parts[0] == "crates" and parts[1] in dir_of:
        return dir_of[parts[1]]
    return None


def _seeds(files: list[str], root: str) -> str:
    """SEEDS on the `all` tier: the members whose own non-docs files changed,
    the same set `classify` reports on `closure`, read off the same file list
    the tier was decided on. A member's `Cargo.toml` is its own file here even
    though it forces the tier."""
    dir_of, _ = _members(root)
    try:
        consumed = _consumed_markdown(root)
    except Bail as exc:
        # Every markdown file under a member then counts as its own: wider,
        # never narrower.
        print(f"ci-filter: seeds: no consumed-markdown set ({exc})", file=sys.stderr)
        consumed = None
    out = {
        m for f in files
        if (consumed is None or not _is_docs(f, consumed))
        and (m := _own_member(f, dir_of)) is not None
    }
    return ",".join(sorted(out))


# THE SLOW-SET LIST SCOPES BY ITS NAMES. `.config/nextest.toml` is
# workspace-level — a profile setting moves every run — except for the one
# edit the implementer discipline asks of every PR that adds a slow test: an
# exact-name entry of the `ci` profile's `default-filter` added, dropped or
# moved. That edit moves only the tests it names, so it seeds their crates: a
# dropped name runs in that crate's default step, an added one in the
# slow-set step when the diff also spells it or edits its file (else the nightly),
# and the name check reads both binaries' listings.
#
# THE TEST IS STRUCTURAL AND FAILS SAFE. Both revisions must parse; the file
# outside the filter's string must be byte-identical but for whole `#` comment
# lines, and parse to the same settings; `slow_set.entries` (the
# one parser of the filter, shared with check-slow-set-names.py and ci.yml)
# must read both filters; and every package an added or dropped pair names
# must be a member. Anything else — a setting, a new profile, a matcher
# `slow_set` refuses (a non-exact one, whitespace inside its text), a
# reordering that moves no pair, a file this cannot read — raises `Bail`,
# i.e. TIER=all.
#
# A COST COMMENT SEEDS AS ITS ENTRY DOES. The discipline asks for a measured
# cost beside each slow-set entry, written as `#` lines above the filter
# (`#    0.27 s  sweep::all a::b`), so the PR that adds an entry edits them
# too. A comment runs nothing, so a changed comment line seeds the members it
# names in the cost line's `<binary id> <test name>` shape, and nothing else;
# a comment-only edit that names no member is not scoped (`Bail`).
NEXTEST_CONFIG = slow_set.CONFIG
_FILTER_OPEN_RE = re.compile(r'^default-filter\s*=\s*"""\n?', re.M)


def _filter_span(text: str, rev: str) -> tuple[str, str, str]:
    """`(before, filter, after)` of one revision's nextest config: the text
    around its one multi-line `default-filter` string, and the `ci` profile's
    parsed filter."""
    try:
        value = slow_set.ci_filter(text)
    except slow_set.SlowSetError as exc:
        raise Bail(f"{NEXTEST_CONFIG} at {rev}: {exc}") from exc
    opens = list(_FILTER_OPEN_RE.finditer(text))
    if len(opens) != 1:
        raise Bail(f"{NEXTEST_CONFIG} at {rev}: not one multi-line default-filter string")
    start = opens[0].end()
    end = text.find('"""', start)
    return text[:start], value, text[end:]


def _slow_entries(value: str, rev: str) -> frozenset[tuple[str, str]]:
    try:
        return frozenset(slow_set.entries(value))
    except slow_set.SlowSetError as exc:
        raise Bail(f"{NEXTEST_CONFIG} at {rev}: {exc}") from exc


def _is_comment_line(line: str) -> bool:
    return line.lstrip().startswith("#")


def _comment_seeds(old_text: str, new_text: str, members: set[str]) -> set[str]:
    """The members the `#` lines changed between two spans of text name as a
    cost line does: a `<pkg>[::<bin>]` token followed by a test name."""
    old_lines = [ln for ln in old_text.splitlines() if _is_comment_line(ln)]
    new_lines = [ln for ln in new_text.splitlines() if _is_comment_line(ln)]
    changed = (collections.Counter(old_lines) - collections.Counter(new_lines)) + (
        collections.Counter(new_lines) - collections.Counter(old_lines)
    )
    pkgs: set[str] = set()
    for line in changed:
        toks = line.lstrip().lstrip("#").split()
        for binary, name in itertools.pairwise(toks):
            if (slow_set._BINARY_RE.fullmatch(binary) and slow_set._NAME_RE.fullmatch(name)
                    and binary.split("::")[0] in members):
                pkgs.add(binary.split("::")[0])
    return pkgs


def _settings_beside_filter(text: str, rev: str) -> dict:
    """The parsed config less the `ci` profile's `default-filter`."""
    try:
        data = tomllib.loads(text)
        del data["profile"]["ci"]["default-filter"]
    except (tomllib.TOMLDecodeError, KeyError, TypeError) as exc:
        raise Bail(f"{NEXTEST_CONFIG} at {rev}: {exc!r}") from exc
    return data


def _slow_set_seeds(root: str, base: str | None, members: set[str]) -> set[str]:
    """The members a slow-set-only edit of `.config/nextest.toml` names, or
    `Bail` when the edit is anything else."""
    if base is None:
        raise Bail(f"{NEXTEST_CONFIG} changed and there is no base revision to read it at")
    try:
        try:
            old_rev = _run(["git", "merge-base", base, "HEAD"], root).strip()
        except subprocess.CalledProcessError:
            old_rev = base
        old = _run(["git", "show", f"{old_rev}:{NEXTEST_CONFIG}"], root)
        new = _run(["git", "show", f"HEAD:{NEXTEST_CONFIG}"], root)
    except subprocess.CalledProcessError as exc:
        raise Bail(f"cannot read {NEXTEST_CONFIG} at both revisions ({exc})") from exc
    old_before, old_filter, old_after = _filter_span(old, old_rev)
    new_before, new_filter, new_after = _filter_span(new, "HEAD")
    def code(span: str) -> list[str]:
        return [ln for ln in span.splitlines() if not _is_comment_line(ln)]

    # The line comparison holds everything but comments; the parse comparison
    # holds what a `#`-led line inside some other multi-line string would hide.
    if ((code(old_before), code(old_after)) != (code(new_before), code(new_after))
            or _settings_beside_filter(old, old_rev) != _settings_beside_filter(new, "HEAD")):
        raise Bail(f"{NEXTEST_CONFIG} changed outside the ci profile's default-filter")
    commented = _comment_seeds(old_before + old_after, new_before + new_after, members)
    moved = _slow_entries(old_filter, old_rev) ^ _slow_entries(new_filter, "HEAD")
    if not moved and old_filter == new_filter:
        if not commented:
            raise Bail(f"{NEXTEST_CONFIG} changed only in comments that name no member's test")
        return commented
    if not moved:
        raise Bail(f"{NEXTEST_CONFIG}'s ci filter changed and no exact-name entry moved")
    pkgs = {binary.split("::")[0] for binary, _ in moved} | commented
    if not pkgs <= members:
        raise Bail(f"{NEXTEST_CONFIG}: slow-set entries name non-members {sorted(pkgs - members)}")
    return pkgs


def classify(files: list[str], root: str, base: str | None = None) -> dict[str, str]:
    if not files:
        # No diff at all is not "nothing changed" as far as we can prove —
        # it is a base ref we failed to resolve. Fail closed.
        raise Bail("empty change set")

    consumed = _consumed_markdown(root)
    if all(_is_docs(f, consumed) for f in files):
        return {"TIER": "docs", "PKGS": "", "SEEDS": "", "REACHED": "",
                "CARGO_SCOPE": ""}

    dir_of, deps = _members(root)
    seeds: set[str] = set()
    aux: list[str] = []
    render_only: frozenset[str] | None = None
    for f in files:
        if _is_docs(f, consumed):
            continue
        # AUX PATHS build no workspace crate: the excluded demo and tool
        # workspaces, the grep gates, the tracker, committed evidence, and the
        # workflow files no gate job runs. Their own jobs key on the diff directly (ci.yml's
        # `filter` job), and the nightly re-takes everything, so they do not
        # force the whole-workspace tier.
        if f.startswith(AUX_PREFIXES):
            aux.append(f)
            continue
        if f.startswith(".github/"):
            if render_only is None:
                render_only = _render_only_units(root)
            if f in OFF_GATE_WORKFLOWS or _workflow_unit(f) in render_only:
                aux.append(f)
                continue
        if f == NEXTEST_CONFIG:
            seeds |= _slow_set_seeds(root, base, set(dir_of.values()))
            continue
        if f.startswith("scripts/") and f.count("/") == 1 and f != _SELF:
            readers_of = _script_reader_members(root, f, consumed, dir_of)
            seeds |= readers_of
            if not readers_of:  # only the lint job reads it, on every tier
                aux.append(f)
            continue
        member = _own_member(f, dir_of)
        # A PAGE A MEMBER READS seeds its readers, wherever it lives: an
        # `include_str!`ed page can move the reader's build, a page a suite
        # opens only the reader's tests. A reader outside every member (an
        # excluded workspace) leaves the page unscopable.
        if f in consumed:
            readers = _markdown_readers(root)[f]
            if not all(r in dir_of for r in readers):
                raise Bail(f"{f} is read outside the workspace members")
            seeds |= {dir_of[r] for r in readers}  # type: ignore[index]
            if member is not None:
                seeds.add(member)
            continue
        # ALLOWLIST: only a file inside a member's directory is scopable.
        # Everything else is workspace-level and forces TIER=all:
        #   root Cargo.toml / Cargo.lock / rust-toolchain.toml — resolution
        #     and toolchain move every crate;
        #   .cargo/**, .github/** (but the units no gate job runs, above),
        #     scripts/** (but a script whose readers are derived above) — how
        #     everything is built/run;
        #   demos/**, tools/**, interval-transcendentals/** — the EXCLUDED
        #     workspaces; interval-transcendentals is a path dependency of
        #     geom-core, and demos/tour path-depends on nine members;
        #   docs/k-report-data/** — the k-lint job's committed input;
        #   anything new and unrecognised — by construction.
        if member is None:
            raise Bail(f"workspace-level or unrecognised path: {f}")
        # A MEMBER's Cargo.toml is workspace-level too, even though it lives
        # under crates/: cargo unifies features across the whole workspace
        # build, so adding a feature or a dependency to one member can change
        # which features a SHARED dependency is compiled with for every other
        # member. There is no sound per-crate scoping of a manifest edit.
        if f.count("/") == 2 and f.endswith("/Cargo.toml"):
            raise Bail(f"member manifest changed (feature unification): {f}")
        seeds.add(member)

    if not seeds:
        if aux:
            return {"TIER": "aux", "PKGS": "", "SEEDS": "", "REACHED": "",
                    "CARGO_SCOPE": ""}
        raise Bail("no member attributed")
    closed = set(_closure(seeds, deps))

    # NO READ REACH (2026-09-28, CI latency): a guard that reads the whole
    # tree runs when its own crate is in the closure, and every night. Pinning
    # those crates into every closure put editor-core and topo — the longest
    # compiles — on every PR's critical path.
    pinned: set[str] = set()
    pkgs = sorted(closed | pinned)
    return {
        "TIER": "closure",
        "PKGS": ",".join(pkgs),
        # WHAT THE REACH ADDED, and nothing the dependent closure already held.
        # RECORDED, NEVER SILENT, like every other widening here: a reader of
        # the filter's output can see which crates are in scope for what they
        # READ rather than for what they depend on, and `decorate` subtracts
        # this set again so that no job axis keyed on the closure flips
        # because a guard was pinned.
        "REACHED": ",".join(sorted(pinned - closed)),
        # THE SEEDS, kept and reported alongside the closure they generate.
        # The closure answers "what must be rebuilt"; the seeds answer "what
        # did the author actually touch", and those are different questions
        # with different consumers. `pncad` is in almost every kernel change's
        # CLOSURE (it re-exports everything) and in almost none of their
        # SEEDS, which is exactly the distinction the viewer-toolkit axis in
        # `decorate` is keyed on. Reported rather than derived-and-discarded
        # so a reader of the filter's output can see the input to that
        # decision, not only its verdict.
        "SEEDS": ",".join(sorted(seeds)),
        "CARGO_SCOPE": " ".join(f"-p {p}" for p in pkgs),
    }


def _all_tier(root: str, files: list[str] | None = None) -> dict[str, str]:
    try:
        dir_of, _ = _members(root)
        pkgs = ",".join(sorted(dir_of.values()))
    # Fail CLOSED, the same posture as the caller below and stated in the same
    # words on purpose. TIER is already "all" and CARGO_SCOPE already
    # "--workspace" by the time this runs, and `decorate` sets every job flag
    # true on TIER=all without consulting PKGS — so an unreadable member list
    # costs the ECHOED package names and nothing that is RUN. No job is skipped
    # by taking this branch.
    except Exception:  # noqa: BLE001 — fail CLOSED, like the caller below
        pkgs = ""
    # SEEDS MEANS THE SAME ON EVERY TIER: the members whose own files
    # changed. The tier widens what is BUILT, not what was TOUCHED, so a crate
    # diff that also edits a workspace-level file still names its crates here
    # and still runs their slow set. Empty when no member's own files moved
    # (`Cargo.toml` alone) and when no diff was read (`--force-all`, an
    # unresolvable base). The seed-keyed axes in `decorate` branch on the
    # tier first and run whole on `all`, so this reaches only the rows that
    # key on SEEDS itself.
    seeds = ""
    if files is not None:
        try:
            seeds = _seeds(files, root)
        except Exception as exc:  # noqa: BLE001 — reported; the tier still runs whole
            print(f"ci-filter: seeds underivable on the all tier: {exc}", file=sys.stderr)
    return {"TIER": "all", "PKGS": pkgs, "SEEDS": seeds, "REACHED": "",
            "CARGO_SCOPE": "--workspace"}


# Root packages per pipeline job. A job runs iff one of its roots is in the
# closure; the closure is already upward, so a root set is minimal — e.g.
# `stl` covers a geom-core change because stl transitively depends on it.
#
# watertight    builds bodies profile -> sweep -> topo -> mesh and writes
#               them with `cargo run -p stl --example export_acceptance`;
#               everything it touches is under stl's (dev-)dependency graph.
#               It runs in nightly.yml UNGATED — once a day is not a bill
#               worth filtering — so no job reads this signal.
# step-import   runs FreeCAD over the COMMITTED fixtures in
#               crates/step-export/tests/fixtures (no cargo build at all),
#               which are byte-golden against the step-export writer.
# editor-core   the named `cargo test -p editor-core --test ...` rows. THREE
#               OF THE FOUR WENT AWAY on 2026-08-22 and the signal survives on
#               the fourth: `persistence` and `band 4 corpus` were deleted
#               outright (their modules are ordinary tests in the archive, and
#               the jobs re-ran them at two fixed ε, defeating the ε sampling
#               for exactly those modules), and `rebuild latency` moved to
#               nightly.yml. What still reads this is ci.yml's `test`
#               job — its two named interval rows.
# pncad-py      NOT HERE, AND NOT A GATE ANYWHERE. `RUN_PNCAD_PY` is
#               computed in `decorate` off the SEEDS and is REPORTING:
#               the python suite runs on every code-tier run in both
#               halves, so no job reads the key. A closure entry here
#               would not have gated anything either — the wheel
#               compiles pncad-py's whole dependency graph, the entire
#               façade stack, so "something the wheel compiles moved" is
#               true of nearly every kernel change.
# topo          the release-profile corrupt-input row compiles
#               `-p topo --lib`, so topo's own closure membership is
#               exactly the condition under which anything it runs can
#               have moved. It is the one root whose crate is where the
#               suite lives rather than a downstream consumer. Both
#               halves read it.
# A SCRIPT DIRECTLY UNDER `scripts/` SEEDS THE MEMBERS THAT READ IT, the way a
# consumed page seeds its readers, instead of forcing TIER=all — and the
# readers are DERIVED ON EVERY RUN, for the edited script, by
# `_script_reader_members`. A reader it can account for is one of two:
#   a python file under a member that opens the script by a `ROOT / "scripts"
#     / "<name>"` chain (the `_markdown_python_readers` shape), when that
#     member is one whose seeding runs ci.yml's python job (its `flag python
#     "seeded <member>"` line, read on the run): the member is seeded;
#   a line of ci.yml's `lint` job, which runs on every tier.
# A line of a workflow in `OFF_GATE_WORKFLOWS` is neither: no gate job runs
# it, so it cannot move a gate result, and it does not make a script visible.
# ANY OTHER LIVE MENTION OF THE SCRIPT'S STEM ANYWHERE A HOSTED JOB CAN READ —
# Rust code, a doc-comment code block (a doctest) or an attribute under any
# Rust tree, python outside a reader, another script, any other workflow line,
# data — is a reader it cannot account for, and raises `Bail`. So does a script
# nothing visibly reads at all, and one this filter itself imports. Prose is
# not a reader, and only these are prose: a `//` line comment; a `///`/`//!`
# line outside a code fence and not indented; a `.md` line outside a fence and
# not indented (a `#` there is a heading, never a hidden doctest line, which
# sits inside a fence); a `#` line in yaml, toml or shell; a python comment;
# a page `_is_docs` keeps in the docs tier. The files read are those git
# tracks.
#
# BLIND SPOT: a reader that never writes the stem (a glob over `scripts/`, a
# name assembled from parts) is not seen; none runs in a PR job today.
_PYTHON_FLAG_RE = re.compile(r'^\s*flag python "([^"]*)"\s*$', re.M)
_SEEDED_ONLY_RE = re.compile(r"seeded [A-Za-z0-9_-]+(?: \|\| seeded [A-Za-z0-9_-]+)*")
# Where a `#` line is a comment and nothing compiles it. A `.md` line is code
# inside a fence or indented (a rustdoc hidden `# ` line, an indented block),
# and prose otherwise; `.rs` and `.py` are read by their own rules above.
_HASH_COMMENT_SUFFIXES = (".yml", ".yaml", ".toml", ".sh", ".bash")


def _md_indented(line: str) -> bool:
    """A CommonMark indented-code line, read wide: no blank-line check."""
    return line.startswith(("    ", "\t"))


def _tracked_files(root: str) -> list[str]:
    """The repo-relative files git tracks under `root`, which is what a hosted
    checkout holds; a tree that is not a git checkout's top (the selftest's
    fixtures) is walked instead."""
    try:
        top = _run(["git", "rev-parse", "--show-toplevel"], root).strip()
    except (subprocess.CalledProcessError, OSError):
        top = None
    if top is None or os.path.realpath(top) != os.path.realpath(root):
        if os.path.exists(os.path.join(root, ".git")):
            raise Bail(f"{root} has a .git and git cannot list its files")
        out = []
        for base, dirs, names in os.walk(root):
            dirs[:] = [d for d in dirs if d not in (".git", "target", "__pycache__")]
            out += [os.path.relpath(os.path.join(base, n), root).replace(os.sep, "/") for n in names]
        return out
    try:
        listing = _run(["git", "ls-files", "-z"], root)
    except subprocess.CalledProcessError as exc:
        raise Bail(f"git ls-files failed in {root}: {exc}") from exc
    return [f for f in listing.split("\0") if f]


def _script_reader_members(
    root: str, script: str, consumed: frozenset[str], dir_of: dict[str, str]
) -> set[str]:
    """The members whose suites read `script` (see above), or `Bail`."""
    import ast
    import io
    import tokenize

    name = script.rsplit("/", 1)[-1]
    stem = name.rsplit(".", 1)[0]
    needles = {stem, stem.replace("-", "_")}

    def mentions(text: str) -> bool:
        return any(n in text for n in needles)

    hits: dict[str, str] = {}
    for rel in _tracked_files(root):
        # A tracked symlink to a directory: what it points at is tracked too.
        if rel == script or _is_docs(rel, consumed) or os.path.isdir(os.path.join(root, rel)):
            continue
        try:
            with open(os.path.join(root, rel), "rb") as fh:
                data = fh.read()
        except OSError as exc:
            raise Bail(f"cannot read {rel}: {exc}") from exc
        if any(n.encode() in data for n in needles):
            hits[rel] = data.decode("utf-8", errors="replace")

    def unaccounted(rel: str, why: str) -> Bail:
        return Bail(f"{rel} {why} {script}, and that read is not one the filter can scope")

    def py_live(rel: str, text: str) -> "tuple[ast.Module, str]":
        try:
            tree = ast.parse(text, filename=rel)
            toks = tokenize.generate_tokens(io.StringIO(text).readline)
            live = "".join(t.string + " " for t in toks if t.type != tokenize.COMMENT)
        except (SyntaxError, tokenize.TokenError) as exc:
            raise Bail(f"cannot parse {rel}: {exc}") from exc
        return tree, live

    def python_run_members() -> set[str]:
        # The members whose seeding runs ci.yml's python job, read off that
        # job's flag. A condition of any other shape cannot be read here.
        try:
            with open(os.path.join(root, GATE_WORKFLOW), encoding="utf-8") as fh:
                flags = [m.group(1) for m in _PYTHON_FLAG_RE.finditer(fh.read())]
        except OSError as exc:
            raise Bail(f"cannot read {GATE_WORKFLOW}: {exc}") from exc
        if len(flags) != 1 or not _SEEDED_ONLY_RE.fullmatch(flags[0]):
            raise Bail(f"{GATE_WORKFLOW}'s python flag is not one `seeded <member>` condition: {flags}")
        return set(re.findall(r"seeded ([A-Za-z0-9_-]+)", flags[0]))

    readers: set[str] = set()
    for rel, text in sorted(hits.items()):
        if rel.endswith(".py") and rel.startswith("crates/") and rel != _SELF:
            tree, _ = py_live(rel, text)
            chains = (_py_path_chain(n) for n in ast.walk(tree)
                      if isinstance(n, ast.BinOp) and isinstance(n.op, ast.Div))
            joined = ("/".join(c) for c in chains if c)
            if any(j == script or j.endswith("/" + script) for j in joined):
                if (member := _own_member(rel, dir_of)) is not None:
                    if member not in python_run_members():
                        raise unaccounted(rel, "opens, from a member whose python seeding it does not run,")
                    readers.add(member)

    visible = bool(readers)
    job_re = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
    for rel, text in sorted(hits.items()):
        if _own_member(rel, dir_of) in readers:
            continue
        if rel == _SELF:
            # This file names scripts to classify them; it READS only what it imports.
            tree, _ = py_live(rel, text)
            for n in ast.walk(tree):
                mods = ([a.name for a in n.names] if isinstance(n, ast.Import)
                        else [n.module or ""] if isinstance(n, ast.ImportFrom) else [])
                if any(m.split(".")[0] in needles for m in mods):
                    raise unaccounted(rel, "imports")
            continue
        if rel.endswith(".rs"):
            if mentions(_rust_code_view(text)):
                raise unaccounted(rel, "names in code")
            fenced = False
            for ln in text.splitlines():
                if _ATTRIBUTE_LINE_RE.match(ln) and not ln.lstrip().startswith("#"):
                    body = ln.lstrip()[3:]
                    if body.strip().startswith(("```", "~~~")):
                        fenced = not fenced
                    elif (fenced or _md_indented(body)) and mentions(body):
                        raise unaccounted(rel, "names in a doctest")
                    continue
                fenced = False
                if mentions(ln) and not ln.lstrip().startswith("//"):
                    raise unaccounted(rel, "names outside a line comment")
            continue
        if rel.endswith(".py"):
            if mentions(py_live(rel, text)[1]):
                raise unaccounted(rel, "names")
            continue
        if rel.endswith(".md"):
            fenced = False
            for ln in text.splitlines():
                if ln.strip().startswith(("```", "~~~")):
                    fenced = not fenced
                elif (fenced or _md_indented(ln)) and mentions(ln):
                    raise unaccounted(rel, "names in a code block")
            continue
        hash_comments = rel.endswith(_HASH_COMMENT_SUFFIXES)
        job = None
        if rel in OFF_GATE_WORKFLOWS:
            continue
        for ln in text.splitlines():
            if rel.startswith(".github/"):
                if ln[:1].strip():
                    job = None
                elif m := job_re.match(ln):
                    job = m.group(1)
            if not mentions(ln) or (hash_comments and ln.lstrip().startswith("#")):
                continue
            if rel == GATE_WORKFLOW and job == "lint":
                visible = True
                continue
            raise unaccounted(rel, "names")
    if not visible:
        raise Bail(f"nothing visibly reads {script}, so whatever runs it is out of this filter's sight")
    return readers


AUX_PREFIXES: tuple[str, ...] = (
    "demos/",
    "tools/",
    "font-readers/",
    "scripts/gates/",
    "scripts/work.py",
    "work/",
    "docs/k-report-data/",
    "docs/tess-budget-data/",
    "docs/perf-data/",
    # Committed evidence: probes, logs and pictures a review or a measurement
    # left behind. No job builds, runs or reads any of it, a `.rs` there
    # included; the lint job's python and gate rows still see it.
    "analysis/",
    "review/",
    "review-probes/",
    "docs/gui-shots/",
    "docs/renders/",
    # The criterion harness is its own cargo root, and only the nightly builds
    # it. Its lockfile alone: geom-core's `enclosure_mints` reads its sources.
    "benches/Cargo.lock",
)

# THE WORKFLOWS NO GATE JOB RUNS, aux paths too: a TIER=all run of ci.yml
# executes none of them, so it says nothing about an edit to one. What does
# read them is the lint job (actionlint, the `scripts/gates` rows), on every
# tier. `closure.yml` does run on a PR, from the PR's own copy, but on
# TIER=all it has nothing to test and stops after classifying. The selftest
# holds that ci.yml reaches none of these (`_selftest_off_gate_premise`).
OFF_GATE_WORKFLOWS: frozenset[str] = frozenset({
    ".github/workflows/nightly.yml",
    ".github/workflows/closure.yml",
    ".github/workflows/probe.yml",
})


# THE RENDER-ONLY WORKFLOW FILES are aux paths too. Nothing the PR gate runs
# reads them, so an edit to one cannot move a result the gate reports; the
# render workflow they belong to runs nightly, and on a branch whose commit
# subject carries `[render]` (ci.yml's `render tag` step, which reads the
# commit and not the tier).
#
# DERIVED FROM THE TREE. A UNIT is a workflow file or an action directory
# under `.github/`. `RENDER_WORKFLOW` is render-only unless the gate workflow
# reaches it; any other unit is render-only when it is referenced at all and
# every unit referring to it is render-only. A reference is the unit's path
# written anywhere in a file under `_REFERENCE_TREES` — a `uses:`, a
# `source`, a comment alike, which errs toward more referrers and so toward
# TIER=all. A file under `scripts/` or `crates/` that names a unit is a
# referrer that is never render-only. This script is not a referrer: it reads
# no unit, and it names them to classify them.
#
# BLIND SPOT: a reader that never spells a unit's path (a walk over
# `.github/` as a tree) is not seen. The one such reader today is a lint gate,
# and the lint job runs on every tier.
RENDER_WORKFLOW = ".github/workflows/render.yml"
GATE_WORKFLOW = ".github/workflows/ci.yml"
_REFERENCE_TREES = (".github", "scripts", "crates")
_UNIT_RE = re.compile(rb"\.github/(actions/[A-Za-z0-9_.-]+|workflows/[A-Za-z0-9_.-]+\.ya?ml)")
_SELF = "scripts/ci-filter.py"


def _workflow_unit(path: str) -> str | None:
    parts = path.split("/")
    if len(parts) >= 3 and parts[0] == ".github" and parts[1] == "actions":
        return "/".join(parts[:3])
    if len(parts) == 3 and parts[:2] == [".github", "workflows"]:
        return path
    return None


def _render_only_units(root: str) -> frozenset[str]:
    """The units only the render workflow reads. See RENDER-ONLY above."""
    units: set[str] = set()
    referrers: dict[str, set[str]] = {}
    for tree in _REFERENCE_TREES:
        for base, dirs, names in os.walk(os.path.join(root, tree)):
            dirs[:] = [d for d in dirs if d != "target"]
            for name in names:
                path = os.path.join(base, name)
                rel = os.path.relpath(path, root).replace(os.sep, "/")
                if rel == _SELF:
                    continue
                try:
                    with open(path, "rb") as fh:
                        data = fh.read()
                except OSError as exc:
                    raise Bail(f"cannot read {rel}: {exc}") from exc
                own = _workflow_unit(rel)
                if own is not None:
                    units.add(own)
                for m in _UNIT_RE.finditer(data):
                    unit = ".github/" + m.group(1).decode()
                    if unit != own:
                        referrers.setdefault(unit, set()).add(own or rel)
    if RENDER_WORKFLOW not in units:
        return frozenset()
    reached = {GATE_WORKFLOW}
    stack = [GATE_WORKFLOW]
    while stack:
        cur = stack.pop()
        for unit, by in referrers.items():
            if cur in by and unit not in reached:
                reached.add(unit)
                stack.append(unit)
    if RENDER_WORKFLOW in reached:
        return frozenset()
    render = {RENDER_WORKFLOW}
    grew = True
    while grew:
        grew = False
        for unit in sorted(units - render):
            by = referrers.get(unit, set())
            if by and by <= render:
                render.add(unit)
                grew = True
    return frozenset(render)


JOB_ROOTS = {
    "RUN_EDITOR_CORE": {"editor-core"},
    "RUN_STL": {"stl"},
    "RUN_STEP_EXPORT": {"step-export"},
    "RUN_TOPO_RELEASE": {"topo"},
}


# The oracle-inari certification tier is the ONE job keyed on paths rather
# than on TIER/PKGS, and it has to be.
#
# `interval-transcendentals` is its own workspace, so `classify`'s allowlist
# sends every change under it to TIER=all — and TIER=all is the majority
# verdict across merges, so `tier == "all"` (what RUN_INTERVAL_BACKEND uses)
# would fire this on most of them. That is affordable for the backend's
# oracle-free tier, which is seconds; it is not affordable here, because this
# job builds GMP and MPFR from C source: 234s of the ~250s it costs, measured
# on a hosted runner in #480, against 7s for the 4M certification cases
# themselves.
#
# Keyed on the paths, it fires when the certified code or its dependency
# pinning moves — 2 of the last 400 first-parent merges — for about eight
# runner-minutes a year.
ORACLE_PATHS: tuple[str, ...] = (
    "interval-transcendentals/src/",
    "interval-transcendentals/tests/",
    "interval-transcendentals/Cargo.toml",
    "interval-transcendentals/Cargo.lock",
)


def _touches_oracle(files: list[str] | None) -> bool:
    # Fail CLOSED, like everything else here: if we could not resolve a file
    # list at all, we cannot prove the certified code held still, so run it.
    #
    # An EMPTY list counts as unresolved, not as "nothing changed" — the same
    # reading `classify` already takes of an empty diff, and for the same
    # reason. Keeping the two consistent matters: otherwise the one input
    # that makes `classify` shout would make this signal go quiet.
    if not files:
        return True
    return any(f.startswith(ORACLE_PATHS) for f in files)


# THE SEEDS THAT BUY THE GUI TOOLKIT ROWS (Ev's viewer-CI-posture ruling,
# 2026-08-27, which was recorded in the closed GUI program's log; that log left
# the tracker with the program's directory and reads at
# `git show f955ddc75cda454a268f9214d2a753ae1a9bbd0f:work/gui/log.md`).
# SEEDS, not the closure — the argument is at
# `RUN_VIEWER_TOOLKIT` in `decorate`, and it is the whole of why this is a
# three-name set rather than "anything viewer depends on".
#
# Adding a name here is a decision about what can break the eframe/wgpu half
# without touching viewer's own sources; it is not a convenience. The nightly
# lane re-takes the whole row daily, which is what makes the set safe to keep
# small.
VIEWER_TOOLKIT_SEEDS: frozenset[str] = frozenset({"viewer", "pncad", "bvh"})

# THE MEMBER THE PYTHON SUITE IS ABOUT. The seed set below is derived from it
# and nothing else names it.
PNCAD_PY = "pncad-py"


def pncad_py_seeds(root: str) -> frozenset[str]:
    """The members whose own sources can move what the python suite observes.

    THE CONDITION IS THE DEPENDENCY GRAPH, not a list and not a text. `pncad`
    re-exports the kernel and the bindings wrap what it hands them, so the
    question "can a change to crate X reach the wheel's Python surface" has
    the same answer as "does building the wheel compile X" — and that answer
    lives in `cargo metadata`, where nothing can spell it wrong.

    WHY NOT THE FAÇADE'S OWN TEXT, which is the reading this replaced and the
    reason it had to. A crate reaches Python through any path the re-exports
    take, not only through a whole-crate `pub use` at the façade's top level:
    `bvh::Ray` arrives via `editor_core`'s `pub use bvh::Ray`
    (`crates/editor-core/src/lib.rs`), `pncad::select`'s re-export of it, and
    a `#[pyclass] Ray` in `crates/pncad-py/src/py/pick.rs` that
    `tests/test_picking.py` drives through `pick_face`. Top-level naming is
    SUFFICIENT for reach and not necessary, so a rule keyed on it calls a
    crate unreachable that the suite calls in 37 places.

    THIS MAKES THE AXIS the closure condition `RUN_PNCAD_PY` carried before
    S-TCOST C3, up to dev edges — `seed in deps(pncad-py)` and
    `pncad-py in dependents(seed)` are one statement read from two ends. C3
    withdrew it on cost: a second compile of the kernel under the `python`
    feature, bought on nearly every code-tier run. That cost was re-measured
    on 2026-09-06 and does not survive the reading this repository actually
    uses — see the wall-clock figures at `RUN_PNCAD_PY` in `decorate`.

    DEV EDGES ARE NOT FOLLOWED, so `test-utils` — a dev-dependency of
    `pncad-py` and of half the workspace — stays out: `maturin build` compiles
    no test target, so nothing it contains can reach the wheel. `viewer` stays
    out because nothing under `pncad-py` depends on it.

    FAILS CLOSED — uncertain means the row RUNS, which is the conservative
    action for a gate. A workspace with no `pncad-py` in it is a reader that
    has stopped reading, not a wheel that compiles nothing, and
    `_dependency_closure`'s `Bail` puts the suite back on."""
    _, _, normal = _member_graph(root)
    return _dependency_closure(PNCAD_PY, normal)


# THE MATRIX. Every EPS_ROWS row runs on every hosted code-tier run
# (2026-09-04); the list is also the legal values a request may narrow a run
# to, and ci.yml's eps matrix legs are the same three rows. There is one
# COMPILE MODE: the `interval` feature that made a second one is deleted
# (RING-4), and the one archive holds every test, so every leg runs the WHOLE
# suite.

# EPS rows straddle the compiled default (DEFAULT_EPS = 1e-9): 1e-6 above it
# and `least`, the least ε a run admits as `.config/least-eps` names it, below; and `default` means the variable genuinely UNSET — an empty
# CAD_TOLERANCE_EPS is a parse error by design (geom-core/src/tolerance.rs).
# All three run on every hosted run, as three matrix legs over ONE archive:
# eps is runtime env, so they execute bit-identical binaries.
EPS_ROWS: tuple[str, ...] = ("default", "1e-6", "least")

# `k-lint (gate)`'s FIVE FEATURE UNIFICATIONS. ALL FIVE RUN ON EVERY RUN
# (2026-09-04); until that day one was drawn per run from the head SHA. ci.yml
# expands `KLINT_ROW=all` into five matrix legs, one per row below, and the
# CONFIGURATION COVERAGE note at the top of this file carries the argument and
# the miss that ended the draw.
#
# NO COST FIGURE IS RESTATED HERE. This comment used to say the job "bills 8-10
# minutes", and so did ci.yml's `k-lint` header; both were quoting a
# PRE-SAMPLING column of docs/CI-MINUTES-2026-08.md as though it were current,
# and that document's 2026-08-31 addendum states the rule that settles it — a
# billed-minute figure there is maintained BY HAND and is only true as of the
# measurement it names a run id for. What matters at this site is the SHAPE:
# five unifications that share almost no artifacts, because `--release` and dev
# are different profiles and `budget` and `probe` are opt-in features gated at a
# module boundary, so each is its own fingerprint for every crate that sees it.
# That shape is why the rows are five parallel matrix legs rather than five
# passes through one job, and why no cache configuration collapses them.
#
#   dev-default      demos/tour + demos/wild + the three tools/ crates,
#                    `cargo fmt --check` / `clippy --all-targets` / `cargo
#                    test`, dev profile, default features
#   release-default  the demos/tour suite: `cargo test --release` in
#                    demos/tour (the #99 ε pin plus the tour bin's own
#                    unit probes), default features
#   release-budget   the tessellation-budget sweep (`cargo run --release
#                    --features budget`) and the tess-lint gate over its CSV
#   dev-budget       `cargo clippy`/`cargo test -p mesh --features budget`,
#                    which is also where MIN-1's per-triangle certificate
#                    falsifier runs
#   dev-probe        the probe-gated test targets (compile + listing) and the
#                    K-telemetry sweep (`--features probe`, dev), and the
#                    large-K lint over the CSVs it writes
#
# THE PROFILE IS THE FIRST TOKEN, deliberately: ci.yml keys this job's
# `Swatinem/rust-cache` entry on it, so the two dev legs and the two release
# legs each share a cache lane instead of one lane thrashing between profiles.
# Renaming a row means reading that expression.
#
# WHAT SAMPLING THEM COST, kept because it is the argument against putting the
# draw back. The five are all PERSISTENCE-detectors — a clippy finding, a
# failed assertion, a grown triangle budget, a probe suite that stopped
# compiling all stay broken until someone fixes them — which is what licensed
# drawing one, and each was audited against that rule individually (2026-08-22)
# rather than as a group. The rule is sound and it was never the whole story:
# what a draw gives up is WHOSE merge finds the break, and the answer was
# whoever next drew the row. `#1756` -> `#1775` is that bill paid in full, and
# `demos/` is where it landed, because the demo roots are excluded workspaces
# that no `--workspace` check reaches and the drawn row was their only gate.
#
# TWO RATIFIED REVIEW OUTCOMES NAMED ROWS HERE AS UNCONDITIONAL, and from
# 2026-08-22 to 2026-09-04 they were not. Both are unconditional again: MIN-1's
# per-triangle certificate falsifier (`dev-budget`), and
# `crates/sweep/tests/k_report.rs` + docs/K-REPORT.md's "on every building
# merge" (`dev-probe`). No gate reds on a frequency claim — the census greps for
# the STEP NAME, not for how often it runs — so every one of those sites is
# corrected by hand, in the same PR that makes the correction true.
KLINT_ROWS: tuple[str, ...] = (
    "dev-default", "release-default", "release-budget", "dev-budget", "dev-probe",
)


# THE `tools/` PATH PIN STOOD HERE AND IS DELETED (2026-09-04), with
# `KLINT_PATH_ROWS`, `KLINT_PIN_ROOTS`, `KLINT_PIN_FALLBACK` and
# `_forces_klint`. It substituted the row that RUNS a changed tool crate's own
# suite ahead of the seeded draw (Ev's ruling, 2026-08-29) and failed closed
# into `all` on an unresolvable file list. A run that gates every row has
# nothing left for it to do: a pin over an un-sampled dimension can only
# re-state the default or narrow it, and no path in this file narrows a gate.
# The ruling's subject — a guard living in a tool crate's own tests, executed
# by exactly one of the five rows — now holds on every run instead of on the
# runs a hand-derived mapping remembered to cover. This is `_forces_interval`'s
# tombstone one dimension over, and for the same reason.

# THE LANE'S PIN AND ITS ADVISORY STOOD HERE. `_forces_interval` went with the
# draw on 2026-09-04; `_advises_interval`, which named the interval files of a
# run narrowed to the default lane, went with the lane axis itself (RING-4).


# ----------------------------------------------------- the per-file test gate
#
# WHAT A MARKER IS. A gated suite names, in its own file, the source paths it
# was written to exercise:
#
#     test_utils::gated_to!["crates/geom-core/src/ring.rs", "crates/geom-core/src/interval/"];
#
# The suite then runs on a pull-request gate only when one of those paths, or
# the suite's own file, is in the diff. `crates/test-utils/src/lib.rs` carries
# the macro and the rules a marker's AUTHOR needs; what follows is what the
# READER of this file needs, which is how the set becomes a nextest expression
# and every way that derivation is allowed to fail.
#
# WHY THIS IS READ FROM THE TEXT AND NOT FROM A ROSTER. A central list of which
# suites are gated is a second copy of a fact the tree already holds, free to
# drift from it, while a mark at the test cannot. The set below is DERIVED on
# every run, from the tree that is about to be tested.
#
# WHY IT IS A MACRO AND NOT A COMMENT, given that this script reads text
# either way. A comment can be misspelt and stay a comment; the misspelling
# then reads as "this suite is not gated", which is the safe direction for
# COVERAGE and the wrong one for a reader who believes their fuzzer is gated.
# `gated_to!` is a real path into a real crate, so the same typo is a compile
# error. The macro expands to nothing and costs no build time.
#
# `crates/test-utils/` IS NOT SCANNED. It is the marker's home, its docs quote
# the spelling, and a diff touching it empties this filter outright (below) —
# so a marker there could never gate anything and would only make this scan's
# own fixtures ambiguous.

# `gated_to!` with any of the three delimiters a macro call may use, whether or
# not it is written through the `test_utils::` path. The literals are pulled
# out of the balanced text that follows, so a call rustfmt has wrapped across
# lines reads exactly like a one-line one.
_GATED_CALL_RE = re.compile(r"\bgated_to!\s*([\[({])")
_GATED_CLOSER = {"[": "]", "(": ")", "{": "}"}
_GATED_LITERAL_RE = re.compile(r'"([^"\n\\]*)"')
# `#[path = "curves/lt_r1_probes.rs"]` immediately above `mod curves_lt_r1_probes;`
# in a crate's aggregated `tests/all.rs`. That pair is the only place the
# module prefix a nextest test id carries is written down.
_ALL_RS_PATH_RE = re.compile(r'#\s*\[\s*path\s*=\s*"([^"\n]+)"\s*\]')
# Any visibility: `pub(crate) mod kept_rows;` and `pub(super) mod x;` are live
# mounts (crates/topo/src/merge_faces.rs, boolean/reduce.rs), and a reader that
# took only bare `pub` missed them and derived a module path from the filename.
_VIS = r"(?:pub(?:\s*\([^)]*\))?\s+)?"
_ALL_RS_MOD_RE = re.compile(r"^\s*" + _VIS + r"mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;")
# What may go into `test(/^<module>::/)` unquoted and unescaped. A Rust module
# path cannot contain anything else; a path that does is not silently emitted
# as a malformed filterset, it fails open (below).
_MODULE_PATH_RE = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*$")
# A suite's dependency on a SIBLING module of its own test binary. `crate::`
# and `super::` are the two spellings that reach one; a `use` of the crate
# under test goes through its package name and is not this.
_USE_SIBLING_RE = re.compile(
    r"^[ \t]*(?:pub[ \t]+)?use[ \t]+(?:crate|super)[ \t]*::[ \t]*(\{|[A-Za-z_][A-Za-z0-9_]*)",
    re.M,
)
_IDENT_HEAD_RE = re.compile(r"([A-Za-z_][A-Za-z0-9_]*)")
# An attribute or a doc line, which may sit BETWEEN a `#[path]` and the `mod`
# it decorates — `crates/mesh/src/lib.rs` writes `#[allow(...)]` there — and
# must not break the pair for a reader looking for one.
_ATTRIBUTE_LINE_RE = re.compile(r"^\s*(?:#!?\[|///|//!)")
_BINARY_ID_RE = re.compile(r"^[A-Za-z0-9_-]+(?:::[A-Za-z0-9_-]+)?$")

# A diff touching one of these empties the whole filter: they are the inputs
# the derivation itself is made of, and a run that changed how the gate is
# COMPUTED has no business trusting the gate's answer about itself.
#
#   crates/test-utils/ — the macro, and the harness every gated suite draws
#     its RNG and its EFFORT dial from. A change here can move what any of
#     them does.
#   scripts/ci-filter.py — this file.
#   */tests/all.rs — the aggregation file each `tests/` term's module prefix
#     is read out of. A suite renamed there is a term pointing at nothing, and
#     a term that matches no test EXCLUDES no test, which is silent.
#
# The first two are already unscopable by `classify` (a `scripts/` path forces
# TIER=all, a test-utils change seeds a closure that is nearly the workspace),
# so this is belt and braces for those; `tests/all.rs` is not, and is the one
# that earns the arm.
def _gate_fails_open(files: list[str] | None) -> str | None:
    for f in files or ():
        if f.startswith("crates/test-utils/"):
            return f
        if f == "scripts/ci-filter.py":
            return f
        if f.endswith("/tests/all.rs"):
            return f
    return None


class GatedSuite:
    """One marked file: what it declared, and the nextest term that selects it.

    `problem` is set when the term could not be derived or a declared path
    does not resolve. Such a suite is never excluded — it runs — and says so
    in a notice. The LOUD half of that is `scripts/gates/gated-suite-paths.sh`
    in the `discipline` row: this script's job is to keep the gate honest, and
    a gate that reds the run is the gate's job.
    """

    def __init__(self, path: str, paths: list[str], term: str | None, problem: str | None):
        self.path = path
        self.paths = paths
        self.term = term
        self.problem = problem

    def selected_by(self, changed: set[str]) -> bool:
        """Is one of this suite's paths — its OWN FILE INCLUDED — in the diff?"""
        if self.path in changed:
            return True
        for want in self.paths:
            if want.endswith("/"):
                if any(f.startswith(want) for f in changed):
                    return True
            elif want in changed:
                return True
        return False


def _gated_code_only(text: str) -> str:
    """`text` with `//`-to-end-of-line comments removed.

    A MARKER IS AN ITEM AND NEVER A COMMENT, and the difference has to be
    drawn or the macro's own documentation reads as a marker: three files here
    quote the spelling in prose without calling it (the macro's docs, the gate
    that describes it, the reader census that subtracts what a marker
    declares). This is a line cut, not a lexer — a `//` inside a string
    literal truncates the line early, which can only LOSE a call and never
    invent one, and losing one leaves its suite running.
    """
    return "\n".join(
        line if (i := line.find("//")) < 0 else line[:i] for line in text.splitlines()
    )


def _marker_paths(text: str) -> list[str] | None:
    """The literals of the ONE `gated_to!` call in `text`, or None if there is
    no call. Raises `Bail` on a second call in one file, and on a call this
    reader cannot bracket-match — both of which mean the file says something
    this script would otherwise answer by ignoring half of it."""
    calls = list(_GATED_CALL_RE.finditer(text))
    if not calls:
        return None
    if len(calls) > 1:
        raise Bail(
            "more than one gated_to! call: one marker per file, so that the "
            "path set a reader sees at the top is the whole set"
        )
    match = calls[0]
    opener = match.group(1)
    closer = _GATED_CLOSER[opener]
    depth = 0
    end = None
    for i in range(match.end() - 1, len(text)):
        ch = text[i]
        if ch == opener:
            depth += 1
        elif ch == closer:
            depth -= 1
            if depth == 0:
                end = i
                break
    if end is None:
        raise Bail("a gated_to! call whose delimiters do not close")
    return [m.group(1) for m in _GATED_LITERAL_RE.finditer(text[match.end() : end])]


def _all_rs_modules(root: str, crate_dir: str) -> dict[str, str]:
    """`tests/<file>.rs` -> the module name `tests/all.rs` includes it under.

    The module name is what a nextest test id is prefixed with, and it is NOT
    derivable from the filename: `crates/geom/tests/all.rs` includes
    `curves/lt_r1_probes.rs` as `curves_lt_r1_probes`. Read the pair, never
    guess it.
    """
    all_rs = os.path.join(root, "crates", crate_dir, "tests", "all.rs")
    out: dict[str, str] = {}
    try:
        with open(all_rs, encoding="utf-8", errors="replace") as fh:
            lines = fh.read().splitlines()
    except OSError:
        return out
    pending: str | None = None
    for line in lines:
        found = _ALL_RS_PATH_RE.search(line)
        if found:
            pending = found.group(1)
            continue
        mod = _ALL_RS_MOD_RE.match(line)
        if mod and pending is not None:
            out[pending] = mod.group(1)
        if line.strip():
            pending = None
    return out


def _src_path_mounts(root: str) -> dict[str, str]:
    """Mounted file -> `"<mounting file>:<line>"`, over `crates/*/src`.

    `_suite_term`'s `src/` arm assumes THE MODULE PATH IS THE FILE PATH, and
    that is false for a `#[cfg(test)]` module mounted from a sibling with
    `#[path]`: `crates/topo/src/r1_probes.rs` is
    `solid_contain::r1_probes::`, not `boolean::r1_probes::`. A term
    built from the file path would match no test at all — and a term matching
    nothing EXCLUDES nothing, so the suite runs on every pull request while
    reading, in the file, as a gate. It is also the one direction
    `--gated-set` cannot catch: the nightly runs what it derives, so such a
    term quietly SHRINKS the re-take instead of reddening it, and the tree
    reports two green gates over a suite that is neither gated nor re-taken.

    So a marker on a mounted file is refused, by name, here. Resolving the
    mount instead was weighed and is the larger fix: a mount can nest, and the
    module path depends on where the mounting `mod` sits in its own file's
    module tree, so a reader that resolves one level and stops derives a wrong
    prefix and goes back to selecting nothing — this defect one level deeper.
    Refusing is exact; deriving would have to be right.

    INTERVENING ATTRIBUTES ARE THE LIVE SHAPE, not a hypothetical:
    `crates/mesh/src/lib.rs` writes `#[cfg(test)]`, `#[path = "..."]`,
    `#[allow(...)]`, then `mod`. A reader that required the two to be adjacent
    would miss it and report a clean tree.
    """
    out: dict[str, str] = {}
    crates = os.path.join(root, "crates")
    for crate_dir in sorted(os.listdir(crates)):
        base = os.path.join(crates, crate_dir, "src")
        for dirpath, dirs, names in os.walk(base):
            dirs.sort()
            for name in sorted(names):
                if not name.endswith(".rs"):
                    continue
                full = os.path.join(dirpath, name)
                here = os.path.relpath(full, root).replace(os.sep, "/")
                with open(full, encoding="utf-8", errors="replace") as fh:
                    lines = _gated_code_only(fh.read()).splitlines()
                pending: tuple[str, int] | None = None
                for lineno, line in enumerate(lines, 1):
                    found = _ALL_RS_PATH_RE.search(line)
                    if found:
                        pending = (found.group(1), lineno)
                        continue
                    if pending is not None and _ATTRIBUTE_LINE_RE.match(line):
                        continue
                    mod = _ALL_RS_MOD_RE.match(line)
                    if mod and pending is not None:
                        target = os.path.normpath(os.path.join(dirpath, pending[0]))
                        rel = os.path.relpath(target, root).replace(os.sep, "/")
                        out.setdefault(rel, f"{here}:{pending[1]}")
                    if line.strip():
                        pending = None
    return out


def _tests_sibling_files(root: str, crate_dir: str) -> dict[str, str]:
    """Module name -> the `tests/`-relative file `tests/all.rs` mounts it from.

    `_all_rs_modules` READS THE OTHER HALF OF THIS FILE and cannot stand in for
    it. It records `#[path = "..."] mod x;` pairs, because a suite's test-id
    prefix is not derivable from its filename; the HELPER modules are declared
    as a bare `mod common;` with no attribute at all, and are invisible to it.
    That is not a quirk of one crate — it is how every helper tree in the repo
    is mounted, and reusing the term reader here would have made this check
    resolve nothing and pass every tree, silently and in green.

    So: the `#[path]` pairs, plus the bare `mod x;` declarations resolved by
    Rust's own rule — `x/mod.rs` first, then `x.rs`. A name that resolves to
    neither is left out rather than guessed at.
    """
    out = {mod: inner for inner, mod in _all_rs_modules(root, crate_dir).items()}
    tests_dir = os.path.join(root, "crates", crate_dir, "tests")
    try:
        with open(os.path.join(tests_dir, "all.rs"), encoding="utf-8", errors="replace") as fh:
            lines = _gated_code_only(fh.read()).splitlines()
    except OSError:
        return out
    attributed = False
    for line in lines:
        if _ALL_RS_PATH_RE.search(line):
            attributed = True
            continue
        mod = _ALL_RS_MOD_RE.match(line)
        if mod:
            name = mod.group(1)
            if not attributed and name not in out:
                for candidate in (f"{name}/mod.rs", f"{name}.rs"):
                    if os.path.isfile(os.path.join(tests_dir, candidate)):
                        out[name] = candidate
                        break
            attributed = False
            continue
        if line.strip():
            attributed = False
    return out


def _sibling_module_heads(text: str) -> set[str]:
    """The head identifiers of every `use crate::<h>` / `use super::<h>` in `text`.

    The HEAD is the whole question: `use crate::common::bodies::brick` depends
    on the `common` module, and which item it reaches inside it is a fact about
    Rust and not about the change filter. A brace list is split on its TOP-LEVEL
    commas only — `use crate::{common::{a, b}, corpus}` is `common` and `corpus`
    and never `a` — because an over-matched head that happened to collide with a
    real module name would demand a path the suite does not depend on, and that
    reds a correct tree. This check may only ever be wrong in the direction of
    missing an import.
    """
    heads: set[str] = set()
    for match in _USE_SIBLING_RE.finditer(text):
        if match.group(1) != "{":
            heads.add(match.group(1))
            continue
        start = text.index("{", match.start())
        depth = 0
        end = None
        for i in range(start, len(text)):
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
                if depth == 0:
                    end = i
                    break
        if end is None:
            continue
        depth = 0
        entry: list[str] = []
        for ch in text[start + 1 : end] + ",":
            if ch == "{":
                depth += 1
            elif ch == "}":
                depth -= 1
            if ch == "," and depth == 0:
                found = _IDENT_HEAD_RE.match("".join(entry).strip())
                if found:
                    heads.add(found.group(1))
                entry = []
            else:
                entry.append(ch)
    return heads


def _unnamed_helper_imports(root: str, suite: "GatedSuite") -> list[str]:
    """The sibling helper modules `suite` imports and its marker does not name.

    THE CONVERSE OF THE PATH CHECK, and the hole it closes is silent and green.
    A marker's own file is an implicit member of its path set; a sibling helper
    module is NOT. A suite that writes `use crate::common;` takes its fixtures,
    its bodies and often its tolerance from that directory — so a pull request
    editing `crates/<c>/tests/common/mod.rs` seeds the crate, and the filter
    then SKIPS every gated suite whose set omits it, on the one diff most
    likely to have broken them. Nothing reds, and the notice line reads exactly
    like a correct skip.

    That is not hypothetical. TCOST-9 swept all 54 markers in the tree for this
    and found TEN — seven of them written under TCOST-1's review and three
    under its own, whose stated bar in both cases WAS the path set. Every
    author made the same omission. The ten were widened by hand; this is the
    arm that stops the eleventh.

    `tests/` shape only. A `src/` marker's `use crate::<m>` names a crate
    SOURCE module, where whether the suite is specific to it is the ordinary
    path-set judgement a reviewer makes and not a fact this script can derive.
    """
    parts = suite.path.split("/")
    if len(parts) < 4 or parts[2] != "tests":
        return []
    crate_dir = parts[1]
    file_of = _tests_sibling_files(root, crate_dir)
    try:
        with open(os.path.join(root, suite.path), encoding="utf-8", errors="replace") as fh:
            text = _gated_code_only(fh.read())
    except OSError:
        return []
    missing: list[str] = []
    for head in sorted(_sibling_module_heads(text)):
        inner = file_of.get(head)
        if inner is None:
            # Not a module `tests/all.rs` mounts, so not a sibling of this
            # suite at all — a re-export through the crate's own lib, or a
            # name this reader cannot resolve. Silence is the safe answer.
            continue
        resolved = f"crates/{crate_dir}/tests/{inner}"
        if resolved == suite.path:
            continue
        # THE SAME MATCH `selected_by` MAKES, and it has to be: a check that
        # accepted a spelling the filter would not honour would pass a marker
        # that still skips on the diff it must run for.
        covered = any(
            resolved.startswith(want) if want.endswith("/") else want == resolved
            for want in suite.paths
        )
        if not covered:
            missing.append(f"`use crate::{head};` -> {resolved}")
    return missing


def _suite_term(root: str, rel: str, dir_of: dict[str, str] | None) -> tuple[str | None, str | None]:
    """`(term, problem)` — the nextest filterset term selecting `rel`'s tests.

    Two shapes, because the tree has two. A `tests/` suite is one `#[path]`
    module of its crate's single aggregated test binary, so the term names
    that binary and the module prefix. A `src/` file's tests are in the
    crate's LIB test binary, whose binary id is the package name alone, and
    the module prefix is the file's own module path.
    """
    parts = rel.split("/")
    crate_dir = parts[1]
    pkg = (dir_of or {}).get(crate_dir, crate_dir)
    if not _BINARY_ID_RE.match(pkg):
        return None, f"package name {pkg!r} cannot go into a filterset unquoted"
    if parts[2] == "tests":
        inner = "/".join(parts[3:])
        modules = _all_rs_modules(root, crate_dir)
        mod = modules.get(inner)
        if mod is None:
            return None, (
                f"crates/{crate_dir}/tests/all.rs declares no `#[path = \"{inner}\"]` "
                "module, so the test-id prefix this suite's tests carry is unknown"
            )
        return f"(binary_id({pkg}::all) & test(/^{mod}::/))", None
    # src/: the module path IS the file path. `mod.rs` names its directory.
    inner = parts[3:]
    if inner[-1] == "mod.rs":
        inner = inner[:-1]
    else:
        inner[-1] = inner[-1][: -len(".rs")]
    mod = "::".join(inner)
    if not mod or not _MODULE_PATH_RE.match(mod):
        return None, f"module path {mod!r} is not a plain Rust path"
    return f"(binary_id({pkg}) & test(/^{mod}::/))", None


def _scan_gated(root: str, dir_of: dict[str, str] | None = None) -> list[GatedSuite]:
    """Every marked file under `crates/`, in path order.

    Walks `crates/*/src` and `crates/*/tests` only: a marker anywhere else is
    not a suite this gate can name a binary for, and `gated-suite-paths.sh`
    reds the run on one.
    """
    out: list[GatedSuite] = []
    crates = os.path.join(root, "crates")
    for crate_dir in sorted(os.listdir(crates)):
        if crate_dir == "test-utils":
            continue
        for sub in ("src", "tests"):
            base = os.path.join(crates, crate_dir, sub)
            for dirpath, dirs, names in os.walk(base):
                dirs.sort()
                for name in sorted(names):
                    if not name.endswith(".rs"):
                        continue
                    full = os.path.join(dirpath, name)
                    rel = os.path.relpath(full, root).replace(os.sep, "/")
                    with open(full, encoding="utf-8", errors="replace") as fh:
                        text = fh.read()
                    if "gated_to!" not in text:
                        continue
                    paths = _marker_paths(_gated_code_only(text))
                    if paths is None:
                        continue
                    problem = None
                    if not paths:
                        problem = "the marker names no path at all"
                    for want in paths:
                        if want.startswith("/") or ".." in want.split("/"):
                            problem = f"{want!r} is not a repo-relative path"
                            break
                        target = os.path.join(root, want)
                        if want.endswith("/"):
                            if not os.path.isdir(target):
                                problem = f"{want!r} does not exist in the tree as a directory"
                                break
                        elif not os.path.isfile(target):
                            # A DIRECTORY WRITTEN WITHOUT ITS TRAILING SLASH is
                            # the one near-miss that would otherwise pass a
                            # bare existence test and then match no changed
                            # file ever — the path is compared for EQUALITY
                            # unless it ends in `/`, and no changed file equals
                            # a directory.
                            extra = (
                                " — it is a DIRECTORY: name it with a trailing `/`, which is "
                                "what makes it match everything under it"
                                if os.path.isdir(target)
                                else ""
                            )
                            problem = f"{want!r} does not exist in the tree{extra}"
                            break
                    term, term_problem = _suite_term(root, rel, dir_of)
                    out.append(GatedSuite(rel, paths, term, problem or term_problem))
    return out


def gated_filter(
    root: str,
    files: list[str] | None,
    tier: str,
    dir_of: dict[str, str] | None = None,
) -> tuple[str, list[str]]:
    """`(TEST_FILTER, notices)` for this run.

    FAILS OPEN, ALWAYS TOWARD RUNNING, and the empty string is what that looks
    like: it is the ordinary whole-suite run, byte for byte what ran before
    this key existed. Every arm below returns it —
    tier `docs` (nothing runs at all), tier `all` (a workspace-level change
    can move any suite, so nothing can be proven still), a diff with no file
    list, a diff touching the derivation's own inputs, and any exception
    anywhere in the scan.
    A suite whose own marker cannot be resolved fails open ALONE, so one
    broken marker cannot un-gate the rest.
    """
    if tier != "closure" or files is None:
        return "", []
    touched = _gate_fails_open(files)
    if touched is not None:
        return "", [
            f"gated suites: the whole gated set RUNS — this diff touches {touched}, "
            "which is an input to the gate's own derivation.\n"
            "  A change to the marker macro, to the fuzz harness, to this filter or to a "
            "crate's tests/all.rs can move what a gated suite DOES or which tests its term "
            "names, so the gate does not get to answer a question about itself."
        ]
    try:
        suites = _scan_gated(root, dir_of)
    except Exception as exc:  # noqa: BLE001 — fail OPEN, like every other arm here
        return "", [
            f"gated suites: the whole gated set RUNS — the marker scan failed ({exc}).\n"
            "  Nothing is excluded on a scan this script could not complete; "
            "scripts/gates/gated-suite-paths.sh is the row that reds for it."
        ]
    changed = set(files)
    notices: list[str] = []
    excluded: list[str] = []
    for suite in suites:
        if suite.selected_by(changed):
            continue
        if suite.problem is not None or suite.term is None:
            notices.append(
                f"gated: {suite.path} RUNS despite an untouched path set — {suite.problem}.\n"
                "  A marker this script cannot resolve never skips its suite. Fix the marker; "
                "scripts/gates/gated-suite-paths.sh reds the discipline row until it is fixed."
            )
            continue
        excluded.append(suite.term)
        shown = ", ".join(suite.paths) or "(no paths)"
        notices.append(f"gated: {suite.path} skipped — none of {shown} in the diff")
    if not excluded:
        return "", notices
    return "not (" + " | ".join(excluded) + ")", notices


# ------------------------------------------------- the extra eps rows (EPS_EXTRA)
#
# The nextest expression ci.yml's `test (eps 1e-6 and the least eps …)` step runs at each
# of the two non-default tolerances, ANDed with TEST_FILTER. Every row runs at
# every eps nightly; this is what a pull request pays for before merge. Two
# halves, each keyed to the diff:
#
#   WHOLE CRATES — `package(c)` for each seed in EPS_ROWS_PACKAGES, and for
#     each crate with a changed path matching `(probe|golden)`.
#   CHANGED TEST FILES, in ANY crate — the rows of each `tests/` suite the
#     diff adds or modifies (its module of the crate's aggregated `all`
#     binary), of each changed `src/` file that DEFINES tests, and of a changed
#     `tests/all.rs`'s own top-level tests. A file's rows are the tests written
#     IN it — its inline modules — and never its file-backed child modules:
#     `test(/^names::/)` alone would also select every `names::<child>::` row,
#     so each `mod <child>;` the file declares is subtracted from its term.
#     A file whose only test item is such a child mount defines no test and
#     gets no term. A new or edited test is the likeliest home of a
#     non-portable ε literal, and these rows cost the file's own tests, not
#     its crate's suite.
#
# What the file half cannot name, it says by notice and leaves to the nightly:
# a `tests/` helper no `#[path]` line includes (its callers are other suites),
# a `src/` file mounted by `#[path]` (`_src_path_mounts` says why its module
# path is not derived), a crate root (`lib.rs`/`main.rs`), whose own tests
# carry no module prefix of their own, and a `src/bin/` file, which is its own
# binary target. A term whose rows are in ci's slow set (`.config/nextest.toml`)
# is also said by notice: those rows are filtered out of this step, so a
# slow-only suite is not covered here however its term reads.
#
# A dependent crate's rows are not here: a topo change that reds only a sweep
# row at 1e-12 meets it at the nightly unless the diff edits that sweep file.

# Crates whose whole suite runs at both extra rows when the diff seeds them.
EPS_ROWS_PACKAGES = frozenset({"step-import", "geom-brep", "profile", "topo"})
_EPS_PATH_RE = re.compile(r"^crates/([^/]+)/.*(probe|golden)")
_LEADING_ATTRS_RE = re.compile(r"^\s*(?:#\s*\[[^\]]*\]\s*)*")
_INLINE_MOD_RE = re.compile(r"^" + _VIS + r"mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{")
_RS_LITERAL_RE = re.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'')
_DEFINES_TEST_RE = re.compile(r"#\s*\[\s*test\s*\]|\bproptest!")


def _file_test_layout(text: str) -> tuple[list[str], bool]:
    """`(children, own_tests)` of one Rust file.

    `children` is every module the file mounts from ANOTHER file (`mod x;`,
    any visibility, any attributes), as a path relative to the file's own
    module — `a::x` when the declaration sits inside an inline `mod a { }`.
    Their tests carry this file's prefix and are not this file's rows.

    `own_tests` is whether the file DEFINES a test: a `#[test]` or a
    `proptest!` written in it (the two spellings the tree uses). A
    `#[cfg(test)]` defines none: `crates/viewer/src/pane.rs` holds one only on
    an inline helper module and on no test, and `names/mod.rs` only to mount
    a child.

    A line reader with brace counting, string and char literals blanked: a
    brace inside a raw string can misplace a nested mount, and the error is a
    child left unsubtracted, i.e. more rows selected, never fewer.
    """
    code = _gated_code_only(text)
    children: list[str] = []
    stack: list[str | None] = []
    for raw in code.splitlines():
        line = _RS_LITERAL_RE.sub('""', raw)
        body = line[_LEADING_ATTRS_RE.match(line).end():]  # type: ignore[union-attr]
        decl = _ALL_RS_MOD_RE.match(body)
        if decl and None not in stack:
            children.append("::".join([*stack, decl.group(1)]))  # type: ignore[list-item]
        inline = _INLINE_MOD_RE.match(body)
        opener = len(line) - len(body) + inline.end() - 1 if inline else -1
        for k, ch in enumerate(line):
            if ch == "{":
                stack.append(inline.group(1) if k == opener else None)  # type: ignore[union-attr]
            elif ch == "}" and stack:
                stack.pop()
    return children, bool(_DEFINES_TEST_RE.search(code))


def _own_rows_term(binary: str, prefix: str, children: list[str]) -> str:
    """The filterset for a file's own rows: its prefix less its file-backed
    children. `prefix` empty is a binary's top level (`tests/all.rs`)."""
    if not prefix:
        if not children:
            return f"binary_id({binary})"
        return f"(binary_id({binary}) & not test(/^({'|'.join(children)})::/))"
    term = f"(binary_id({binary}) & test(/^{prefix}::/)"
    if children:
        term += f" & not test(/^{prefix}::({'|'.join(children)})::/)"
    return term + ")"


def _slow_set(root: str) -> dict[str, list[str]]:
    """Binary id -> the test names ci's `default-filter` leaves out of every
    per-PR step, this one included."""
    out: dict[str, list[str]] = {}
    try:
        with open(os.path.join(root, NEXTEST_CONFIG), encoding="utf-8") as fh:
            pairs = slow_set.entries(slow_set.ci_filter(fh.read()))
    except (OSError, slow_set.SlowSetError):
        return out
    for binary, name in pairs:
        out.setdefault(binary, []).append(name)
    return out


def _slow_notice(
    f: str, binary: str, prefix: str, children: list[str], text: str, slow: dict[str, list[str]]
) -> str | None:
    """A notice when some of `f`'s rows are in the slow set, and says so
    louder when they may be all of them (as many slow names as `#[test]`s)."""
    heads = [f"{prefix}::{c}::" if prefix else f"{c}::" for c in children]
    mine = [
        n for n in slow.get(binary, [])
        if (not prefix or n.startswith(prefix + "::")) and not any(n.startswith(h) for h in heads)
    ]
    if not mine:
        return None
    written = len(re.findall(r"#\s*\[\s*test\s*\]", _gated_code_only(text)))
    every = (
        "EVERY row of it may be slow-set, so this step may run none of it; "
        if len(mine) >= written else ""
    )
    return (
        f"eps rows: {f}: {len(mine)} of its rows are in ci's slow set and skip this step; "
        f"{every}they run at 1e-6 and the least ε nightly"
    )


def _changed_file_term(
    root: str,
    f: str,
    dir_of: dict[str, str] | None,
    mounts: dict[str, str],
    slow: dict[str, list[str]],
) -> tuple[str | None, list[str]]:
    """`(term, notices)` for one changed file; `(None, [])` when it holds no rows."""
    parts = f.split("/")
    if len(parts) < 4 or parts[0] != "crates" or not f.endswith(".rs"):
        return None, []
    if parts[2] not in ("src", "tests") or not os.path.isfile(os.path.join(root, f)):
        return None, []
    pkg = (dir_of or {}).get(parts[1], parts[1])
    with open(os.path.join(root, f), encoding="utf-8", errors="replace") as fh:
        text = fh.read()
    if parts[2] == "tests":
        if not os.path.isfile(os.path.join(root, "crates", parts[1], "tests", "all.rs")):
            if len(parts) == 4 and _BINARY_ID_RE.match(pkg) and _MODULE_PATH_RE.match(parts[3][:-3]):
                return f"binary_id({pkg}::{parts[3][:-3]})", []
            return None, [f"eps rows: {f} is in no test binary this filter can name"]
        binary = f"{pkg}::all"
        if parts[3:] == ["all.rs"]:
            children, own = _file_test_layout(text)
            if not own or not _BINARY_ID_RE.match(pkg):
                return None, []
            notice = _slow_notice(f, binary, "", children, text, slow)
            return _own_rows_term(binary, "", children), [notice] if notice else []
        mod = _all_rs_modules(root, parts[1]).get("/".join(parts[3:]))
        if mod is None:
            return None, [
                f"eps rows: {f} is a helper no `#[path]` line in tests/all.rs includes; "
                "the suites that use it run at 1e-6 and the least ε nightly"
            ]
        term, problem = _suite_term(root, f, dir_of)
        if term is None:
            return None, [f"eps rows: {f}: {problem}"]
        notice = _slow_notice(f, binary, mod, [], text, slow)
        return term, [notice] if notice else []
    if parts[3] == "bin":
        if _DEFINES_TEST_RE.search(_gated_code_only(text)):
            return None, [
                f"eps rows: {f} is under src/bin/, its own binary target; "
                "its rows run at 1e-6 and the least ε nightly"
            ]
        return None, []
    children, own = _file_test_layout(text)
    if not own:
        return None, []
    if f in mounts:
        return None, [
            f"eps rows: {f} is mounted by `#[path]` at {mounts[f]}, so its test-id prefix "
            "is not derived; its rows run at 1e-6 and the least ε nightly"
        ]
    if parts[3:] in (["lib.rs"], ["main.rs"]):
        return None, [f"eps rows: {f} is a crate root; its own rows run at 1e-6 and the least ε nightly"]
    term, problem = _suite_term(root, f, dir_of)
    if term is None:
        return None, [f"eps rows: {f}: {problem}"]
    prefix = term[term.index("/^") + 2 : term.index("::/")]
    notice = _slow_notice(f, pkg, prefix, children, text, slow)
    return _own_rows_term(pkg, prefix, children), [notice] if notice else []


def eps_rows_filter(
    root: str,
    files: list[str] | None,
    tier: str,
    seeds: str,
    dir_of: dict[str, str] | None = None,
) -> tuple[str, list[str]]:
    """`(EPS_EXTRA, notices)`. Empty means no extra row runs; `all()` on the
    `all` tier and on any failure here, the direction that runs more."""
    if tier in ("docs", "aux"):
        return "", []
    if tier != "closure" or files is None:
        return "all()", []
    try:
        pkg_of = dir_of or {}
        whole = [s for s in sorted(set(seeds.split(",")) & EPS_ROWS_PACKAGES)]
        for f in files:
            m = _EPS_PATH_RE.match(f)
            if m:
                pkg = pkg_of.get(m.group(1), m.group(1))
                if pkg not in whole:
                    whole.append(pkg)
        terms = [f"package({p})" for p in whole]
        notices: list[str] = []
        mounts = _src_path_mounts(root)
        slow = _slow_set(root)
        for f in files:
            parts = f.split("/")
            if len(parts) > 1 and pkg_of.get(parts[1], parts[1]) in whole:
                continue
            term, more = _changed_file_term(root, f, dir_of, mounts, slow)
            notices.extend(more)
            if term and term not in terms:
                terms.append(term)
        return " | ".join(terms), notices
    except Exception as exc:  # noqa: BLE001 — fail toward running more
        return "all()", [f"eps rows: every row runs at 1e-6 and the least ε — the derivation failed ({exc})"]


def gated_set(root: str) -> int:
    """`--gated-set`: the union of EVERY gated suite's term, for the nightly.

    NOT the KEY=value stream — one filterset expression on stdout, because
    the caller passes it straight to `nextest -E`.

    AN EMPTY SET IS LEGITIMATE AND IS STILL NOT ACCEPTED BLINDLY, exactly as
    the demoted lane's is: a tree with no marker anywhere has no gated set,
    and `none()` is the honest answer. Markers PRESENT with nothing derivable
    is a broken rig — the shape that would report green having executed
    nothing, every night — and it exits 1.
    """
    try:
        dir_of, _ = _members(root)
    except Exception as exc:  # noqa: BLE001
        print(f"ci-filter: cargo metadata unavailable ({exc}); using directory names", file=sys.stderr)
        dir_of = None
    suites = _scan_gated(root, dir_of)
    if not suites:
        sys.stderr.write(
            "NOTE: no gated suites — not one file under crates/ carries a "
            "`test_utils::gated_to!` marker, so this tree HAS none and the nightly has "
            "nothing of this kind to re-take. Emitting `none()`.\n"
        )
        print("none()")
        return 0
    broken = [s for s in suites if s.problem is not None or s.term is None]
    if broken:
        for s in broken:
            sys.stderr.write(f"    {s.path}: {s.problem}\n")
        raise SystemExit(
            "error: {} of {} gated suite(s) could not be resolved to a nextest term. This lane "
            "exists to run the set the pull-request gate skipped, so emitting a filter that "
            "silently omits them would report green over exactly the suites nothing else "
            "runs. Fix the markers (scripts/gates/gated-suite-paths.sh names them "
            "individually).".format(len(broken), len(suites))
        )
    sys.stderr.write("gated suites: {} selected\n".format(len(suites)))
    for s in suites:
        sys.stderr.write("    {} -> {}\n".format(s.path, s.term))
    print(" | ".join(s.term for s in suites))
    return 0


def gated_check(root: str) -> int:
    """`--gated-check`: every marker in the tree resolves. The LOUD half.

    THE FILTER FAILS OPEN AND THIS DOES NOT, and that division is the whole
    design. A marker whose paths have been renamed out from under it still
    RUNS its suite — nothing is lost, only minutes are spent — which means
    nothing about the run says the marker is broken. Left there, the marker
    would stay broken, and the next reader would believe a gate that had
    quietly become "always runs". So the state is made loud somewhere it stops
    a merge instead: `scripts/gates/gated-suite-paths.sh`, in the `discipline`
    row of both halves.

    It is also what stops a rename going the OTHER way. A marker naming a path
    that no longer exists is one edit away from naming a path that never runs,
    and `--gated-set`'s nightly row refuses such a tree outright — so without
    this row a renamed source file would red the NIGHTLY, hours later and in
    someone else's lane.
    """
    problems: list[str] = []
    try:
        dir_of, _ = _members(root)
    except Exception as exc:  # noqa: BLE001 — the directory name stands in
        print(f"ci-filter: gated-check: no member map ({exc})", file=sys.stderr)
        dir_of = None

    # MARKERS SITED WHERE NOTHING WILL EVER READ THEM. `_scan_gated` walks
    # `crates/*/{src,tests}` because those are the two shapes a nextest term
    # can be derived for; a marker anywhere else is not a narrower gate, it is
    # a comment, and it reads exactly like the real thing to its author.
    for dirpath, dirs, names in os.walk(root):
        dirs[:] = sorted(d for d in dirs if d not in (".git", "target", "node_modules"))
        for name in sorted(names):
            if not name.endswith(".rs"):
                continue
            full = os.path.join(dirpath, name)
            rel = os.path.relpath(full, root).replace(os.sep, "/")
            parts = rel.split("/")
            sited = (
                len(parts) > 3
                and parts[0] == "crates"
                and parts[1] != "test-utils"
                and parts[2] in ("src", "tests")
            )
            if sited:
                continue
            with open(full, encoding="utf-8", errors="replace") as fh:
                text = fh.read()
            # THE SAME RECOGNISER THE SCANNER USES, and it has to be. A bare
            # substring test fires on the macro's own NAME, which is written
            # without being called in three legitimate places — the macro's
            # docs, its definition, and `reader_census.rs`, which counts the
            # paths a marker declares so it can subtract them. A gate that
            # reds on a file for saying the word is a gate authors route
            # around.
            if not _GATED_CALL_RE.search(_gated_code_only(text)):
                continue
            if rel.startswith("crates/test-utils/"):
                problems.append(
                    f"{rel}: a gated_to! call inside crates/test-utils/, which is the "
                    "marker's own home and is never scanned — nothing would ever read it"
                )
            else:
                problems.append(
                    f"{rel}: a gated_to! call outside crates/<crate>/src/ and "
                    "crates/<crate>/tests/. Those are the two shapes a nextest term can "
                    "be derived for, so a marker here gates nothing while reading like "
                    "one that does"
                )

    mounts = _src_path_mounts(root)
    suites = _scan_gated(root, dir_of)
    for suite in suites:
        if suite.problem is not None:
            problems.append(f"{suite.path}: {suite.problem}")
        # A MARKER ON A FILE THAT HOLDS NO TEST gates an empty set. Harmless to
        # the run and misleading to every reader of it, which is the class this
        # whole unit is about.
        with open(os.path.join(root, suite.path), encoding="utf-8", errors="replace") as fh:
            body = fh.read()
        if "#[test]" not in body and "#[cfg(test)]" not in body:
            problems.append(
                f"{suite.path}: carries a marker and no `#[test]` or `#[cfg(test)]`. "
                "The term it derives selects nothing, so the marker gates nothing and "
                "says otherwise"
            )
        # A MARKER ON A `#[path]`-MOUNTED FILE. Its term is derived from the
        # file path and the compiler's module path is the MOUNTING module's,
        # so the term selects nothing — the suite runs on every run while
        # reading as gated, and drops out of the nightly re-take silently.
        if suite.path in mounts:
            problems.append(
                f"{suite.path}: carries a marker and is `#[path]`-mounted from "
                f"{mounts[suite.path]}, so its module path is the MOUNTING module's "
                "and the term derived from this file's path selects no test. Move the "
                "gated rows to a file whose path matches its module path, and mark that"
            )

        # A HELPER THE SUITE IMPORTS AND THE MARKER DOES NOT NAME. Everything
        # above asks whether what the marker SAYS resolves; this asks the
        # converse — whether what the suite DEPENDS ON is said — for the one
        # dependency the tree makes mechanically checkable.
        for missing in _unnamed_helper_imports(root, suite):
            problems.append(
                f"{suite.path}: imports {missing}, which its marker does not name. "
                "A diff editing that helper would SKIP this suite — its fixtures "
                "change and it does not run"
            )

    if problems:
        for p in problems:
            sys.stderr.write(f"    {p}\n")
        sys.stderr.write(
            "\nA marker names the source paths its suite is SPECIFIC TO, repo-relative, "
            "files or directories with a trailing `/`; the suite's own file is implicit "
            "and is never listed. Fix the path, or delete the marker deliberately — an "
            "unresolvable one leaves the suite running on every pull request while "
            "reading as gated, and reds the nightly's ungated re-take.\n"
            "\nAn UNNAMED HELPER IMPORT is the other direction and fails the other "
            "way: the suite is skipped on the diff that moved its fixtures, silently "
            "and in green. Add the helper's directory to the marker with a trailing "
            "`/` — `crates/<crate>/tests/common/` — which is what makes it match "
            "everything under it.\n"
        )
        raise SystemExit(
            "error: {} problem(s) in {} gated-suite marker(s)".format(len(problems), len(suites))
        )
    print(
        "gated-suite markers OK: {} suite(s), every named path resolves in the tree "
        "and every term derives".format(len(suites))
    )
    return 0


# `_sample` STOOD HERE AND IS DELETED (2026-09-04). It was the seeded draw —
# `sha256(salt + seed) % len(choices)`, salted per dimension so that two draws
# off one seed were not the same number — and the k-lint row was its last
# caller. Nothing in this file is chosen for anyone any more, so there is no
# salt to keep independent and no seed to keep. What the salt cost when it was
# missing is written into the record rather than into a helper nobody calls:
# lane, eps and k-lint off one unsalted digest would have been the SAME number,
# making 20 of those 30 points unreachable forever. Whoever adds a draw back
# owes that argument again, from scratch.


class ConfigError(Exception):
    """A configuration request that names no real point of the matrix."""


# THE DIMENSIONS A HUMAN CAN NAME: what they write -> (output key, legal
# values). The legal sets are NOT the sampled tuples: each is the sampled
# tuple plus whatever "every row of this dimension" is spelled as in the job
# conditions that read it — `all` for both.
#
# `all` is never interpolated into CAD_TOLERANCE_EPS, where it is a parse
# error by design (geom-core/src/tolerance.rs): the workflows expand `all`
# into one leg per ROW, so nothing puts the word in the variable, and `all`
# is what an un-narrowed run prints.
CONFIG_DIMENSIONS: dict[str, tuple[str, tuple[str, ...]]] = {
    "eps": ("EPS", (*EPS_ROWS, "all")),
    "klint": ("KLINT_ROW", (*KLINT_ROWS, "all")),
}


def parse_config(tokens: list[str], source: str) -> dict[str, tuple[str, str]]:
    """`["eps=least", ...]` -> `{"EPS": ("least", source)}`, or raise.

    Raises rather than skipping: see the docstring's REQUEST section — an
    input error is the one failure here that must not fail open.

    ONE CALLER, ONE AUTHORITY (2026-09-04). This used to take `additive_only`
    for the commit-trailer spelling, which could add but never narrow; that
    spelling is deleted, so every request reaching here was typed by whoever is
    standing there now and MAY narrow.
    """
    legal_keys = ", ".join(sorted(CONFIG_DIMENSIONS))
    out: dict[str, tuple[str, str]] = {}
    for token in tokens:
        key, sep, value = token.partition("=")
        if not sep or not key or not value:
            raise ConfigError(
                f"{source}: {token!r} is not `key=value` (keys: {legal_keys})"
            )
        if key not in CONFIG_DIMENSIONS:
            raise ConfigError(f"{source}: no configuration dimension {key!r} (keys: {legal_keys})")
        out_key, choices = CONFIG_DIMENSIONS[key]
        if value not in choices:
            raise ConfigError(
                f"{source}: {key}={value!r} is not one of {', '.join(choices)}"
            )
        if out_key in out:
            raise ConfigError(f"{source}: {key} named twice; say it once")
        out[out_key] = (value, source)
    return out


# THE TEST SHARDS. The gate's test build is the per-PR floor and is
# throughput-bound on one 4-core runner, so its scope (`gate_shards`) is split
# in three and each part builds and runs on its own runner (closure.yml, which
# no one waits on, runs its scope on one): `app` is `APP_ROOT`, every member
# that depends on it (dev edges included), and `APP_BALLAST`; `sweep` is
# `SWEEP_ROOT`, every member outside `app` that depends on it, and
# `SWEEP_BALLAST`; `kernel` is the rest. A part the scope leaves empty is not
# run.
#
# `sweep` stands apart from `kernel` because most kernel diffs seed sweep with
# topo and geom-brep, whose test crates are the largest here: built on one
# runner they wait for each other's cores. Both parts still build topo's
# library, so this buys a third of the wait and not half.
#
# The graph rule alone leaves the parts unequal: `app` waits on the editor-core
# chain with cores idle, and `sweep` on topo's library, while `kernel` has more
# test binaries than cores. The two ballasts are kernel members whose tests are
# moved into those idle cores to even the parts out. That is a timing choice
# the member graph cannot express, so they are kept by hand and re-chosen when
# the shard times drift apart. Both rosters are spelled out so the shard scopes
# keep their order; `_selftest_shard_rosters` checks them against the graph.
APP_ROOT = "verbs"
APP_BALLAST: tuple[str, ...] = ("mesh",)
APP_SHARD: tuple[str, ...] = ("verbs", "editor-core", "pncad", "pncad-py", "viewer", "mesh")
SWEEP_ROOT = "sweep"
SWEEP_BALLAST: tuple[str, ...] = ("geom-brep",)
SWEEP_SHARD: tuple[str, ...] = ("sweep", "stl", "step-export", "step-import", "geom-brep")


class ShardError(Exception):
    """A run that builds, with no test shard to run its tests in."""


def test_shards(tier: str, cargo_scope: str, run_build: str) -> tuple[str, str]:
    """`(scope, shards)`: a cargo scope, and the JSON matrix `include` list
    that splits it into the `kernel`, `sweep` and `app` shards. Over the
    closure it is TEST_SCOPE/TEST_SHARDS; `gate_shards` calls it over the gate's scope.

    test-utils holds the tree-wide source-reader ledger and has no
    dependencies, so every closure builds it: a new source-reading test
    anywhere owes that ledger a line, and this is where it hears about it.

    Raises ShardError when a run that builds would get no shard: the test job
    would skip and drop every test from the gate.
    """
    pkgs = cargo_scope.replace("-p ", "").split()
    if tier == "closure" and "test-utils" not in pkgs:
        pkgs.append("test-utils")
    if cargo_scope == "--workspace":
        scope = cargo_scope
        kernel = ["--workspace", *(f"--exclude {p}" for p in APP_SHARD + SWEEP_SHARD)]
        sweeps = [f"-p {p}" for p in SWEEP_SHARD]
        apps = [f"-p {p}" for p in APP_SHARD]
    else:
        scope = " ".join(f"-p {p}" for p in pkgs)
        kernel = [f"-p {p}" for p in pkgs if p not in APP_SHARD + SWEEP_SHARD]
        sweeps = [f"-p {p}" for p in pkgs if p in SWEEP_SHARD]
        apps = [f"-p {p}" for p in pkgs if p in APP_SHARD]
        # test-utils alone is not worth a runner of its own.
        if kernel == ["-p test-utils"] and (sweeps or apps):
            (sweeps or apps).extend(kernel)
            kernel = []
    shards = [
        {"shard": name, "scope": " ".join(part)}
        for name, part in (("kernel", kernel), ("sweep", sweeps), ("app", apps))
        if part
    ]
    if run_build == "true" and not shards:
        raise ShardError(
            f"a run that builds has no test shard (scope: '{scope}'); "
            "the test job would skip and drop every test from the gate"
        )
    return scope, json.dumps(shards, separators=(",", ":"))


def gate_shards(tier: str, cargo_scope: str, seeds: str, run_build: str) -> tuple[str, str]:
    """`(GATE_SCOPE, GATE_SHARDS)`: what the PR gate's test job builds and
    runs. On a closure that is the SEEDS — the members whose own files changed
    — plus test-utils, split as `test_shards` splits; the rest of the closure
    is `closure_scope`'s. Every other tier gates whatever `test_shards` gives
    it, so a workspace-level diff is still tested whole before it merges."""
    if tier != "closure":
        return test_shards(tier, cargo_scope, run_build)
    names = [s for s in seeds.split(",") if s]
    if not names:
        raise ShardError(f"a closure with no seed (scope: '{cargo_scope}'): the gate would test nothing")
    return test_shards(tier, " ".join(f"-p {s}" for s in names), run_build)


# A PACKAGE WITH THIS MANY SELECTED TESTS HAS RUNNERS OF ITS OWN, two of them.
# Slow tests keep four cores busy, so a large selection's time is the run's: of
# 30 `slow set` jobs of 2026-12-30 and 31, 13 of the 17 with such a package
# tested for 9.9 to 35 minutes, and the 13 others for 6.6 or less. By package,
# because a part then builds its own test binaries alone: geom-brep's take a
# minute or two, and wait nine for sweep's when one runner builds both.
SLOW_OWN_PART = 100


def slow_parts(pairs: list[tuple[str, str]], tokens: set[str], seeds: str) -> list[dict[str, str]]:
    """SLOW_PARTS: the slow-set entries `pairs` that the diff's `tokens` select
    (`slow_set.selected`) in a SEED, as the matrix `include` list of ci.yml's
    `slow set` job. Each package with `SLOW_OWN_PART` or more of them is two
    parts, which build the same and run every other test (nextest's
    `slice:k/2`), and all the others are one part together; with no such
    package there is one part. Empty when nothing is selected."""
    seeded = {s for s in seeds.split(",") if s}
    chosen = [(b, n) for b, n in slow_set.selected(pairs, tokens) if b.split("::")[0] in seeded]
    by_pkg: dict[str, list[tuple[str, str]]] = {}
    for b, n in chosen:
        by_pkg.setdefault(b.split("::")[0], []).append((b, n))
    large = sorted(p for p, own in by_pkg.items() if len(own) >= SLOW_OWN_PART)
    rest = [(b, n) for b, n in chosen if b.split("::")[0] not in large]
    parts = [
        {"part": f"{p} {k}/2", **slow_build(pairs, by_pkg[p]), "slice": f"{k}/2"}
        for p in large
        for k in (1, 2)
    ]
    if rest:
        name = "the rest" if large else "the tests this diff adds or edits"
        parts.append({"part": name, **slow_build(pairs, rest), "slice": "1/1"})
    return parts


def slow_build(pairs: list[tuple[str, str]], chosen: list[tuple[str, str]]) -> dict[str, str]:
    """What it takes to build and run `chosen`, entries of the slow set
    `pairs`: one filterset (`expr`), the packages owning them (`scope`), and
    the test targets holding them (`targets`): `--lib` for a binary id naming
    the package alone, `--test <name>` for `<pkg>::<name>`. ci.yml's `slow set`
    job builds only these targets, beside the test job, so it compiles no
    example, no other test binary and no doc-test. A target flag reaches every
    package the scope selects, so two packages owning different binaries build
    a few extra."""
    binaries = sorted({b for b, _ in chosen})
    pkgs = sorted({b.split("::")[0] for b in binaries})
    tests = sorted({b.split("::", 1)[1] for b in binaries if "::" in b})
    targets = (["--lib"] if any("::" not in b for b in binaries) else []) + [f"--test {t}" for t in tests]
    return {
        "expr": slow_set.chosen_expr(pairs, chosen),
        "scope": " ".join(f"-p {p}" for p in pkgs),
        "targets": " ".join(targets),
    }


def closure_scope(tier: str, cargo_scope: str, gate_scope: str) -> str:
    """CLOSURE_SCOPE: the closure's members the gate does not test, as `-p`
    flags, for closure.yml. Empty off the closure tier, where the gate tests
    everything the tier scopes."""
    if tier != "closure":
        return ""
    gated = set(gate_scope.replace("-p ", "").split())
    return " ".join(f"-p {p}" for p in cargo_scope.replace("-p ", "").split() if p not in gated)


def decorate(
    res: dict[str, str],
    files: list[str] | None = None,
    config: dict[str, tuple[str, str]] | None = None,
    wheel_members: frozenset[str] | None = None,
) -> dict[str, str]:
    tier = res["TIER"]
    if tier == "aux":
        tier = "docs"
    pkgs = set(p for p in res["PKGS"].split(",") if p)
    # THE DEPENDENT CLOSURE, WITH THE READ REACH TAKEN BACK OFF. `PKGS` is the
    # archive's scope and the reach widens it; `JOB_ROOTS` below asks a
    # different question — whether a NAMED job's own subject can have moved —
    # and the answer to that is still the dependency graph. `editor-core` is
    # pinned into every code-tier closure by `fix_loop_polygon_expr.rs`, whose
    # subject is `crates/*/src`; that is no reason to run the two named
    # `cargo test -p editor-core --test …` interval rows, whose subject is
    # editor-core's own behaviour and which ride the ordinary closure. Keying
    # these on `PKGS` would have flipped all four of them permanently true as a
    # SIDE EFFECT of pinning a guard, which is a cost change nobody asked for
    # and nothing would have announced.
    closed = pkgs - set(p for p in res.get("REACHED", "").split(",") if p)
    res["RUN_BUILD"] = "false" if tier == "docs" else "true"
    for key, roots in JOB_ROOTS.items():
        if tier == "docs":
            res[key] = "false"
        elif tier == "all":
            res[key] = "true"
        else:
            res[key] = "true" if closed & roots else "false"
    # interval-transcendentals is its OWN workspace, so no file under it can
    # appear in TIER=closure (any such change is TIER=all). Its job therefore
    # has nothing to verify in the closure tier.
    res["RUN_INTERVAL_BACKEND"] = "true" if tier == "all" else "false"
    res["RUN_INTERVAL_ORACLE"] = "true" if _touches_oracle(files) else "false"
    # k-lint has no minimal root set: it is the only job that compiles
    # demos/tour (a path-dependent of NINE members) and tools/k-lint, and its
    # probe sweep records predicate margins from every kernel crate. Any
    # member change can break it, so it runs whenever anything builds.
    res["RUN_K_LINT"] = "false" if tier == "docs" else "true"
    # THE VIEWER TOOLKIT AXIS — SEED-KEYED, NOT CLOSURE-KEYED (Ev,
    # 2026-08-27, ruling recorded in the closed GUI program's log: "the GUI is
    # treated as a third-party consumer of the API"; that log left the tracker
    # with the program's directory and reads at
    # `git show f955ddc75cda454a268f9214d2a753ae1a9bbd0f:work/gui/log.md`).
    #
    # What it gates: the two rows that compile eframe + wgpu + naga + winit —
    # `clippy -p viewer --features app` and the rustdoc gate's `--all-features`
    # pass over `viewer`. Roughly 140 crates that no other row in this workflow
    # needs, and a permanent per-PR bill if every kernel change pays it.
    #
    # WHY SEEDS AND NOT THE CLOSURE, which is the whole substance of the
    # ruling. `viewer` sits downstream of `pncad`, which re-exports the entire
    # kernel — so `viewer` is in the dependent CLOSURE of nearly every kernel
    # change, and a closure-keyed test would be true almost always and would
    # gate nothing. The SEEDS are the members whose own files moved. `pncad` is
    # in every kernel change's closure and in almost none of their seeds, which
    # is exactly the difference that makes this axis mean something.
    #
    # WHY THESE THREE. `viewer` — its own code. `pncad` — the façade the
    # viewer's whole public-API path goes through, and the one crate whose own
    # source can break the app half without any kernel crate moving. `bvh` —
    # `Camera` speaks `bvh::Aabb` in its public signatures, the one direct
    # non-façade edge the crate has. A kernel crate that `pncad` merely
    # re-exports is deliberately NOT here: a breaking change to a re-exported
    # type still reaches viewer's DEFAULT-feature rows, which stay in the
    # ordinary closure below and put that breakage on the offending PR.
    #
    # WHAT THIS DOES NOT GATE, and the reason the ruling is affordable:
    # viewer's default-feature build and its headless suites — the camera,
    # input-mapping and scene rows, including the volume/winding tripwires —
    # ride the ordinary dependent closure like any other crate. This axis
    # skips the TOOLKIT only.
    #
    # THE COVERAGE THE SKIP GIVES UP is re-taken daily: nightly.yml runs the
    # app-feature clippy row ungated, so toolkit-dependency drift surfaces
    # within a day rather than at whichever unlucky PR next touches viewer.
    #
    # RECORDED, NEVER SILENT (the KLINT_ROW lesson): this is an output key, the
    # filter echoes it with the seeds it was computed from, and the workflow
    # prints the verdict in a step that always runs. A green job name over a
    # skipped step is the failure mode this shape exists to avoid.
    if tier == "docs":
        res["RUN_VIEWER_TOOLKIT"] = "false"
    elif tier == "all":
        # Unscopable: the workspace-level half of the change can move the
        # toolkit build whatever the seeds say, so the axis fails OPEN.
        res["RUN_VIEWER_TOOLKIT"] = "true"
    else:
        seeds = set(s for s in res.get("SEEDS", "").split(",") if s)
        res["RUN_VIEWER_TOOLKIT"] = "true" if seeds & VIEWER_TOOLKIT_SEEDS else "false"
    # THE PYTHON SUITE'S SEED REACH — REPORTED, NOT A GATE. What this
    # computes is whether the diff's SEEDS reach the members a BUILD OF THE
    # WHEEL compiles; `pncad_py_seeds` derives that set from `cargo metadata`
    # and its dev-edge rule is argued there.
    #
    # NO JOB READS IT. `python suite (wheel + guide + north-star)` runs on
    # every code-tier run of ci.yml: the
    # job hangs off `filter` in parallel beside the serial build -> test chain
    # that sets a run's length, so narrowing it returns nothing to the
    # contributor waiting on the gate while costing the attribution a per-PR
    # row buys. What it gates is the ONLY execution of
    # `crates/pncad-py/tests/*.py` and the only compile of the kernel under
    # the non-default `python` feature that any run has.
    #
    # WHAT IT IS STILL FOR: the value is echoed with the seeds it was computed
    # from, so the filter's log answers "did this change reach the bindings"
    # for a reader triaging a python-suite red — a question about the diff,
    # which this file is the one place that can answer.
    #
    # THE ARMS BELOW KEEP THEIR FAIL-CLOSED DIRECTION, so the reported value
    # never reads narrower than the truth: unscopable tiers and an unreadable
    # graph both report `true`.
    if tier == "docs":
        res["RUN_PNCAD_PY"] = "false"
    elif tier == "all":
        # Unscopable: the workspace-level half of the change can move the
        # wheel build whatever the seeds say, so the axis fails CLOSED —
        # uncertain means the row RUNS — as every signal here does.
        res["RUN_PNCAD_PY"] = "true"
    elif wheel_members is None:
        # The graph could not be read, so what the wheel compiles is unknown,
        # and an unknown reach fails CLOSED exactly as an unresolvable diff
        # does above. `main` says on stderr which way it went and why.
        res["RUN_PNCAD_PY"] = "true"
    else:
        seeds = set(s for s in res.get("SEEDS", "").split(",") if s)
        res["RUN_PNCAD_PY"] = "true" if seeds & wheel_members else "false"
    # THE CONFIGURATION IS THE LAST WORD AND READS NOTHING ABOVE IT: which
    # points of the matrix a run gates is independent of which rows the change
    # filter selected, and keeping the two apart is what lets the local gate
    # consume the same output while ignoring these keys entirely.
    #
    # NOTHING HERE READS A SEED (2026-09-04). Every run gates every tolerance
    # row and every k-lint unification; a request below is the only thing that
    # narrows either, and ci.yml expands the two `all`s into matrix legs.
    res["EPS"], res["KLINT_ROW"] = "all", "all"
    # THE REQUEST IS THE LAST WORD OF THE LAST WORD, and it is recorded in the
    # same breath. A run that gates less than the whole matrix is only honest
    # if the output says so: CONFIG_SOURCE is per-dimension because the mixed
    # case is the common one — one dimension narrowed, the others whole.
    #
    # `unsampled` IS THE WORD FOR "THE WHOLE DIMENSION RUNS", and it is now the
    # standing value for eps and the k-lint row on every hosted run, not just
    # a seedless one. The value beside it (`EPS=all`) says the same in the
    # machine-readable half.
    source = dict.fromkeys(
        (key for key, _ in CONFIG_DIMENSIONS.values()), "unsampled"
    )
    for out_key, (value, src) in (config or {}).items():
        res[out_key] = value
        source[out_key] = src
    res["CONFIG_SOURCE"] = " ".join(
        f"{name}:{source[out_key]}" for name, (out_key, _) in CONFIG_DIMENSIONS.items()
    )
    return res


# ---------------------------------------------------------------- self-test
#
# WHAT THIS IS AIMED AT. Every gate under `scripts/gates/` carries a
# `--selftest`, and `lib.sh` states the reason: a guard never shown to fire is
# not a guard. That sentence had never been applied one level up, to the script
# that decides whether any of those gates run at all.
#
# The fail-CLOSED direction is the cheap half to test and the less interesting
# one: `Bail` is caught in `main` and becomes TIER=all, so garbage runs
# everything. THE BRANCH THAT MATTERS IS `_is_docs`. It is taken before any of
# that, it is the one fail-OPEN path here, and when it is wrong the whole gate
# is skipped on a change that builds. So the battery below is weighted at it
# from both sides: change sets that MUST classify docs, and change sets that
# must NOT — a path one character off a docs prefix, a non-`.md` file under
# `docs/`, a `.md` beside a `.rs`, a rename, a deletion, an empty diff.
#
# THE FIXTURE IS A MINIATURE REPO and every case runs this script AS A
# SUBPROCESS, the way both halves invoke it. `--files` cases go through stdin;
# the `--base` cases run against a real git repo built in the fixture, because
# the rename and empty-diff shapes are properties of how the file list is
# OBTAINED and are invisible to a test that hands `classify` a list directly.
#
# The fixture ships a STUB `cargo` on PATH. The hosted job this runs in
# may run without a toolchain, so a
# self-test shelling out to the real cargo would be testing the runner image
# and would report TIER=all — the safe answer — for the wrong reason on every
# closure case. The stub also lets the closure cases state a dependency graph
# small enough to read.
_FIXTURE_PKGS = {
    # `stl` reaches `topo` by a DEV-dependency: `cargo test -p stl` builds it,
    # so the closure must propagate along that edge exactly like a normal one.
    "geom-core": [],
    "topo": [("geom-core", "normal")],
    "stl": [("topo", "dev")],
    # `verbs` DEPENDS ON NOTHING AND NOTHING DEPENDS ON IT, so it is in no
    # dependent closure this fixture can draw and it moves none of the
    # expectations below. Its only route into a run is the READ EDGE
    # `_plant_reach` gives it — which is what makes it able to tell a read edge
    # from the closure, and to tell a SEED from a closure member.
    "verbs": [],
    # `geom` IS HERE FOR ITS NAME. It is a string PREFIX of `geom-core`, which
    # is the shape this workspace actually has twice (`geom`/`geom-core`,
    # `step-export`/`step-import`), and it reads `geom-core`'s source. A
    # within-own-crate test written as a string prefix rather than over path
    # COMPONENTS drops that read silently, and every other case here stays
    # green. Same graph position as `verbs`: no deps, no dependents.
    "geom": [],
}


# A SECOND, SMALLER FIXTURE, for the seed-vs-closure axis only.
#
# It is separate from `_FIXTURE_PKGS` on purpose: adding `pncad` and `viewer`
# to that graph would move the expected closures of half the cases above, so
# the battery would be re-stating the fixture rather than the rule. Here the
# shape is the minimum that can tell the two questions apart —
#
#   viewer -> pncad -> topo      (and viewer -> bvh)
#
# so a `topo` change puts `pncad` and `viewer` in the CLOSURE while seeding
# neither, which is precisely the case a closure-keyed test would get wrong.
_VIEWER_FIXTURE_PKGS = {
    "topo": [],
    "bvh": [],
    "pncad": [("topo", "normal")],
    "viewer": [("pncad", "normal"), ("bvh", "normal")],
}


# THE PYTHON SUITE'S FIXTURE, the wheel's graph in miniature:
#
#   pncad-py -> pncad -> editor-core -> {topo, bvh}
#   pncad-py -(dev)-> test-utils
#   viewer   -> pncad                      (over the wheel, not under it)
#
# `bvh` is in it BY THE REAL CHAIN it travels here: `editor-core` re-exports
# `bvh::Ray`, `pncad::select` re-exports that, and the bindings wrap it as a
# `#[pyclass]`. `viewer` and `test-utils` are the two members that must not
# buy the suite, and they fail it for different reasons — one is not under the
# wheel at all, the other reaches it only along a dev edge no wheel build
# follows — so a rule that got either reason wrong would still be caught.
_PY_FIXTURE_PKGS = {
    "topo": [],
    "bvh": [],
    "test-utils": [],
    "editor-core": [("topo", "normal"), ("bvh", "normal")],
    "pncad": [("editor-core", "normal")],
    "pncad-py": [("pncad", "normal"), ("test-utils", "dev")],
    "viewer": [("pncad", "normal")],
}

def _plant_seed_axis_fixture(
    t: str,
    pkgs: dict[str, list] = _VIEWER_FIXTURE_PKGS,
    tree_reaching: str = "viewer",
) -> str:
    """A minimal workspace exercising a SEED-keyed axis — `RUN_VIEWER_TOOLKIT`
    by default, `RUN_PNCAD_PY` with `_PY_FIXTURE_PKGS`.

    ONE PLANTER, TWO GRAPHS, and they stay separate graphs deliberately: the
    viewer cases assert an exact PKGS closure, so growing one fixture to serve
    both axes would make every one of those expectations a statement about the
    other axis's dependency edges.
    """
    for pkg in pkgs:
        os.makedirs(os.path.join(t, "crates", pkg, "src"), exist_ok=True)
        open(os.path.join(t, "crates", pkg, "Cargo.toml"), "w").close()
        open(os.path.join(t, "crates", pkg, "src", "lib.rs"), "w").close()
    # EVERY FIXTURE NEEDS ONE, because `classify` bails when the reach finds no
    # tree-wide guard at all — a tree that has none is a scanner that has
    # stopped reading. It goes in the SINK crate of each graph here, the one
    # already in every closure these cases assert, so this battery keeps
    # testing the axis it is about rather than restating the reach.
    os.makedirs(os.path.join(t, "crates", tree_reaching, "tests"), exist_ok=True)
    with open(
        os.path.join(t, "crates", tree_reaching, "tests", "tree_census.rs"), "w"
    ) as fh:
        fh.write(
            "#[test]\n"
            "fn every_crate_is_walked() {\n"
            '    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");\n'
            "    let _ = root;\n"
            "}\n"
        )
    os.makedirs(os.path.join(t, "scripts"), exist_ok=True)
    os.makedirs(os.path.join(t, "bin"), exist_ok=True)
    _copy_scripts(t)
    meta = {
        "packages": [
            {
                "name": pkg,
                "manifest_path": os.path.join(t, "crates", pkg, "Cargo.toml"),
                "dependencies": [{"name": d, "kind": k} for d, k in deps],
            }
            for pkg, deps in pkgs.items()
        ]
    }
    stub = os.path.join(t, "bin", "cargo")
    with open(stub, "w") as fh:
        fh.write("#!/bin/sh\n")
        fh.write('[ "$1" = metadata ] || { echo "stub cargo: $*" >&2; exit 1; }\n')
        fh.write("cat <<'JSON'\n" + json.dumps(meta) + "\nJSON\n")
    os.chmod(stub, 0o700)
    return t


# THE READ REACH'S FIXTURE FILES, planted into `_plant_fixture`'s miniature
# workspace. They are the shapes this tree actually spells, one arm each, and
# the pinning one is deliberately in the LEAF: `geom-core` here sits below
# `topo` and `stl` exactly as `test-utils` sits below everything, so a case
# that seeds `stl` and expects `geom-core` in its scope is the real defect in
# miniature. Remove the reach from `classify` and that case is the one that
# reds.
def _plant_reach(t: str) -> None:
    def write(rel: str, body: str) -> None:
        path = os.path.join(t, *rel.split("/"))
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as fh:
            fh.write(body)

    # THE TREE-WIDE GUARD, through the shared `crate_dir` wrapper and the
    # `../..` ascent — the spelling four of this repo's six real ones use.
    write(
        "crates/geom-core/tests/tree_census.rs",
        'fn repo_root() -> PathBuf {\n'
        '    test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR")).join("../..")\n'
        "}\n"
        "#[test]\n"
        "fn every_crate_is_walked() {\n"
        "    let root = repo_root();\n"
        '    for f in rust_sources(&root.join("crates")) { let _ = f; }\n'
        "}\n",
    )
    # A READ EDGE, in the crate that has no other way in. `verbs` reads `stl`'s
    # source and neither depends on it nor is depended on by anything, so this
    # edge is the ONLY thing that can put `verbs` in a scope — and it must fire
    # on `stl` being a SEED, not on `stl` being in the closure.
    write(
        "crates/verbs/tests/reads_stl.rs",
        "#[test]\n"
        "fn the_writer_spells_it_once() {\n"
        '    let lib = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../stl/src/lib.rs");\n'
        "    let _ = std::fs::read_to_string(lib);\n"
        "}\n",
    )
    # THE PREFIX PAIR. `geom` reads `geom-core`'s source, and `crates/geom` is
    # a string prefix of `crates/geom-core/src/lib.rs`.
    write(
        "crates/geom/tests/reads_geom_core.rs",
        "#[test]\n"
        "fn the_kernel_lib_still_re_exports_it() {\n"
        '    let lib = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../geom-core/src/lib.rs");\n'
        "    let _ = std::fs::read_to_string(lib);\n"
        "}\n",
    )
    # A PAGE A SUITE READS. Same shape as `flagged_census.rs` reading
    # `docs/predicate-dimension-audit.md`: the page leaves the docs tier.
    write("docs/AUDIT.md", "- **F1** a row\n")
    write(
        "crates/stl/tests/reads_page.rs",
        "#[test]\n"
        "fn every_site_cites_a_row() {\n"
        '    let page = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR"))\n'
        '        .join("../../docs/AUDIT.md");\n'
        "    let _ = std::fs::read_to_string(page);\n"
        "}\n",
    )
    # THE NEGATIVES, one per way a path expression stays put. Without these the
    # reach could widen to "any file naming a path" and every case above would
    # still pass, which is the shape that turns a scoped run into TIER=all.
    write(
        "crates/topo/tests/fixture_path.rs",
        "#[test]\n"
        "fn a_golden_is_read_from_this_crate() {\n"
        '    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");\n'
        "    let _ = dir;\n"
        "}\n",
    )
    write(
        "crates/topo/tests/scratch_path.rs",
        "#[test]\n"
        "fn a_scratch_file_is_written_under_target() {\n"
        '    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/scratch");\n'
        "    let _ = dir;\n"
        "}\n",
    )
    # THE BINDING SHAPE, and it is the one a statement-local reader gets wrong:
    # the anchor is bound in one statement and the ascent happens in the next.
    # `crates/mesh/tests/profile_overrides.rs` is spelled exactly like this, and
    # what it reaches is the workspace manifest — a root FILE, which is
    # unscopable already and is not the tree.
    write(
        "crates/topo/tests/manifest_probe.rs",
        "#[test]\n"
        "fn the_dev_profile_still_optimises() {\n"
        '    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));\n'
        '    let root = manifest_dir.join("..").join("..").join("Cargo.toml");\n'
        "    let _ = std::fs::read_to_string(root);\n"
        "}\n",
    )


# The render-only derivation's fixture. Every unit is named unlike the real
# ones, so the derivation is what classifies them and no name can.
_FIXTURE_WORKFLOWS = {
    ".github/workflows/ci.yml": "steps:\n  - uses: ./.github/actions/setup-tool\n",
    ".github/workflows/nightly.yml": (
        "jobs:\n  render:\n    uses: ./.github/workflows/render.yml\n"
        "  probe:\n    steps:\n      - uses: ./.github/actions/shared-step\n"
    ),
    ".github/workflows/render.yml": (
        "steps:\n  - uses: ./.github/actions/redo-lane\n"
        "  - uses: ./.github/actions/setup-tool\n"
        "  - uses: ./.github/actions/shared-step\n"
        "  - uses: ./.github/actions/script-read\n"
    ),
    # Self-references, as the real lane's `lib.sh` makes: not a referrer.
    ".github/actions/redo-lane/action.yml": (
        "runs:\n  steps:\n    - uses: ./.github/actions/nested-step\n"
        "    - run: source .github/actions/redo-lane/lib.sh\n"
    ),
    ".github/actions/redo-lane/lib.sh": "# sourced from .github/actions/redo-lane/action.yml\n",
    ".github/actions/nested-step/action.yml": "runs: {}\n",
    ".github/actions/setup-tool/action.yml": "runs: {}\n",
    ".github/actions/shared-step/action.yml": "runs: {}\n",
    ".github/actions/script-read/action.yml": "runs: {}\n",
    ".github/actions/orphan/action.yml": "runs: {}\n",
    "scripts/reads-action.sh": "cat .github/actions/script-read/action.yml\n",
}


def _plant_workflows(t: str) -> None:
    for rel, text in _FIXTURE_WORKFLOWS.items():
        os.makedirs(os.path.dirname(os.path.join(t, rel)), exist_ok=True)
        with open(os.path.join(t, rel), "w") as fh:
            fh.write(text)


def _copy_scripts(t: str) -> None:
    """This script and the slow-set parser it imports, into a fixture."""
    import shutil

    here = os.path.dirname(os.path.abspath(__file__))
    for name in ("ci-filter.py", "slow_set.py"):
        shutil.copy(os.path.join(here, name), os.path.join(t, "scripts", name))


# One script per guard in `_script_reader_members`, each also run by ci.yml's
# lint job so that its guard is the only thing holding it at TIER=all, plus
# `pinned-sweep.py`, which every guard must let narrow: a member's python opens
# it, the lint job runs it, and the rest of its mentions are prose.
_FIXTURE_SCRIPT_READERS = {
    "crates/stl/tests/test_rung.py": 'SWEEP = ROOT / "scripts" / "pinned-sweep.py"\n',
    "crates/geom/src/rung_prose.rs": (
        "/// `scripts/pinned-sweep.py` names this, in prose.\n// pinned-sweep.py, in a comment\npub fn f() {}\n"
    ),
    # The mention starts a line inside a string, where a comment would.
    "crates/geom/src/rung_code.rs": 'pub const S: &str = "\n// scripts/rung-code.py\n";\n',
    "crates/geom/src/rung_doctest.rs": (
        "/// ```\n/// let s = include_str!(\"../../../scripts/rung-doctest.py\");\n/// ```\npub fn g() {}\n"
    ),
    "crates/geom/src/rung_block.rs": (
        "/**\n * ```\n * let s = include_str!(\"../../../scripts/rung-block.py\");\n * ```\n */\npub fn h() {}\n"
    ),
    # rustdoc compiles an indented block exactly as a fenced one.
    "crates/geom/src/rung_indent.rs": (
        "/// Example:\n///\n///     let s = include_str!(\"../../../scripts/rung-indent.py\");\npub fn i() {}\n"
    ),
    # A consumed page (`guide.rs` compiles it): a hidden `# ` doctest line in
    # a fence, an indented block, and a heading and a sentence that are prose.
    "docs/GUIDE.md": (
        "\n# pinned-sweep.py, a heading\n\npinned-sweep.py, a sentence.\n\n"
        "```rust\n# let s = include_str!(\"../scripts/rung-hidden.py\");\n```\n\n"
        "    let s = include_str!(\"../scripts/rung-mdindent.py\");\n"
    ),
    # Data, where `#` is not a comment.
    "crates/geom/tests/rung.txt": "# rung-data.py\n",
    "crates/ghost/tests/test_rung.py": 'SWEEP = ROOT / "scripts" / "rung-ghost.py"\n',
    "crates/verbs/tests/test_rung.py": 'SWEEP = ROOT / "scripts" / "rung-pyjob.py"\n',
    ".github/workflows/ci.yml": (
        "jobs:\n  filter:\n    steps:\n      - run: |\n          flag python \"seeded stl\"\n"
        "  lint:\n    steps:\n"
        "      - run: python3 scripts/pinned-sweep.py --check\n"
        "      - run: python3 scripts/slow_set.py --selftest\n"
        "      - run: for s in rung-code rung-doctest rung-indent rung-block rung-hidden rung-mdindent rung-data rung-ghost rung-pyjob rung-wf rung-offgate; do python3 scripts/$s.py; done\n"
        "  test:\n    steps:\n      # pinned-sweep.py, in a comment\n      - run: python3 scripts/rung-wf.py\n"
    ),
    ".github/workflows/nightly.yml": "      - run: python3 scripts/rung-offgate.py\n",
}


def _plant_script_readers(t: str) -> None:
    for name in ("pinned-sweep", "rung-code", "rung-doctest", "rung-indent", "rung-block",
                 "rung-hidden", "rung-mdindent", "rung-data", "rung-ghost", "rung-pyjob",
                 "rung-wf", "rung-orphan", "rung-offgate"):
        open(os.path.join(t, "scripts", f"{name}.py"), "w").close()
    for rel, text in _FIXTURE_SCRIPT_READERS.items():
        os.makedirs(os.path.dirname(os.path.join(t, rel)), exist_ok=True)
        with open(os.path.join(t, rel), "a") as fh:
            fh.write(text)


def _plant_fixture(t: str) -> str:
    for pkg in _FIXTURE_PKGS:
        os.makedirs(os.path.join(t, "crates", pkg, "src"), exist_ok=True)
        open(os.path.join(t, "crates", pkg, "Cargo.toml"), "w").close()
        open(os.path.join(t, "crates", pkg, "src", "lib.rs"), "w").close()
    # Four consumed pages and one that is only prose. The docs tier must
    # separate them, and the four are spelled deliberately unlike each other:
    # every arm of the derivation is the only thing holding one of them out of
    # the docs tier, so narrowing any one arm drops a page and reds a case.
    #
    # SUBDIRECTORIES ARE THE LIVE SHAPE. Four of this repo's five real consumed
    # pages sit under `docs/guide/`, so the fixture puts consumed pages there
    # too: a battery that only ever planted them at `docs/` top level would
    # pass with `docs/guide/` treated as a documentation prefix.
    os.makedirs(os.path.join(t, "docs", "guide"), exist_ok=True)
    for page in ("GUIDE.md", "TOURPAGE.md", "PROSE.md"):
        with open(os.path.join(t, "docs", page), "w") as fh:
            fh.write("prose\n")
    for page in ("PYPAGE.md", "ASSET.md"):
        with open(os.path.join(t, "docs", "guide", page), "w") as fh:
            fh.write("prose\n")
    # `include_str!` from a workspace member, and `include_bytes!` from the
    # same one: the regex spans the family, not one spelling of it.
    with open(os.path.join(t, "crates", "topo", "src", "guide.rs"), "w") as fh:
        fh.write('#![doc = include_str!("../../../docs/GUIDE.md")]\n')
        fh.write('const A: &[u8] = include_bytes!("../../../docs/guide/ASSET.md");\n')
    # An EXCLUDED workspace compiles one in too. `demos/tour` is a real crate
    # with real doctests; the docs tier does not stop at the workspace edge.
    os.makedirs(os.path.join(t, "demos", "tour", "src"), exist_ok=True)
    with open(os.path.join(t, "demos", "tour", "src", "lib.rs"), "w") as fh:
        fh.write('#![doc = include_str!("../../../docs/TOURPAGE.md")]\n')
    os.makedirs(os.path.join(t, "crates", "stl", "tests"), exist_ok=True)
    with open(os.path.join(t, "crates", "stl", "tests", "test_pages.py"), "w") as fh:
        fh.write('PAGE = ROOT / "docs" / "guide" / "PYPAGE.md"\n')
    _plant_reach(t)
    _plant_workflows(t)
    os.makedirs(os.path.join(t, "scripts"), exist_ok=True)
    os.makedirs(os.path.join(t, "bin"), exist_ok=True)
    _copy_scripts(t)
    _plant_script_readers(t)
    meta = {
        "packages": [
            {
                "name": pkg,
                "manifest_path": os.path.join(t, "crates", pkg, "Cargo.toml"),
                "dependencies": [{"name": d, "kind": k} for d, k in deps],
            }
            for pkg, deps in _FIXTURE_PKGS.items()
        ]
    }
    stub = os.path.join(t, "bin", "cargo")
    with open(stub, "w") as fh:
        fh.write("#!/bin/sh\n")
        fh.write('[ "$1" = metadata ] || { echo "stub cargo: $*" >&2; exit 1; }\n')
        fh.write("cat <<'JSON'\n" + json.dumps(meta) + "\nJSON\n")
    # Owner-only. The stub is executed by this process out of a tempdir it
    # owns; nothing else needs to read it, let alone run it.
    os.chmod(stub, 0o700)
    return t


def _selftest_run(t: str, argv: list[str], stdin: str = "", allow_fail: bool = False):
    """One invocation of this script as a SUBPROCESS, both streams kept.

    Separate from `_selftest_invoke` because stdout and stderr carry
    different contracts here — stdout is the machine-readable KEY=value
    stream, stderr is what a human reads — and the advisory battery is the one
    case that has to look at the second.

    `allow_fail` returns the completed process instead of raising, for the one
    kind of case that is ABOUT a refusal: a retired option, whose whole point
    is that it exits non-zero rather than being ignored.
    """
    env = dict(os.environ)
    env["PATH"] = os.path.join(t, "bin") + os.pathsep + env.get("PATH", "")
    r = subprocess.run(
        [sys.executable, os.path.join(t, "scripts", "ci-filter.py"), *argv],
        input=stdin, capture_output=True, text=True, env=env, cwd=t,
    )
    if r.returncode != 0 and not allow_fail:
        raise SystemExit(f"SELFTEST FAILED: {argv} exited {r.returncode}\n{r.stdout}{r.stderr}")
    return r


def _selftest_invoke(t: str, argv: list[str], stdin: str = "") -> dict[str, str]:
    r = _selftest_run(t, argv, stdin)
    out: dict[str, str] = {}
    for line in r.stdout.splitlines():
        k, _, v = line.partition("=")
        out[k] = v
    for key in ("TIER", "PKGS", "RUN_BUILD", "RUN_K_LINT", "RUN_INTERVAL_ORACLE"):
        if key not in out:
            raise SystemExit(f"SELFTEST FAILED: {argv} printed no {key} line\n{r.stdout}{r.stderr}")
    return out


def _selftest_invoke_must_fail(t: str, argv: list[str], stdin: str = "") -> str:
    """The other half of `_selftest_invoke`: an invocation that must NOT be
    served. Returns stderr, so the caller can require the message to name the
    thing that was wrong — a nonzero exit that says nothing is a worse gate
    than the one that fails open, because it fails in front of someone who now
    has to guess what to type instead."""
    env = dict(os.environ)
    env["PATH"] = os.path.join(t, "bin") + os.pathsep + env.get("PATH", "")
    r = subprocess.run(
        [sys.executable, os.path.join(t, "scripts", "ci-filter.py"), *argv],
        input=stdin, capture_output=True, text=True, env=env, cwd=t,
    )
    if r.returncode == 0:
        raise SystemExit(
            f"SELFTEST FAILED: {argv} was served (exit 0) — a configuration request "
            f"that names no real point must red the step, not fall back to the draw\n{r.stdout}"
        )
    return r.stderr


def _expect(what: str, got: dict[str, str], want: dict[str, str]) -> None:
    bad = {k: (v, got.get(k)) for k, v in want.items() if got.get(k) != v}
    if bad:
        detail = "; ".join(f"{k}: want {w!r}, got {g!r}" for k, (w, g) in sorted(bad.items()))
        raise SystemExit(f"SELFTEST FAILED: {what} — {detail}\nfull output: {got}")


def _files_case(t: str, what: str, files: list[str], **want: str) -> None:
    _expect(what, _selftest_invoke(t, ["--files", "-"], "\n".join(files) + "\n"), want)


def _git(t: str, *args: str) -> None:
    env = dict(os.environ, GIT_AUTHOR_NAME="s", GIT_AUTHOR_EMAIL="s@e",
               GIT_COMMITTER_NAME="s", GIT_COMMITTER_EMAIL="s@e")
    subprocess.run(["git", "-C", t, *args], check=True, capture_output=True, env=env)


def selftest() -> None:
    import tempfile

    with tempfile.TemporaryDirectory() as t:
        _plant_fixture(t)

        # --- the docs branch, the direction it is ALLOWED to take.
        for what, files in (
            ("a design doc", ["docs/DESIGN.md"]),
            ("prose anywhere", ["README.md", "crates/topo/src/NOTES.md"]),
            ("the memories tree", ["memories/MEMORY.md", "memories/evan-profile.md"]),
            ("the local half", ["local-scripts/test-fast.sh"]),
            ("agent session config", [".claude/settings.json"]),
            # The other side of the two rows below: a page NOTHING consumes
            # stays in the docs tier. Widening `_is_docs`'s exception to all
            # of `docs/` would pass those and fail this.
            ("a page nothing consumes", ["docs/PROSE.md"]),
            ("an empty directory's placeholder", ["docs/log/rows/.gitkeep"]),
        ):
            _files_case(t, f"{what} must classify docs", files,
                        TIER="docs", PKGS="", RUN_BUILD="false", RUN_K_LINT="false",
                        RUN_INTERVAL_ORACLE="false")

        # --- THE FAIL-OPEN FAMILY. Each of these is a change set that BUILDS,
        # and a docs verdict on any of them skips every gate in the pipeline.
        for what, files, tier in (
            # One kernel source file in a change set of prose. `all()` is the
            # whole guard against this, and `all()` over a list nobody tests
            # is a claim.
            ("a .rs beside a .md", ["docs/DESIGN.md", "crates/topo/src/lib.rs"], "closure"),
            # NOT WORKSPACE-LEVEL, so these two are not in that allowlist —
            # they sit inside a member and must SCOPE. They are here because
            # the docs tier is about what a build reads, not about what a human
            # reads, and both of these are read by a build: this repo carries
            # `crates/topo/proptest-regressions/*.txt` (the seeds a proptest
            # replays) and `.step`/`.expect` pairs under `tests/fixtures/` (the
            # goldens a comparison asserts against). Treating either as prose
            # skips the suite whose input just changed.
            ("a proptest regression seed", ["crates/topo/proptest-regressions/seq.txt"], "closure"),
            ("a golden test fixture", ["crates/topo/tests/fixtures/cube.step"], "closure"),
            # `docs/` is not a docs PREFIX here and must not become one: the
            # k-lint job's committed input lives under it.
            # One character off a docs prefix. `startswith("local-scripts/")`
            # keeps the slash for exactly this reason.
            ("a near-miss on the local-scripts prefix", ["local-scriptsy/tool.rs"], "all"),
            ("a near-miss on the .claude prefix", [".claude-old/hook.sh"], "all"),
            # The self-referential case: a diff that edits THIS FILE. If it
            # ever classified docs, the run that could have caught the edit is
            # the run the edit skips.
            ("an edit to the filter itself", ["scripts/ci-filter.py"], "all"),
            ("the hosted half", [".github/workflows/ci.yml"], "all"),
            ("the lockfile", ["Cargo.lock"], "all"),
            # A member manifest: feature unification has no per-crate scoping.
            ("a member manifest", ["crates/topo/Cargo.toml"], "all"),
            ("an unrecognised crate directory", ["crates/brand-new/src/lib.rs"], "all"),
            ("an unrecognised top-level file", ["deny.toml"], "all"),
            ("an unrecognised file under docs/", ["docs/new-data/rows.csv"], "all"),
            ("a benchmark source", ["benches/benches/kernel.rs"], "all"),
            # THE REST OF THE ALLOWLIST COMMENT IN `classify`, one case each.
            # That comment enumerates what is workspace-level and therefore
            # unscopable; an entry named there with no case here is a rule
            # stated and not held, and widening `_is_docs` over it stays green.
            ("the workspace manifest", ["Cargo.toml"], "all"),
            ("the toolchain pin", ["rust-toolchain.toml"], "all"),
            ("cargo configuration", [".cargo/config.toml"], "all"),
            # `k-lint` is the only job that compiles these two, so a docs
            # verdict on either skips the only build that would have seen it.
            ("the excluded interval workspace", ["interval-transcendentals/src/lib.rs"], "all"),
            # A SCRIPT'S READERS (`_plant_script_readers`): each row is the
            # one reader its guard in `_script_reader_members` sees.
            ("a script a member's Rust code names", ["scripts/rung-code.py", "crates/topo/src/lib.rs"], "all"),
            ("a script a /// doctest names", ["scripts/rung-doctest.py", "crates/topo/src/lib.rs"], "all"),
            ("a script an indented /// doctest names", ["scripts/rung-indent.py", "crates/topo/src/lib.rs"], "all"),
            ("a script a hidden # line in a consumed page's fence names",
             ["scripts/rung-hidden.py", "crates/topo/src/lib.rs"], "all"),
            ("a script a consumed page's indented block names",
             ["scripts/rung-mdindent.py", "crates/topo/src/lib.rs"], "all"),
            ("a script a #-led data line names", ["scripts/rung-data.py", "crates/topo/src/lib.rs"], "all"),
            ("a script a /** */ doctest names", ["scripts/rung-block.py", "crates/topo/src/lib.rs"], "all"),
            ("a script a non-member's python opens", ["scripts/rung-ghost.py", "crates/topo/src/lib.rs"], "all"),
            ("a script python opens from a member the python job does not run",
             ["scripts/rung-pyjob.py", "crates/topo/src/lib.rs"], "all"),
            ("a script a non-lint job runs", ["scripts/rung-wf.py", "crates/topo/src/lib.rs"], "all"),
            ("a script nothing visibly reads", ["scripts/rung-orphan.py", "crates/topo/src/lib.rs"], "all"),
            ("a script the filter imports", ["scripts/slow_set.py", "crates/topo/src/lib.rs"], "all"),
            # A .md rustdoc COMPILES IN: every Rust block in it is a doctest,
            # so an edit to it can turn a build red. This is the live shape —
            # `crates/pncad/src/guide.rs` does exactly this to `docs/GUIDE.md`
            # and four pages under `docs/guide/`.
            ("a page compiled into rustdoc", ["docs/GUIDE.md"], "closure"),
            # The same fact through the other two arms of the same derivation.
            # Without these, `_INCLUDE_RE` could narrow to `include_str!` alone
            # and `_RUST_TREES` could shrink to `("crates",)` with every case
            # green — two claims in the header that nothing checked.
            ("a page embedded as bytes", ["docs/guide/ASSET.md"], "closure"),
            ("a page compiled into an excluded workspace", ["docs/TOURPAGE.md"], "all"),
            # And the other consumer: a page a python suite executes, IN A
            # SUBDIRECTORY, which is where the real ones live.
            ("a page a python suite reads", ["docs/guide/PYPAGE.md"], "closure"),
        ):
            _files_case(t, f"{what} must NOT classify docs", files,
                        TIER=tier, RUN_BUILD="true", RUN_K_LINT="true")

        # --- A CONSUMED PAGE SEEDS THE MEMBERS THAT READ IT, derived from the
        # same three halves that take it out of the docs tier. `docs/AUDIT.md`
        # is `docs/predicate-dimension-audit.md`'s shape: one suite opens it.
        # A reader outside every member (`docs/TOURPAGE.md`, above) keeps the
        # page unscopable.
        for what, files, seeds, pkgs in (
            ("a page one suite reads", ["docs/AUDIT.md"], "stl", "stl"),
            ("a page compiled into a member", ["docs/GUIDE.md"], "topo", "stl,topo"),
            ("a page a member's python test reads", ["docs/guide/PYPAGE.md"], "stl", "stl"),
            ("a read page beside a crate source", ["docs/AUDIT.md", "crates/geom-core/src/lib.rs"],
             "geom-core,stl", "geom-core,stl,topo"),
        ):
            _files_case(t, f"{what} seeds {seeds}", files, TIER="closure", SEEDS=seeds, PKGS=pkgs)
        _files_case(t, "a page read outside the members beside a crate source must classify all",
                    ["docs/TOURPAGE.md", "crates/stl/src/lib.rs"], TIER="all")
        # A SCRIPT seeds the members whose suites read it, the same way: the
        # one row every guard in `_script_reader_members` must let through.
        _files_case(t, "a script one member's python opens, beside a crate source, seeds it",
                    ["scripts/pinned-sweep.py", "crates/geom-core/src/lib.rs"],
                    TIER="closure", SEEDS="geom-core,stl", PKGS="geom-core,stl,topo")

        # --- ALL_REASON says which of the three ways the tier became `all`.
        for what, argv, stdin, says in (
            ("a workspace-level change", ["--files", "-"], "Cargo.toml\n", "a workspace-level change ("),
            ("a requested whole run", ["--force-all"], "", "a requested whole run"),
            ("an empty diff", ["--files", "-"], "", "no readable diff"),
            ("a closure", ["--files", "-"], "crates/stl/src/lib.rs\n", ""),
        ):
            got = _selftest_invoke(t, argv, stdin).get("ALL_REASON")
            if not ((got or "").startswith(says) if says else got == ""):
                raise SystemExit(f"SELFTEST FAILED: ALL_REASON on {what}: want {says!r}…, got {got!r}")

        # --- AUX paths build no workspace crate; their own jobs key on the diff.
        for what, files in (
            ("a non-.md file under docs/", ["docs/k-report-data/margins.json"]),
            ("a gate script", ["scripts/gates/lib.sh"]),
            ("the excluded demos workspace", ["demos/tour/src/main.rs"]),
            ("the excluded tools workspace", ["tools/k-lint/src/main.rs"]),
            ("a font reader's source", ["font-readers/harfrust-0.16.2/src/read.rs"]),
            ("a committed probe", ["analysis/oneround/probe.rs", "review-probes/x/m.py", "review/r1/run.txt"]),
            ("a committed picture", ["docs/gui-shots/2026-12-13/a.png", "docs/renders/band/b.png"]),
            ("the benchmark lockfile", ["benches/Cargo.lock"]),
            ("a script the lint job and an off-gate workflow run", ["scripts/rung-offgate.py"]),
        ):
            _files_case(t, f"{what} must classify aux", files,
                        TIER="aux", PKGS="", RUN_BUILD="false")
        _files_case(t, "an aux path beside a crate source scopes to the crate",
                    ["demos/tour/src/main.rs", "crates/stl/src/lib.rs"],
                    TIER="closure", PKGS="stl")

        # --- RENDER-ONLY WORKFLOW FILES are aux; anything the gate can reach
        # is not. The fixture is `_FIXTURE_WORKFLOWS`.
        for what, files, tier in (
            ("the render workflow alone", [".github/workflows/render.yml"], "aux"),
            ("a render-only action", [".github/actions/redo-lane/lib.sh",
                                      ".github/actions/redo-lane/action.yml"], "aux"),
            ("an action only a render-only action uses",
             [".github/actions/nested-step/action.yml"], "aux"),
            ("the render workflow beside the gate workflow",
             [".github/workflows/render.yml", ".github/workflows/ci.yml"], "all"),
            ("an action the gate workflow uses", [".github/actions/setup-tool/action.yml"], "all"),
            ("an action the nightly uses too", [".github/actions/shared-step/action.yml"], "all"),
            ("an action a script reads", [".github/actions/script-read/action.yml"], "all"),
            ("an action nothing uses", [".github/actions/orphan/action.yml"], "all"),
            ("a workflow no gate job runs", [".github/workflows/nightly.yml"], "aux"),
            ("a workflow no gate job runs beside the gate workflow",
             [".github/workflows/nightly.yml", ".github/workflows/ci.yml"], "all"),
            ("an unrecognised file under .github", [".github/CODEOWNERS"], "all"),
        ):
            _files_case(t, f"{what} must classify {tier}", files,
                        TIER=tier, RUN_BUILD="false" if tier == "aux" else "true")
        _files_case(t, "the render workflow beside a crate source scopes to the crate",
                    [".github/workflows/render.yml", "crates/stl/src/lib.rs"],
                    TIER="closure", PKGS="stl")
        # The gate reaching the render workflow makes none of it render-only.
        gate = os.path.join(t, GATE_WORKFLOW)
        with open(gate, "a") as fh:
            fh.write("  - uses: ./.github/workflows/render.yml\n")
        for what, files in (
            ("the render workflow, once the gate calls it", [".github/workflows/render.yml"]),
            ("a render-only action, once the gate calls its workflow",
             [".github/actions/redo-lane/action.yml"]),
        ):
            _files_case(t, f"{what} must classify all", files, TIER="all")
        with open(gate, "w") as fh:
            fh.write(_FIXTURE_WORKFLOWS[GATE_WORKFLOW])

        # --- SEEDS ON THE `all` TIER name the members whose own files moved,
        # as they do on `closure`; the seed-keyed rows (the slow set, the
        # python suite, the extra eps rows) read it. The workspace-level path
        # comes FIRST in two rows below: `classify` bails at it, so seeds
        # collected by that loop would stop there.
        for what, files, seeds in (
            ("a crate beside the slow-set list", [".config/nextest.toml", "crates/topo/src/lib.rs"],
             "topo"),
            ("two crates beside the lockfile",
             ["Cargo.lock", "crates/topo/src/lib.rs", "crates/stl/src/lib.rs"], "stl,topo"),
            ("a member manifest, its member's own file", ["crates/topo/Cargo.toml"], "topo"),
            ("a workspace-level file alone", ["Cargo.toml"], ""),
            ("member prose beside a workspace-level file",
             ["crates/topo/src/NOTES.md", "Cargo.toml"], ""),
        ):
            _files_case(t, f"{what}: SEEDS={seeds or '(empty)'} on the all tier", files,
                        TIER="all", SEEDS=seeds)

        # --- an empty change set is UNRESOLVED, never "nothing changed".
        _expect("an empty change set must run everything",
                _selftest_invoke(t, ["--files", "-"], ""),
                {"TIER": "all", "RUN_BUILD": "true", "RUN_INTERVAL_ORACLE": "true"})

        # --- the dependent closure, including the dev-dependency edge. There
        # is no read reach: a tree-wide guard runs when its own crate is in
        # the closure (and nightly), so `REACHED` is always empty.
        _files_case(t, "a leaf crate seeds its dependents", ["crates/geom-core/src/lib.rs"],
                    TIER="closure", PKGS="geom-core,stl,topo", REACHED="",
                    RUN_STL="true",
                    CARGO_SCOPE="-p geom-core -p stl -p topo")
        _files_case(t, "a dependent crate does not seed its dependencies",
                    ["crates/stl/src/lib.rs"], TIER="closure",
                    PKGS="stl", RUN_STL="true", REACHED="",
                    RUN_TOPO_RELEASE="false")
        _selftest_test_shards(t)

        # --- the oracle signal, which is keyed on PATHS and not on the tier.
        _files_case(t, "certified sources re-certify",
                    ["interval-transcendentals/src/pad.rs"], RUN_INTERVAL_ORACLE="true")
        _files_case(t, "the backend lockfile re-certifies",
                    ["interval-transcendentals/Cargo.lock"], RUN_INTERVAL_ORACLE="true")
        _files_case(t, "the derivation prose does not re-certify",
                    ["interval-transcendentals/docs/pads.md"], RUN_INTERVAL_ORACLE="false")
        _files_case(t, "a kernel change does not re-certify",
                    ["crates/topo/src/lib.rs"], RUN_INTERVAL_ORACLE="false")

        # --- THE `--base` CASES. Everything above hands the script a file
        # list; these make it derive one, which is where the rename shape
        # lives.
        _git(t, "init", "-q", ".")
        _git(t, "add", "-A")
        _git(t, "commit", "-qm", "base")

        os.makedirs(os.path.join(t, "docs"), exist_ok=True)
        with open(os.path.join(t, "docs", "PLAN.md"), "w") as fh:
            fh.write("prose\n")
        _git(t, "add", "-A")
        _git(t, "commit", "-qm", "prose")
        _expect("a real docs-only commit classifies docs",
                _selftest_invoke(t, ["--base", "HEAD~1"]), {"TIER": "docs"})

        # THE RENAME. `git diff --name-only` reports a rename as its
        # DESTINATION only, so a crate source moved to a .md arrives as one
        # docs path and the deletion is invisible — TIER=docs over a change
        # that empties a crate. `--no-renames` is what makes both sides
        # visible; delete that flag and this case goes red.
        _git(t, "mv", "crates/topo/src/lib.rs", "docs/moved.md")
        _git(t, "commit", "-qm", "rename out of a crate")
        _expect("a crate source renamed to a .md must not classify docs",
                _selftest_invoke(t, ["--base", "HEAD~1"]),
                {"TIER": "closure", "PKGS": "stl,topo",
                 "REACHED": "", "RUN_BUILD": "true"})

        _git(t, "rm", "-q", "crates/geom-core/src/lib.rs")
        _git(t, "commit", "-qm", "delete")
        _expect("a deleted crate source is still a crate change",
                _selftest_invoke(t, ["--base", "HEAD~1"]),
                {"TIER": "closure", "PKGS": "geom-core,stl,topo", "REACHED": ""})

        _expect("a base that does not resolve runs everything",
                _selftest_invoke(t, ["--base", "0000000000000000000000000000000000000000"]),
                {"TIER": "all", "RUN_BUILD": "true", "RUN_INTERVAL_ORACLE": "true"})
        _expect("a base equal to HEAD is an empty diff, not a docs change",
                _selftest_invoke(t, ["--base", "HEAD"]),
                {"TIER": "all", "RUN_BUILD": "true"})

        _selftest_slow_set_edits(t)
        _selftest_slow_parts(t)

    # --- THE VIEWER TOOLKIT AXIS, on its own fixture (`_VIEWER_FIXTURE_PKGS`).
    #
    # The rule under test is SEED keying, and the only way to see it is a case
    # where the seeds and the closure disagree. Both directions are here: a
    # crate that seeds the axis, and a crate that reaches it only through the
    # closure. Without the second case a closure-keyed implementation passes
    # this battery, which would make the ruling unenforced.
    with tempfile.TemporaryDirectory() as t:
        _plant_seed_axis_fixture(t)
        _files_case(t, "viewer's own sources buy the toolkit rows",
                    ["crates/viewer/src/app.rs"],
                    TIER="closure", SEEDS="viewer", RUN_VIEWER_TOOLKIT="true")
        _files_case(t, "the facade's own sources buy them",
                    ["crates/pncad/src/lib.rs"],
                    TIER="closure", SEEDS="pncad", RUN_VIEWER_TOOLKIT="true")
        _files_case(t, "bvh's own sources buy them (Camera speaks bvh::Aabb)",
                    ["crates/bvh/src/aabb.rs"],
                    TIER="closure", SEEDS="bvh", RUN_VIEWER_TOOLKIT="true")
        # THE CASE THAT MATTERS. `topo` is under `pncad`, so `pncad` and
        # `viewer` are both in the closure — and neither is a seed. A
        # closure-keyed axis would say true here and gate nothing, which is
        # the whole reason the ruling says "seeds".
        _files_case(t, "a kernel crate reaching viewer only through the closure does NOT",
                    ["crates/topo/src/lib.rs"],
                    TIER="closure", PKGS="pncad,topo,viewer", SEEDS="topo",
                    RUN_VIEWER_TOOLKIT="false")
        # Fails OPEN with the rest of the filter: an unscopable change that
        # touches no member has no seeds, and "no seeds" must not read as
        # "no toolkit".
        _files_case(t, "an unscopable change runs the toolkit rows",
                    ["Cargo.toml"], TIER="all", SEEDS="", RUN_VIEWER_TOOLKIT="true")
        _files_case(t, "a docs-only change runs nothing, toolkit included",
                    ["README.md"], TIER="docs", SEEDS="", RUN_VIEWER_TOOLKIT="false")
        # THE PYTHON AXIS'S FAILURE ARM, sited here because this workspace has
        # NO `pncad-py` in it — so `pncad_py_seeds` cannot say what a wheel
        # build compiles, and the arm that answers when it cannot is the one
        # with the most prose and the least exercise. A run that cannot scope
        # the axis must RUN the suite, not skip it: the alternative is a green
        # gate over a job nothing decided to skip. Asserting the OTHER key
        # here is what left this hole open before.
        _files_case(t, "a workspace the wheel's graph cannot be read from runs the suite",
                    ["crates/topo/src/lib.rs"],
                    TIER="closure", SEEDS="topo", RUN_PNCAD_PY="true")

    # --- THE PYTHON SUITE AXIS, on `_PY_FIXTURE_PKGS`. SEED-keyed against
    # what a BUILD OF THE WHEEL compiles, so the two directions this battery
    # has to walk are "under the wheel" and "not under it" — and the second
    # has two distinct shapes, a crate over the wheel and a crate reachable
    # only along a dev edge.
    with tempfile.TemporaryDirectory() as t:
        _plant_seed_axis_fixture(t, _PY_FIXTURE_PKGS, tree_reaching="guards")
        _files_case(t, "the binding crate's own sources buy the python suite",
                    ["crates/pncad-py/src/lib.rs"],
                    TIER="closure", SEEDS="pncad-py", RUN_PNCAD_PY="true")
        # THE SUITE'S OWN FILES. They are .py and .pyi under the member
        # directory, so they are neither docs nor Rust — and they seed the
        # member like any other source, which is the arm that keeps a
        # test-only edit from skipping the job that runs it.
        _files_case(t, "the suite's own .py files buy it",
                    ["crates/pncad-py/tests/test_guide.py"],
                    TIER="closure", SEEDS="pncad-py", RUN_PNCAD_PY="true")
        _files_case(t, "the facade's own sources buy it",
                    ["crates/pncad/src/lib.rs"],
                    TIER="closure", SEEDS="pncad", RUN_PNCAD_PY="true")
        _files_case(t, "the document model's own sources buy it",
                    ["crates/editor-core/src/doc.rs"],
                    TIER="closure", SEEDS="editor-core", RUN_PNCAD_PY="true")
        # A KERNEL CRATE THE WHEEL COMPILES. `topo` seeds nothing else the
        # suite names, and the wheel still compiles it, so a change to it can
        # move a number the .py assertions pin — the only job that runs them.
        _files_case(t, "a kernel crate two hops under the wheel buys it",
                    ["crates/topo/src/lib.rs"],
                    TIER="closure", SEEDS="topo", RUN_PNCAD_PY="true")
        # THE CASE THIS AXIS WAS GETTING WRONG. `bvh` reaches Python by the
        # chain it travels in the real tree — `editor-core` re-exports
        # `bvh::Ray`, `pncad::select` re-exports that, and the bindings wrap
        # it as a `#[pyclass]` that `tests/test_picking.py` drives — and no
        # line of the façade names `bvh`. A rule keyed on the façade's own
        # text calls this false; the graph does not.
        _files_case(t, "a crate reaching Python through a re-export chain buys it",
                    ["crates/bvh/src/lib.rs"],
                    TIER="closure", SEEDS="bvh", RUN_PNCAD_PY="true")
        # NOT A CLOSURE KEY IN DISGUISE, first shape: `viewer` is OVER the
        # wheel, not under it. Nothing a wheel build compiles moved.
        _files_case(t, "a crate above the wheel does NOT buy it",
                    ["crates/viewer/src/lib.rs"],
                    TIER="closure", PKGS="viewer", SEEDS="viewer",
                    RUN_PNCAD_PY="false")
        # NOT A CLOSURE KEY IN DISGUISE, second shape and the sharper one:
        # `test-utils` reaches `pncad-py` along a DEV edge, so `pncad-py` IS
        # in the dependent closure here — `cargo test -p pncad-py` rebuilds —
        # and `maturin build` compiles no test target, so the wheel does not.
        # A key that read the closure, or that followed dev edges downward,
        # says true here.
        _files_case(t, "a dev-only dependency of the binding crate does NOT buy it",
                    ["crates/test-utils/src/lib.rs"],
                    TIER="closure", PKGS="pncad-py,test-utils", SEEDS="test-utils",
                    RUN_PNCAD_PY="false")
        # Fails OPEN with the rest of the filter.
        _files_case(t, "an unscopable change runs the python suite",
                    ["Cargo.toml"], TIER="all", SEEDS="", RUN_PNCAD_PY="true")
        _files_case(t, "a docs-only change runs nothing, the python suite included",
                    ["README.md"], TIER="docs", SEEDS="", RUN_PNCAD_PY="false")

    with tempfile.TemporaryDirectory() as t:
        _plant_fixture(t)
        with open(os.path.join(t, "crates", "topo", "src", "gen.rs"), "w") as fh:
            fh.write('const X: &str = include_str!(concat!(env!("OUT_DIR"), "/x.md"));\n')
        _expect("an include! that cannot be read must not leave the docs tier open",
                _selftest_invoke(t, ["--files", "-"], "docs/PROSE.md\n"),
                {"TIER": "all", "RUN_BUILD": "true"})

    # An `include!(` spelled in a comment or inside a string literal is text,
    # not an include: it neither names a page nor poisons the derivation, so a
    # docs-only change stays docs.
    with tempfile.TemporaryDirectory() as t:
        _plant_fixture(t)
        with open(os.path.join(t, "crates", "topo", "src", "gen.rs"), "w") as fh:
            fh.write('// include!(concat!("x"))\n'
                     'fn f(s: &str) -> bool { s.contains("include!(") '
                     '|| s.contains("include_str!(\\"a\\")") }\n')
        _expect("an include! inside a comment or a string is no include",
                _selftest_invoke(t, ["--files", "-"], "docs/PROSE.md\n"),
                {"TIER": "docs"})

    # --- THE DERIVATION ITSELF FAILING TO PARSE, on the python side. Its own
    # fixture, for the same reason the `include!` case above has one: this is
    # supposed to poison every verdict, so it cannot share a tree with cases
    # that expect a clean derivation.
    #
    # A page named by any spelling the `/`-chain walk does not parse is the one
    # failure with no other tell — the suite still reads the page, the set
    # silently loses it, and the page falls into the docs tier where that suite
    # stops running. `_selftest_docs_premise` cannot catch it: "everything in
    # the set is non-docs" is true of a set that lost a member. The visible
    # `.md` literal is what is left to fail closed on.
    with tempfile.TemporaryDirectory() as t:
        _plant_fixture(t)
        with open(os.path.join(t, "crates", "stl", "tests", "test_pages.py"), "w") as fh:
            fh.write('PAGE = Path(__file__).resolve().parents[2] / "docs" / "guide" / "PYPAGE.md"\n')
        _expect("a page named by a spelling the scan cannot resolve must not leave the docs tier open",
                _selftest_invoke(t, ["--files", "-"], "docs/guide/PYPAGE.md\n"),
                {"TIER": "all", "RUN_BUILD": "true"})

    with tempfile.TemporaryDirectory() as t:
        _plant_fixture(t)
        _selftest_eps_requested(t)
    # --- THE REQUEST PATH THROUGH THE CLI. `_selftest_config` covers the
    # applier as a function; what only a subprocess can show is the wiring —
    # that the flag reaches it, that a bad request exits NONZERO rather than
    # printing a fallback, that the DELETED second spelling reds rather than
    # being quietly ignored, and that `--force-all` returns a tier without
    # touching a diff. All of it is what ci.yml actually invokes.
    with tempfile.TemporaryDirectory() as t:
        _plant_fixture(t)
        _expect("a requested point must reach the output through the flag",
                _selftest_invoke(t, ["--files", "-",
                                     "--config", "eps=least", "klint=dev-probe"],
                                 "crates/geom-core/src/lib.rs\n"),
                {"EPS": "least", "KLINT_ROW": "dev-probe",
                 "CONFIG_SOURCE": "eps:requested klint:requested"})
        # `lane` IS AN ERROR NOW: the axis is gone with the `interval`
        # feature, and a dispatch or a brief that still names it must red
        # rather than be read as a narrowing that happened.
        err = _selftest_invoke_must_fail(
            t, ["--files", "-", "--config", "lane=interval"],
            "crates/geom-core/src/lib.rs\n")
        if "lane" not in err:
            raise SystemExit(f"SELFTEST FAILED: the refusal of `lane` must name it: {err!r}")
        # `--config-from-message` IS AN ERROR NOW, on the same terms as
        # `--seed`: the trailer spelling is deleted, and an option that took a
        # commit message and ignored it would read, to every caller copied from
        # an older brief or an older ci.yml, as a trailer that still configures
        # the run. There is nothing left for it to mean.
        with open(os.path.join(t, "msg.txt"), "w") as fh:
            fh.write("topo: a commit\n\nCI-Config: eps=all\n")
        stale = _selftest_run(t, ["--files", "-", "--config-from-message", "msg.txt"],
                              "crates/geom-core/src/lib.rs\n", allow_fail=True)
        if stale.returncode == 0:
            raise SystemExit("SELFTEST FAILED: `--config-from-message` was accepted. The commit "
                             "trailer is deleted; accepting the flag tells a caller their "
                             f"trailer still configures the run\n{stale.stdout}")
        err = _selftest_invoke_must_fail(
            t, ["--files", "-", "--config", "eps=1e-13"],
            "crates/geom-core/src/lib.rs\n")
        if "1e-13" not in err:
            raise SystemExit(f"SELFTEST FAILED: the refusal must name the value refused: {err!r}")
        # `--force-all` takes no diff, so the path-keyed signals fail CLOSED:
        # the oracle tier runs. KLINT_ROW is not one of those signals any more
        # — it is `all` because it always is, which is what the old pinned-`all`
        # expectation here was standing in for.
        _expect("--force-all must return the all tier with no diff taken",
                _selftest_invoke(t, ["--force-all"]),
                {"TIER": "all", "RUN_BUILD": "true", "RUN_INTERVAL_ORACLE": "true",
                 "EPS": "all", "KLINT_ROW": "all", "SEEDS": ""})

    _selftest_docs_premise()
    _selftest_off_gate_premise()
    _selftest_rust_code_view()
    _selftest_wheel_members_premise()
    _selftest_shard_rosters()
    _selftest_unsampled()
    _selftest_config()
    _selftest_gated()
    _selftest_eps_rows()
    print("ci-filter selftest OK: docs/aux/closure/all tiers, the dependent closure, "
          "the render-only workflow files, the python and viewer axes, the oracle signal, requests, the per-file test gate and the extra eps rows")


# A THIRD FIXTURE, for the per-file test gate. Separate from the two above for
# the reason the viewer one is separate from the docs one: this one needs a
# `tests/all.rs`, a `#[path]` module whose name is NOT its filename, a `src/`
# file whose module path is its file path, and a marker that names a directory
# — none of which the other fixtures have any use for, and all of which would
# move the closures those cases assert.
_GATED_FIXTURE_PKGS = {
    "geom-core": [],
    "stl": [("geom-core", "normal")],
    "topo": [("geom-core", "normal")],
}

# The two terms the fixture's healthy markers derive to, written out here
# rather than rebuilt by the cases: a case that computed its own expectation
# from the same rule the code uses would assert that the rule is applied
# consistently, not that it is right.
_GATED_TERM_RING = "(binary_id(geom-core::all) & test(/^ring_fuzz::/))"
_GATED_TERM_PROBE = "(binary_id(topo) & test(/^review_probe::/))"


_FIXTURE_NEXTEST = (
    "[profile.ci]\n"
    "fail-fast = false\n"
    "# The slow rows (this box):\n"
    "#    1.20 s  topo::all a::slow\n"
    'default-filter = """\n'
    "not (\n"
    "  (binary_id(topo::all) & (test(=a::slow) | test(=a::slower))) |\n"
    "  (binary_id(stl) & test(=b::slow))\n"
    ")\n"
    '"""\n'
    "\n"
    "[profile.ci.junit]\n"
    'path = "junit.xml"\n'
)


def _selftest_shard_rosters() -> None:
    """`APP_SHARD` is `APP_ROOT`, its dependents on THIS tree's member graph, and
    `APP_BALLAST`; `SWEEP_SHARD` is `SWEEP_ROOT`, its dependents outside
    `APP_SHARD`, and `SWEEP_BALLAST`. So a new dependent of verbs, editor-core
    or sweep reds here rather than landing in the kernel shard. Each ballast
    entry is a member that the graph rule leaves elsewhere: a renamed member,
    or one already in that shard or on both lists, reds rather than leaving a
    ballast line that moves nothing."""
    try:
        members, deps = _members(_repo_root())
        apps = set(_closure({APP_ROOT}, deps))
        sweeps = set(_closure({SWEEP_ROOT}, deps)) - apps - set(APP_BALLAST)
    except Bail as exc:
        raise SystemExit(f"SELFTEST FAILED: the test shards' rosters cannot be derived: {exc}") from exc
    for name, ballast, held in (
        ("APP_BALLAST", APP_BALLAST, apps),
        ("SWEEP_BALLAST", SWEEP_BALLAST, apps | set(APP_BALLAST) | sweeps),
    ):
        for b in ballast:
            if b not in members or b in held:
                raise SystemExit(
                    f"SELFTEST FAILED: {name} names {b!r}, which is "
                    + ("not a member of this tree" if b not in members else "already in a shard without it")
                )
    for name, roster, want, what in (
        ("APP_SHARD", APP_SHARD, apps | set(APP_BALLAST),
         f"{APP_ROOT}, its dependents on this tree and APP_BALLAST"),
        ("SWEEP_SHARD", SWEEP_SHARD, sweeps | set(SWEEP_BALLAST),
         f"{SWEEP_ROOT}, its dependents outside APP_SHARD and SWEEP_BALLAST"),
    ):
        if set(roster) != want or len(roster) != len(want):
            raise SystemExit(
                f"SELFTEST FAILED: {name} is {sorted(roster)}, but {what} are {sorted(want)}"
            )


def _selftest_test_shards(t: str) -> None:
    """The test job's matrix, through the CLI on the fixture (where `verbs` and
    `stl` are the roster members) and, for the scopes no fixture diff can draw,
    through `test_shards` directly."""
    def shards(*parts: tuple[str, str]) -> str:
        return json.dumps([{"shard": n, "scope": s} for n, s in parts], separators=(",", ":"))

    kernel = ("--workspace --exclude verbs --exclude editor-core --exclude pncad"
              " --exclude pncad-py --exclude viewer --exclude mesh"
              " --exclude sweep --exclude stl --exclude step-export --exclude step-import"
              " --exclude geom-brep")
    sweep = "-p sweep -p stl -p step-export -p step-import -p geom-brep"
    app = "-p verbs -p editor-core -p pncad -p pncad-py -p viewer -p mesh"
    for what, files, scope, want in (
        # test-utils, alone in the kernel shard, rides with sweep's, or app's.
        ("an app-only closure", ["crates/verbs/src/lib.rs"], "-p verbs -p test-utils",
         shards(("app", "-p verbs -p test-utils"))),
        ("a sweep-only closure", ["crates/stl/src/lib.rs"], "-p stl -p test-utils",
         shards(("sweep", "-p stl -p test-utils"))),
        ("a closure over kernel and sweep", ["crates/geom-core/src/lib.rs"],
         "-p geom-core -p stl -p topo -p test-utils",
         shards(("kernel", "-p geom-core -p topo -p test-utils"), ("sweep", "-p stl"))),
        ("a closure over sweep and app", ["crates/stl/src/lib.rs", "crates/verbs/src/lib.rs"],
         "-p stl -p verbs -p test-utils",
         shards(("sweep", "-p stl -p test-utils"), ("app", "-p verbs"))),
        ("the whole workspace", ["Cargo.toml"], "--workspace",
         shards(("kernel", kernel), ("sweep", sweep), ("app", app))),
        ("a docs change", ["docs/DESIGN.md"], "", "[]"),
    ):
        _files_case(t, f"test shards: {what}", files, TEST_SCOPE=scope, TEST_SHARDS=want)
    # THE GATE TESTS THE SEEDS; closure.yml tests the rest of the closure.
    for what, files, gate, rest in (
        ("a leaf seeds the gate alone", ["crates/geom-core/src/lib.rs"],
         shards(("kernel", "-p geom-core -p test-utils")),
         "-p stl -p topo"),
        ("a seed with no dependents leaves closure.yml nothing", ["crates/stl/src/lib.rs"],
         shards(("sweep", "-p stl -p test-utils")), ""),
        ("two seeds, one of them in the other's closure",
         ["crates/geom-core/src/lib.rs", "crates/topo/src/lib.rs"],
         shards(("kernel", "-p geom-core -p topo -p test-utils")),
         "-p stl"),
        ("a workspace-level diff gates the whole workspace", ["Cargo.toml"],
         shards(("kernel", kernel), ("sweep", sweep), ("app", app)), ""),
        ("a docs change gates nothing", ["docs/DESIGN.md"], "[]", ""),
    ):
        _files_case(t, f"gate shards: {what}", files, GATE_SHARDS=gate, CLOSURE_SCOPE=rest)
    # The fixture has no test-utils member, so its two cases go direct: a
    # seeded test-utils is gated once and left out of closure.yml's scope.
    scope, _ = gate_shards("closure", "-p test-utils -p topo", "test-utils", "true")
    rest = closure_scope("closure", "-p test-utils -p topo", scope)
    if (scope, rest) != ("-p test-utils", "-p topo"):
        raise SystemExit(f"ci-filter selftest FAILED: gate shards: a seeded test-utils: {scope!r} / {rest!r}")
    if closure_scope("all", "--workspace", "--workspace") != "":
        raise SystemExit("ci-filter selftest FAILED: gate shards: closure.yml has a scope on the all tier")
    try:
        got = gate_shards("closure", "-p geom-core", "", "true")
    except ShardError:
        pass
    else:
        raise SystemExit(f"ci-filter selftest FAILED: gate shards: a seedless closure returned {got}")
    for what, args, want in (
        ("lone test-utils keeps a shard", ("closure", "-p test-utils", "true"),
         ("-p test-utils", shards(("kernel", "-p test-utils")))),
        ("test-utils is not added twice", ("closure", "-p geom-core -p test-utils -p verbs", "true"),
         ("-p geom-core -p test-utils -p verbs",
          shards(("kernel", "-p geom-core -p test-utils"), ("app", "-p verbs")))),
        ("a ballast member rides with app", ("closure", "-p mesh -p topo -p test-utils", "true"),
         ("-p mesh -p topo -p test-utils",
          shards(("kernel", "-p topo -p test-utils"), ("app", "-p mesh")))),
        ("geom-brep rides with sweep", ("closure", "-p geom-brep -p sweep -p topo", "true"),
         ("-p geom-brep -p sweep -p topo -p test-utils",
          shards(("kernel", "-p topo -p test-utils"), ("sweep", "-p geom-brep -p sweep")))),
    ):
        got = test_shards(*args)
        if got != want:
            raise SystemExit(f"ci-filter selftest FAILED: test shards: {what}: got {got}, want {want}")
    # Whatever the scope, each of its packages is in one shard and one alone.
    names = [*APP_SHARD, *SWEEP_SHARD, "topo", "geom", "test-utils"]
    for left_out in (None, *names):
        pkgs = [p for p in names if p != left_out]
        for scope in (pkgs, [left_out] if left_out else []):
            if not scope:
                continue
            _, got = test_shards("closure", " ".join(f"-p {p}" for p in scope), "true")
            held = sorted(" ".join(s["scope"] for s in json.loads(got)).replace("-p ", "").split())
            if held != sorted({*scope, "test-utils"}):
                raise SystemExit(f"ci-filter selftest FAILED: test shards: {scope} is built as {held}")
    try:
        got = test_shards("docs", "", "true")
    except ShardError:
        pass
    else:
        raise SystemExit(f"ci-filter selftest FAILED: test shards: a build with no shard returned {got}")


def _selftest_slow_parts(t: str) -> None:
    """SLOW_PARTS through `--slow-tokens` on the fixture's slow set (topo::all
    a::slow, a::slower; stl b::slow), and `slow_parts` on larger ones."""
    tok = os.path.join(t, "tokens.txt")

    def part(expr: str, scope: str, targets: str) -> dict[str, str]:
        return {
            "part": "the tests this diff adds or edits",
            "expr": f"(not default() & ({expr}))",
            "scope": scope,
            "targets": targets,
            "slice": "1/1",
        }

    def case(what: str, files: list[str], tokens: str, *want: dict[str, str]) -> None:
        with open(tok, "w") as fh:
            fh.write(tokens)
        got = _selftest_invoke(t, ["--files", "-", "--slow-tokens", tok], "\n".join(files) + "\n")
        _expect(f"slow parts: {what}", got, {"SLOW_PARTS": json.dumps(want, separators=(",", ":"))})

    case("one edited slow test builds its package's one binary",
         ["crates/topo/src/lib.rs"], "topo:fn:slower topo:fn:other",
         part("(binary_id(topo::all) & (test(=a::slower)))", "-p topo", "--test all"))
    case("a slow test of a crate the diff does not seed is not run",
         ["crates/topo/src/lib.rs"], "stl:file:lib stl:fn:slow")
    case("no slow test selected runs no slow job", ["crates/topo/src/lib.rs"], "topo:fn:fast")
    case("a lib binary and an integration binary in two seeds",
         ["crates/topo/src/lib.rs", "crates/stl/src/lib.rs"], "topo:file:a stl:slow",
         part("(binary_id(topo::all) & (all())) | (binary_id(stl) & (test(=b::slow)))",
              "-p stl -p topo", "--lib --test all"))
    case("a docs change seeds nothing", ["docs/DESIGN.md"], "topo:fn:slower")
    # The fixture's slow set is three tests, so a large selection goes direct.
    few = [("sweep::all", "m::t0"), ("stl", "m::t0")]
    for n, m, want in (
        (SLOW_OWN_PART - 1, 0,
         [("the tests this diff adds or edits", "-p stl -p sweep -p topo", "--lib --test all", "1/1")]),
        (SLOW_OWN_PART, 0,
         [("topo 1/2", "-p topo", "--test all", "1/2"), ("topo 2/2", "-p topo", "--test all", "2/2"),
          ("the rest", "-p stl -p sweep", "--lib --test all", "1/1")]),
        (SLOW_OWN_PART, SLOW_OWN_PART,
         [("geom 1/2", "-p geom", "--lib", "1/2"), ("geom 2/2", "-p geom", "--lib", "2/2"),
          ("topo 1/2", "-p topo", "--test all", "1/2"), ("topo 2/2", "-p topo", "--test all", "2/2"),
          ("the rest", "-p stl -p sweep", "--lib --test all", "1/1")]),
    ):
        pairs = few + [("topo::all", f"m::t{i}") for i in range(n)] + [("geom", f"m::t{i}") for i in range(m)]
        tokens = {f"{p}:file:m" for p in ("geom", "stl", "sweep", "topo")}
        parts = slow_parts(pairs, tokens, "geom,stl,sweep,topo")
        got = [(p["part"], p["scope"], p["targets"], p["slice"]) for p in parts]
        if got != want:
            raise SystemExit(f"ci-filter selftest FAILED: slow parts: {n} of topo's and {m} of geom's: {got}, want {want}")
        # Every selected test is in one part, or in all the slices of one.
        ran: list[tuple[str, str]] = []
        for expr in {p["expr"] for p in parts}:
            slices = sorted(p["slice"] for p in parts if p["expr"] == expr)
            if slices != [f"{k}/{len(slices)}" for k in range(1, len(slices) + 1)]:
                raise SystemExit(f"ci-filter selftest FAILED: slow parts: {expr} runs in slices {slices}")
            ran += slow_set.chosen_by(pairs, expr)
        if sorted(ran) != sorted(pairs):
            raise SystemExit(
                f"ci-filter selftest FAILED: slow parts: {len(pairs)} tests selected and {len(ran)} run, "
                f"or not the same: {sorted(set(pairs) ^ set(ran))[:5]}"
            )
    got = _selftest_invoke(t, ["--files", "-"], "crates/topo/src/lib.rs\n")
    if "SLOW_PARTS" in got:
        raise SystemExit("ci-filter selftest FAILED: slow parts: printed without --slow-tokens")
    err = _selftest_run(t, ["--files", "-", "--slow-tokens", os.path.join(t, "absent.txt")],
                        "crates/topo/src/lib.rs\n", allow_fail=True)
    if err.returncode == 0 or "slow-set tests" not in err.stderr:
        raise SystemExit(f"ci-filter selftest FAILED: slow parts: an unreadable token file was served\n{err.stderr}")


def _selftest_slow_set_edits(t: str) -> None:
    """`.config/nextest.toml` edits through `--base`: an exact-name slow-set
    edit seeds the crates its names belong to, and every other edit stays
    TIER=all. Each case is one commit on the same baseline."""
    path = os.path.join(t, ".config", "nextest.toml")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as fh:
        fh.write(_FIXTURE_NEXTEST)
    _git(t, "add", "-A")
    _git(t, "commit", "-qm", "slow set")
    _git(t, "tag", "slowbase")

    def case(what: str, edits: list[tuple[str, str]], extra: list[str] = (), **want: str) -> None:
        _git(t, "reset", "-q", "--hard", "slowbase")
        text = _FIXTURE_NEXTEST
        for old, new in edits:
            if old not in text:
                raise SystemExit(f"SELFTEST FAILED: {what}: the fixture holds no {old!r}")
            text = text.replace(old, new, 1)
        with open(path, "w") as fh:
            fh.write(text)
        for rel in extra:
            with open(os.path.join(t, rel), "a") as fh:
                fh.write("// edit\n")
        _git(t, "commit", "-qam", what)
        _expect(what, _selftest_invoke(t, ["--base", "HEAD~1"]), want)

    name_added = ("test(=a::slower)", "test(=a::slower) | test(=a::slowest)")
    case("a slow-set name added seeds its crate", [name_added],
         TIER="closure", SEEDS="topo", PKGS="stl,topo")
    case("a slow-set name dropped seeds its crate",
         [("(test(=a::slow) | test(=a::slower))", "test(=a::slow)")],
         TIER="closure", SEEDS="topo", PKGS="stl,topo")
    case("a whole slow-set entry dropped seeds its crate",
         [(" |\n  (binary_id(stl) & test(=b::slow))", "")],
         TIER="closure", SEEDS="stl", PKGS="stl")
    case("a slow-set name moved between binaries seeds both crates",
         [("binary_id(stl) & test(=b::slow)", "binary_id(geom-core::all) & test(=b::slow)")],
         TIER="closure", SEEDS="geom-core,stl", PKGS="geom-core,stl,topo")
    case("a slow-set name beside a crate source seeds both",
         [("test(=b::slow)", "(test(=b::slow) | test(=b::slowish))")],
         ["crates/verbs/src/lib.rs"],
         TIER="closure", SEEDS="stl,verbs", PKGS="stl,verbs")
    cost = ("#    1.20 s  topo::all a::slow\n",
            "#    1.20 s  topo::all a::slow\n#    0.90 s  stl b::slowish\n")
    case("a slow-set name added with its cost comment seeds its crate",
         [("test(=b::slow)", "(test(=b::slow) | test(=b::slowish))"), cost],
         TIER="closure", SEEDS="stl", PKGS="stl")
    case("a cost comment edited alone seeds the crate it names",
         [("1.20 s  topo::all", "1.35 s  topo::all")],
         TIER="closure", SEEDS="topo", PKGS="stl,topo")
    case("a prose comment edited alone must classify all",
         [("The slow rows", "The slowest rows")], TIER="all")
    case("a comment beside a profile setting changed must classify all",
         [("fail-fast = false", "fail-fast = true"), cost], TIER="all")
    case("a profile setting changed must classify all",
         [("fail-fast = false", "fail-fast = true")], TIER="all", SEEDS="")
    case("a profile setting changed beside a slow-set name must classify all",
         [("fail-fast = false", "fail-fast = true"), name_added], TIER="all")
    case("a new profile must classify all",
         [('path = "junit.xml"\n', 'path = "junit.xml"\n\n[profile.quick]\nretries = 2\n')],
         TIER="all")
    case("a non-exact predicate must classify all",
         [("test(=b::slow)", "test(/b::/)")], TIER="all")
    case("an entry naming no member must classify all",
         [("(binary_id(stl) & test(=b::slow))",
           "(binary_id(stl) & test(=b::slow)) |\n  (binary_id(nowhere::all) & test(=c::slow))")],
         TIER="all")
    case("entries joined by something other than `|` must classify all",
         [(") |\n  (binary_id(stl)", ") &\n  (binary_id(stl)"), name_added], TIER="all")
    case("a reordering that moves no name must classify all",
         [("test(=a::slow) | test(=a::slower)", "test(=a::slower) | test(=a::slow)")],
         TIER="all")
    # nextest keeps a matcher's text literally, so whitespace inside one makes
    # it name no test: the entry is dead, not unchanged.
    case("a space inside a name beside a real name move must classify all",
         [name_added, ("test(=b::slow)", "test(=b::slow )")], TIER="all")
    case("a space inside a binary id beside a real name move must classify all",
         [name_added, ("binary_id(topo::all)", "binary_id(topo:: all)")], TIER="all")
    case("a setting after the filter changed beside a name move must classify all",
         [name_added, ('path = "junit.xml"', 'path = "j.xml"')], TIER="all")
    case("a malformed nextest.toml must classify all",
         [('"""\n\n', "\n\n")], TIER="all")
    _git(t, "reset", "-q", "--hard", "slowbase")
    _files_case(t, "a slow-set edit with no base to read it at must classify all",
                [".config/nextest.toml"], TIER="all")


def _plant_gated_fixture(t: str) -> str:
    """A miniature workspace carrying three markers: a healthy `tests/` suite,
    a healthy `src/` one, and one naming a path that is not there."""
    for pkg in _GATED_FIXTURE_PKGS:
        os.makedirs(os.path.join(t, "crates", pkg, "src"), exist_ok=True)
        os.makedirs(os.path.join(t, "crates", pkg, "tests"), exist_ok=True)
        open(os.path.join(t, "crates", pkg, "Cargo.toml"), "w").close()
        open(os.path.join(t, "crates", pkg, "src", "lib.rs"), "w").close()
    # The code the gated suites are about.
    open(os.path.join(t, "crates", "geom-core", "src", "ring.rs"), "w").close()
    os.makedirs(os.path.join(t, "crates", "geom-core", "src", "interval"), exist_ok=True)
    open(os.path.join(t, "crates", "geom-core", "src", "interval", "scalar.rs"), "w").close()
    open(os.path.join(t, "crates", "topo", "src", "euler.rs"), "w").close()
    # THE MODULE NAME IS NOT THE FILENAME, deliberately: `geom`'s real
    # `tests/all.rs` includes `curves/lt_r1_probes.rs` as
    # `curves_lt_r1_probes`, so a fixture whose two agreed would pass with the
    # `#[path]` pair unread.
    with open(os.path.join(t, "crates", "geom-core", "tests", "all.rs"), "w") as fh:
        fh.write('#[path = "ring_fuzz.rs"]\nmod ring_fuzz;\n')
        fh.write('#[path = "sub/orphan_fuzz.rs"]\nmod sub_orphan_fuzz;\n')
    with open(os.path.join(t, "crates", "geom-core", "tests", "ring_fuzz.rs"), "w") as fh:
        fh.write(
            'test_utils::gated_to![\n'
            '    "crates/geom-core/src/ring.rs",\n'
            '    "crates/geom-core/src/interval/",\n'
            '];\n'
        )
    # THE MARKER THAT CANNOT RESOLVE, and it is a live shape rather than an
    # invented one: a suite whose subject was renamed away under it.
    os.makedirs(os.path.join(t, "crates", "geom-core", "tests", "sub"), exist_ok=True)
    with open(os.path.join(t, "crates", "geom-core", "tests", "sub", "orphan_fuzz.rs"), "w") as fh:
        fh.write('test_utils::gated_to!["crates/geom-core/src/renamed_away.rs"];\n')
    with open(os.path.join(t, "crates", "topo", "src", "review_probe.rs"), "w") as fh:
        fh.write('test_utils::gated_to!["crates/topo/src/euler.rs"];\n')
    os.makedirs(os.path.join(t, "crates", "test-utils", "src"), exist_ok=True)
    open(os.path.join(t, "crates", "test-utils", "Cargo.toml"), "w").close()
    with open(os.path.join(t, "crates", "test-utils", "src", "lib.rs"), "w") as fh:
        fh.write("// the marker's home; never scanned\n")
    # One tree-wide guard, for the reason stated at `_plant_seed_axis_fixture`.
    with open(
        os.path.join(t, "crates", "geom-core", "tests", "tree_census.rs"), "w"
    ) as fh:
        fh.write(
            "#[test]\n"
            "fn every_crate_is_walked() {\n"
            '    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");\n'
            "    let _ = root;\n"
            "}\n"
        )
    os.makedirs(os.path.join(t, "scripts"), exist_ok=True)
    os.makedirs(os.path.join(t, "bin"), exist_ok=True)
    _copy_scripts(t)
    meta = {
        "packages": [
            {
                "name": pkg,
                "manifest_path": os.path.join(t, "crates", pkg, "Cargo.toml"),
                "dependencies": [{"name": d, "kind": k} for d, k in deps],
            }
            for pkg, deps in _GATED_FIXTURE_PKGS.items()
        ]
    }
    stub = os.path.join(t, "bin", "cargo")
    with open(stub, "w") as fh:
        fh.write("#!/bin/sh\n")
        fh.write('[ "$1" = metadata ] || { echo "stub cargo: $*" >&2; exit 1; }\n')
        fh.write("cat <<'JSON'\n" + json.dumps(meta) + "\nJSON\n")
    os.chmod(stub, 0o700)
    return t


def _selftest_gated() -> None:
    """The per-file test gate, from both directions.

    WEIGHTED AT THE DIRECTION THAT LOSES COVERAGE, the way the docs battery
    above is. Emitting an expression that excludes a suite the diff SHOULD
    have run is the failure that ships a break; emitting nothing is the
    ordinary whole-suite run and costs only minutes. So every case that must
    RUN a suite asserts the term is absent, and the one case that skips
    asserts the exact expression and the notice a reader will look for.
    """
    import tempfile

    with tempfile.TemporaryDirectory() as t:
        _plant_gated_fixture(t)

        def case(what: str, files: list[str], **want: str) -> None:
            _expect(
                what,
                _selftest_invoke(t, ["--files", "-"], "\n".join(files) + "\n"),
                want,
            )

        # UNTOUCHED: both healthy suites are excluded, the unresolvable one is
        # not. Full-string, because the shape of the expression is the
        # contract with nextest and a substring test would pass on a filter
        # that had lost its `not`.
        case(
            "a change touching neither suite's paths",
            ["crates/stl/src/lib.rs"],
            TIER="closure",
            TEST_FILTER=f"not ({_GATED_TERM_RING} | {_GATED_TERM_PROBE})",
        )
        # A NAMED FILE moved: that suite runs, the other stays skipped.
        case(
            "a named file in the diff",
            ["crates/geom-core/src/ring.rs"],
            TEST_FILTER=f"not ({_GATED_TERM_PROBE})",
        )
        # A NAMED DIRECTORY's descendant moved. `crates/geom-core/src/interval/`
        # means anything under it, at any depth.
        case(
            "a named directory's descendant in the diff",
            ["crates/geom-core/src/interval/scalar.rs"],
            TEST_FILTER=f"not ({_GATED_TERM_PROBE})",
        )
        # THE SUITE'S OWN FILE is an implicit member of its own path set —
        # editing a fuzzer is the one change certain to be about it.
        case(
            "the suite's own file in the diff",
            ["crates/geom-core/tests/ring_fuzz.rs"],
            TEST_FILTER=f"not ({_GATED_TERM_PROBE})",
        )
        # The `src/`-module shape, from its own side.
        case(
            "a src/ marker's named file in the diff",
            ["crates/topo/src/euler.rs"],
            TEST_FILTER=f"not ({_GATED_TERM_RING})",
        )
        # TIER=all — no diff that can prove anything held still.
        case(
            "an unscopable change",
            ["Cargo.lock"],
            TIER="all",
            TEST_FILTER="",
        )
        # THE DERIVATION'S OWN INPUTS. A test-utils change can move what every
        # gated suite DOES; a tests/all.rs change can move which tests a term
        # NAMES, and a term that names nothing excludes nothing, silently.
        case(
            "a test-utils change",
            ["crates/test-utils/src/fuzz.rs"],
            TEST_FILTER="",
        )
        case(
            "a tests/all.rs change",
            ["crates/geom-core/tests/all.rs", "crates/stl/src/lib.rs"],
            TEST_FILTER="",
        )
        # A DOCS-TIER RUN RUNS NO TESTS AT ALL, so the key is empty rather
        # than an expression nothing will consume.
        case("a docs-tier change", ["README.md"], TIER="docs", TEST_FILTER="")

        # THE UNRESOLVABLE MARKER, and both halves of what it must do: never
        # skip its own suite, and say why in the notices a reader of the run
        # is handed. The healthy sibling is still skipped in the same run —
        # one broken marker does not un-gate the tree.
        run = _selftest_run(
            t, ["--files", "-"], "crates/stl/src/lib.rs\n"
        )
        for want in (
            "crates/geom-core/tests/sub/orphan_fuzz.rs RUNS despite an untouched path set",
            "'crates/geom-core/src/renamed_away.rs' does not exist in the tree",
            "gated: crates/topo/src/review_probe.rs skipped — none of "
            "crates/topo/src/euler.rs in the diff",
        ):
            if want not in run.stderr:
                raise SystemExit(
                    f"SELFTEST FAILED: the gate's notices did not carry {want!r}\n{run.stderr}"
                )

        # --gated-set: EVERY marked suite, and a tree whose markers cannot all
        # be resolved is a RED step rather than a short filter — the nightly
        # runs only what this prints.
        broken = _selftest_invoke_must_fail(t, ["--gated-set"])
        if "could not be resolved to a nextest term" not in broken:
            raise SystemExit(f"SELFTEST FAILED: --gated-set was not loud about a broken marker\n{broken}")
        os.remove(os.path.join(t, "crates", "geom-core", "tests", "sub", "orphan_fuzz.rs"))

        # THE RELAY FILE, which is the only reason ci.yml does not restate
        # these notices in its own prose. Two properties, and the second is the
        # one a reader would never think to check: the file CARRIES the notice,
        # and it is TRUNCATED when there is none — a relay that leaves the
        # previous run's notice in place announces something this run does not
        # have, and the consumer `cat`s it unconditionally.
        notes = os.path.join(t, "notices.txt")
        _selftest_run(t, ["--files", "-", "--notices", notes], "crates/stl/src/lib.rs\n")
        with open(notes) as fh:
            relayed = fh.read()
        if "gated: crates/topo/src/review_probe.rs skipped" not in relayed:
            raise SystemExit("SELFTEST FAILED: --notices did not carry the gated-suite skip, so "
                             f"ci.yml's relay would print nothing where it used to print prose\n{relayed!r}")
        # A DOCS-TIER RUN runs no tests, so it has no skip to announce.
        _selftest_run(t, ["--files", "-", "--notices", notes], "README.md\n")
        with open(notes) as fh:
            if fh.read() != "":
                raise SystemExit("SELFTEST FAILED: --notices was not truncated on a run with no "
                                 "notice — the relay would announce the PREVIOUS run's skips")
        run = _selftest_run(t, ["--gated-set"])
        want_set = f"{_GATED_TERM_RING} | {_GATED_TERM_PROBE}"
        if run.stdout.strip() != want_set:
            raise SystemExit(
                f"SELFTEST FAILED: --gated-set printed {run.stdout.strip()!r}, wanted {want_set!r}"
            )

    # AND THE EMPTY TREE, which is legitimate and is still not accepted
    # blindly. Here
    # `none()` is provable from the source: no marker anywhere under crates/.
    with tempfile.TemporaryDirectory() as t:
        _plant_fixture(t)
        run = _selftest_run(t, ["--gated-set"])
        if run.stdout.strip() != "none()":
            raise SystemExit(
                f"SELFTEST FAILED: --gated-set on a marker-free tree printed "
                f"{run.stdout.strip()!r}, wanted 'none()'"
            )
        if "no gated suites" not in run.stderr:
            raise SystemExit(
                f"SELFTEST FAILED: --gated-set said nothing about the empty case\n{run.stderr}"
            )


def _selftest_eps_rows() -> None:
    """EPS_EXTRA from the diff, over the gated fixture plus a few rows of its
    own. Every expectation is written out, for the reason `_GATED_TERM_RING`
    states. Each fixture is shaped so that one plausible mutation of the rule
    turns its case red: a nested path, a `mod.rs`, the no-`all.rs` fallback
    under a package name that is not its directory's, subsumption by a seed
    whose file WOULD otherwise get a term, a deleted suite `all.rs` still
    names, a file-backed child of a file and of an inline module."""
    import tempfile

    with tempfile.TemporaryDirectory() as t:
        _plant_gated_fixture(t)

        def write(rel: str, body: str) -> None:
            os.makedirs(os.path.dirname(os.path.join(t, rel)), exist_ok=True)
            with open(os.path.join(t, rel), "w") as fh:
                fh.write(body)

        # `stl` is not in EPS_ROWS_PACKAGES, so its files are named one by one.
        # `gone.rs` is declared and absent: a deleted suite whose `#[path]`
        # line outlived it, so only the existence check keeps it out.
        write("crates/stl/tests/all.rs",
              '#[path = "nested/a_row.rs"]\nmod nested_a_row;\nmod corpus;\n'
              '#[path = "gone.rs"]\nmod gone;\n')
        write("crates/stl/tests/nested/a_row.rs", "#[test]\nfn r() {}\n")
        write("crates/stl/tests/corpus/mod.rs", "pub fn body() {}\n")
        write("crates/stl/src/facets.rs", "#[cfg(test)]\nmod tests {\n    #[test]\n    fn r() {}\n}\n")
        write("crates/stl/src/plain.rs", "pub fn f() {}\n")
        write("crates/stl/src/lib.rs",
              '#[cfg(test)]\n#[path = "mounted_rows.rs"]\nmod mounted_rows;\n'
              "#[cfg(test)]\nmod tests {\n    #[test]\n    fn r() {}\n}\n")
        write("crates/stl/src/mounted_rows.rs", "#[test]\nfn r() {}\n")
        # A `mod.rs` with a plain child, a `pub(super)` `#[path]` child, and a
        # child declared inside its inline test module.
        write("crates/stl/src/geo/mod.rs",
              "pub mod facets;\n#[cfg(test)]\n#[path = \"kept_rows.rs\"]\npub(super) mod kept;\n"
              "#[cfg(test)]\nmod tests {\n    mod deep;\n    #[test]\n    fn r() { let _ = \"{\"; }\n}\n")
        write("crates/stl/src/geo/facets.rs", "#[test]\nfn r() {}\n")
        write("crates/stl/src/geo/kept_rows.rs", "#[test]\nfn r() {}\n")
        # pane.rs's shape: `#[cfg(test)]` on a child mount and on an inline
        # helper, and not one test of its own.
        write("crates/stl/src/pane.rs",
              "#[cfg(test)]\npub(crate) mod headless;\n#[cfg(test)]\nmod helper {\n    pub fn h() {}\n}\n")
        write("crates/stl/src/bin/tool.rs", "fn main() {}\n#[test]\nfn r() {}\n")
        write("crates/topo/src/kept.rs", "#[test]\nfn r() {}\n")
        write("crates/wire/Cargo.toml", "")
        write("crates/wire/src/lib.rs", "")
        write("crates/wire/tests/roundtrip.rs", "#[test]\nfn r() {}\n")
        write(".config/nextest.toml",
              '[profile.ci]\ndefault-filter = """\nnot (\n'
              "  (binary_id(stl::all) & (test(=nested_a_row::r))) |\n"
              "  (binary_id(stl) & (test(=geo::facets::r)))\n)\n\"\"\"\n")
        # `wire`'s package is `wire-fmt`, so a fallback term built from the
        # directory name names a binary that does not exist.
        stub = os.path.join(t, "bin", "cargo")
        with open(stub) as fh:
            text = fh.read()
        start = text.index("<<'JSON'\n") + len("<<'JSON'\n")
        end = text.rindex("\nJSON")
        meta = json.loads(text[start:end])
        meta["packages"].append({"name": "wire-fmt",
                                 "manifest_path": os.path.join(t, "crates", "wire", "Cargo.toml"),
                                 "dependencies": []})
        with open(stub, "w") as fh:
            fh.write(text[:start] + json.dumps(meta) + text[end:])

        def case(what: str, files: list[str], want: str, notice: str | None = None,
                 quiet: bool = False) -> None:
            run = _selftest_run(t, ["--files", "-"], "\n".join(files) + "\n")
            got = dict(ln.split("=", 1) for ln in run.stdout.splitlines() if "=" in ln)
            if got.get("EPS_EXTRA") != want:
                raise SystemExit(
                    f"ci-filter selftest FAILED: eps rows, {what}: "
                    f"EPS_EXTRA={got.get('EPS_EXTRA')!r}, want {want!r}\n{run.stderr}"
                )
            if notice is not None and notice not in run.stderr:
                raise SystemExit(
                    f"ci-filter selftest FAILED: eps rows, {what}: no notice "
                    f"containing {notice!r} in:\n{run.stderr}"
                )
            if quiet and "eps rows" in run.stderr:
                raise SystemExit(
                    f"ci-filter selftest FAILED: eps rows, {what}: a notice where none is "
                    f"due:\n{run.stderr}"
                )

        row = "(binary_id(stl::all) & test(/^nested_a_row::/))"
        case("a changed suite outside the whole-crate list, by its `#[path]` module, "
             "every row of it slow-set",
             ["crates/stl/tests/nested/a_row.rs"], row, "EVERY row of it may be slow-set")
        case("a changed src file holding tests",
             ["crates/stl/src/facets.rs"], "(binary_id(stl) & test(/^facets::/))", quiet=True)
        case("a nested src file, one row slow-set",
             ["crates/stl/src/geo/facets.rs"], "(binary_id(stl) & test(/^geo::facets::/))",
             "1 of its rows are in ci's slow set")
        case("a `mod.rs`, less its file-backed children of any visibility and depth",
             ["crates/stl/src/geo/mod.rs"],
             "(binary_id(stl) & test(/^geo::/) & not test(/^geo::(facets|kept|tests::deep)::/))",
             quiet=True)
        case("a src file holding no tests", ["crates/stl/src/plain.rs"], "", quiet=True)
        case("a src file whose `#[cfg(test)]` only mounts a child and gates a helper",
             ["crates/stl/src/pane.rs"], "", quiet=True)
        case("a seed in the whole-crate list subsumes its own files, others still named",
             ["crates/topo/src/kept.rs", "crates/topo/src/review_probe.rs",
              "crates/stl/tests/nested/a_row.rs"],
             f"package(topo) | {row}")
        case("a probe path takes its whole crate", ["crates/geom-core/src/probe_rows.rs"],
             "package(geom-core)")
        case("a suite in a crate with no all.rs, under its package's name",
             ["crates/wire/tests/roundtrip.rs"], "binary_id(wire-fmt::roundtrip)", quiet=True)
        case("a helper no `#[path]` line includes", ["crates/stl/tests/corpus/mod.rs"], "",
             "crates/stl/tests/corpus/mod.rs is a helper")
        case("a src file mounted by `#[path]`", ["crates/stl/src/mounted_rows.rs"], "",
             "is mounted by `#[path]`")
        case("a src file mounted by `#[path]` under `pub(super)`",
             ["crates/stl/src/geo/kept_rows.rs"], "", "is mounted by `#[path]`")
        case("a crate root", ["crates/stl/src/lib.rs"], "", "is a crate root")
        case("a src/bin file", ["crates/stl/src/bin/tool.rs"], "", "is under src/bin/")
        case("an all.rs with no test of its own", ["crates/stl/tests/all.rs"], "", quiet=True)
        write("crates/stl/tests/all.rs",
              '#[path = "nested/a_row.rs"]\nmod nested_a_row;\nmod corpus;\n'
              '#[path = "gone.rs"]\nmod gone;\n#[test]\nfn top() {}\n')
        case("an all.rs's own top-level rows, less every module it mounts",
             ["crates/stl/tests/all.rs"],
             "(binary_id(stl::all) & not test(/^(nested_a_row|corpus|gone)::/))", quiet=True)
        case("a deleted suite all.rs still names: no term and no notice",
             ["crates/stl/tests/gone.rs"], "", quiet=True)
        case("the docs tier", ["README.md"], "")
        case("the all tier", ["Cargo.lock"], "all()")


def _selftest_unsampled() -> None:
    """THAT NOTHING HERE IS CHOSEN FOR YOU, which is the claim no single run's
    output can support.

    A RE-INTRODUCED DRAW WOULD NOT FAIL LOUDLY. Every run would still print a
    legal `EPS=` and `KLINT_ROW=`, every job condition would still read
    them, and the gate would stay green while covering a fraction of what it
    says it covers — one row in three for eps, one row in five for k-lint. That is what this walks: the classification is required to come back
    whole over a spread of file lists, including the two that used to PIN a
    dimension and the tools/ path whose pin was deleted on 2026-09-04.

    THE SEED IS NOT PASSED BECAUSE THERE IS NOWHERE TO PASS IT. `decorate` no
    longer takes one, so a draw could only come back by someone adding a
    parameter — and the values below are what would catch it if they did.

    Deterministic and in-process: `decorate` is a pure function of (result,
    files, config), so a subprocess would only be slower."""
    base = {"TIER": "closure", "PKGS": "geom-core", "CARGO_SCOPE": "-p geom-core"}
    lists: list[tuple[str, list[str] | None]] = [
        ("an ordinary crate change", ["crates/geom-core/src/lib.rs"]),
        ("the tree the lane pin used to read", ["interval-transcendentals/src/lib.rs"]),
        ("an interval-NAMED source", ["crates/topo/src/ring_interval.rs"]),
        ("the tree the k-lint pin used to read", ["tools/tess-meter/src/main.rs"]),
        ("a tools/ path no mapping ever named", ["tools/notyet/src/main.rs"]),
        ("the demo roots the pin deliberately left alone", ["demos/tour/src/main.rs"]),
        ("an unresolvable change set", None),
    ]
    for label, files in lists:
        got = decorate(dict(base), files)
        if "LANE" in got or "LANE_ADVISORY" in got:
            raise SystemExit(
                f"SELFTEST FAILED: {label} printed a LANE key. The compile-mode axis is gone "
                "with the `interval` feature; a LANE line is a consumer's cue that it still "
                "exists")
        for key, want in (("EPS", "all"), ("KLINT_ROW", "all")):
            if got[key] != want:
                raise SystemExit(
                    f"SELFTEST FAILED: {label} gated {key}={got[key]!r}, want {want!r}. No "
                    "dimension here is sampled or pinned (2026-09-04, Ev's two authorisations): "
                    "every run gates every tolerance row and all five k-lint unifications, and a draw or a pin returning here would silently hand back a "
                    "gate that covers a fraction of what its job names say")
        if got["CONFIG_SOURCE"] != "eps:unsampled klint:unsampled":
            raise SystemExit(
                f"SELFTEST FAILED: {label} reported {got['CONFIG_SOURCE']!r}. The value and the "
                "source have to agree, or a reader answering `which configuration gated this "
                "commit` off the outputs gets two different answers")


def _selftest_eps_requested(t: str) -> None:
    """THAT THE EPS ROW IS NOT CHOSEN FOR YOU, AND THAT ASKING FOR ONE WORKS.

    The lane half of this test went with the lane axis (RING-4): there is
    one compile mode, so there is nothing to draw, pin or advise about.
    """
    # NO SEED IS PASSED AND NONE CAN BE: `--seed` was deleted with the last
    # draw (2026-09-04) and is now an unrecognised option. These cases run the
    # CLI exactly as ci.yml does.
    exact = _selftest_run(t, ["--files", "-"],
                          "interval-transcendentals/src/lib.rs\n")
    if any(line.startswith("LANE") for line in exact.stdout.splitlines()):
        raise SystemExit("SELFTEST FAILED: a run printed a LANE key; the compile-mode axis is "
                         f"gone\n{exact.stdout}")
    if "CONFIG_SOURCE=eps:unsampled klint:unsampled" not in exact.stdout.splitlines():
        raise SystemExit("SELFTEST FAILED: a run reported a dimension as sampled or pinned — "
                         f"nothing here is either\n{exact.stdout}")

    # THE EPS ROW. Nothing else in this file would notice a draw returning to
    # it; `_selftest_unsampled` walks the file lists for that, and this is the
    # request half — narrowing works, and says it was a request.
    one_row = _selftest_run(t, ["--files", "-", "--config", "eps=least"],
                            "crates/topo/src/lib.rs\n")
    if "EPS=least" not in one_row.stdout.splitlines() or "eps:requested" not in one_row.stdout:
        raise SystemExit("SELFTEST FAILED: a requested eps row did not narrow the run, or did not "
                         f"say it was requested\n{one_row.stdout}")
    every_row = _selftest_run(t, ["--files", "-", "--config", "eps=all"],
                              "crates/topo/src/lib.rs\n")
    if "EPS=all" not in every_row.stdout.splitlines():
        raise SystemExit("SELFTEST FAILED: `eps=all` was refused. It became legal when the hosted "
                         "half started expanding it into three matrix legs, and refusing a value "
                         f"this script PRINTS as its own default is incoherent\n{every_row.stdout}")

    # `--seed` IS AN ERROR NOW, and that is deliberate rather than a leftover:
    # an option that accepted the head SHA and ignored it would read, to every
    # caller copied from an older brief, as a run that still draws.
    stale = _selftest_run(t, ["--files", "-", "--seed", "deadbeef"],
                          "crates/topo/src/lib.rs\n", allow_fail=True)
    if stale.returncode == 0:
        raise SystemExit("SELFTEST FAILED: `--seed` was accepted. It was deleted with the last "
                         "draw; silently ignoring it tells a caller their run still draws a "
                         f"k-lint row\n{stale.stdout}")


def _selftest_config() -> None:
    """THE REQUEST PATH, in-process where it is a pure function and through the
    CLI where the wiring is.

    WHAT IS ACTUALLY AT RISK HERE, and it is not "does an override override".
    It is the SILENT failure a request can have: one that is READ BUT NOT
    APPLIED, or applied to the wrong dimension. Nothing reds; the run gates
    the wrong point and reports a green that answers a question nobody asked.

    So every legal value of every dimension is requested and checked, and the
    dimensions nobody named are required to still be the whole dimension.

    THE COMMIT-TRAILER SPELLING'S CASES STOOD HERE AND ARE DELETED WITH IT
    (2026-09-04): the regex near-misses, the case-insensitivity, the
    precedence pair and the additive-only refusals all asserted properties of
    a path that no longer exists. Its wiring is now covered by the one thing
    left to say about it — `--config-from-message` reds — in `selftest`."""
    files = ["crates/geom-core/src/lib.rs"]
    base = {"TIER": "closure", "PKGS": "geom-core", "CARGO_SCOPE": "-p geom-core"}
    unasked = decorate(dict(base), files)
    keys = [out_key for out_key, _ in CONFIG_DIMENSIONS.values()]

    if unasked["CONFIG_SOURCE"] != "eps:unsampled klint:unsampled":
        raise SystemExit("SELFTEST FAILED: a run nobody narrowed must record every dimension as "
                         f"unsampled — CONFIG_SOURCE is {unasked['CONFIG_SOURCE']!r}")

    for name, (out_key, choices) in CONFIG_DIMENSIONS.items():
        for value in choices:
            got = decorate(dict(base), files, parse_config([f"{name}={value}"], "requested"))
            if got[out_key] != value:
                raise SystemExit(f"SELFTEST FAILED: {name}={value} was requested and {out_key} came "
                                 f"back {got[out_key]!r} — the request is being read and dropped")
            if f"{name}:requested" not in got["CONFIG_SOURCE"]:
                raise SystemExit(f"SELFTEST FAILED: {name}={value} was requested and CONFIG_SOURCE "
                                 f"says {got['CONFIG_SOURCE']!r} — an unrecorded override is a run "
                                 "that cannot be read back")
            for other in keys:
                if other != out_key and got[other] != unasked[other]:
                    raise SystemExit(f"SELFTEST FAILED: requesting {name} moved {other} as well "
                                     "— the dimensions nobody named must keep their default")

    # LOUD ON EVERY MALFORMED REQUEST.
    # `eps=all` is NOT in this list any more (2026-09-04): it became legal
    # when the hosted half started expanding it into three matrix legs. What
    # replaces it here is `eps=every`, a value that is still not one.
    for bad in (["eps"], ["eps="], ["=1e-12"], ["mode=1e-12"], ["eps=fast"],
                ["eps=every"], ["eps=default", "eps=least"], ["lane=interval"], ["lane=both"]):
        try:
            parse_config(bad, "requested")
        except ConfigError:
            continue
        raise SystemExit(f"SELFTEST FAILED: {bad} was accepted as a configuration request")


def _selftest_docs_premise() -> None:
    """THE PREMISE THE DOCS TIER RESTS ON, read off the REAL tree rather than
    asserted in a header.

    WHAT THIS PROVES AND WHAT IT DOES NOT, because the difference is the whole
    reason this function is not enough on its own. It proves the union comes
    back derivable on this tree and that nothing in it is misfiled as
    documentation. It does NOT prove the union is COMPLETE: "every member of
    this set is non-docs" is vacuously true of a set that has quietly lost
    members, and a derivation that stopped recognising a spelling loses them
    without erroring. Completeness rests on `_markdown_python_readers` and
    `_compiled_markdown_readers` failing closed on every consumption they can
    see — a mention neither can resolve raises `Bail` rather than going missing — and
    that is what turns a re-spelled page into the red below instead of into a
    quietly smaller set.

    The `Bail` is caught here for one reason: in a real run its only trace is a
    line on stderr inside the filter job, under a TIER=all that looks like any
    other conservative verdict. Here it is a named self-test failure."""
    root = _repo_root()
    try:
        consumed = _consumed_markdown(root)
    except Bail as exc:
        raise SystemExit(
            f"SELFTEST FAILED: this tree's consumed-markdown set cannot be derived: {exc}"
        ) from exc
    for path in sorted(consumed):
        if _is_docs(path, consumed):
            raise SystemExit(f"SELFTEST FAILED: {path} is consumed by a build or a suite and still "
                             "classifies as documentation")
    print("ci-filter selftest: markdown this tree compiles or executes, and so keeps out of the docs "
          "tier: " + (", ".join(sorted(consumed)) or "(none)"))


def _selftest_off_gate_premise() -> None:
    """`OFF_GATE_WORKFLOWS` on the REAL tree: each exists, and nothing ci.yml
    `uses:`, at any depth, is one of them."""
    root = _repo_root()
    seen: set[str] = set()
    stack = [GATE_WORKFLOW]
    while stack:
        unit = stack.pop()
        if unit in seen:
            continue
        seen.add(unit)
        path = os.path.join(root, unit)
        if os.path.isdir(path):
            path = os.path.join(path, "action.yml")
        with open(path, encoding="utf-8") as fh:
            stack += re.findall(r"uses:\s*\./(\.github/[A-Za-z0-9_./-]+)", fh.read())
    if reached := sorted(seen & OFF_GATE_WORKFLOWS):
        raise SystemExit(f"SELFTEST FAILED: the gate runs {reached}, listed as workflows no gate job runs")
    if gone := sorted(w for w in OFF_GATE_WORKFLOWS if not os.path.isfile(os.path.join(root, w))):
        raise SystemExit(f"SELFTEST FAILED: OFF_GATE_WORKFLOWS names {gone}, which this tree does not have")


def _selftest_rust_code_view() -> None:
    """A quote that opens no string must not turn the rest of the file inside
    out: the comment after it stays a comment, the string after it a string."""
    for lead in ("'\"'", "b'\"'", "'\\''", "'\\\\'", 'r"\\"', 'r#"a " b"#', "f::<'a>(\"x\")"):
        text = f'let c = {lead}; // PROSE\nlet p = "KEPT//";\n'
        code, bare = _rust_code_view(text), _rust_code_view(text, blank_literals=True)
        if not (len(code) == len(bare) == len(text) and "PROSE" not in code
                and '"KEPT//"' in code and "KEPT" not in bare):
            raise SystemExit(f"SELFTEST FAILED: the code view loses its place after {lead}: {code!r}")


def _selftest_wheel_members_premise() -> None:
    """THE PYTHON SUITE'S SEED SET, read off the REAL member graph — the
    fixture battery proves the RULE, and this proves the rule still reads
    THIS tree.

    WHAT IT PROVES AND WHAT IT DOES NOT. It proves the set comes back on this
    tree, that the dev-edge rule bites here rather than only in a fixture, and
    that `bvh` — the member the previous, text-keyed reading of this axis
    wrongly excluded — is in it. It does NOT prove the set is RIGHT for the
    suite: the graph answers "does a wheel build compile this crate", and a
    crate the wheel compiles but no binding path can observe is a false TRUE,
    which costs a job run and never a missed failure. The set is therefore
    over-approximate on purpose, and the complement printed below is the whole
    of what it excludes."""
    root = _repo_root()
    try:
        seeds = pncad_py_seeds(root)
    except Bail as exc:
        raise SystemExit(
            f"SELFTEST FAILED: this tree's python-suite seed set cannot be derived: {exc}"
        ) from exc
    # `bvh` is the regression this axis carried: no line of the façade names
    # it, and it still reaches Python — `crates/editor-core/src/lib.rs` does
    # `pub use bvh::Ray`, `crates/pncad/src/select.rs` re-exports it, and
    # `crates/pncad-py/src/py/pick.rs` wraps it as a `#[pyclass]` that
    # `crates/pncad-py/tests/test_picking.py` drives through `pick_face`.
    if "bvh" not in seeds:
        raise SystemExit(
            "SELFTEST FAILED: bvh is not in the python suite's seed set. Its `Ray` crosses "
            "into Python as a #[pyclass] and tests/test_picking.py drives it, so a change to "
            "it can red the suite while every other row stays green")
    # THE DEV-EDGE RULE, CHECKED AGAINST THE REAL MANIFESTS rather than
    # restated: `test-utils` is in `pncad-py`'s dependency closure when every
    # kind is followed and out of it when dev edges are not, so the two edge
    # sets have to disagree here or the rule is not being applied.
    dir_of, deps, _ = _member_graph(root)
    if "test-utils" not in _dependency_closure(PNCAD_PY, deps):
        raise SystemExit(
            "SELFTEST FAILED: test-utils is not a dependency of pncad-py at any kind, so this "
            "tree can no longer tell a dev edge from a normal one and the check below is "
            "vacuous. Re-site it on whatever dev-dependency the binding crate now has")
    if "test-utils" in seeds:
        raise SystemExit(
            "SELFTEST FAILED: test-utils is in the python suite's seed set. It reaches pncad-py "
            "along a DEV edge only, and `maturin build` compiles no test target, so nothing in "
            "it can reach the wheel")
    outside = sorted(set(dir_of.values()) - seeds)
    print("ci-filter selftest: the python suite's seeds on this tree — every member a wheel "
          "build compiles: " + ", ".join(sorted(seeds)))
    print("ci-filter selftest: members outside them, the whole of what this axis skips: "
          + (", ".join(outside) or "(none)"))


def main() -> int:
    ap = argparse.ArgumentParser()
    src = ap.add_mutually_exclusive_group(required=True)
    src.add_argument("--base", help="git ref/sha to diff HEAD against")
    src.add_argument("--files", help="file with a newline-separated list, or -")
    src.add_argument("--selftest", action="store_true", help="run the fixture battery")
    # In the `src` group for the same reason `--force-all` is: it takes no
    # diff. The gated SET is a property of the tree alone — every marked
    # suite, whether or not anything changed — which is exactly the question
    # the nightly re-take asks.
    src.add_argument(
        "--gated-check",
        nargs="?",
        const="",
        metavar="DIR",
        help="check every gated-suite marker in DIR (default: this repo) — "
        "paths resolve, terms derive, markers are sited where they are read; "
        "reds on the first problem. scripts/gates/gated-suite-paths.sh is its "
        "wrapper under lib.sh's two-mode contract",
    )
    src.add_argument(
        "--gated-set",
        action="store_true",
        help="print one nextest filterset expression selecting EVERY gated "
        "suite in the tree (the nightly's ungated re-take), or `none()` when "
        "the tree carries no marker; not the KEY=value stream",
    )
    # In the `src` group because it is the third way to answer "what changed":
    # by declining to ask. It takes no diff, so it cannot be combined with one.
    src.add_argument(
        "--force-all",
        action="store_true",
        help="take no diff at all and return the `all` tier (everything runs, "
        "unscoped; the path-keyed signals then fail closed)",
    )
    # `--seed` STOOD HERE AND IS DELETED (2026-09-04). It carried the head SHA
    # the k-lint row was drawn from; nothing is drawn any more, and an option
    # that accepted a value and ignored it would be worse than one that reds.
    ap.add_argument(
        "--config",
        action="extend",
        nargs="+",
        metavar="KEY=VALUE",
        help="narrow this run to a named point, e.g. "
        "`--config eps=least klint=dev-probe`; unnamed "
        "dimensions keep their default, which is the WHOLE dimension (every "
        "eps row, every k-lint unification)",
    )
    # `--config-from-message` STOOD HERE AND IS DELETED (2026-09-04), on the
    # same terms as `--seed`. It read a `CI-Config:` trailer out of the head
    # commit's message, and once every dimension ran whole by default the
    # additive-only rule left it no value it could name that changed anything.
    # An option that read a message and ignored it would tell every caller
    # copied from an older brief that their trailer still configures the run.
    ap.add_argument(
        "--notices",
        metavar="FILE",
        help="also write the human notices (the gated "
        "suites this run skips) to FILE, so a caller can relay them verbatim "
        "instead of restating them; truncated to empty when there are none",
    )
    ap.add_argument(
        "--slow-tokens",
        metavar="FILE",
        help="the diff's tokens (`check-fast-set-times.py --new-since`): also "
        "print SLOW_PARTS, the slow-set tests it adds or edits in a seed "
        "(`slow_parts`)",
    )
    args = ap.parse_args()
    if args.selftest:
        selftest()
        return 0

    if args.gated_check is not None:
        # Outside the fail-closed wrapper, like `--gated-set` and for the twin
        # reason: this mode's whole product is a verdict about the markers, so
        # a failure to reach one is the verdict, not a fallback.
        return gated_check(args.gated_check or _repo_root())

    if args.gated_set:
        # NOT under the fail-closed wrapper below, and that is the whole
        # difference between this mode and the filter. The filter's failure
        # answer is "run everything", which is safe because everything then
        # runs; this mode's caller runs ONLY what it prints, so its failure
        # answer has to be a red step. An empty answer it cannot prove is the
        # silent-zero-coverage shape.
        return gated_set(_repo_root())

    # BEFORE ANY WORK, AND OUTSIDE THE FAIL-CLOSED WRAPPER BELOW. A malformed
    # request is not a classification that could not be made, so it does not
    # become TIER=all — it becomes a red step under the person who typed it.
    config: dict[str, tuple[str, str]] = {}
    try:
        if args.config:
            config.update(parse_config(args.config, "requested"))
    except (ConfigError, OSError) as exc:
        print(f"ci-filter: {exc}", file=sys.stderr)
        return 2

    root = _repo_root()

    # `None` until a file list is actually in hand, so that a failure ANYWHERE
    # below — including one that happens before `files` is ever bound — still
    # reaches the path-keyed signals as "unknown", which they read as run.
    files: list[str] | None = None
    # WHY THE TIER IS `all`, for the gate summary: a requested whole run, a
    # diff that could not be read, or a workspace-level change. Empty on every
    # other tier.
    all_reason = ""
    try:
        if args.force_all:
            all_reason = "a requested whole run (--force-all, a `scope=all` dispatch), which reads no diff"
            # `files` stays None, and that is the honest reading: nothing was
            # diffed, so nothing here can prove the oracle sources held still.
            # The signal runs.
            res = _all_tier(root)
        elif args.files:
            raw = sys.stdin.read() if args.files == "-" else open(args.files).read()
            files = [ln.strip() for ln in raw.splitlines() if ln.strip()]
            res = classify(files, root)
        else:
            try:
                raw = _run(["git", "diff", *_DIFF_FLAGS, f"{args.base}...HEAD"], root)
            except subprocess.CalledProcessError:
                # Unrelated histories / shallow clone: fall back to the
                # two-dot form rather than guessing.
                raw = _run(["git", "diff", *_DIFF_FLAGS, args.base, "HEAD"], root)
            files = [ln.strip() for ln in raw.splitlines() if ln.strip()]
            res = classify(files, root, args.base)
    except Exception as exc:  # noqa: BLE001 — fail CLOSED on anything at all
        print(f"ci-filter: falling back to TIER=all: {exc}", file=sys.stderr)
        res = _all_tier(root, files)
        detail = " ".join(str(exc).split())
        all_reason = (
            f"a workspace-level change ({detail})"
            if files
            else f"no readable diff against the base ({detail})"
        )

    # `files` deliberately survives the `except` above. A Bail out of
    # `classify` is the NORMAL route for this signal, not a breakdown:
    # every interval-transcendentals path is workspace-level by the
    # allowlist, so the very changes the oracle cares about arrive here as
    # TIER=all with a perfectly good file list. Only a failure to resolve
    # the diff at all leaves `files` None, and that is the case that runs.

    # THE PYTHON SUITE'S SEED SET IS READ OFF THE MEMBER GRAPH, HERE AND NOT
    # IN `decorate`, which stays a pure function of its arguments.
    # `_member_graph` is memoised, so on the ordinary path this costs nothing.
    #
    # RECORDED, NEVER SILENT: the set is printed either way, so the filter
    # job's log says which members bought the suite — or that the graph could
    # not be read and the suite runs unconditionally because of it.
    wheel_members: frozenset[str] | None = None
    try:
        wheel_members = pncad_py_seeds(root)
        print(
            "ci-filter: python-suite seeds: " + ",".join(sorted(wheel_members)),
            file=sys.stderr,
        )
    except Exception as exc:  # noqa: BLE001 — fail OPEN on this axis
        print(
            f"ci-filter: the python-suite seed set is underivable, so the suite runs: {exc}",
            file=sys.stderr,
        )

    out = decorate(res, files, config, wheel_members)
    out["ALL_REASON"] = all_reason if out["TIER"] == "all" else ""
    # Outside the fail-closed wrapper: a run that builds and tests nothing is
    # a red step, not a classification to fall back from. It checks the
    # classification itself, so a draft (whose RUN_* ci.yml turns off after
    # this) reds on it too.
    try:
        out["TEST_SCOPE"], out["TEST_SHARDS"] = test_shards(
            out["TIER"], out["CARGO_SCOPE"], out["RUN_BUILD"]
        )
        out["GATE_SCOPE"], out["GATE_SHARDS"] = gate_shards(
            out["TIER"], out["CARGO_SCOPE"], out.get("SEEDS", ""), out["RUN_BUILD"]
        )
    except ShardError as exc:
        print(f"::error::{exc}", file=sys.stderr)
        return 1
    out["CLOSURE_SCOPE"] = closure_scope(out["TIER"], out["CARGO_SCOPE"], out["GATE_SCOPE"])
    # Outside the fail-closed wrapper too: the slow job runs ONLY what this
    # prints, so a slow set or token file it cannot read is a red step.
    if args.slow_tokens is not None:
        tokens, pairs = set(), []
        try:
            with open(args.slow_tokens, encoding="utf-8") as fh:
                tokens = set(fh.read().split())
            if out.get("SEEDS"):
                with open(os.path.join(root, slow_set.CONFIG), encoding="utf-8") as fh:
                    pairs = slow_set.entries(slow_set.ci_filter(fh.read()))
        except (OSError, slow_set.SlowSetError) as exc:
            print(f"::error::the slow-set tests this diff adds or edits: {exc}", file=sys.stderr)
            return 1
        parts = slow_parts(pairs, tokens, out.get("SEEDS", ""))
        out["SLOW_PARTS"] = json.dumps(parts, separators=(",", ":"))
        print(
            f"ci-filter: slow set: {len(slow_set.selected(pairs, tokens))} of {len(pairs)} entries "
            f"selected by the diff's tokens; run over the seeds: "
            + ("; ".join(f"[{p['part']}] {p['scope']} {p['targets']}" for p in parts) or "none"),
            file=sys.stderr,
        )

    # THE NOTICES ARE COMPOSED HERE AND WRITTEN TWICE, TO ONE WORDING. They go
    # to stderr, where the local half and anyone running this by hand sees
    # them, and — when `--notices` names a file — to that file, which ci.yml's
    # always-run configuration step relays VERBATIM. Before that relay existed
    # ci.yml restated the notices in its own prose, and the two copies had
    # already drifted twice: one said a pin's reason names a file, which the
    # fail-closed arm could not, and the other said "DEFAULT LANE DRAWN" over a
    # lane that had been requested. There is one wording now, and it is the one
    # that can see the values it is describing.
    #
    # THE PIN NOTICE STOOD HERE AND IS DELETED (2026-09-04) with `_forces_klint`
    # — the last pinned dimension — and with the `CONFIG_DIMENSIONS` loop that
    # composed it. `decorate` stays free of I/O either way, which is what let
    # `_selftest_sampling` call it thousands of times in-process.
    notices: list[str] = []

    # THE GATED-SUITE FILTER, COMPUTED LAST AND FAILING OPEN INTO THE EMPTY
    # STRING. It reads the tier `decorate` has already settled and the same
    # file list every other path-keyed signal here reads, and it is the one
    # output key whose value is a nextest expression rather than a word — so
    # it is composed here, beside the notices that explain it, rather than in
    # `decorate`, which does no I/O and cannot open a source file.
    #
    # THE MEMBER MAP IS BEST-EFFORT. It supplies the PACKAGE name for a term's
    # binary id; without it the directory name stands in, which is the same
    # string for every member of this workspace and is checked by the local
    # verification the gate's own `--selftest` cannot do (a term that matches
    # no test excludes no test). A cargo that cannot run is therefore not a
    # reason to skip the gate, and not a reason to trust it either: the
    # `gated: … skipped` notices name every suite the run did not execute.
    try:
        gate_dir_of, _ = _members(root)
    except Exception as exc:  # noqa: BLE001 — the directory name stands in
        print(f"ci-filter: gated suites: no member map ({exc})", file=sys.stderr)
        gate_dir_of = None
    test_filter, gate_notices = gated_filter(root, files, out["TIER"], gate_dir_of)
    out["TEST_FILTER"] = test_filter
    notices.extend(gate_notices)
    eps_extra, eps_notices = eps_rows_filter(
        root, files, res["TIER"], out.get("SEEDS", ""), gate_dir_of
    )
    out["EPS_EXTRA"] = eps_extra
    notices.extend(eps_notices)

    for note in notices:
        print(f"ci-filter: {note}", file=sys.stderr)
    if args.notices:
        # Truncated even when empty: the relay `cat`s this file unconditionally,
        # and a stale one from an earlier invocation would announce a pin this
        # run does not have.
        with open(args.notices, "w") as fh:
            for note in notices:
                fh.write(f"ci-filter: {note}\n")

    for key, val in out.items():
        print(f"{key}={val}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
