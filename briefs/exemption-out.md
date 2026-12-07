# Lane: exemption-out — HELDRECORDS plan step 3: the census's shared-bounds exemption comes out

Read first:
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md`;
- `briefs/common.md`;
- `work/heldrecords/plan.md` (step 3);
- the log entries on steps 3 and 5 (`grep -n exemption work/heldrecords/log.md`);
- `crates/topo/README.md`'s tier 3′ text ("the census infers no record from shared bounds").

## What has been ruled

Ev, on PR 5967, decision 3: "`census.rs` `ee_collinear_lane`'s shared-bounds exemption retires, once the split and the Boolean's pinch and slit lanes emit those records". Those emitters are all on main now:
- split-on and the split's records;
- slit-pinch (PR 8628);
- notched-cone (8676);
- doubled-line (8679);
- spell-parting (8687): the parting's row is input-keyed.

So this is not a design question. Do not re-open it.

## Task (one PR)

1. **Drop the exemption.** In `crates/topo/src/census.rs` `ee_collinear_lane` (around :6677), remove the `(low, high) == (Shared, Shared) ||` term. Then update every doc that describes it:
   - :2721, :5480, :10654, :20231 and any others: `grep -n "shared bound\|Shared, Shared\|both bounds" crates/topo/src/census.rs`;
   - the README companion text, if it names the exemption as present.

   Wording that changes only because this change removes what it describes lands with the change.
2. **Fold in the two P1 E rows and close them in your state-sync.**
   - `work/heldrecords/the-notched-blocks-split-rows-read-tier-3-prime-without-their-halves-records.md`: four rows read the half's own `records()`. Follow PR 8679's pattern in `crates/topo/tests/a_doubled_line_does_not_revert.rs`.
   - `work/heldrecords/the-shared-bounds-exemptions-own-pins-assert-an-unrecorded-overlap-passes.md`: six pins. Each pin inverts. It either reads the record where the body holds one, or asserts the typed `UnrecordedContact { EdgeEdgeOverlap }` refusal where it holds none. The touch_union helper serves three tests, so fix it once.
   - Correct the PR 4793 "ratified" message text. It was superseded by PR 5967; say so with the citation.
3. **Measure, base vs head, per-test fail-list diff.** Use the hosted `probe.yml`, slow set on, packages topo+pncad-py / sweep / editor-core (unfiltered), at ε default / 1e-6 / 1e-12, plus the `interval` feature's `tier3prime_interval`.
   - Split sweep's slow set in halves or by module if a job hits the 180-minute cap.
   - Sweep's 1e-12 slow set OOM-killed the runner before. If it does again, run the parting/slit/keel/split/pinch/union/touch modules at 1e-12 and say what was left out.
   - Every built→refused (Ok → `UnrecordedContact`) is either:
     - a fixture or test gap: the body holds the record and the test reads none. Fix the test.
     - a real door gap: a door builds a shared-bounds overlap and emits no record. File a P1 row naming the door with its `file:line`, and pin the test `pinned_red::row` citing that row. Do not put the exemption back.

     If the door gaps exceed about 8 distinct doors, stop and report before pinning.
4. **Gate-flip interplay.** The gate-flip-measure lane is measuring at the same time on its own branch. Don't touch the gate row or its flip.

Branch `heldrecords/exemption-out` off main. Open a non-draft PR. Its body holds:
- the ruling's citation;
- the measurement table (movers by crate × ε, each classified);
- the rows filed.

State-sync is the last commit: close the two E rows; append a line to log.md.

Wait for `gate ok` green, then report the head to `session_01BJC3B4hMz7j6aCEF4MEnj2` by `mcp__claude-code-remote__send_message`, and stop.

Review tier: single FULL review (Opus). The reason: it makes tier 3′ stricter at every door.

Foreground rule: never end your turn with background work running; poll in the foreground; launch anything over 600 s `setsid`-detached.

Scratch and per-ε aliases go on `heldrecords/exemption-out-{base,measure}-*`.

No model names (commit trailers included). No email or personal identifier anywhere.
