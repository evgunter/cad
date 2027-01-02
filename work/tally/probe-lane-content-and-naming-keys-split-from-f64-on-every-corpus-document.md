---
id: probe-lane-content-and-naming-keys-split-from-f64-on-every-corpus-document
kind: issue
title: The Probe lane decides axis_projection's node 44 differently from f64 (122 pcurve verdicts it never makes), and its content and naming keys split from f64's; pinned red
status: open
opened: 2026-10-28
priority: P3
cost: M
---


Filed by GREEN (`green/slow-set-reds-pins`, 2026-10-28), from
`work/green/main-reds-editor-core-slow-set-and-the-k-probe-sweep.md`.
The code is `editor_core::eval::memo` (`ContentBits for geom_core::Probe`),
which is TALLY's and DOCTAIL's ground.

`crates/editor-core/tests/m4_pr8_k_probe.rs`'s
`probe_agrees_with_f64_bit_for_bit_save_the_pinned_key_splits` is ignored, and is
run by `scripts/k_probe_sweep.sh` at ε 1e-6, 1e-9 and 1e-12. It asserts that a
node's content key and naming key are the same word in the `f64` and
`Probe` lanes, because `ContentBits for Probe` feeds the wrapped f64's
bits.

On main `fa2a942f45`, at 1e-9 and 1e-12 (and at 1e-6, run by PR 5966's
reviewer), the two keys split on 26 corpus
documents, starting at node ordinal 5 to 26 of each. Every node that
splits one key splits the other. Every other comparison the row makes
holds on those nodes: arm, refusal, name tables, verdicts, escalations,
contacts and findings. So the bits a key reads differ between the lanes
while the lanes decide and name alike.

The row is now pinned at main's split set (`PINNED_KEY_SPLITS`: per
document, the mint ordinals of the 333 nodes that split), and renamed
`probe_agrees_with_f64_bit_for_bit_save_the_pinned_key_splits`, so the
sweep runs past it. The pin goes red the day the set moves.

**Un-pinning owes a re-measure.** With the pin, `scripts/k_probe_sweep.sh`
runs past this row, where it stopped before. The sweep's later rows and
the K-report dump now run with nothing having recorded their state, so
whoever closes this row re-measures what ran past the old stop.

Unbisected. The split was already present on main `d39fbfc` (PR 5552's
review, 2026-10-21, per the GREEN row).

Reproduce: `CAD_TOLERANCE_EPS=1e-9 cargo test -p editor-core --features
probe --test all -- --ignored
m4_pr8_k_probe::probe_agrees_with_f64_bit_for_bit_save_the_pinned_key_splits`, with
`PINNED_KEY_SPLITS` emptied.

**2026-10-29, nightly triage** (run 40823227622, `k-lint (dev-probe)`, main `5648e577eb`): `m4_pr8_k_probe::probe_agrees_with_f64_bit_for_bit_save_the_pinned_key_splits` (`crates/editor-core/tests/m4_pr8_k_probe.rs:646`) reds with "the content keys split between the lanes on other nodes than the pinned ones". Five documents' node ordinals moved off `PINNED_KEY_SPLITS`: `heat_sink`, `kitchen_sink`, `heat_sink_fins`, `die_tool` and `part_select`. These are the corpus documents PR 5954 (INTENT G, patterns as index variables) rewrote (`tests/corpus/{heatsink,sink,die_tool,part_select}.rs`). The probe row runs only under `--features probe`, so G's gate did not see it. The split itself is unchanged; the pin needs re-taking at G's ordinals.

**Re-pinned 2026-10-29 (GREEN, after PR 5954).** PR 5954 (INTENT stage 3
G, patterns are index variables) rewrote the `heat_sink`,
`heat_sink_fins`, `kitchen_sink`, `die_tool` and `part_select` corpus
documents. It was the only merge to touch `crates/editor-core/tests/corpus`
after PR 5966 wrote the pin, and it merged without re-pinning. Their
split nodes renumber with the new mint order, and the other 21 documents
read the old pin exactly. `PINNED_KEY_SPLITS` now holds main's set,
identical at 1e-6, 1e-9 and 1e-12 and identical to nightly 76's message.
The split itself is unchanged in kind: 26 documents, and every node
splits both keys.

INTENT stage 6 A then added four corpus documents (`axis_projection`,
`blocks_on_one_floor`, `pin_in_bore`, `revolves_on_one_axis`). They
split the same way and are pinned too: 30 documents, with the other
26 entries unchanged.

**Moved again (bisected 2026-11-06, `onecopy/main-reds-k-and-m10`).** The pin held at `90f5db7a7e`; the splits left `PINNED_KEY_SPLITS` at PR 6341's merge (`449f6f6097`, `reads/loft-section-ids`), first-parent over main at ε 1e-6. The split set on main now covers every corpus document (the full list is the row's own panic message, `CAD_TOLERANCE_EPS=1e-6 cargo test -p editor-core --features probe --test all -- --ignored m4_pr8_k_probe::`). It stops `scripts/k_probe_sweep.sh` at its first corpus dump, so the K roster cannot be revalued until it is re-pinned or fixed.


**The row now fails on a verdict split, and is pinned (GREEN, 2026-12-10).**
The row is now `probe_agrees_with_f64_bit_for_bit_save_the_lane_pass_keys`
(the key splits are read through `lane_pass_nodes`), and it fails
earlier than the keys, at 1e-6, 1e-9 and 1e-12 alike (nightly
48479865826 and scratch probe run 48501860841):

```
axis_projection: node RecipeNodeId(MintId { ordinal: 44, digest: 16026402599930616190 }): verdict log — the two lanes decided differently, which is the wrapper property failing at the decision itself
```

The f64 lane's log (45441 verdicts) carries 122 verdicts the Probe
lane's (45347) does not, all `pcurve_*` chart readings
(`pcurve_line_chart_incident`, `pcurve_chart_radial_moving`,
`pcurve_chart_cut_side`, `pcurve_chart_placement`,
`pcurve_cylinder_chart_incident`, `pcurve_chart_orientation`,
`pcurve_loop_branch`), from verdict 41205 on. So the f64 lane builds
pcurve charts on that node that the Probe lane does not read: a lane
divergence at the decision, not a key-bits split. Unbisected.

GREEN pinned the row red at every row on that message
(`test_utils::pinned_red::row`), so `scripts/k_probe_sweep.sh` runs
past it; the pin goes red the day the node's logs agree or the row
stops elsewhere.

**The stop moved again (2026-12-24, `onecopy/easy-rows`).** On main `70fadc9009` at 1e-9 the row gets past `axis_projection`'s node 44 and stops on the key rule: "the content keys differ between the lanes on other nodes than those reading a profile's second pass". It no longer matches its pin, so it is red. That nightly 51517239357 (main `b5f71c32d3`) does not report it dates the move to after that commit. Unbisected.

**It stops the K sweep, so the K numbers are not measured (2026-12-27, CIW).** Nightly
52062352842 (main `654cfd53fab`) stops `scripts/k_probe_sweep.sh` here at 1e-6, on the key
rule, before the other two ε and before the sweep's other suites. The two k-lint steps then
do not run, so there is no large-K count and no driver count.
The row is pinned at the key rule's stop, which the entry above read at 1e-9 and the nightly at
1e-6; 1.37e-12 was not read. The un-pinning note above still holds.
