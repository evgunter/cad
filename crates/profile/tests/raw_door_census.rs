//! The raw door's census: what a shipped build can and cannot mint.
//!
//! [`profile::RawLoop`] is a fixture door behind
//! `#[cfg(any(test, feature = "test-support"))]`, and the claim that
//! buys is a claim about a build nobody here runs: the one a downstream
//! crate makes with `cargo build [--release]`, where no dev-dependency
//! edge exists to turn the feature on. Two rows stand under it:
//!
//! 1. [`no_production_source_writes_a_vertex_table`] — the census of
//!    the tree as it stands. Every writer the emission layer and
//!    `ProfileLoop`'s walk do not account for is inside a
//!    test region or a test target.
//! 2. [`the_door_carries_its_gate`] — the door itself, so an edit that
//!    widens the gate fails here rather than silently restoring the
//!    minting tier.
//!
//! Two more rows stand outside this file. `crates/pncad`'s
//! `every_profile_layer_root_export_is_carried_or_listed` reads the
//! façade's side: `RawLoop` is not in this layer's shipped root export
//! set at all any more, which is why that guard's interior list is
//! empty. And `scripts/gates/test-features-dev-only.sh` reads the
//! manifests: no non-dev edge in the repository turns `test-support`
//! on.
//!
//! **What is and is not compiler-checked, precisely.**
//!
//! The IN-REPO half is compiler-guarded, and the unit's PR under-claimed
//! this until R1 found the job: CI's `rustfmt + rustdoc (gate) + wasm32`
//! row runs
//!
//! ```text
//! cargo check --workspace --exclude pncad --exclude pncad-py \
//!   --exclude viewer --target wasm32-unknown-unknown
//! ```
//!
//! — a NON-dev compile of the kernel plus `editor-core` on every code
//! run. `--target` builds no test targets, so nothing turns
//! `test-support` on there: a production writer inside this repository
//! is a compile error in that job, not merely a red row here. What the
//! rows below add over it is the reason a red is understandable and the
//! coverage of `demos/` and `tools/`, which that job excludes.
//!
//! The OUT-OF-REPO half — a downstream crate's `cargo build`, where the
//! reach is what has to be absent — has no compiling instrument in this
//! repository. The counterfactual was measured by hand (both arms are in
//! the unit's PR); a permanent home for it needs a toolchain on a gate
//! job, which was weighed and declined as not worth its CI cost
//! (`work/ciw/raw-door-compile-proof-needs-a-gate.md`, closed). The suite cannot host it: these rows run from a
//! `cargo nextest` archive on a machine with no toolchain and no
//! registry, and a row that reports "cargo was not available" is not the
//! row it claims to be.
//!
//! # Why this is a second cfg reader, and stays one
//!
//! `crates/pncad/tests/all.rs` has `code_without_cfg_gated`, which
//! reads cfg regions out of the same `lib.rs`. It is not reusable here,
//! and the reason is polarity rather than duplication. That guard asks
//! *which names does the SHIPPED root surface export unconditionally*,
//! so it drops EVERY cfg-gated item — a `#[cfg(not(test))]` export is
//! not an unconditional one. This census asks *which lines does a
//! shipped build COMPILE*, where a `#[cfg(not(test))]` region is
//! precisely the code in question. On the one construct that matters
//! most here the two answers must be opposite, so a shared
//! implementation would be one parameterized by which question is being
//! asked — a cfg evaluator, not a lexer, and above what
//! `test_utils::source` is for. The Rust READING both do is shared: both
//! go through that module's views.
//!
//! # What this census cannot see
//!
//! [`is_writer`] reads TEXT, and three routes to the door leave no text
//! it can match:
//!
//! - **A type alias.** `type Tbl = ProfileLoop<f64>;` and then
//!   `Tbl::new(..)` names neither `ProfileLoop` nor `RawLoop` on the
//!   calling line. Following aliases is name resolution, which is the
//!   compiler's job — see the wasm32 row above, which does it.
//! - **A generic bound.** `fn f<L: RawLoop<f64>>() { L::new(..) }`
//!   likewise.
//! - **A macro.** A writer assembled inside a `macro_rules!` body from
//!   fragments is invisible until expansion.
//!
//! Each of those is caught by the wasm32 compile for in-repo code, which
//! is why these are stated rather than chased: a text census that tries
//! to become a resolver ends up a worse one.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use test_utils::source::{
    after_visibility, balanced_end, code_and_literals, code_only, rust_sources, skip_ws,
};

/// The repository root, from this crate's manifest directory.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root resolves from crates/profile")
}

/// The attributes attached to line `i`: every `#[…]` between it and the
/// item above, however many lines each spans.
fn attributes_above(lines: &[&str], i: usize) -> String {
    let mut out = String::new();
    let mut k = i;
    while let Some(from) = lines[..k]
        .iter()
        .rposition(|line| line.trim_start().starts_with("#["))
    {
        let run = lines[from..k].join("\n");
        if !only_attributes(&code_only(&run)) {
            break;
        }
        out.push_str(run.trim());
        k = from;
    }
    out
}

/// Whether `code`, its literals blanked, is attributes and nothing else.
fn only_attributes(code: &str) -> bool {
    let mut at = skip_ws(code, 0);
    while code[at..].starts_with("#[") {
        let Some(end) = balanced_end(code, at + 1) else {
            return false;
        };
        at = skip_ws(code, end + 1);
    }
    at == code.len()
}

/// Removes every balanced `not(...)` group from an attribute run.
///
/// `#[cfg(not(any(test, feature = "test-support")))]` is the SHUT arm —
/// the code a shipped build DOES compile — and a matcher that only asks
/// whether the text contains "test" reads it as a test region and skips
/// exactly the lines it exists to find. R2 found this: the review's
/// mutation put a writer under `#[cfg(not(test))]` and the census went
/// quiet.
fn without_negations(attrs: &str) -> String {
    let b = attrs.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        if attrs[i..].starts_with("not(") {
            let mut depth = 0usize;
            let mut j = i + 3;
            while j < b.len() {
                match b[j] {
                    b'(' => depth += 1,
                    b')' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            i = (j + 1).min(b.len());
            continue;
        }
        out.push(b[i] as char);
        i += 1;
    }
    out
}

/// Does this attribute run gate on a test cfg? `#[cfg(test)]` and
/// `#[cfg(any(test, feature = "test-support"))]` both count; the
/// question this census asks is only whether a shipped build compiles
/// what follows — so a cfg that NEGATES the test cfgs counts for
/// nothing, which is what [`without_negations`] is for.
fn gates_on_test(attrs: &str) -> bool {
    let positive = without_negations(attrs);
    positive.contains("cfg(") && positive.contains("test")
}

/// What follows `mod ` on a line that declares a module, at any
/// visibility ([`after_visibility`]): the name, then `;` or the block.
/// `no_production_source_writes_a_vertex_table` cuts every file by it.
fn after_mod_keyword(trimmed: &str) -> Option<&str> {
    after_visibility(trimmed).strip_prefix("mod ")
}

/// The `#[path = "…"]` among an attribute run, if it carries one.
fn path_attribute(attrs: &str) -> Option<&str> {
    let (_, rest) = attrs.split_once("#[path")?;
    let (_, rest) = rest.trim_start().strip_prefix('=')?.split_once('"')?;
    rest.split_once('"').map(|(target, _)| target)
}

/// The cut finds a gated test module at each visibility a module can be
/// declared at, and does not take a gated item that is not a module.
#[test]
fn the_test_region_starts_at_a_gated_module_of_any_visibility() {
    for vis in [
        "",
        "pub ",
        "pub(crate) ",
        "pub(super) ",
        "pub(in crate::a) ",
    ] {
        let view = format!("fn shipped() {{}}\n#[cfg(test)]\n{vis}mod tests {{\n}}\n");
        assert_eq!(test_module_starts_at(&view), 2, "`{vis}mod tests`");
    }
    let not_a_module = "#[cfg(test)]\npub(super) fn model() {}\n";
    assert_eq!(test_module_starts_at(not_a_module), usize::MAX);
}

/// Where a file's in-file test region begins — the first `mod` BLOCK
/// carrying a test cfg — or `usize::MAX` if it has none.
///
/// Deliberately coarse: the region runs to the end of the file. Every
/// hit in this tree is in a trailing test module, and a rule that
/// OVER-counts test regions can only make this census miss a writer,
/// never invent one.
fn test_module_starts_at(view: &str) -> usize {
    let lines: Vec<&str> = view.lines().collect();
    lines
        .iter()
        .enumerate()
        .find_map(|(i, l)| {
            let t = l.trim_start();
            (after_mod_keyword(t).is_some()
                && !t.ends_with(';')
                && gates_on_test(&attributes_above(&lines, i)))
            .then_some(i)
        })
        .unwrap_or(usize::MAX)
}

/// The FILE modules a source declares behind a test cfg
/// (`#[cfg(any(test, feature = "test-support"))] pub mod test_support;`).
///
/// A file gated at its declaration is not production source at all, and
/// the gate is one file away from the code it covers — which is why
/// this is resolved rather than allow-listed. `sweep::test_support` is
/// the live instance; the resolution is general. A `#[path]` on the
/// declaration names the file instead, relative to the declaring file's
/// directory.
fn gated_module_files(file: &Path, view: &str, out: &mut Vec<PathBuf>) {
    let dir = match file.file_name().and_then(|n| n.to_str()) {
        Some("lib.rs" | "main.rs" | "mod.rs") => file.parent().map(Path::to_path_buf),
        _ => file.parent().map(|p| {
            p.join(
                file.file_stem()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default(),
            )
        }),
    };
    let Some(dir) = dir else { return };
    let lines: Vec<&str> = view.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        let Some(rest) = after_mod_keyword(t) else {
            continue;
        };
        let Some(name) = rest.strip_suffix(';') else {
            continue;
        };
        let attrs = attributes_above(&lines, i);
        if !gates_on_test(&attrs) {
            continue;
        }
        match (path_attribute(&attrs), file.parent()) {
            (Some(target), Some(beside)) => {
                // Lexically, so a `..` in the target compares as the
                // path the walk reports.
                let mut mounted = PathBuf::new();
                for part in beside.join(target).components() {
                    match part {
                        std::path::Component::ParentDir => {
                            mounted.pop();
                        }
                        other => mounted.push(other),
                    }
                }
                // The module's own directory: beside a `name.rs`, or the
                // one a `mod.rs` sits in.
                out.push(if mounted.ends_with("mod.rs") {
                    mounted.parent().map(Path::to_path_buf).unwrap_or_default()
                } else {
                    mounted.with_extension("")
                });
                out.push(mounted);
            }
            _ => {
                out.push(dir.join(format!("{name}.rs")));
                out.push(dir.join(name));
            }
        }
    }
}

/// The file form of the cut: a gated `mod rows;` at each visibility a
/// module can be declared at resolves to the files a shipped build does
/// not compile, and the ungated declaration beside it resolves to none.
#[test]
fn a_gated_file_module_of_any_visibility_is_resolved() {
    for vis in [
        "",
        "pub ",
        "pub(crate) ",
        "pub(super) ",
        "pub(in crate::a) ",
    ] {
        let view = format!("#[cfg(test)]\n{vis}mod rows;\n{vis}mod shipped;\n");
        let mut out = Vec::new();
        gated_module_files(Path::new("crates/x/src/lib.rs"), &view, &mut out);
        assert_eq!(
            out,
            [
                PathBuf::from("crates/x/src/rows.rs"),
                PathBuf::from("crates/x/src/rows")
            ],
            "`{vis}mod rows;`"
        );
    }
}

/// The cfg is found past whatever stands between it and its module: an
/// attribute over several lines, one with a bracket in its text, two on
/// a line, a comment (blank in the view). One that belongs to the item
/// before is not found.
#[test]
fn a_gate_is_found_past_the_attributes_under_it() {
    let files = |view: &str| {
        let mut out = Vec::new();
        gated_module_files(Path::new("crates/x/src/lib.rs"), view, &mut out);
        out.len()
    };
    for between in [
        "#[allow(\n    clippy::disallowed_methods,\n    reason = \"a ] in its text\"\n)]\n",
        "#[doc(hidden)] #[allow(dead_code)]\n",
        "\n",
    ] {
        let gated = format!("#[cfg(test)]\n{between}pub mod rows;\n");
        assert_eq!(files(&gated), 2, "{between:?}");
        let shipped = format!("#[cfg(test)]\nfn model() {{}}\n{between}pub mod shipped;\n");
        assert_eq!(files(&shipped), 0, "{between:?}");
    }
}

/// A gated `#[path]` mount resolves to the file it names, beside the
/// declaring file, and not to a file of the module's own name.
#[test]
fn a_gated_path_mount_resolves_to_the_file_it_names() {
    let view = "#[cfg(test)]\n#[path = \"in_plane_rows.rs\"]\npub(super) mod rows;\n";
    let mut out = Vec::new();
    gated_module_files(Path::new("crates/x/src/boolean/reduce.rs"), view, &mut out);
    gated_module_files(
        Path::new("crates/x/src/spline/compose.rs"),
        "#[cfg(test)]\n#[path = \"../../tests/exact_q/mod.rs\"]\nmod exact_q;\n",
        &mut out,
    );
    assert_eq!(
        out,
        [
            PathBuf::from("crates/x/src/boolean/in_plane_rows"),
            PathBuf::from("crates/x/src/boolean/in_plane_rows.rs"),
            PathBuf::from("crates/x/tests/exact_q"),
            PathBuf::from("crates/x/tests/exact_q/mod.rs"),
        ]
    );
}

/// Does this tree hold any `.rs` file at all? Asked before the shared
/// walk, which treats an empty result as the caller's bug.
fn has_rust(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|e| {
        let p = e.path();
        if p.is_dir() {
            has_rust(&p)
        } else {
            p.extension().is_some_and(|x| x == "rs")
        }
    })
}

/// Deletes every balanced generic argument list, so one needle answers
/// for every way the same call can be spelled.
///
/// `<ProfileLoop<f64> as RawLoop<f64>>::new(` becomes
/// `<ProfileLoop as RawLoop>::new(` and `ProfileLoop::<f64>::new(`
/// becomes `ProfileLoop::new(`. The turbofish's `::` is eaten with the
/// list, which is what folds the second form onto the first.
pub(crate) fn without_generics(squashed: &str) -> String {
    let b = squashed.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        // Only an angle bracket that OPENS a generic list: preceded by
        // an identifier character or by a turbofish `::`. `a<b`, `->`
        // and `<<` are left alone.
        let opens = b[i] == b'<'
            && i > 0
            && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_' || b[i - 1] == b':');
        if opens {
            let mut depth = 0usize;
            let mut j = i;
            while j < b.len() {
                match b[j] {
                    b'<' => depth += 1,
                    b'>' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            if j < b.len() {
                // Eat a turbofish's `::` along with its list.
                if out.ends_with("::") {
                    out.truncate(out.len() - 2);
                }
                i = j + 1;
                continue;
            }
        }
        out.push(b[i] as char);
        i += 1;
    }
    out
}

/// Is this line a hand-written vertex table?
///
/// The needles are PATHS, not calls: `.map(ProfileLoop::new)` passes
/// the constructor without ever writing a `(` after it, and the first
/// draft of this matcher required one.
pub(crate) fn is_writer(line: &str) -> bool {
    let squashed: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let normal = without_generics(&squashed);
    [
        // The plain and turbofish spellings.
        "ProfileLoop::new",
        "ProfileLoop::polygon",
        // The trait named directly.
        "RawLoop::new",
        "RawLoop::polygon",
        // Fully qualified: `<ProfileLoop as RawLoop>::new`.
        "RawLoop>::new",
        "RawLoop>::polygon",
        // The constructed-loop fixture door.
        "ConstructedLoop::fixture",
        // The bulge-chain fixture helper, which reaches the lowering.
        "bulge_loop",
    ]
    .iter()
    .any(|m| normal.contains(m))
}

/// Every `src/` file in the repository, outside this crate.
fn production_sources(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for area in ["crates", "demos", "tools"] {
        let Ok(entries) = std::fs::read_dir(root.join(area)) else {
            continue;
        };
        for entry in entries.flatten() {
            if area == "crates" && entry.file_name() == "profile" {
                continue;
            }
            let src = entry.path().join("src");
            if src.is_dir() {
                out.extend(rust_sources(&src));
            }
        }
    }
    out.sort();
    out
}

/// **The tree as it stands**: no production source writes a vertex
/// table.
///
/// The scan is over `src/` only. `tests/`, `examples/` and `benches/`
/// are test targets — the door's whole population, and the reason it
/// still exists — so scanning them would be asking the wrong question.
///
/// The view is `code_and_literals`, so a comment showing the retired
/// spelling does not answer for a call. Literals are KEPT because the
/// module gates this scan resolves are spelled with one
/// (`feature = "test-support"`); the cost is that a needle written
/// inside a string would read as a writer, which is a false RED and
/// therefore the safe direction.
#[test]
fn no_production_source_writes_a_vertex_table() {
    let root = repo_root();
    let sources: Vec<(PathBuf, String)> = production_sources(&root)
        .into_iter()
        .map(|f| {
            let text = std::fs::read_to_string(&f).expect("a source file reads");
            (f, code_and_literals(&text))
        })
        .collect();
    assert!(
        sources.len() > 100,
        "the scanner found only {} source files — the tree's shape \
         changed and this census was about to pass vacuously",
        sources.len()
    );

    let mut gated = Vec::new();
    for (file, view) in &sources {
        gated_module_files(file, view, &mut gated);
    }

    let mut hits = Vec::new();
    for (file, view) in &sources {
        if gated.iter().any(|g| file.starts_with(g) || file == g) {
            continue;
        }
        let cut = test_module_starts_at(view);
        for (n, line) in view.lines().enumerate() {
            if n < cut && is_writer(line) {
                hits.push(format!(
                    "{}:{}",
                    file.strip_prefix(&root).unwrap_or(file).display(),
                    n + 1
                ));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "production source writes a vertex table by hand — author \
         through the `path` lattice, or, for a table that already \
         exists in another scalar, `ProfileLoop`'s walk:\n  {}",
        hits.join("\n  ")
    );
}

/// **The two arms are still the two arms** — the shape, read from the
/// source that declares it.
///
/// This row is deliberately the WEAKEST of the three, and says so: the
/// enforcement is the compiler. The trait item is declared at the
/// visibility its arm grants (`raw_door!(pub)` / `raw_door!(pub(crate))`),
/// so in a shipped build the item is crate-private and **any** `pub use`
/// of it, under any name, anywhere in the crate, is E0365 — measured,
/// with `pub use crate::RawLoop as LoopMint;` added to the carried
/// `path` module: red in the shut arm, green in the wide one.
///
/// What is left for a row is that nobody quietly replaces that shape
/// with a gated re-export again, which is the shape the reviews broke:
/// while the item was `pub` in a private module, that same one-line
/// re-export compiled and sixteen rows stayed green.
#[test]
fn the_door_is_declared_at_its_arms_visibility() {
    let text = std::fs::read_to_string(repo_root().join("crates/profile/src/lib.rs"))
        .expect("profile's lib.rs reads");
    let view = code_and_literals(&text);
    let wide = "#[cfg(any(test, feature = \"test-support\"))]\nraw_door!(pub);";
    let shut = "#[cfg(not(any(test, feature = \"test-support\")))]\nraw_door!(pub(crate));";
    assert!(
        view.contains(wide),
        "the door's OPEN arm is not `raw_door!(pub)` under the test gate \
         — if the spelling moved, move this row with it"
    );
    assert!(
        view.contains(shut),
        "the door's SHUT arm is not `raw_door!(pub(crate))` — a shut arm \
         that declares the trait `pub` puts the minting tier back on \
         every shipped build's surface, and a re-export of it would then \
         compile"
    );
    assert!(
        view.contains("$vis trait RawLoop<T: Real>: Sized {"),
        "the trait is no longer declared at the macro's visibility \
         parameter — a literal visibility on the item is the gated \
         re-export shape coming back under another name"
    );
    assert!(
        !view.contains("pub trait RawLoop"),
        "`RawLoop` is declared `pub` somewhere — a literal `pub trait` is \
         exported unconditionally, and every re-export of it then \
         compiles too"
    );
    assert!(
        !view.contains("use raw_loop::RawLoop"),
        "the door is reached through a re-export again; the arms are the \
         declaration itself now, and a re-export is what this row exists \
         to keep out"
    );
}

/// **A crate that names the door must be able to REACH it**, from its
/// own manifest and not from a sibling's.
///
/// Cargo unifies features across a build graph, so a crate whose test
/// targets name a gated item compiles green inside a workspace build
/// where some OTHER crate's dev-dependency happens to turn the feature
/// on — and reds the moment someone builds it alone. That is not a
/// hypothetical: at this branch's first head `crates/sweep`'s
/// `test-support` did not forward `profile/test-support` while
/// `sweep/src/test_support.rs` named `profile::RawLoop`, and
/// `cargo check -p verbs --all-targets` was red with E0603 and five
/// E0599s against a fully green workspace.
///
/// Two textual requirements, one per half of that failure:
///
/// 1. a crate whose TEST-VISIBLE sources name the door names
///    `test-support` in its manifest;
/// 2. a crate whose `src/` names the door and that declares its own
///    `test-support` feature FORWARDS `profile/test-support` — the
///    exact miss above.
///
/// Textual, so it cannot see a feature reached through a two-deep
/// forward chain that spells neither string. The instrument for that is
/// a per-member `cargo check`, which this unit ran across all 18
/// workspace members and all 4 excluded roots and which CI does not
/// run; a permanent gate for compile-shaped proof was weighed and
/// declined (`work/ciw/raw-door-compile-proof-needs-a-gate.md`, closed).
#[test]
fn every_crate_that_names_the_door_reaches_it() {
    let root = repo_root();
    let mut roots = Vec::new();
    for area in ["crates", "demos", "tools"] {
        let Ok(entries) = std::fs::read_dir(root.join(area)) else {
            continue;
        };
        for entry in entries.flatten() {
            if entry.path().join("Cargo.toml").is_file() {
                roots.push(entry.path());
            }
        }
    }
    roots.sort();
    assert!(
        roots.len() > 15,
        "the scanner found only {} cargo roots — the tree's shape changed",
        roots.len()
    );

    let mut faults = Vec::new();
    for krate in &roots {
        let name = krate
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if name == "profile" {
            continue;
        }
        // Comment lines are dropped BEFORE the containment checks: a
        // manifest whose prose explains the forward would otherwise
        // answer for the forward itself, and this row measured that on
        // itself — with the forward deleted and the comment left, it
        // still passed.
        let manifest: String = std::fs::read_to_string(krate.join("Cargo.toml"))
            .expect("a manifest reads")
            .lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n");

        let names_door = |dir: &Path| -> bool {
            // `rust_sources` PANICS on a walk that finds nothing (its
            // anti-vacuity rule), and `benches/` is legitimately absent
            // or empty here — so the emptiness is answered before the
            // shared walk is asked.
            dir.is_dir()
                && has_rust(dir)
                && rust_sources(dir).iter().any(|f| {
                    let text = std::fs::read_to_string(f).unwrap_or_default();
                    code_and_literals(&text).lines().any(is_writer)
                })
        };
        let in_tests = ["tests", "examples", "benches"]
            .iter()
            .any(|d| names_door(&krate.join(d)));
        let in_src = names_door(&krate.join("src"));

        if (in_tests || in_src) && !manifest.contains("test-support") {
            faults.push(format!(
                "{name}: names the raw door but its manifest never says \
                 `test-support` — the door is gated, and a build of this \
                 crate alone cannot reach it"
            ));
        }
        if in_src
            && manifest.contains("\ntest-support = [")
            && !manifest.contains("profile/test-support")
        {
            faults.push(format!(
                "{name}: `src/` names the raw door and this crate has its \
                 own `test-support` feature, but that feature does not \
                 forward `profile/test-support` — it compiles only where \
                 a sibling's dev-dependency unifies the feature in"
            ));
        }
    }
    assert!(
        faults.is_empty(),
        "a crate cannot reach the door it names:\n  {}",
        faults.join("\n  ")
    );
}

/// **The type's own public surface mints nothing** — the hole the
/// review's mutation C found, closed.
///
/// Gating the TRAIT gates the trait. It says nothing about an inherent
/// `pub fn from_table(vertices) -> Self` added to `impl ProfileLoop`
/// three lines below it, which is a fourth door wearing no gate at all
/// — and when that mutation was applied, every row in this file, the
/// façade's root-export census and `seal.rs` all stayed green.
///
/// So every public inherent fn on the type takes a receiver: a method
/// reads or derives from a loop that already exists, and an associated
/// fn with no `self` is a constructor, the authoring tier the Q1 ruling
/// retired.
///
/// **What this cannot see**: a receiver method that mints from a table
/// it is handed (`with_vertices(&self, v)`), which takes `self` and
/// reads nothing of it. Telling that from a reader is reading the body.
#[test]
fn the_types_public_surface_mints_nothing() {
    let text = std::fs::read_to_string(repo_root().join("crates/profile/src/lib.rs"))
        .expect("profile's lib.rs reads");
    let view = code_and_literals(&text);

    // The inherent impl blocks on the type, by their opening lines; the
    // trait impl inside the macro is not one of them.
    let lines: Vec<&str> = view.lines().collect();
    let mut found: Vec<(String, bool)> = Vec::new();
    let mut inside = false;
    for (i, line) in lines.iter().enumerate() {
        if line.starts_with("impl ProfileLoop<") || line.starts_with("impl<T: Real> ProfileLoop<") {
            inside = true;
            continue;
        }
        if inside && *line == "}" {
            inside = false;
            continue;
        }
        if inside && let Some(rest) = line.trim_start().strip_prefix("pub fn ") {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            // The first parameter: after the `(` on this line, or on the
            // next line once rustfmt wraps the signature.
            let after = rest.split_once('(').map_or("", |(_, p)| p).trim_start();
            let first = if after.is_empty() {
                lines.get(i + 1).map_or("", |l| l.trim_start())
            } else {
                after
            };
            // `self`, `&self`, `&'a mut self`, `self: Box<Self>`: the
            // receiver is the word `self` itself, not a name starting so.
            let first = first.trim_start_matches('&').trim_start();
            let first = match first.strip_prefix('\'') {
                Some(rest) => rest
                    .trim_start_matches(|c: char| c.is_alphanumeric() || c == '_')
                    .trim_start(),
                None => first,
            };
            let first = first.strip_prefix("mut ").unwrap_or(first).trim_start();
            let word: String = first
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            found.push((name, word == "self"));
        }
    }
    assert!(
        !found.is_empty(),
        "the scanner found no inherent methods on ProfileLoop — the impl \
         blocks were re-spelled and this row is reading nothing"
    );
    let constructors: Vec<&String> = found
        .iter()
        .filter(|(_, takes_self)| !takes_self)
        .map(|(name, _)| name)
        .collect();
    assert!(
        constructors.is_empty(),
        "`ProfileLoop` has a public associated fn with no receiver: {constructors:?}. A \
         method that READS or derives from a loop is welcome. One that MINTS a loop from a \
         vertex table is the authoring tier coming back as an inherent method, where the \
         raw door's gate cannot reach it: that is a ruling, not an edit."
    );
}
