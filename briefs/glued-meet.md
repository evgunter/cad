# Lane: glued-meet — the door decides and consumes a glued tangency over the faces' meet

Read first:
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md`;
- `briefs/common.md`;
- the row `work/heldrecords/a-glued-tangency-is-decided-and-consumed-over-both-faces-union-at-the-door.md`;
- `crates/topo/README.md`'s tier 3′ clause from Ev's PR 8582: "a face–face tangency is read over the two faces' meet … at the door that records it and at rest alike";
- PR 8476. It built the at-rest half (`boolean::common_reach`, `boolean::tangent_pair_at_rest`); read its body and the log entry on it.

The clause is ratified, so this is not a design question.

**Task**: do the row's Owed.
1. At the door sites `verify_distinct` → `tangent_line(…)` and `coaxial_circle_typed` → `coaxial_circle(…)`, read the carriers over the meet (`common_reach`) in place of `carrier_pair::pair_extent`.
2. In `GluedPairs::build`, give Tangent-class pairs the meet as their consumed extent. Keep `pair_extent` for Rest, Continuation and Junction.
3. Check that the four readers the row's audit lists (`insert.rs` `germ_dir`, `vtxfac.rs` `tangent_lump`, `recl.rs` ×2) now read the meet through `reach_of`. Say for each whether its own reading is still honest over the narrower extent. A reader that needs the union for a reason the verdict does not cover must refuse loudly where the meet is too small, never widen silently.
4. Add the pinned door row: one long plate, with no merge, meets a rod leaning between ε/150 and ε/2.6, and the union mints and confirms the touch. Then pin the two ends of the window: just inside it builds tangent; just outside it parts or refuses typed.

**Measure.** Run a hosted `probe.yml` per-test diff, base main vs head, over topo / sweep / editor-core at ε default, 1e-6 and 1e-12, with the slow set on. Split sweep if it hits the 180-minute cap.
- Explain every moved Boolean verdict.
- built→refused must be none, or each one explained as more honest and pinned.
- refused→built must each be shown valid, with tier 3′ and a volume or oracle.

Branch: `heldrecords/glued-meet` off main.

Open a non-draft PR. Its body holds the clause citation, the measurement table and the reader audit.

The state-sync is the last commit: close the row and append a line to log.md. Wait for `gate ok` to go green, then report the head to `session_01BJC3B4hMz7j6aCEF4MEnj2` by `mcp__claude-code-remote__send_message`, and stop.

Review tier: a single FULL review (Opus). The reason: it changes what a door's verdict covers.

Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.

Scratch refs go to `heldrecords/glued-meet-{base,measure}-*`.

No model names (commit trailers included). No email or personal identifier anywhere.

The `heldrecords/rim-wrap` and `heldrecords/exemption-out` lanes are live. Coordinate only if you touch `boolean/slit.rs` or `census.rs` `ee_collinear_lane`; you should not need to.
