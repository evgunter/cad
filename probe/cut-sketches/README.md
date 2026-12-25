Which cut sketches certify over a box. Never merges. A throwaway binary crate
outside the workspace: copy it beside the checkout, give it a `Cargo.toml` with
path dependencies on editor-core, topo, sweep, profile, geom-core, geom-brep and
geom (each with the feature `test-support`), and on mesh, test-utils, quantity,
bvh, serde_json, rayon and sha2, at `opt-level = 1`, and put your checkout's path
in the `#[path]` of `mod fixture`.

    <bin> 1e-3 then=cut "only=square hole slides"

The numbers are half-widths; `then=` is nothing, `cut` or `shell`; `only=` is part
of a sketch's name. Columns: `f64` at the ends, the quarters and the middle; one
evaluation over the whole box, with what it leaves OPEN; the drive's receipt and
the reasons of its refused leaves (12 leaves at most with `then=`, 64 without).
