#!/usr/bin/env bash
# rustc-test-crates-opt0.sh — the RUSTC_WORKSPACE_WRAPPER of the PR test
# job, of the jobs that build as it does (probe, closure, the drift check, the
# nightly's all-features suite and viewer's), and of local-scripts/test-fast.sh.
# The nightly's `app` build sets it with a list of its own (CAD_OPT0_ONLY).
#
# A workspace member's integration-test binary (`tests/all.rs`, which
# `scripts/gates/test-aggregation.sh` holds to one per member) and the
# unit-test harnesses of `topo`, `geom-brep` and `editor-core` build at
# opt-level 0 when cargo asked for 1. So do both of `mesh`'s test crates when
# cargo asked for 2, the level the root manifest's override gives that
# package. Every library (`mesh`'s stays at 2), every dependency, every other
# lib's unit-test harness, and any other package whose override asks for more
# than 1 keep the level cargo chose.
#
# WHY. An integration binary's build is mostly codegen of the kernel's
# generics at the scalars the suites drive (`Interval`, `Sym<_>`, `Dual<_>`),
# which no library instantiates and so none can share. The `f64` code the
# suites mostly run is shared from the libraries, which stay at opt 1. The
# measurement is in work/green/kernel-shard-long-pole-is-one-test-binary.md.
#
# A lib's unit-test harness recompiles the crate's own code, so at opt 0 its
# tests run that code unoptimized; what they call in other crates stays at
# opt 1. The harnesses here are the ones a PR to their crates waits
# on, and their fast sets stay under the 1 s bar (one 4-vCPU container;
# docs/LOCAL-BUILD-PERF.md, "Unit-test harnesses at opt 0"):
# topo's compiles in about 120 s against 327 s, geom-brep's in 46 s against
# 118 s, editor-core's in 42 s against 92 s. sweep's is too small to matter.
# `mesh`'s harness took 210 s at 2 and takes 11 s, its integration binary
# 226 s and 7 s (same file, "mesh's two test crates at opt 0"). Measure a
# harness's tests before adding it: a crate whose tests spend their time in
# its own f64 code loses.
#
# THE STACK. Kernel generics built at opt 0 keep a stack slot for every
# temporary, so their frames are several times larger than at opt 1:
# `topo`'s `split_edge_landing` at `Sym<Interval>` takes 538 KB, and the
# 78-frame stack of `trim_3_windows_interval`'s holed-cylinder row comes
# to 2.09 MB, over a Rust test thread's default 2 MiB. That row passes at
# opt 1 on 2 MiB and at opt 0 on 4 MiB, so the overflow is the cost of
# this wrapper, not the kernel's depth. Every place that sets this wrapper
# without CAD_OPT0_ONLY also sets RUST_MIN_STACK=8388608 (8 MiB, twice the
# measured need) for the test threads it runs. A row that pins a door's depth
# runs its subject on a stack of a stated size
# (`test_utils::own_thread::on_the_smallest_stack`), which RUST_MIN_STACK does
# not change.
#
# CAD_OPT0_ONLY, when set, is a space-separated list of test crates by their
# source (`crates/stl/tests/all.rs`, `crates/sweep/src/lib.rs` for a lib's
# unit-test harness). Those build at 0 whatever level cargo chose, and every
# other crate keeps cargo's. It is for a job whose build is worth optimizing
# except for the binaries that take minutes to compile and seconds to run
# (the nightly's `app` build). There the WHY above does not hold: rustc
# shares no generic out of a library at opt 2, so such a binary compiles the
# kernel's `f64` code over again, and at 0 runs its own slow copy. Measure its
# tests against libraries at the job's own level, and on the stack that job
# gives them: the nightly's has no RUST_MIN_STACK. CAD_OPT0_LOG gets no `kept`
# line from a list, and CAD_OPT0_MEMBERS wins where both are set. Cargo does not
# see this variable, so a changed list needs a clean target directory.
#
# CAD_OPT0_MEMBERS=1 builds every workspace member at 0, libraries and
# profile overrides included, for a job whose tests take seconds and whose
# build takes minutes (ci.yml's mesh budget row). The externals keep cargo's
# level, so they still come from the shared cache. Cargo does not see this
# variable: give such a build a target directory of its own.
#
# CAD_OPT0_LOG, when set, gets one line per binary named above:
# `rewrote <src>` or `kept <src> <cargo's opt-level>`. ci.yml's test job
# checks it against the binaries the build wrote, so a wrapper that stops
# applying (cargo no longer spelling `-C opt-level=1`, a level in the profile
# moving) leaves a `kept` line and goes red instead of silently costing the
# build again.
#
# rustc takes the last `-C opt-level`, so appending one overrides cargo's.
set -euo pipefail
rustc=$1
shift
test_crate=false
rewrite=false
src=
level=none
prev=
only=
for arg in "$@"; do
  case " ${CAD_OPT0_ONLY:-} " in
    *" $arg "*) only=$arg ;;
  esac
  case $arg in
    --test) test_crate=true ;;
    */tests/all.rs | crates/topo/src/lib.rs | crates/geom-brep/src/lib.rs | crates/editor-core/src/lib.rs | crates/mesh/src/lib.rs) src=$arg ;;
  esac
  case $prev/$arg in
    -C/opt-level=*) level=${arg#opt-level=} ;;
  esac
  prev=$arg
done
if [ "${CAD_OPT0_MEMBERS:-}" = 1 ] && [ "$level" != none ]; then
  exec "$rustc" "$@" -C opt-level=0
fi
if [ -n "${CAD_OPT0_ONLY:-}" ]; then
  if $test_crate && [ -n "$only" ]; then
    [ -z "${CAD_OPT0_LOG:-}" ] || echo "rewrote $only" >> "$CAD_OPT0_LOG"
    exec "$rustc" "$@" -C opt-level=0
  fi
  exec "$rustc" "$@"
fi
if $test_crate && [ -n "$src" ]; then
  # 1 is the test profile's. 2 is rewritten for `mesh` alone, whose override
  # in the root manifest asks for it.
  case $src:$level in
    *:1 | crates/mesh/*:2) rewrite=true ;;
  esac
  if $rewrite; then
    [ -z "${CAD_OPT0_LOG:-}" ] || echo "rewrote $src" >> "$CAD_OPT0_LOG"
    exec "$rustc" "$@" -C opt-level=0
  fi
  [ -z "${CAD_OPT0_LOG:-}" ] || echo "kept $src $level" >> "$CAD_OPT0_LOG"
fi
exec "$rustc" "$@"
