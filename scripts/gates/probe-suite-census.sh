#!/usr/bin/env bash
# probe-suite-census.sh — every `probe`-gated test suite is compiled by
# CI, and every sentence claiming so names the step that provides it.
#
# THE INVARIANT. `probe` (`geom_core::k_stats::Probe`) is an opt-in
# feature, so a `tests/*.rs` behind a `probe` cfg gate is invisible to
# every default row: it can rot into a build error, or out of existence,
# with the whole matrix green. This gate derives the census of such
# suites; `k-lint`'s *compile and list every probe-gated test target*
# step compiles exactly the crates it prints, and feeds each crate's test
# listing back to `--check-listing` below.
#
# WHY DERIVED AND NOT LISTED. The set of crates owning such suites is not
# a constant — it has grown four times — so a literal list in a workflow
# is a snapshot that goes stale silently, which is the same failure one
# level up. A crate that gains its first `probe` suite is covered by the
# next run, with nothing to remember.
#
# WHY THE PREDICATE IS THE CFG ATTRIBUTE, AND WHY IT IS NOT VERBATIM.
# Matching a MENTION of the feature is wrong: a doc comment naming it is
# not a gate, and the substring form let prose satisfy the floor below —
# including prose describing this very mechanism. Requiring the ATTRIBUTE
# form is what makes the census a statement about what compiles rather
# than about what is written. Requiring it VERBATIM is the same mistake
# from the other side, which is case 2 below: the condition is therefore
# matched anywhere inside the attribute's parentheses, so `all(…)`,
# `any(…)` and conjunctions count.
#
# AND WHY IT READS A VIEW RATHER THAN THE FILE. Prose is kept out by
# `lib.sh`'s reader, not by an anchor: the census scans the
# `code_and_literals` view (comments stripped, string literals kept),
# which is the view a needle CONTAINING a literal wants and the third of
# `test_utils::source`'s three. The anchors that did that job before
# charged for it — a gate line with a trailing comment was invisible,
# and a gate line commented out inside a `/* … */` block was counted —
# and both are fixtures below now.
#
# THREE WAYS A COUNTED GATE CAN GO UNCOVERED, AND WHAT ANSWERS EACH. The
# predicate above is one of them; naming the other two is the point.
#
#   1. MISSPELT (`feature = "prboe"`) — the COMPILER'S, not this gate's.
#      Cargo emits `--check-cfg` per declared feature, so `unexpected_cfgs`
#      fires on an unknown VALUE even where the condition is false and the
#      module is stripped, and a `-D warnings` clippy row makes it an
#      error. That row is part of this gate's coverage argument, so it is
#      checked below rather than assumed.
#
#   2. UNCOUNTED — a correct compound gate the predicate had no vocabulary
#      for, whose crate therefore never entered the derived list. The
#      widening above is the answer.
#
#   3. COUNTED BUT NEVER BUILT — undecidable from the gate line, and the
#      case this gate once got WRONG. Whether `all(feature = "probe",
#      feature = "X")` compiles depends on the crate's manifest, not on
#      the gate: `crates/{topo,sweep}/Cargo.toml` carry SELF
#      DEV-DEPENDENCIES enabling `test-support` and `sweep-testing`, so
#      those gates DO compile, while `budget` does not. Nor
#      can a line-reader tell `all` from `any`, or a required feature from
#      a negated one. So this half is BEHAVIOURAL: `--check-listing` reads
#      what the compiler built.
#
# WHERE THE BEHAVIOURAL HALF IS SPLIT, AND WHY THERE. The cargo run stays
# in the workflow beside the compile loop that already consumes
# `--crates`; what arrives here is its `--list` OUTPUT, on stdin. The
# deciding half therefore keeps `--root` and a `--selftest` whose fixture
# is TEXT, not a compilable workspace — which is why it costs no fixture
# build. It was adopted on correctness: it is the only mechanism that
# accepts a `test-support` gate and refuses one on a feature the probe
# loop does not enable, both checked by planting when it was adopted.
#
# ITS COST IS SMALL, AND BOUNDED RATHER THAN KNOWN. The marginal is the
# link `--test all -- --list` needs, which the sweep two steps later pays
# anyway. Hosted, `k-lint`'s two probe steps summed 196 s and 212 s over
# two runs WITHOUT this half, and 219 s TWICE with it. So the delta is
# +7 s to +23 s, and most of that range is the no-listing arm's own
# spread (16 s) rather than the change. A fifth run priced the
# arrangement that TYPE-CHECKS and then builds at 271 s, which is why the
# step builds directly instead. **These numbers have no guard and cannot
# get one**: nothing in the repo records `k-lint` step times
# (`rebuild-latency` measures kernel rebuilds), and a threshold over
# runner-to-runner variance would fire on weather. They are a decision's
# dated, sourced evidence, not a baseline — a taker who needs them
# re-measures.
#
# WHAT READING A VIEW COSTS, AS A DATED READING AND NOT AS A CLAIM
# ABOUT TODAY. Lexing every `crates/*/tests/**.rs` is the whole of the
# difference, and it lands on EVERY MODE THAT READS THE CENSUS, not
# only on the real pass. Best of three, 2026-09-06, 4-core container at
# load average ~0.8, `mawk`, against the same tree before the
# conversion:
#
#   real pass             0.29 -> 2.42     `discipline`
#   --crates              0.05 -> 1.11     k-lint, dev-probe row
#   --check-listing CRATE 0.07 -> 1.18     k-lint, once PER CRATE (6)
#   --suites              0.06 -> 1.05     not called by CI today
#   --selftest           17.99 -> 21.32    three jobs
#   --citations           0.03 -> 0.06     unchanged, and NOT an
#                                          accident: `--citations` and
#                                          `--check-executed` return
#                                          before `census_read_code`,
#                                          so neither reads the view.
#
# WHERE THAT ADDS UP: the dev-probe row calls `--crates` once and
# `--check-listing` once per censused crate, so about +7 s in a job
# whose two probe steps already sum to ~220 s; `discipline` pays +2 s
# on the pass and +3 s on the self-test; `mirror` pays the self-test
# only. No job these steps run in carries a `timeout-minutes`, so no
# budget is at risk and this is a statement about wall clock, not
# about a threshold. Every other gate in the directory
# is unmoved to two decimal places (0.02–0.52 s).
#
# There is NO PREFILTER between the file list and the reader,
# deliberately: one on the raw text would be sound only under an
# argument about what a comment can sit inside, and this gate would
# then be as fast as it was and blind in a way its fixtures do not
# reach. A taker who needs the numbers re-measures.
#
# WHAT THE PREDICATE CANNOT MATCH, stated because the previous one's blind
# spot was not: a gate split across lines (the reader emits one record
# per line, and `[^]]` holds a match inside one attribute); a gate
# reached through `cfg_attr` or a macro; and
# `cfg(not(feature = "probe"))`, counted though it means the opposite — an
# over-count, and the harmless direction, since such a file compiles under
# the DEFAULT rows. AND WHAT IT MATCHES THAT IS NOT A GATE, which is what
# keeping literals costs: a RAW string literal spelling the attribute
# verbatim (`r#"#![cfg(feature = "probe")]"#`) is counted, because the
# view keeps it and its inner quotes are unescaped. An ORDINARY literal
# cannot — Rust escapes its inner quotes, so the view carries
# `feature = \"probe\"`, which this needle does not match, and the clean
# fixture plants one. WHAT THE LISTING HALF CANNOT SEE: a counted suite
# declaring no `#[test]` of its own lists nothing and is reported missing.
# None exists today; the remedy if one arrives is a test or a de-count,
# never an exception list — that would be the second roster this
# directory exists to avoid.
#
# Usage: --selftest | --crates (bare crate names, for the compile loop)
# | --suites (`<crate><TAB><module>` rows) | --check-listing CRATE
# (read a `--test all -- --list` listing on stdin and assert every
# counted suite of CRATE is in it) | --executed (the executed-set roster,
# `<mode><TAB><crate><TAB><module><TAB><floor>`) | --check-executed (read
# the sweep's `<mode><TAB><crate><TAB><module><TAB><passed>` tally on
# stdin and assert every rostered row RAN) | --root DIR | no args
# (report).
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

GATE_SCAN_NOUN="probe-gated test suite"

# `<crate>:<suites>` — the crates whose probe coverage was argued for,
# and the suite count each had when it was. Not the type-check loop's
# crate list: that is derived. This is the floor beneath it.
CENSUS_FLOOR=(editor-core:2 geom-brep:4 geom-core:1 profile:4 sweep:2 topo:5)

# THE EXECUTED SET, AND WHY IT NEEDS A FLOOR OF ITS OWN. `CENSUS_FLOOR`
# above is a floor on what COMPILES, and compiling is not running: a
# probe suite can be censused, listed, and still assert nothing on any
# merge. What nothing asserted was the SET OF CALLS the sweep makes.
#
# KEYED ON TESTS THAT RAN, NEVER ON REACHABILITY, and the distinction is
# the whole point. The obvious floor — every censused suite is named by
# some filter the sweep passes — is unsound here, and unsound in a way
# that reproduces the defect it would close: `k_probe_sweep.sh`'s
# `run_dump` passes `--ignored`, so a filter naming a suite whose tests
# carry no `#[ignore]` SELECTS it and runs NOTHING. Reachability would
# score such a suite covered while it is inert.
#
# THE MODE IS PART OF THE KEY, for the same reason one level down.
# `--ignored` and the default selection run DISJOINT halves of a suite,
# so a roster keyed on the module alone cannot tell "the dump ran" from
# "the pins ran" — and the pins were the half that never ran.
#
# AND A FLOOR ALONE STILL LEAVES THE SAME HOLE ONE STEP FURTHER IN. It
# catches a suite that stops running; it cannot catch a suite that GROWS
# a test no rostered selection reaches — append a plain `#[test]` to a
# module rostered only under `ignored` and every count stays met while
# the new test never runs. So the roster is not the whole check: see
# THE COMPLEMENT RULE in `census_check_executed`, which closes the set
# exactly, from the runner's own skipped-test count.
#
# `<mode>:<crate>:<module>:<tests>` — the probe suites CI executes and
# the number of tests each ran under that selection when its execution
# was argued for. A FLOOR, deliberately: growth is caught by the
# complement rule, not here, so these do not have to be maintained
# upward. Every rostered suite needs a `plain` row even when that
# selection runs nothing, because that row is what reports the
# complement.
RUN_FLOOR=(
  ignored:editor-core:m10_3_driver_k_probe_interval:1
  # Two, not one: the dump and the Probe-vs-f64 differential do
  # different jobs, and the differential only asserts, so the complement
  # rule cannot see it deleted (both of its counts drop by one).
  ignored:editor-core:m4_pr8_k_probe:2
  ignored:sweep:k_report:1
  plain:editor-core:assemble_one_local_battery:1
  plain:editor-core:intent_s3_c_mates:19
  plain:editor-core:m10_3_driver_k_probe_interval:1
  plain:editor-core:m10_p_fence:2
  plain:editor-core:m4_pr8_k_probe:1
  plain:editor-core:m5_pr5_corpus_probe:1
  plain:editor-core:parallel_node_map_probe:1
  plain:editor-core:parts_entered_before_the_map:3
  plain:geom-brep:m8_f67_r1_probes:8
  plain:geom-brep:rim_dim_review_probes:2
  plain:geom-brep:rim_dim_scale_twins:6
  plain:geom-brep:span_meter_dim_twins:5
  plain:geom-core:certified_door:6
  plain:geom-core:k_stats_doors:2
  plain:geom-core:m10_7_r1_retag_probe:1
  plain:geom-core:m10_7_r2_sym_probes:18
  plain:geom-core:review_bound_side:3
  plain:geom-core:sym11_witness_kind_rows:6
  plain:mesh:k_funnel_composition:2
  plain:profile:review_m2_pr2_probe:2
  plain:profile:review_s2_probe:1
  plain:profile:scalar_channels_probe:4
  plain:profile:validate_ok_probe:1
  # Four: the file has held four tests since this floor was written on
  # 2026-12-02 (strut), one of them `probe`-gated, and every nightly from
  # 12-12 that was read found four executed against the five written here.
  plain:sweep:blend_junction_verdict:4
  plain:sweep:contact_edge_must_carry:6
  plain:sweep:k_report:0
  plain:sweep:must_carry_rule:10
  plain:sweep:r1_lane0_e2e:2
  plain:sweep:ray_wall_margin_twins:2
  plain:sweep:review_chamfer_r1_probes:7
  plain:sweep:review_contact_edge_must_carry_r1_probes:5
  plain:sweep:review_contact_edge_must_carry_r2_probes:6
  plain:sweep:review_must_carry_rule_r1_probes:4
  plain:sweep:review_fillet_e1_probes:4
  plain:sweep:review_ring_clearance_r1_probes:7
  plain:sweep:side_reader_aims_ask_nothing:2
  plain:sweep:sym11_far_placement_rows:3
  plain:sweep:thread_count_probe_populations:1
  plain:sweep:tilted_sphere_pair_k_rows:1
  plain:topo:lane0_r2_probes:6
  plain:topo:probe_census:1
  plain:topo:probe_s5_sectors:1
  plain:topo:review_m3_pr2:9
  plain:topo:rim_dim_boolean_twins:1
  plain:topo:rim_dim_review_probes:2
  plain:topo:stated_general_image_mint:11
)

# EVERY CENSUSED SUITE DECLARES WHICH SIDE IT IS ON. What the executed
# set was missing was never only a floor: a suite's disposition was
# decided by a filter nobody read, and both dispositions are defensible
# while being decided by accident is not. So a censused suite is either
# in `RUN_FLOOR` above or says so in its own header, and never both.
#
# TWO SENTENCES, BECAUSE THE CENSUS COUNTS FILES AND A DISPOSITION IS A
# PROPERTY OF TESTS. Most probe suites carry a whole-file `#![cfg(…)]`,
# so nothing in them runs. Two do not: `topo/tests/review_m3_pr2.rs`
# gates one block inside one of ten tests and
# `geom-core/tests/k_stats_doors.rs` gates one test of two — their
# ungated halves run on EVERY merge, and a blanket "this suite is not
# executed" is flatly false in them. The gate therefore picks the
# sentence by the cfg FORM it found and refuses the other one, so the
# false blanket cannot be written rather than merely being fixed once.
FILE_NOT_RUN_MARKER='NO TEST IN THIS FILE IS EXECUTED BY CI'
ITEM_NOT_RUN_MARKER='ITS PROBE-GATED CODE IS NOT EXECUTED BY CI'
# Matched only in a `//!` line, for the reason the cfg predicate below is
# matched only as an attribute: the claim is what the FILE SAYS TO A
# READER, and a string literal or an inline comment mentioning the
# sentence is not that. Neither has regex metacharacters, and neither is
# a substring of the other, so each doubles as its own pattern and the
# wrong one is detectable.

# The sweep's own wiring. Without it the floor above is removable by
# deleting one line from a script no gate reads — or, worse, by putting a
# `#` in front of it, which is why the call is matched against the script
# with its comment lines stripped. An unstripped grep is the same defect
# the census predicate above was hardened against, one file over.
SWEEP_SCRIPT=scripts/k_probe_sweep.sh
SWEEP_CHECK_RE='probe-suite-census\.sh[^|]*--check-executed'

# The step whose existence the sentences below cite. #706's
# `release-corruption` job carries the same defence for the same reason:
# renaming the step would otherwise leave every one of them quietly
# false, and a claim citing a mechanism nobody checks is how the
# sentences this gate now guards came to be wrong in the first place.
#
# THIS HALF (`--citations`) RUNS IN NO CI JOB. Its inputs are prose —
# two crate headers and the K-REPORT runbook — and it runs by hand.
CITED_STEP='compile and list every probe-gated test target'

# LIVE CLAIMS. Each of these says, in the present tense, what CI does to
# probe-gated suites; each is false the moment the step is renamed.
CITING_FILES=(
  crates/topo/tests/probe_s5_sectors.rs
  crates/sweep/tests/k_report.rs
  docs/K-REPORT.md
)

# NOT LIVE CLAIMS, and the reason this list exists at all. A dated scan
# or a milestone log RECORDS what CI did on the day it was written; the
# step name in it is history and stays correct when the step is renamed.
# A living register under `docs/` used to sit in CITING_FILES, which made
# a document every concurrent lane edits daily into a hard CI dependency
# on a literal string: archiving or reorganising it would have reddened
# the build for a reason its diff could not explain. The argument is
# about a document's rate of change, not its size. Removing it is not narrowing the guard: the rename
# it exists to catch is caught by the `ci.yml` check below, which is the
# load-bearing half, and by the four live claims above.
#
# `docs/` IS EXEMPT AS A TREE, and that is the deliberate half of the
# trade. The first version exempted named patterns — dated scans, track
# logs, milestone plans — which left `docs/prompts/`, `docs/REVIEW-*.md`
# and every future document quoting the step name as a hard CI failure
# on EVERY tier, in a directory four concurrent tracks write to daily.
# That replaced one literal-string dependency with a wider one. What
# survives is the claim worth having: a citation in CODE or in CI —
# `crates/`, `scripts/`, `local-scripts/`, `.github/` — is a live claim
# about a mechanism and must be registered. `docs/K-REPORT.md` stays a
# registered live claim below because it is the runbook a reader is sent
# to; the rest of `docs/` is record, and a record naming a step by the
# name it had is not false when the step is renamed.
#
# WHAT THIS GIVES UP, plainly: a NEW document that cites the step and
# later goes stale is not caught. The load-bearing check against the
# rename — that ci.yml still carries a step of this name — is unaffected.
#
# Shell globs, matched against the repo-relative path; `*` matches `/`.
# `work/*` IS EXEMPT ON THE SAME ARGUMENT AS `docs/*`, and it is the
# tracker rather than a document tree: an item file is a DATED FINDING,
# and a finding that quoted the step name on the day it was written
# stays true when the step is renamed — the finding is history the
# moment it is filed. It is also the tree where a closed issue's note
# most naturally quotes the step it was about, which is exactly how
# this exemption came to be needed (the four k-probe items, 2026-09-03).
CITATION_EXEMPT=(
  '.github/workflows/ci.yml'                # the step itself
  'scripts/gates/probe-suite-census.sh'     # this gate
  'docs/*'                                  # records, plans, prompts, logs
  'work/*'                                  # the tracker: dated findings
)

# The clippy row that makes a misspelt cfg gate a hard error.
# `--all-targets` is what compiles the `tests/all.rs` aggregate at all,
# and `-D warnings` is what promotes `unexpected_cfgs`. The scope clause
# is matched too, but claim only what it gives: `cargo_scope` is
# `--workspace` on TIER=all and `-p a -p b …` on a narrower tier
# (`ci-filter.py`), so what this pins is that the row is SCOPED BY THE
# FILTER rather than hand-pinned — not that every crate is linted on
# every run. A new suite lands in its own crate's scope either way.
CLIPPY_ROW_RE='cargo clippy .*(cargo_scope|\$SCOPE).*--all-targets.*-D warnings'
# The other way to re-open the hole: silence the lint at the site.
CFG_LINT_SILENCED_RE='(allow|expect)\(unexpected_cfgs\)|unexpected_cfgs[[:space:]]*=[[:space:]]*"allow"'

CENSUS_CRATES=false
CENSUS_CITATIONS=false
CENSUS_SUITES=false
CENSUS_EXECUTED=false
CENSUS_CHECK_EXECUTED=false
CENSUS_LISTING=
gate_args=()
want_crate=false
for a in "$@"; do
  if [ "$want_crate" = true ]; then CENSUS_LISTING=$a; want_crate=false; continue; fi
  case "$a" in
    --crates) CENSUS_CRATES=true ;;
    --citations) CENSUS_CITATIONS=true ;;
    --suites) CENSUS_SUITES=true ;;
    --executed) CENSUS_EXECUTED=true ;;
    --check-executed) CENSUS_CHECK_EXECUTED=true ;;
    --check-listing) want_crate=true ;;
    *) gate_args+=("$a") ;;
  esac
done
if [ "$want_crate" = true ]; then
  printf 'usage: %s --check-listing CRATE < listing\n' "$0" >&2; exit 2
fi
gate_parse_args ${gate_args[@]+"${gate_args[@]}"}

# The cfg ATTRIBUTE, file-level or per-item — both spellings are live
# (`crates/topo/tests/review_m3_pr2.rs` gates a single test) — with the
# `probe` condition anywhere inside its parentheses.
#
# NOT ANCHORED TO THE WHOLE LINE, because it no longer has to be. The
# needle CONTAINS A STRING LITERAL, so the census reads its files
# through `lib.sh`'s `code_and_literals` view (comments stripped,
# literals kept) — the one of `test_utils::source`'s three views this
# needle wants. Prose is then gone before the matcher runs, which is
# what the anchors were for, and their price is gone with them: a gate
# line carrying a TRAILING COMMENT is counted, and a gate line sitting
# in a `/* … */` block is not. `[^]]` in place of `.` keeps the match
# inside one attribute, which is what the closing anchor also did.
PROBE_GATE_RE='#!?\[cfg\([^]]*feature = "probe"[^]]*\)\]'
# The WHOLE-FILE spelling of the same predicate, derived from it rather
# than written again: the disposition half needs to tell "no test in this
# file runs" from "one item is gated and the rest run", and two hand-kept
# regexes for one shape drift.
FILE_GATE_RE=${PROBE_GATE_RE/'#!?'/'#!'}

# THE CENSUSED TREES, READ ONCE. `code_and_literals` records for every
# `crates/*/tests/**.rs`, in the `FILE:LINE:TEXT` shape `grep -rn`
# emits, held in one variable because both predicates below ask the same
# text a different question and a second read is a second answer.
# `find`'s stderr stays suppressed: its only failure here (no
# crates/*/tests) is diagnosed loudly by the guard the gate runs before
# calling this.
CENSUS_CODE=
census_read_code() {
  local -a candidates=()
  local c
  mapfile -t candidates < <(find crates/*/tests -type f -name '*.rs' 2>/dev/null | sort)
  CENSUS_CODE=
  [ "${#candidates[@]}" -gt 0 ] || return 0
  # THE PREFIX CUT BELOW IS ONLY SOUND WHILE A PATH CARRIES NO COLON, so
  # that is CHECKED and not asserted: `FILE:LINE:TEXT` is cut at the
  # first `:<digits>:`, and a path holding one would hand every
  # downstream check a truncated name — a file reported as censused
  # under a name that is not its own, and a rostered suite reported
  # missing. A filesystem allows the character; nothing else here does.
  for c in "${candidates[@]}"; do
    case $c in
      *:*) gate_error "$(gate_name): $c is a censused test path containing a colon, and this gate cuts the shared reader's \`FILE:LINE:\` prefix at the first one — so the path it would report is not the path it read. Rename the file"
           exit 1 ;;
    esac
  done
  # A file, not a shell variable: a view this size is copied into every
  # matcher that reads it from one.
  CENSUS_CODE=$GATE_VIEW_FILE.code
  gate_rust_code --keep-literals "${candidates[@]}" > "$CENSUS_CODE"
}

# The files whose code carries a gate matching $1, one path per line.
# The matcher runs through `gate_grep` (lib.sh): exit 1 is an empty
# census, which the caller diagnoses; anything else is grep saying it
# could not search, which must end the gate rather than read as an empty
# tree. `sed` cuts the reader's `FILE:LINE:` prefix at the first
# `:<digits>:`, which `census_read_code` has proved is the separator.
census_gated_files() {
  [ -n "$CENSUS_CODE" ] || return 0
  gate_grep -E "$1" < "$CENSUS_CODE" |
    sed 's/:[0-9][0-9]*:.*$//' | sort -u
}
census_files() { census_gated_files "$PROBE_GATE_RE"; }

census_tally() {
  sed 's|^crates/\([^/]*\)/tests/.*|\1|' | sort | uniq -c |
    while read -r n c; do printf '%s %s\n' "$c" "$n"; done
}

# THE CITATION HALF, sited in the `mirror` job. Sentences in the tree
# describe what CI does to these suites; nothing else greps for the step
# that makes them true, so renaming it would leave all of them quietly
# false — the exact shape that let their predecessors rot.
census_citations() {
  local rc=0 entry hit pat exempt
  if [ ! -f .github/workflows/ci.yml ]; then
    gate_error "$(gate_name): .github/workflows/ci.yml does not exist under $PWD — the cited step cannot be checked"
    exit 1
  fi
  grep -qF "$CITED_STEP" .github/workflows/ci.yml ||
    { gate_error "$(gate_name): .github/workflows/ci.yml has no step named \`$CITED_STEP\`, which ${#CITING_FILES[@]} files cite as their mechanism"; rc=1; }

  for entry in "${CITING_FILES[@]}"; do
    [ -f "$entry" ] || { gate_error "$(gate_name): $entry is gone; it cited CI's \`$CITED_STEP\` step. Move the citation with the file or drop it from CITING_FILES deliberately"; rc=1; continue; }
    grep -qF "$CITED_STEP" "$entry" ||
      { gate_error "$(gate_name): $entry no longer names CI's \`$CITED_STEP\` step, but describes what CI does to probe-gated suites. Re-cite the step or rewrite the claim"; rc=1; }
  done

  # COMPLETENESS, so the list above cannot silently go stale. A hand
  # list of claim sites is a roster, and an unchecked roster drifts:
  # every file in the tree that names the step is either a live claim
  # (in CITING_FILES) or declared history (CITATION_EXEMPT). A new
  # citation lands visible instead of unguarded.
  while IFS= read -r hit; do
    hit=${hit#./}
    for entry in "${CITING_FILES[@]}"; do
      [ "$hit" = "$entry" ] && continue 2
    done
    exempt=false
    for pat in "${CITATION_EXEMPT[@]}"; do
      # shellcheck disable=SC2053
      [[ $hit == $pat ]] && { exempt=true; break; }
    done
    [ "$exempt" = true ] && continue
    gate_error "$(gate_name): $hit names CI's \`$CITED_STEP\` step but is neither a live claim this gate keeps true (CITING_FILES) nor declared history (CITATION_EXEMPT). A citation nobody checks is how the sentences this gate guards became false in the first place — add it to one list or the other, with the reason"
    rc=1
  # `gate_grep` although the status cannot cross a process substitution:
  # the marker it leaves is what `gate_ok` below refuses to print over,
  # so a completeness scan that could not run cannot end in a green.
  done < <(gate_grep -rlF "$CITED_STEP" . \
             --exclude-dir=.git --exclude-dir=target --exclude-dir=node_modules \
             | sort)

  [ "$rc" -eq 0 ] || exit 1
  GATE_SCAN_FILES=${#CITING_FILES[@]}
  GATE_SCAN_NOUN='citing file'
  gate_ok "every live claim about the probe type-check loop names the \`$CITED_STEP\` step that ci.yml still carries, and no undeclared citation of it exists in the tree"
}

# THE EXECUTED HALF, sited on the sweep's own output. Its input is the
# `N passed` line `cargo test` prints for each invocation
# `scripts/k_probe_sweep.sh` makes, tallied as
# `<mode><TAB><crate><TAB><module><TAB><passed>`. A count of tests that
# RAN is the only reading that can tell a covered suite from a selected
# and inert one, which is the case a reachability floor gets wrong.
census_check_executed() {
  local rc=0 tally bad entry mode crate module want rows have suite ign ran_ign
  tally=$(cat)
  if [ -z "${tally//[[:space:]]/}" ]; then
    gate_error "$(gate_name): the executed-set tally is EMPTY — the sweep recorded no invocation at all. A sweep that ran nothing produces exactly this, so it is a failure and not a clean run"
    exit 1
  fi
  bad=$(printf '%s\n' "$tally" | awk -F'\t' 'NF && (NF != 5 || $4 !~ /^[0-9]+$/ || $5 !~ /^[0-9]+$/) { printf "  line %d: %s\n", NR, $0 }')
  if [ -n "$bad" ]; then
    gate_error "$(gate_name): the executed-set tally has unreadable rows; the shape is \`<mode><TAB><crate><TAB><module><TAB><passed><TAB><ignored>\`"
    printf '%s\n' "$bad" >&2
    exit 1
  fi

  for entry in "${RUN_FLOOR[@]}"; do
    mode=${entry%%:*}; entry=${entry#*:}
    crate=${entry%%:*}; entry=${entry#*:}
    module=${entry%%:*}; want=${entry##*:}
    rows=$(census_tally_rows "$tally" "$mode" "$crate" "$module" | wc -l | tr -d ' ')
    if [ "$rows" -eq 0 ]; then
      gate_error "$(gate_name): the sweep never invoked $crate's \`$module\` under the \`$mode\` selection, so nothing in it ran. RUN_FLOOR is the executed set; a call dropped from $SWEEP_SCRIPT reads exactly like this. Restore the call, or drop the row from RUN_FLOOR and give the suite its unrun declaration"
      rc=1
      continue
    fi
    have=$(census_tally_max "$tally" "$mode" "$crate" "$module" 4)
    if [ "$have" -lt "$want" ]; then
      gate_error "$(gate_name): $crate's \`$module\` was SELECTED under the \`$mode\` selection and executed $have test(s), below the $want its execution was argued for. Selection is not execution: a \`--ignored\` filter over a suite whose tests carry no \`#[ignore]\` matches the module and runs none of it, and a floor that read reachability would have called this covered"
      rc=1
    fi
  done

  # THE COMPLEMENT RULE, which is what closes the SET rather than pinning
  # its floor. Every rostered suite is invoked once under the DEFAULT
  # selection, which runs all of its plain `#[test]`s and reports how many
  # `#[ignore]`d ones it skipped. That skipped count must equal what the
  # `--ignored` selection actually ran. So:
  #
  #   plain.passed   — every non-ignored test in the suite, by construction
  #   plain.ignored  — exactly the ones the default selection did not run
  #   ignored.passed — what the `--ignored` invocation did run
  #
  # and `plain.ignored == ignored.passed` says the two halves cover the
  # suite with nothing left over. WITHOUT IT A FLOOR IS NOT ENOUGH: append
  # a plain `#[test]` to a module rostered only under `ignored` and every
  # floor stays met while the new test never runs — this row's own defect,
  # one selection further in. Neither number comes from a predicate over
  # the source; both are the runner's own.
  while IFS= read -r suite; do
    [ -n "$suite" ] || continue
    crate=${suite%%/*}; module=${suite#*/}
    rows=$(census_tally_rows "$tally" plain "$crate" "$module" | wc -l | tr -d ' ')
    if [ "$rows" -eq 0 ]; then
      gate_error "$(gate_name): $crate's \`$module\` is rostered as executed but the sweep never invoked it under the DEFAULT selection, so nothing knows which of its tests the \`--ignored\` half left behind. Every rostered suite owes a \`plain\` row — that row is where the complement is counted, even when it runs no test"
      rc=1
      continue
    fi
    ign=$(census_tally_max "$tally" plain "$crate" "$module" 5)
    ran_ign=$(census_tally_max "$tally" ignored "$crate" "$module" 4)
    if [ "$ign" -ne "$ran_ign" ]; then
      gate_error "$(gate_name): $crate's \`$module\` has $ign \`#[ignore]\`d test(s) the default selection skipped, and the \`--ignored\` selection ran $ran_ign of them. A test in a rostered suite that no rostered selection reaches is exactly the state this floor exists to end — add the missing invocation to $SWEEP_SCRIPT and its row to RUN_FLOOR, or drop the \`#[ignore]\`"
      rc=1
    fi
  done < <(printf '%s\n' "${RUN_FLOOR[@]}" | awk -F: '{ print $2"/"$3 }' | sort -u)

  # THE OTHER DIRECTION, so the roster is a roster and not a sample. A
  # suite CI executes but does not roster can be dropped again silently.
  while IFS=$'\t' read -r mode crate module _; do
    [ -n "$crate" ] || continue
    for entry in "${RUN_FLOOR[@]}"; do
      [ "${entry%:*}" = "$mode:$crate:$module" ] && continue 2
    done
    gate_error "$(gate_name): the sweep executed $crate's \`$module\` under the \`$mode\` selection, and RUN_FLOOR does not roster it. An execution nobody rostered is one nobody will notice the loss of — add it with the count it runs today"
    rc=1
  done < <(printf '%s\n' "$tally" | awk -F'\t' 'NF==5 && $4+0 > 0' | sort -u)

  [ "$rc" -eq 0 ] || exit 1
  GATE_SCAN_FILES=${#RUN_FLOOR[@]}
  GATE_SCAN_NOUN='rostered probe-suite execution'
  gate_ok "every rostered probe-suite execution ran at or above its floor and the two selections cover each suite with nothing left over, counted from the test runner's own passed and ignored lines rather than from what a filter could have matched"
}

# The tally rows for one invocation, and the largest value of one column
# across them — the ε loop repeats an `--ignored` invocation three times,
# so a maximum is the count that invocation achieves.
census_tally_rows() {
  printf '%s\n' "$1" | awk -F'\t' -v m="$2" -v c="$3" -v s="$4" 'NF==5 && $1==m && $2==c && $3==s'
}
census_tally_max() {
  census_tally_rows "$1" "$2" "$3" "$4" |
    awk -F'\t' -v k="$5" '{ if ($k+0 > x) x = $k+0 } END { print x+0 }'
}

gate() {
  local files tally rc=0 entry want n have silenced hosted
  local suite crate rest listed missing suites
  local rostered file_gated dcrate dmod marked mismarked rmod want_marker other_marker shape sweep_live

  if [ "$CENSUS_CITATIONS" = true ]; then
    census_citations
    return 0
  fi

  if [ "$CENSUS_CHECK_EXECUTED" = true ]; then
    census_check_executed
    return 0
  fi

  # A CENSUS THAT SCANNED NOTHING IS NOT A PASS. `crates/*/tests` is a
  # glob; with no match `find` is handed the literal, prints nothing, and
  # an empty answer looks exactly like a clean one.
  if ! find crates/*/tests -maxdepth 0 -type d >/dev/null 2>&1; then
    gate_error "$(gate_name): no crates/*/tests under $PWD — the census scanned nothing, which is not a pass"
    exit 1
  fi

  census_read_code
  files=$(census_files)
  if [ -z "$files" ]; then
    gate_error "$(gate_name): no crates/*/tests file carries a \`probe\` cfg gate under $PWD. Either every probe-gated suite is gone, or the gate spelling changed and this predicate no longer matches it. Both mean the type-check loop covers NOTHING, so this is a failure and not a clean tree."
    exit 1
  fi

  tally=$(printf '%s\n' "$files" | census_tally)

  for entry in "${CENSUS_FLOOR[@]}"; do
    want=${entry%%:*}; n=${entry##*:}
    have=$(printf '%s\n' "$tally" | awk -v c="$want" '$1==c {print $2}')
    have=${have:-0}
    if [ "$have" -lt "$n" ]; then
      gate_error "$(gate_name): $want carries $have probe-gated test suite(s), below the $n its coverage was argued for. A suite deleted, renamed, or re-gated onto a feature this predicate cannot see reads exactly like this. If the drop is intended, lower it in CENSUS_FLOOR deliberately; do not let the loop quietly stop covering it."
      rc=1
    fi
  done
  [ "$rc" -eq 0 ] || exit 1

  if [ "$CENSUS_CRATES" = true ]; then
    printf '%s\n' "$tally" | cut -d' ' -f1
    return 0
  fi

  if [ "$CENSUS_EXECUTED" = true ]; then
    printf '%s\n' "${RUN_FLOOR[@]}" | tr ':' '\t'
    return 0
  fi

  # `<crate><TAB><module>`. The module is the file stem because the
  # aggregator declares it that way (`#[path = "x.rs"] mod x;`), which is
  # what `test-aggregation.sh` keeps true. A suite NESTED under `tests/`
  # would need its parent module too, so it is refused rather than
  # mis-reported: none is nested today.
  if [ "$CENSUS_SUITES" = true ] || [ -n "$CENSUS_LISTING" ]; then
    suites=$(
      while IFS= read -r suite; do
        crate=${suite#crates/}; crate=${crate%%/*}
        rest=${suite#crates/*/tests/}
        case $rest in
          */*) gate_error "$(gate_name): $suite is a probe suite nested under tests/, and the module a listing names is the file stem alone. Flatten it, or teach --suites the nesting"
               exit 1 ;;
        esac
        printf '%s\t%s\n' "$crate" "${rest%.rs}"
      done <<<"$files"
    )
  fi
  if [ "$CENSUS_SUITES" = true ]; then
    printf '%s\n' "$suites"
    return 0
  fi

  # THE BEHAVIOURAL HALF. Given a `cargo test -p CRATE --features probe
  # --test all -- --list` listing on stdin, every suite this census
  # counted for CRATE must appear in it. A counted file that compiles
  # under no configuration the loop builds lists nothing, and that is the
  # only way to tell it from one that does — the gate line cannot say.
  if [ -n "$CENSUS_LISTING" ]; then
    listed=$(sed -n 's/^\([A-Za-z0-9_]*\)::.*/\1/p' | sort -u)
    if [ -z "$listed" ]; then
      gate_error "$(gate_name): the listing for $CENSUS_LISTING named no test at all. A listing that matched nothing is not a pass — check that the crate builds its \`all\` target under \`--features probe\`"
      exit 1
    fi
    missing=$(
      printf '%s\n' "$suites" |
        awk -F'\t' -v c="$CENSUS_LISTING" '$1==c {print $2}' |
        while IFS= read -r m; do
          [ -n "$m" ] || continue
          grep -qx "$m" <<<"$listed" || printf '%s ' "$m"
        done
    )
    if [ -n "$missing" ]; then
      gate_error "$(gate_name): $CENSUS_LISTING counts these as probe suites, but \`--features probe\` built no test from them: $missing. The census reads the gate LINE; a gate can be spelled correctly and still be true under no configuration CI runs — a second feature the probe loop does not enable (\`budget\`; \`test-support\` and \`sweep-testing\` ARE enabled, by the crate's self dev-dependency), or a non-feature condition false on every runner. Fix the gate, give the suite a test, or stop counting the file"
      exit 1
    fi
    GATE_SCAN_FILES=$(printf '%s\n' "$suites" | awk -F'\t' -v c="$CENSUS_LISTING" '$1==c' | wc -l | tr -d ' ')
    gate_ok "every probe suite $CENSUS_LISTING counts was built and listed under \`--features probe\`"
    return 0
  fi

  # THE DISPOSITION HALF. A censused suite is EXECUTED (rostered in
  # RUN_FLOOR, floored by --check-executed) or DECLARED UNRUN in its own
  # header, and never both. The row this closes is not "a suite went
  # unrun"; it is "a suite's disposition was decided by a filter nobody
  # read", and the only durable answer to that is that the file says
  # which side it is on. It is checked here rather than left to prose
  # because a new probe suite otherwise inherits the unrun side in
  # silence, which is the state this gate exists to end.
  #
  # WHICH SENTENCE IS OWED IS DECIDED BY THE CFG FORM, not by the author.
  # A whole-file `#![cfg(…)]` means no test in the file runs; a per-item
  # one means the file's OTHER tests run on every merge, and the blanket
  # sentence would be a false claim that this gate then enforces. The
  # wrong sentence is refused in both directions.
  rostered=$(printf '%s\n' "${RUN_FLOOR[@]}" | awk -F: '{ print $2"/"$3 }' | sort -u)
  # THE SAME VIEW THE CENSUS COUNTED, asked the whole-file question. A
  # herestring and a fixed-string match, never a regex over the path:
  # the file names are the reader's own output, so a path is compared as
  # a path.
  file_gated=$(census_gated_files "$FILE_GATE_RE")
  while IFS= read -r suite; do
    [ -n "$suite" ] || continue
    dcrate=${suite#crates/}; dcrate=${dcrate%%/*}
    rest=${suite#crates/*/tests/}; dmod=${rest%.rs}
    if grep -qxF "$suite" <<<"$file_gated"; then
      want_marker=$FILE_NOT_RUN_MARKER; other_marker=$ITEM_NOT_RUN_MARKER
      shape='every test in it is behind a whole-file `#![cfg(feature = "probe")]`'
    else
      want_marker=$ITEM_NOT_RUN_MARKER; other_marker=$FILE_NOT_RUN_MARKER
      shape='only part of it is `probe`-gated, so its other tests DO run on every merge'
    fi
    marked=false; mismarked=false
    grep -qE "^//!.*$want_marker" "$suite" && marked=true
    grep -qE "^//!.*$other_marker" "$suite" && mismarked=true
    if grep -qxF "$dcrate/$dmod" <<<"$rostered"; then
      if [ "$marked" = true ] || [ "$mismarked" = true ]; then
        gate_error "$(gate_name): $suite is rostered in RUN_FLOOR as a suite CI EXECUTES and its header also declares that it is not run. One of the two is false; decide which"
        rc=1
      fi
      continue
    fi
    if [ "$mismarked" = true ]; then
      gate_error "$(gate_name): $suite carries the WRONG unrun declaration: $shape, so the sentence it owes is \`$want_marker\` and not \`$other_marker\`. The census counts FILES and a disposition is a property of TESTS; a blanket sentence over a partly-gated file tells a reader that live tests are not gates"
      rc=1
    elif [ "$marked" = false ]; then
      gate_error "$(gate_name): $suite is a probe-gated suite that nothing in $SWEEP_SCRIPT runs, and its header does not say so. Either roster it in RUN_FLOOR and have the sweep run it, or write \`$want_marker\` into its header with the reason ($shape). A disposition decided by a filter two directories away is how this suite's siblings came to be compiled-and-inert without anyone choosing it"
      rc=1
    fi
  done <<<"$files"

  # The roster names files, so it can name one that is gone or is not a
  # probe suite at all — in which case --check-executed is floored on a
  # module that cannot exist.
  # A HERESTRING, NEVER A PIPE INTO `grep -q` — the rule for this whole
  # file. `grep -q` exits at its first match; a producer still writing
  # then takes SIGPIPE, and `pipefail` reports the pipeline failed over
  # content that matched. Which side wins is a race the producer usually
  # wins on a short list — this exact site lost it once on a hosted
  # runner, reporting a rostered suite as un-censused over a green tree
  # while the same run's real census passed. A herestring has no reader
  # to close, so the race is impossible at this site — and it is held
  # impossible by `selftest_roster_listing_survives_a_long_census`,
  # whose fixture forces the pre-fix shape deterministically rather
  # than leaving this paragraph as the only guard.
  while IFS= read -r rmod; do
    [ -n "$rmod" ] || continue
    grep -qxF "crates/${rmod%%/*}/tests/${rmod#*/}.rs" <<<"$files" ||
      { gate_error "$(gate_name): RUN_FLOOR rosters \`${rmod#*/}\` in ${rmod%%/*} as an executed probe suite, but no such probe-gated file is censused under $PWD"; rc=1; }
  done <<<"$rostered"

  # THE WIRING. The floor above is enforced by a call in the sweep, and a
  # call is both deletable and commentable-out. MATERIALISED WITH COMMENT
  # LINES STRIPPED, exactly as the clippy-row check below is: an
  # unstripped grep passes on `# DISABLED: … --check-executed …`, which is
  # the "prose satisfies the floor" mistake this file's own predicate was
  # hardened against.
  if [ -f "$SWEEP_SCRIPT" ]; then
    sweep_live=$(gate_grep -vE '^[[:space:]]*#' "$SWEEP_SCRIPT")
    grep -qE "$SWEEP_CHECK_RE" <<<"$sweep_live" ||
      { gate_error "$(gate_name): $SWEEP_SCRIPT no longer feeds its executed-set tally to \`$(gate_name).sh --check-executed\` in a live line. That call is the only thing that turns a sweep which selected everything and ran nothing into a failure; restore it, or re-argue the floor here"; rc=1; }
  else
    gate_error "$(gate_name): $SWEEP_SCRIPT does not exist under $PWD — the executed-set floor has no producer"
    rc=1
  fi

  if [ -f .github/workflows/ci.yml ]; then
    # THE MISSPELT-GATE HALF. This predicate cannot tell a typo from a
    # feature it has not heard of; the compiler can, and says so through
    # `unexpected_cfgs`. That only fails a run where the workspace clippy
    # row still denies warnings over all targets, so the row is checked
    # rather than assumed.
    # MATERIALISED, NOT PIPED: `grep -q` exits on its first match, SIGPIPEs the upstream
    # `grep -v`, and `pipefail` calls the whole pipeline failed. Which
    # side wins is a race — this passed locally on a six-line fixture and
    # fired against a correctly wired ci.yml on the first hosted run.
    hosted=$(gate_grep -vE '^[[:space:]]*#' .github/workflows/ci.yml)
    grep -qE "$CLIPPY_ROW_RE" <<<"$hosted" ||
      { gate_error "$(gate_name): .github/workflows/ci.yml has no workspace \`cargo clippy … --all-targets -- -D warnings\` row. That row is what turns a misspelt cfg gate (\`feature = \"prboe\"\`) into a failure, through rustc's \`unexpected_cfgs\`; without it such a suite compiles to nothing under every row and this census never sees it. Restore the row or re-argue the coverage here"; rc=1; }
  else
    gate_error "$(gate_name): .github/workflows/ci.yml does not exist under $PWD — the clippy row that reports a misspelt cfg gate cannot be checked"
    rc=1
  fi
  # `gate_grep`, and with stderr VISIBLE: the old spelling suppressed the
  # exit-2 diagnostic twice — `2>/dev/null` ate grep's own message and
  # `|| true` ate the status — so a matcher that could not search read as
  # "nothing silences the lint", which is a green this gate never earned.
  silenced=$(gate_grep -rlE "$CFG_LINT_SILENCED_RE" crates)
  if [ -n "$silenced" ]; then
    gate_error "$(gate_name): $(printf '%s' "$silenced" | tr '\n' ' ')silences \`unexpected_cfgs\`, which is the only thing that reports a test suite gated on a misspelt feature. Code that needs an unknown cfg name declares it in check-cfg values, never by allowing the lint"
    rc=1
  fi
  [ "$rc" -eq 0 ] || exit 1

  GATE_SCAN_FILES=$(printf '%s\n' "$files" | wc -l | tr -d ' ')
  gate_ok "$(printf '%s\n' "$tally" | wc -l | tr -d ' ') crates own probe-gated suites, all at or above their floor, every one of them either rostered as executed or declaring in its own header that it is not, the sweep still feeding its tally to --check-executed, and the clippy row that reports a misspelt gate wired (the citation half runs in the \`mirror\` job, where it can fire on prose)"
  printf '%s\n' "$tally" | while read -r c n; do printf '  %-14s %s suite(s)\n' "$c" "$n"; done
}

# The fixture is a miniature repo: crate test trees, the four citing
# files, and a ci.yml carrying both rows this gate reads.
gate_plant_clean() {
  local t=$1 entry c n i m
  for entry in "${CENSUS_FLOOR[@]}"; do
    c=${entry%%:*}; n=${entry##*:}
    mkdir -p "$t/crates/$c/tests"
    for ((i = 0; i < n; i++)); do
      # Unrostered, so each declares its own disposition, in the
      # whole-file form because that is the shape it has.
      printf '//! %s\n#![cfg(feature = "probe")]\n' "$FILE_NOT_RUN_MARKER" \
        > "$t/crates/$c/tests/probe_$i.rs"
    done
  done
  # The rostered suites, which must carry NO unrun sentence. They sit ON
  # TOP of each crate's floor rather than counting toward it, so that
  # deleting one exercises the ROSTER check — which is that case's
  # subject — instead of tripping the floor first.
  for entry in "${RUN_FLOOR[@]}"; do
    c=$(printf '%s' "$entry" | cut -d: -f2); m=$(printf '%s' "$entry" | cut -d: -f3)
    mkdir -p "$t/crates/$c/tests"
    printf '#![cfg(feature = "probe")]\n' > "$t/crates/$c/tests/$m.rs"
  done
  # AN ITEM-GATED SUITE, in a crate with no floor so the counts above are
  # undisturbed. The clean fixture has to carry both shapes: the census
  # counts files, the disposition belongs to tests, and a fixture with
  # only whole-file gates cannot show the gate telling them apart.
  mkdir -p "$t/crates/itemgated/tests"
  printf '//! %s\n#[cfg(feature = "probe")]\n#[test]\nfn gated() {}\n#[test]\nfn ungated() {}\n' \
    "$ITEM_NOT_RUN_MARKER" > "$t/crates/itemgated/tests/probe_item.rs"
  mkdir -p "$t/scripts/gates"
  printf '#!/usr/bin/env bash\nscripts/gates/probe-suite-census.sh --check-executed < "$ran"\n' \
    > "$t/$SWEEP_SCRIPT"
  # THE VIEW'S OWN NEGATIVE CONTROL, in the clean fixture because a
  # count that grew here would fire the disposition half on a file with
  # no gate. The census keeps STRING LITERALS — its needle contains one
  # — so the thing to prove is that a literal SPELLING the attribute is
  # not a gate. It cannot be one: Rust escapes the inner quotes, and
  # `feature = \"probe\"` is not `feature = "probe"`. A raw literal is
  # the one that would count, and the header says so.
  mkdir -p "$t/crates/plain/tests"
  printf 'fn t() { let _ = "#![cfg(feature = \\"probe\\")]"; }\n' \
    > "$t/crates/plain/tests/all.rs"
  mkdir -p "$t/.github/workflows"
  {
    printf 'jobs:\n  clippy:\n    steps:\n'
    printf '      - run: cargo clippy ${{ needs.filter.outputs.cargo_scope }} --all-targets -- -D warnings\n'
    printf '  k-lint:\n    steps:\n      - name: %s\n' "$CITED_STEP"
  } > "$t/.github/workflows/ci.yml"
  # APPENDED, not written: two of the citing files are probe suites, and
  # overwriting them would strip the cfg gate the census counts.
  for entry in "${CITING_FILES[@]}"; do
    mkdir -p "$t/$(dirname "$entry")"
    printf 'cites CI %s\n' "$CITED_STEP" >> "$t/$entry"
  done
}

plant_no_tests_dirs() { rm -rf "$1"/crates/*/tests; }
# The gate spelling changed under every file at once.
plant_gate_renamed() { sed -i 's/"probe"/"probe2"/' "$1"/crates/*/tests/*.rs; }
# ONE CRATE's gates re-spelt onto an always-off feature, so its census
# drops to zero and the per-crate floor is what reports it. Crate-wide
# and not one file, because most crates are now rostered ABOVE their
# floor and a single drop there is caught by the ROSTER check
# (`plant_roster_orphan`) rather than by the floor — the subject here is
# that a misspelt gate is NOT COUNTED, and the floor is what says so.
plant_crate_misgated() { sed -i 's/"probe"/"prboe"/' "$1"/crates/topo/tests/*.rs; }
# EVERY GATE LINE IN ONE CRATE COMMENTED OUT — a real attribute, at
# column zero, inside a `/* … */`. The anchored predicate this gate
# carried before it read `code_and_literals` COUNTED these: the line is
# the attribute and nothing else, which is all that predicate asked. So
# the suites were gone and the census said they were there, which is
# the silent direction. It replaces the prose plant it grew out of: a
# mention in prose is refused twice over now (comment-stripped, and not
# the attribute form), while this one is refused only by the reader.
plant_gates_commented_out() {
  local f
  for f in "$1"/crates/geom-brep/tests/*.rs; do
    printf '/*\n#![cfg(feature = "probe")]\n*/\n' > "$f"
  done
}

# THE SAME THING ONE NESTING DEEPER, which is a fixture for the READER
# rather than for this predicate: the block that hides the gate line
# contains a block of its own, so a reader that ends a comment at the
# FIRST `*/` puts the attribute back into the code view and censuses a
# suite that is commented out. Rust nests block comments; so does the
# shared reader, and this is what holds it there.
plant_gates_in_a_nested_block_comment() {
  local f
  for f in "$1"/crates/geom-brep/tests/*.rs; do
    printf '/* outer /* inner */\n#![cfg(feature = "probe")]\n*/\n' > "$f"
  done
}

# AND THE SHAPE A NESTED COMMENT IS ACTUALLY WRITTEN IN: the inner one
# spans lines. A depth counter that only counts an opener when a closer
# sits on the SAME line leaves the depth at one here, so the third
# line's `*/` ends the outer comment and the attribute below it is code
# again. Both shapes are planted because passing the one-line one is no
# evidence about this one — that is exactly the state this reader was in.
plant_gates_in_a_multiline_nested_block_comment() {
  local f
  for f in "$1"/crates/geom-brep/tests/*.rs; do
    printf '/* outer\n/* inner\n*/\n#![cfg(feature = "probe")]\n*/\nfn a() {}\n' > "$f"
  done
}

# THE PROSE MENTION, in a line comment — the control that says the `//`
# strip is load-bearing here and not merely present. Without it this
# file's own description of a gate reads as the gate, which is the
# substring predicate's original mistake reached by a different route.
plant_gate_only_in_a_line_comment() {
  local f
  for f in "$1"/crates/geom-brep/tests/*.rs; do
    printf '// this file is #![cfg(feature = "probe")] in spirit\n' > "$f"
  done
}

# THE PRICE THE ANCHORS USED TO CHARGE, now a passing case: a gate line
# with a TRAILING COMMENT is a gate. The whole-line anchor could not see
# one, so every suite in this crate would have gone uncounted and its
# floor would have fired.
# EVERY gate line in the fixture, both cfg forms, so the case is about
# the comment and not about which file it landed on: the anchored
# predicate would have censused nothing at all.
#
# AND ONE TRAILING COMMENT THAT SPELLS THE OTHER CFG FORM, because the
# rest of this plant passes whether the comment is stripped or not — an
# unanchored needle finds the attribute either way, so it is no evidence
# about the strip. The item-gated suite's comment names the WHOLE-FILE
# spelling: read as text, this file is wholly gated and owes the blanket
# sentence it does not carry, so the disposition half fires. Only the
# strip makes it the item-gated file it is.
plant_gates_with_trailing_comments() {
  sed -E -i 's|^(#!?\[cfg\(.*\)\])$|\1 // the k-stats probe lands here|' \
    "$1"/crates/*/tests/*.rs
  printf '//! %s\n#[cfg(feature = "probe")] // one item, not the whole-file #![cfg(feature = "probe")]\n#[test]\nfn gated() {}\n#[test]\nfn ungated() {}\n' \
    "$ITEM_NOT_RUN_MARKER" > "$1/crates/itemgated/tests/probe_item.rs"
}
plant_citation_dropped() { printf 'no longer cites it\n' > "$1/${CITING_FILES[1]}"; }
plant_citing_file_gone() { rm -f "$1/${CITING_FILES[2]}"; }
# A NEW citation of the step, in a file on neither list. Before the
# completeness check the hand list could go stale silently; this is the
# case that keeps it a roster rather than a sample.
plant_undeclared_citation() {
  mkdir -p "$1/scripts"
  printf 'CI runs %s on every merge.\n' "$CITED_STEP" > "$1/scripts/new-check.sh"
}
# The same citation in a file the gate declares as history: exempt, and
# the NEGATIVE CONTROL for the case above.
plant_exempt_citation() {
  mkdir -p "$1/docs/prompts"
  printf 'On 2026-08-20 CI ran %s.\n' "$CITED_STEP" > "$1/docs/zz-dated-scan.md"
  printf 'A brief quoting %s.\n' "$CITED_STEP" > "$1/docs/prompts/zz-new-brief.md"
}
# A NEW probe suite with no declared disposition: the state every unrun
# suite was already in, and the one this gate ends.
plant_disposition_undeclared() {
  printf '#![cfg(feature = "probe")]\n' > "$1/crates/topo/tests/probe_new_suite.rs"
}
# THE BLANKET SENTENCE OVER A PARTLY-GATED FILE — the false declaration
# this gate would otherwise have required, and the one this lane's own
# first pass wrote.
plant_blanket_over_item_gate() {
  printf '//! %s\n#[cfg(feature = "probe")]\n#[test]\nfn gated() {}\n#[test]\nfn ungated() {}\n' \
    "$FILE_NOT_RUN_MARKER" > "$1/crates/itemgated/tests/probe_item.rs"
}
# And the mirror: the partial sentence on a file where nothing runs,
# which understates rather than overstates and is still a false claim.
plant_partial_over_file_gate() {
  printf '//! %s\n#![cfg(feature = "probe")]\n' "$ITEM_NOT_RUN_MARKER" \
    > "$1/crates/topo/tests/probe_0.rs"
}
# The sentence on a suite the sweep DOES run: the claim is then false in
# the other direction, and the file is the thing a reader believes.
plant_disposition_both() {
  local c m
  c=$(printf '%s' "${RUN_FLOOR[0]}" | cut -d: -f2); m=$(printf '%s' "${RUN_FLOOR[0]}" | cut -d: -f3)
  printf '//! %s\n#![cfg(feature = "probe")]\n' "$FILE_NOT_RUN_MARKER" > "$1/crates/$c/tests/$m.rs"
}
# The roster naming a suite the census cannot see.
plant_roster_orphan() {
  local c m
  c=$(printf '%s' "${RUN_FLOOR[0]}" | cut -d: -f2); m=$(printf '%s' "${RUN_FLOOR[0]}" | cut -d: -f3)
  rm -f "$1/crates/$c/tests/$m.rs"
}
# The one line that connects the floor to its producer, deleted.
plant_sweep_unwired() { printf '#!/usr/bin/env bash\necho sweeping\n' > "$1/$SWEEP_SCRIPT"; }
# THE SAME CALL, COMMENTED OUT. A grep with no comment strip reports the
# wiring intact and the floor is dead — the mistake this file's own
# predicate was hardened against, reproduced in its newest guard.
plant_sweep_commented_out() {
  printf '#!/usr/bin/env bash\n# DISABLED: scripts/gates/probe-suite-census.sh --check-executed < "$ran"\necho sweeping\n' \
    > "$1/$SWEEP_SCRIPT"
}
# The sentence present, but not where a reader of the file's header would
# find it — the case a bare substring match cannot tell from a real
# declaration, and the same mistake the cfg predicate above already
# refuses from the other side.
plant_disposition_not_a_doc_comment() {
  printf '// %s\n#![cfg(feature = "probe")]\n' "$FILE_NOT_RUN_MARKER" \
    > "$1/crates/topo/tests/probe_0.rs"
}
plant_step_renamed() { printf 'jobs: {}\n' > "$1/.github/workflows/ci.yml"; }
# THE PRODUCER OF THE EXECUTED-SET FLOOR, GONE. Distinct from a sweep
# that stopped calling `--check-executed`: there the wiring is false and
# here there is no file to read, and the second is what a moved or
# renamed script looks like.
plant_sweep_gone() { rm -f "$1/$SWEEP_SCRIPT"; }
# AND THE FILE BOTH CI-FACING CHECKS READ. A census whose ci.yml is not
# there cannot decide the clippy row that turns a misspelt gate into an
# error, and undecided is not clean.
plant_ci_yml_gone() { rm -f "$1/.github/workflows/ci.yml"; }
# A PROBE SUITE NESTED UNDER tests/. The module a `--list` listing names
# is the file stem alone, so a nested suite cannot be matched against one
# — the gate refuses it rather than reporting it missing. Reached only in
# the modes that derive module names, which is why the case runs there.
plant_nested_suite() {
  mkdir -p "$1/crates/topo/tests/nested"
  printf '#![cfg(feature = "probe")]\n' > "$1/crates/topo/tests/nested/probe_deep.rs"
}
# A TEST PATH WITH A COLON IN IT. The filesystem allows it and the
# reader's `FILE:LINE:` records cannot survive it, so the gate refuses
# the tree rather than reporting files under names that are not theirs.
plant_colon_in_a_test_path() {
  printf '#![cfg(feature = "probe")]\n' > "$1/crates/topo/tests/probe:9:x.rs"
}
# The clippy row loses the flag that promotes `unexpected_cfgs`.
plant_clippy_undenied() { sed -i 's/ -- -D warnings//' "$1/.github/workflows/ci.yml"; }
# The lint silenced at the site instead.
plant_cfg_lint_allowed() {
  printf '//! %s\n#![allow(unexpected_cfgs)]\n#![cfg(feature = "probe")]\n' "$FILE_NOT_RUN_MARKER" \
    > "$1/crates/topo/tests/probe_0.rs"
}
# THE BEHAVIOURAL HALF, BOTH DIRECTIONS. Its subject is a listing, so its
# fixture is text: no cargo, no compilable workspace, milliseconds. The
# clean case feeds a listing naming every counted suite of `topo`; the
# planted one drops a single module from it, which is exactly what a gate
# that is spelled correctly and true under nothing produces.
selftest_listing() {
  local tmp out listing
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  listing=$(cd "$tmp" && gate_listing_for topo)
  # REAL SUBPROCESSES, through `--check-listing`, for the same reason
  # every case in `lib.sh` is one: these used to call `gate` inside an
  # `if` condition, where bash suppresses errexit — so a diagnostic path
  # that died at a matcher would have passed all three (S157). The mode
  # reaches the gate through argv because a global set here does not
  # cross into a subprocess.
  if ! out=$(printf '%s\n' "$listing" | "$0" --root "$tmp" --check-listing topo 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the listing check FAILED on a complete listing\n%s\n' "$out" >&2
    exit 1
  fi
  if out=$(printf '%s\n' "$listing" | grep -v '^probe_0::' \
             | "$0" --root "$tmp" --check-listing topo 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the listing check PASSED with a counted suite missing\n%s\n' "$out" >&2
    exit 1
  fi
  gate_selftest_assert_diagnosed "a listing missing a counted suite" "$out"
  case "$out" in
    *'built no test from them: probe_0'*) ;;
    *) rm -rf "$tmp"
       printf 'SELFTEST FAILED: the listing check fired with an unexpected message:\n%s\n' "$out" >&2
       exit 1 ;;
  esac
  if out=$(printf '' | "$0" --root "$tmp" --check-listing topo 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the listing check PASSED on an EMPTY listing\n%s\n' "$out" >&2
    exit 1
  fi
  gate_selftest_assert_diagnosed "an empty listing" "$out"
  rm -rf "$tmp"
}

# One `<module>::<test>` row per counted suite of CRATE, the shape
# `cargo test -- --list` prints.
gate_listing_for() {
  gate_suites_for "$1" | while IFS= read -r m; do printf '%s::t: test\n' "$m"; done
}
gate_suites_for() {
  CENSUS_SUITES=true gate | awk -F'\t' -v c="$1" '$1==c {print $2}'
}

# A SIX-LINE ci.yml CANNOT SHOW A SIGPIPE RACE. The real one is 2,000
# lines, and a `grep -q` that matches near the top leaves the upstream
# filter writing into a closed pipe — which `pipefail` then reports as a
# failed pipeline, i.e. the gate firing against a correctly wired file.
# That is what a first hosted run did. Padding the fixture past the match
# makes the race deterministic, so the structural fix is held in place.
selftest_hosted_half_is_large() {
  local tmp out i
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  # NOT comment lines: those are what the filter drops, so they would
  # never reach the downstream matcher and the race would not happen.
  for ((i = 0; i < 20000; i++)); do
    printf '      - run: echo filler, below every row this gate matches on\n'
  done >> "$tmp/.github/workflows/ci.yml"
  if ! out=$("$0" --root "$tmp" ${GATE_SELFTEST_ARGS[@]+"${GATE_SELFTEST_ARGS[@]}"} 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the gate FAILED on a clean fixture with a long ci.yml\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
}

# A MATCHER HANDED A PATTERN THE REAL GREP REJECTS must end the gate
# with a diagnosis, never in a green. The corruption is an invalid
# backreference appended to whatever pattern the call carries, through
# lib.sh's targeted shim, so it reaches this gate's own `-rlE` scan —
# the silence scan, whose old spelling suppressed the resulting exit 2
# twice (`2>/dev/null` ate grep's message, `|| true` ate the status)
# and printed OK over it. Every other grep call passes through, so the
# gate gets exactly as far as a healthy run before its matcher dies —
# which is what distinguishes this arm from the stubbed-grep one
# beside it: that one proves the FIRST matcher cannot die silently,
# this one proves the LAST cannot either.
selftest_malformed_pattern() {
  gate_selftest_with_broken_tool grep 'it is grep saying it could not search' \
    'case " $* " in *" -rlE "*) exec "$GATE_REAL_TOOL" "$@" -e '\''\9|(?'\'' ;; esac
exec "$GATE_REAL_TOOL" "$@"'
}

# THE FLAKE'S OWN SHAPE, FORCED. The roster-listing check once piped the
# censused-file list into `grep -q`, which exits at its first match; on
# a list longer than a pipe buffer the producer then takes SIGPIPE and
# `pipefail` reds the check over content that matched — hosted, that
# read as a rostered suite "not censused" while the real census in the
# same run passed. The check now reads a herestring, which has no
# reader to close; this fixture is what holds it that way: enough
# LONG-NAMED pad suites that the censused list clears a 64 KiB pipe
# buffer, with every rostered name sorting before the pad, so the
# pre-fix spelling loses the race deterministically and the current one
# must pass.
selftest_roster_listing_survives_a_long_census() {
  local tmp out i pad
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  pad=$(printf 'x%.0s' {1..140})
  mkdir -p "$tmp/crates/zzpad/tests"
  for ((i = 0; i < 400; i++)); do
    printf '//! %s\n#![cfg(feature = "probe")]\n' "$FILE_NOT_RUN_MARKER" \
      > "$tmp/crates/zzpad/tests/probe_pad_$(printf '%03d' "$i")_$pad.rs"
  done
  if ! out=$("$0" --root "$tmp" 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the gate FAILED on a clean fixture whose census is long enough to race the roster-listing check\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
}

# A COMPOUND GATE IS CORRECT, NOT A VIOLATION, and the fixture asserts
# the census counts it — `sweep`'s floor is 1 over exactly one file, so
# a predicate with no vocabulary for `all(…)` reds this case.
selftest_compound_counted() {
  local tmp out
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  printf '//! %s\n#![cfg(all(feature = "probe", not(miri)))]\n' "$FILE_NOT_RUN_MARKER" \
    > "$tmp/crates/sweep/tests/probe_0.rs"
  if ! out=$("$0" --root "$tmp" ${GATE_SELFTEST_ARGS[@]+"${GATE_SELFTEST_ARGS[@]}"} 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: a compound `probe` gate was not counted as a suite\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
}

# THE EXECUTED HALF, BOTH DIRECTIONS. Its subject is a tally, so its
# fixture is text: no cargo, milliseconds. The case that matters is the
# third — a suite SELECTED by a filter that ran none of it, which is the
# state `editor-core`'s corpus replay was in and which a floor keyed on
# reachability scores as covered.
gate_tally_clean() {
  local entry mode c m n other
  for entry in "${RUN_FLOOR[@]}"; do
    IFS=: read -r mode c m n <<<"$entry"
    if [ "$mode" = plain ]; then
      # The complement the default selection would report: whatever the
      # `--ignored` row for the same suite claims to run, or none.
      other=$(printf '%s\n' "${RUN_FLOOR[@]}" |
        awk -F: -v c="$c" -v s="$m" '$1=="ignored" && $2==c && $3==s { print $4 }')
      printf 'plain\t%s\t%s\t%s\t%s\n' "$c" "$m" "$n" "${other:-0}"
    else
      printf 'ignored\t%s\t%s\t%s\t0\n' "$c" "$m" "$n"
    fi
  done
}

# One --check-executed case: PLANT is a filter over the clean tally.
executed_case() {
  local want=$1 what=$2; shift 2
  local tmp out
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  if out=$(cd "$tmp" && gate_tally_clean | "$@" | CENSUS_CHECK_EXECUTED=true gate 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the executed-set floor PASSED on %s\n%s\n' "$what" "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
  case "$out" in
    *"$want"*) ;;
    *) printf 'SELFTEST FAILED (%s): the floor fired with an unexpected message:\n%s\n' "$what" "$out" >&2
       exit 1 ;;
  esac
}

selftest_executed() {
  local tmp out
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  if ! out=$(cd "$tmp" && gate_tally_clean | CENSUS_CHECK_EXECUTED=true gate 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the executed-set floor FAILED on a tally meeting every row\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"

  # SELECTED AND INERT. The invocation happened, matched the module, and
  # executed nothing — a `--ignored` filter over a suite with no
  # `#[ignore]`. Reachability cannot see this; a passed count can.
  executed_case 'executed 0 test(s)' 'a suite that was selected and executed 0 tests' \
    sed '1s/\t[0-9]*\t\([0-9]*\)$/\t0\t\1/'
  # THE CALL DROPPED ALTOGETHER.
  executed_case 'never invoked' 'a rostered invocation missing' tail -n +2
  # A SWEEP THAT RECORDED NOTHING looks exactly like a clean one to
  # anything that only reads rows. `sed d`, not `head -0`: `head` closes
  # its input at once, SIGPIPEs the fixture producer, and this harness
  # then depends on the same closed-reader race the gate itself must not
  # carry; `sed d` drains its input and emits the same empty tally.
  executed_case 'is EMPTY' 'an empty tally' sed d
  # AN EXECUTION NOBODY ROSTERED, which is how a roster goes stale.
  executed_case 'does not roster it' 'an execution absent from RUN_FLOOR' \
    sed '$a\plain\ttopo\tprobe_0\t3\t0'
  # A TALLY THE SWEEP COULD NOT HAVE WRITTEN.
  executed_case 'unreadable rows' 'a malformed tally' tr '\t' ' '
  # THE COMPLEMENT, which is the case a floor cannot reach: a suite grows
  # an `#[ignore]`d test, every rostered count is still met, and the new
  # test is executed by nothing. The default selection reports it as
  # skipped and no `--ignored` invocation accounts for it.
  # Bumped on the FIRST `plain` row rather than a fixed line number:
  # the tally is emitted in `RUN_FLOOR` order, so a line number is a
  # silent dependency on the roster's alphabetical accidents — adding a
  # suite whose name sorts early moved the `ignored` block over the
  # planted line and the case stopped planting anything.
  executed_case 'the `--ignored` selection ran' 'an `#[ignore]`d test no selection runs' \
    awk -F'\t' 'BEGIN{OFS="\t"; done=0} $1=="plain" && !done {$5=$5+1; done=1} {print}'
  # AND THE ROW THAT MAKES THE COMPLEMENT KNOWABLE. A suite rostered
  # under `--ignored` alone reports no skipped count at all, so nothing
  # can tell whether its plain tests run.
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  if out=$(cd "$tmp" && printf 'ignored\tsweep\tk_report\t1\t0\n' |
             { RUN_FLOOR=(ignored:sweep:k_report:1); CENSUS_CHECK_EXECUTED=true; gate; } 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: a suite rostered under `--ignored` alone PASSED with no default-selection row\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
  case "$out" in
    *'owes a `plain` row'*) ;;
    *) printf 'SELFTEST FAILED: the missing-plain-row case fired with an unexpected message:\n%s\n' "$out" >&2
       exit 1 ;;
  esac
}

gate_selftest() {
  gate_selftest_clean
  selftest_hosted_half_is_large
  selftest_listing
  selftest_executed
  selftest_compound_counted
  selftest_malformed_pattern
  selftest_roster_listing_survives_a_long_census
  gate_selftest_without_tool grep "it is grep saying it could not search"
  # THE READER'S OWN DEATH. The census reads its files through
  # `lib.sh`'s shared reader, so `awk` is now as load-bearing here as
  # `grep` is: a reader that cannot run delivers no records, every
  # matcher below it matches nothing, and an empty census reads exactly
  # like a tree whose gate spelling changed. This is the fixture that
  # holds lib.sh's guard on that shut — no other gate reaching the
  # reader carries one.
  gate_selftest_without_tool awk "the shared Rust reader exited"
  # AND THE READER DYING ON THE ONE CALL THAT MATTERS, over a tree with
  # a real breach planted in it. The shim fails only the
  # `code_and_literals` call (a view keyed `l1`); every other awk in the gate
  # passes through, so the gate gets exactly as far as a healthy run. The
  # planted suite declares no disposition, which a live gate fires on —
  # so this case says the thing the clean tree cannot: the gate reports
  # the DEAD READER and not the breach, because a reader that died could
  # not have seen it.
  gate_selftest_with_broken_tool awk 'the shared Rust reader exited' \
    'case " $* " in *" KEYS=c"[01]"l1-"*) exit 7 ;; esac
exec "$GATE_REAL_TOOL" "$@"' plant_disposition_undeclared
  gate_selftest_case 'containing a colon' plant_colon_in_a_test_path
  gate_selftest_case 'scanned nothing' plant_no_tests_dirs
  gate_selftest_case 'no longer matches it' plant_gate_renamed
  gate_selftest_case 'topo carries 0 probe-gated test suite(s), below the 5' plant_crate_misgated
  gate_selftest_case 'geom-brep carries 0 probe-gated test suite(s), below the 4' \
    plant_gates_commented_out
  gate_selftest_case 'geom-brep carries 0 probe-gated test suite(s), below the 4' \
    plant_gates_in_a_nested_block_comment
  gate_selftest_case 'geom-brep carries 0 probe-gated test suite(s), below the 4' \
    plant_gates_in_a_multiline_nested_block_comment
  gate_selftest_case 'geom-brep carries 0 probe-gated test suite(s), below the 4' \
    plant_gate_only_in_a_line_comment
  gate_selftest_passes 'a gate line carrying a trailing comment' \
    plant_gates_with_trailing_comments
  gate_selftest_case 'no workspace `cargo clippy' plant_clippy_undenied
  gate_selftest_case 'silences `unexpected_cfgs`' plant_cfg_lint_allowed
  gate_selftest_case 'does not say so' plant_disposition_undeclared
  gate_selftest_case 'does not say so' plant_disposition_not_a_doc_comment
  gate_selftest_case 'carries the WRONG unrun declaration' plant_blanket_over_item_gate
  gate_selftest_case 'carries the WRONG unrun declaration' plant_partial_over_file_gate
  gate_selftest_case 'One of the two is false' plant_disposition_both
  gate_selftest_case 'no such probe-gated file is censused' plant_roster_orphan
  gate_selftest_case 'no longer feeds its executed-set tally' plant_sweep_unwired
  gate_selftest_case 'no longer feeds its executed-set tally' plant_sweep_commented_out
  gate_selftest_case 'the executed-set floor has no producer' plant_sweep_gone
  gate_selftest_case 'the clippy row that reports a misspelt cfg gate cannot be checked' \
    plant_ci_yml_gone

  # THE MODULE-NAME DERIVATION's own refusal, in the mode that reaches
  # it: the nested-suite diagnosis lives inside the command substitution
  # that builds `<crate><TAB><module>` rows, which only `--suites` and
  # `--check-listing` enter. A case in the default mode cannot reach it,
  # and that is why it had none.
  GATE_SELFTEST_ARGS=(--suites)
  gate_selftest_case 'nested under tests/' plant_nested_suite
  GATE_SELFTEST_ARGS=()

  # THE CITATION HALF's cases, selected through ARGV. The old harness
  # ran the gate in a command substitution, and a subshell inherits a
  # non-exported shell variable, so setting `CENSUS_CITATIONS` here did
  # reach it. A real subprocess does not inherit it, so these five cases
  # would have started running the CENSUS half the moment the harness
  # changed — a hazard this change created and closed in the same commit,
  # not a defect it found. (An earlier version of this comment, and of
  # S157's record, claimed the latter; refuted by executing both trees.)
  GATE_SELFTEST_ARGS=(--citations)
  gate_selftest_clean
  gate_selftest_case 'no longer names CI' plant_citation_dropped
  gate_selftest_case 'is gone; it cited' plant_citing_file_gone
  gate_selftest_case 'has no step named' plant_step_renamed
  gate_selftest_case 'neither a live claim' plant_undeclared_citation
  gate_plant_clean_exempt_control
  # THE MARKER-TO-gate_ok PATH, in the one mode whose scanning matcher
  # lives inside a process substitution: the completeness scan's status
  # is invisible to its caller by construction, so only the marker read
  # at gate_ok can red it. The shim fails just the `-rlF` call; every
  # predicate before it passes the way a healthy run does.
  gate_selftest_with_broken_tool grep 'a matcher failed to run during this pass' \
    'case " $* " in *" -rlF "*) exec "$GATE_REAL_TOOL" -E '\''\9|(?'\'' ;; esac
exec "$GATE_REAL_TOOL" "$@"'
  GATE_SELFTEST_ARGS=()

  printf '%s selftest OK: passes a clean fixture, one with a ci.yml long enough to race, one whose census is long enough to race the roster-listing check, a compound gate, a complete listing, a tally meeting every rostered execution, and every gate line in the tree carrying a TRAILING COMMENT (which the whole-line anchor this predicate used to need could not see); fires on a listing missing a counted suite, on an empty one, and on an absent tests/ tree, a renamed gate spelling, every gate in one crate re-spelt onto a misspelt feature, every gate line in another COMMENTED OUT inside a `/* */` block (which that anchor counted), inside a NESTED one (which a reader ending a comment at the first `*/` counts), inside a nested one whose inner comment SPANS LINES (which a reader counting depth per line counts) and in a `//` line comment (the prose mention this predicate has refused since it stopped being a substring), a test path carrying a colon (which the reader'"'"'s `FILE:LINE:` records cannot survive), a clippy row that stopped denying warnings, the cfg lint silenced at the site, a suite with no declared disposition, the disposition sentence written as an ordinary comment rather than a doc comment, the blanket sentence over a partly-gated file and the partial one over a wholly-gated file, a rostered suite claiming it is not run, a roster row naming no censused file, a sweep that stopped feeding --check-executed or commented the call out, a sweep script that is not there at all, a ci.yml that is not there at all, and — in --suites mode, the only one that derives module names — a probe suite nested under tests/, whose module a listing cannot name, and — matcher-death, both ends — on grep vanishing out from under the gate, on awk vanishing with it (the shared reader is this census'"'"'s first matcher now), on the reader alone dying over a tree carrying a planted breach it therefore never saw, and on the real grep rejecting a live matcher'"'"'s pattern (an invalid backreference riding the -rlE scan), each ending in a diagnosis rather than a green — and in --check-executed mode, on a suite SELECTED that executed nothing, a dropped invocation, an empty tally, an unrostered execution, a malformed row, an `#[ignore]`d test no selection runs, and a suite rostered under `--ignored` alone; and in --citations mode, on a dropped citation, a deleted citing file, a renamed CI step, and an undeclared new citation, on its completeness scan dying inside its process substitution (the marker path through gate_ok), while PASSING the same citation in a declared-history file\n' "$(gate_name)"
}

# The negative control for the completeness check: the same planted
# citation, in a path CITATION_EXEMPT declares as history, must PASS.
# Without it the check above is satisfied by a matcher that fires on
# every file naming the step.
gate_plant_clean_exempt_control() {
  local tmp out
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  plant_exempt_citation "$tmp"
  if ! out=$("$0" --root "$tmp" ${GATE_SELFTEST_ARGS[@]+"${GATE_SELFTEST_ARGS[@]}"} 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the citation completeness check fired on a CITATION_EXEMPT path\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
}

gate_main
