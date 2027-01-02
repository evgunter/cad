# Readers of `SideCode::On` and `PlaneSide::On` that act at one vertex

The sweep behind the PR's list (pattern: the literal `SideCode::On` / `PlaneSide::On` in non-test code under `crates/topo/src/boolean/`, `crates/topo/src/splitting/`, `crates/topo/src/vertex_section.rs`, `crates/topo/src/link/`, `crates/editor-core/src/names/`). Each function here matches on or compares with an On code to classify a bound, place a germ or plan a null edge **at the vertex it reads**; none keeps, drops, merges or lumps a face on it. The whole-face readers are in the PR body's tables.

## Boolean (`SideCode::On`)

- `insert.rs`: `across_tangent`, `plan_null_pairs`, `flankers_of`, `mint_run`.
- `sectors.rs`: `bound_read` (`Rides | Unresolved ⇒ On`), `junction_bound_side`, `tangent_relative_side`, `along`, `one_side`.
- `vtxfac.rs`: `holds_line`, `partner_side`, `cone_classes`, `read_vertex_on_face` (the consecutive-On check and the germs; its lump is in the PR's table), `resolve_on_entries`.
- `recl.rs`: `on_bound`, `sheet_side`, `flank_keys`, `reflank`, `resolve_bisector_graze`, and the code-rewrite guards in `recl_sectors` and `recl_edges` (their lumps are in the PR's table).
- `fan.rs`: `face_side_code` mints On at the bound's reach.
- `link/cone_fuzz.rs`: every use is a test oracle.

## Split (`PlaneSide::On`)

- `splitting/mod.rs`, `vertex_sides` / `classify::classify_vertices`: a vertex's own offset in the band (a length, no lever); new vertices are stamped On in `classify.rs`, `insert.rs`, `finish.rs`.
- `neighborhood::bound_reading`: a line edge takes its far vertex's side; any other bound reads `bound_side::read_plane_side` at the bound's reach, then descends (`Rides ⇒ On`, `Unresolved ⇒ On` with the unresolved flag).
- `neighborhood::classify`: `in_plane[k]`, taken before the rules.
- `rules::apply_rule_b`: the consecutive-On refusal and the S-ON-S table (one bound's class at this vertex).
- `insert::insert_null_edges`, `insert::section_chords`: cuts where classes change round the star; a germ along an in-plane bound.
- `classify`'s edge pass: a line with an On end is skipped (whole edge, from the point-level vertex On; exact for a line).
- `finish::shell_side`: On vertices pass; a shell with every vertex On reads a curved edge's midpoint offset (a length).
- `vertex_section.rs`: no cut at a corner with an On side.
- `editor-core/src/names/emit_topo.rs`: an `unreachable!` on a record's side and a placeholder tag for section holders; neither is a verdict.

## What this sweep could not match

On-ness carried as `in_plane: bool`, `Option<Side>` / `.strict()`, `Descent::Rides`, `Material::On`, `FlankKey::On`, `OnReading`, and `Sign::Zero` matched directly. Followed: `in_plane`, `Descent`, and `Sign::Zero` in `splitting/*.rs` (whole-face or whole-edge uses: the vertex offset; `tangent_sector_osculation` at the face's extent, a whole-face refusal; `finish`'s shell side). Not searched: `Sign::Zero`, `Material::On` and `FlankKey::On` across `boolean/`, and `.strict()` users in `star/`.
