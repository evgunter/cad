//! **The binder door** (D10 `[repetition]`): `Doc.each`, the way Python
//! writes repetition as one action. `DocEdit.set_yields` and
//! `VarDecl.index` stay public, and write a binder edit by edit.
//!
//! A binder `{k in D: …}` is a scope in the recipe. Python opens one
//! with `Doc.each(domain, body)`: the door declares the binder's index
//! (or, for a family's own keys, re-enters the family's binder), calls
//! `body` with the index, and writes what `body` returns as the
//! binder's yields. `with doc.each(domain) as k:` is the same door
//! over a block: its yields are the block's ends, each node the block
//! inserted inside the binder whose outputs nothing else in the block
//! reads.
//!
//! Either form is one action: if `body` raises, the block raises, or
//! the kernel refuses the yields, the document is as it was before the
//! door, and the error propagates.

use pncad::document as d;
use pncad::tolerance::Tol;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyList, PyTuple};

use super::doc::{Doc, NodeId, Var, edit_err};
use super::expr::SlotArg;

/// **What a binder ranges over**: a count, one per index, for a binder
/// of its own; or a family, whose binder is re-entered so its members
/// are read in lockstep.
#[derive(FromPyObject)]
pub(crate) enum Domain {
    /// A family by its node: a pattern's copy, read whole.
    Family(NodeId),
    /// Several counts, one per index, outermost first.
    Counts(Vec<SlotArg>),
    /// One count, or a family by its variable.
    One(SlotArg),
}

impl Domain {
    /// **`domain` as a binder ranges over it**, or a `TypeError` in the
    /// door's own words for anything that is neither a count, a
    /// sequence of counts nor a family.
    pub(crate) fn of(domain: &Bound<'_, PyAny>) -> PyResult<Self> {
        domain.extract::<Self>().map_err(|_| {
            let kind = domain
                .get_type()
                .name()
                .map_or_else(|_| "?".to_owned(), |name| name.to_string());
            PyTypeError::new_err(format!(
                "a binder ranges over a count (an int, a count Formula or a variable), a \
                 sequence of counts, or a family (a pattern's node or a yield's Var); got {kind}"
            ))
        })
    }
}

/// **The document as it stood before the door**, and the action the
/// door opens: put back whole on any error, or landed as one action.
struct Snapshot {
    inner: d::ProfileDoc,
    maintenance: Vec<d::Maintenance>,
    /// The action open before this door: `Some` where this door runs
    /// inside another's (a body that writes a binder of its own), which
    /// then lands the whole.
    outer: Option<Vec<d::Maintenance>>,
}

impl Snapshot {
    /// Take the snapshot and open the door's action: every edit taken
    /// up from here on adds its maintenance to it ([`Doc::action`]).
    fn open(doc: &mut Doc) -> Self {
        let snapshot = Self {
            inner: doc.inner.clone(),
            maintenance: doc.maintenance.clone(),
            outer: doc.action.clone(),
        };
        if doc.action.is_none() {
            doc.action = Some(Vec::new());
        }
        snapshot
    }

    /// The action landed: an outermost door makes its whole maintenance
    /// `last_maintenance`; a door inside another leaves it to that one.
    fn land(self, doc: &mut Doc) {
        if self.outer.is_none() {
            doc.maintenance = doc.action.take().unwrap_or_default();
        }
    }

    /// Put the document back as it stood, through the one swap point
    /// ([`Doc::take_up`]), with the action open before this door.
    fn restore(self, doc: &mut Doc) {
        doc.action = None;
        doc.take_up(self.inner, self.maintenance);
        doc.action = self.outer;
    }
}

/// The binder a door writes into, by its first index, and its indices.
struct Opened {
    binder: d::VarId,
    indices: Vec<d::VarId>,
}

/// A name no variable of `doc` holds: `stem`, else `stem_2`, `stem_3`, ….
fn fresh(doc: &d::ProfileDoc, stem: &str) -> d::VarName {
    let taken = |name: &str| doc.var_named(name).is_some();
    let name = if taken(stem) {
        (2..)
            .map(|n| format!("{stem}_{n}"))
            .find(|name| !taken(name))
            .unwrap_or_else(|| unreachable!("the naturals are unbounded"))
    } else {
        stem.to_owned()
    };
    d::VarName::new(name).unwrap_or_else(|err| unreachable!("a fresh index name parses: {err}"))
}

/// The binder of the family `var` reads whole, if `var` is a yield.
fn family_binder(doc: &d::ProfileDoc, var: d::VarId) -> Option<Opened> {
    let binder = doc.yielding(var)?;
    Some(Opened {
        binder,
        indices: doc.binder_indices(binder),
    })
}

/// Open the binder `domain` names in `doc`: declare its indices, or
/// find the family's binder.
fn open(py: Python<'_>, doc: &mut Doc, domain: &Domain, name: Option<&str>) -> PyResult<Opened> {
    let re_entered = matches!(domain, Domain::Family(_))
        || matches!(domain, Domain::One(SlotArg::Var(var)) if doc.inner.yielding(var.0).is_some());
    if re_entered && let Some(name) = name {
        return Err(PyValueError::new_err(format!(
            "a family's binder is re-entered with the indices it already has, so `name={name}` \
             names nothing. Recourse: drop `name=`; the body is handed the family's own indices"
        )));
    }
    let counts: Vec<&SlotArg> = match domain {
        Domain::Family(node) => {
            let outputs = doc.inner.outputs(node.0);
            return outputs
                .iter()
                .find_map(|&out| family_binder(&doc.inner, out))
                .ok_or_else(|| {
                    PyValueError::new_err(format!(
                        "{} is no family a binder yields, so it names no keys to range over",
                        pncad::document::sentence!(
                            pncad::document::Speaker::of(&doc.inner).node(node.0)
                        )
                    ))
                });
        }
        Domain::One(SlotArg::Var(var)) if doc.inner.yielding(var.0).is_some() => {
            return family_binder(&doc.inner, var.0)
                .ok_or_else(|| unreachable!("a yield has a binder"));
        }
        Domain::One(count) => vec![count],
        Domain::Counts(counts) => counts.iter().collect(),
    };
    if counts.is_empty() {
        return Err(PyValueError::new_err(
            "a binder ranges over at least one count",
        ));
    }
    let stem = name.unwrap_or("k");
    let mut indices: Vec<d::VarId> = Vec::with_capacity(counts.len());
    for (at, count) in counts.into_iter().enumerate() {
        let name = if at == 0 {
            fresh(&doc.inner, stem)
        } else {
            fresh(&doc.inner, &format!("{stem}{at}"))
        };
        let edit = d::DocEdit::DeclareVar {
            name: name.clone(),
            def: d::VarDecl::Index {
                count: count.formula(py, d::Dimension::Count)?,
                after: indices
                    .last()
                    .map(|&prev| d::Formula::var(prev, d::Dimension::Count)),
            },
        };
        let applied =
            d::apply(&doc.inner, &edit, Tol::witness()).map_err(|err| edit_err(py, &err))?;
        doc.accept(applied);
        indices.push(
            doc.inner
                .var_named(name.as_str())
                .unwrap_or_else(|| unreachable!("a declared index is named")),
        );
    }
    Ok(Opened {
        binder: indices[0],
        indices,
    })
}

/// The index handle `body` takes: one `Var`, or a tuple of them.
fn handle<'py>(
    py: Python<'py>,
    doc: &d::ProfileDoc,
    opened: &Opened,
) -> PyResult<Bound<'py, PyAny>> {
    let vars: Vec<Var> = opened.indices.iter().map(|&k| Var::of(doc, k)).collect();
    match vars.as_slice() {
        [one] => Ok(Bound::new(py, *one)?.into_any()),
        _ => Ok(PyTuple::new(py, vars)?.into_any()),
    }
}

/// The variables a body's return names as yields: a node's outputs, a
/// variable itself, or each of a sequence of those.
fn yields_of(doc: &d::ProfileDoc, value: &Bound<'_, PyAny>) -> PyResult<Vec<d::VarId>> {
    if value.is_none() {
        return Ok(Vec::new());
    }
    if let Ok(node) = value.extract::<NodeId>() {
        return Ok(doc.outputs(node.0));
    }
    if let Ok(var) = value.extract::<Var>() {
        return Ok(vec![var.0]);
    }
    if value.is_instance_of::<PyList>() || value.is_instance_of::<PyTuple>() {
        let mut out = Vec::new();
        for item in value.try_iter()? {
            out.extend(yields_of(doc, &item?)?);
        }
        return Ok(out);
    }
    Err(PyTypeError::new_err(format!(
        "a binder yields nodes and variables, got {}",
        value.get_type().name()?
    )))
}

/// Write `added` after the binder's yields, skipping one it yields
/// ([`d::DocEdit::yielding_more`], the one spelling).
fn write_yields(
    py: Python<'_>,
    doc: &mut Doc,
    opened: &Opened,
    added: &[d::VarId],
) -> PyResult<()> {
    let edit = d::DocEdit::yielding_more(&doc.inner, opened.binder, added);
    let applied = d::apply(&doc.inner, &edit, Tol::witness()).map_err(|err| edit_err(py, &err))?;
    doc.accept(applied);
    Ok(())
}

/// The block's ends: each node inserted since `before` that stands in
/// the binder and whose outputs no other inserted node reads.
fn ends(doc: &d::ProfileDoc, opened: &Opened, before: &[d::RecipeNodeId]) -> Vec<d::VarId> {
    let added: Vec<d::RecipeNodeId> = doc
        .ids()
        .into_iter()
        .filter(|id| !before.contains(id))
        .collect();
    let inside = |id: d::RecipeNodeId| {
        doc.node_reach(id)
            .chain()
            .is_some_and(|chain| chain.iter().any(|k| opened.indices.contains(k)))
    };
    let mut out = Vec::new();
    for &id in &added {
        if !inside(id) || matches!(doc.node(id), Some(d::Node::Assertion(_))) {
            continue;
        }
        let outputs = doc.outputs(id);
        let read_inside = added
            .iter()
            .any(|&other| other != id && doc.upstream(other).contains(&id));
        if !read_inside {
            out.extend(outputs);
        }
    }
    out
}

/// **The binder door over a Rust body**: open the binder `domain`
/// names, hand `body` its index, write what `body` answers as yields —
/// or put the document back and raise. `Doc.each`'s body form, and
/// the preset writers' (`Doc.linear_pattern` and its kin).
pub(crate) fn each_with<'py>(
    slf: &Bound<'py, Doc>,
    domain: &Domain,
    name: Option<&str>,
    body: impl FnOnce(Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let py = slf.py();
    let snapshot = Snapshot::open(&mut slf.borrow_mut());
    let run = || -> PyResult<Bound<'py, PyAny>> {
        let opened = open(py, &mut slf.borrow_mut(), domain, name)?;
        let k = handle(py, &slf.borrow().inner, &opened)?;
        let value = body(k)?;
        let added = yields_of(&slf.borrow().inner, &value)?;
        write_yields(py, &mut slf.borrow_mut(), &opened, &added)?;
        Ok(value)
    };
    match run() {
        Ok(value) => {
            snapshot.land(&mut slf.borrow_mut());
            Ok(value)
        }
        Err(err) => {
            snapshot.restore(&mut slf.borrow_mut());
            Err(err)
        }
    }
}

/// `Doc.each(domain, body)` with a Python `body`.
pub(crate) fn each_call<'py>(
    slf: &Bound<'py, Doc>,
    domain: &Domain,
    body: &Bound<'py, PyAny>,
    name: Option<&str>,
) -> PyResult<Bound<'py, PyAny>> {
    each_with(slf, domain, name, |k| body.call1((k,)))
}

/// **A preset writer's body**: insert the one placement `node` builds
/// from the binder's index, answering its id — the binder's yield.
pub(crate) fn preset<'py>(
    slf: &Bound<'py, Doc>,
    domain: &Domain,
    name: Option<&str>,
    node: impl FnOnce(&Bound<'py, PyAny>) -> PyResult<super::doc::Node>,
) -> PyResult<NodeId> {
    let py = slf.py();
    let value = each_with(slf, domain, name, |k| {
        let node = node(&k)?;
        let id = slf
            .borrow_mut()
            .insert_node(node.inner, None)
            .map_err(|err| edit_err(py, &err))?;
        Ok(Bound::new(py, id)?.into_any())
    })?;
    Ok(value.extract::<NodeId>()?)
}

/// **A binder over a block**: `with doc.each(domain) as k:`. The block
/// inserts the binder's steps; on leaving it, the binder yields the
/// block's ends — each node inserted inside the binder whose outputs no
/// other node of the block reads. An assertion in the block is no yield:
/// it states a fact of each member, and nothing reads it. If the block
/// raises, or the kernel refuses the yields, the document is as it was
/// before `with`. A block is entered once.
#[pyclass(module = "pncad", unsendable)]
pub(crate) struct Each {
    doc: Py<Doc>,
    domain: Domain,
    name: Option<String>,
    entered: Option<(Snapshot, Opened, Vec<d::RecipeNodeId>)>,
    /// Whether the block was ever entered: a block is one binder, so it
    /// is entered once, and never again after it is left.
    used: bool,
}

impl Each {
    pub(crate) fn new(doc: Py<Doc>, domain: Domain, name: Option<String>) -> Self {
        Self {
            doc,
            domain,
            name,
            entered: None,
            used: false,
        }
    }
}

#[pymethods]
impl Each {
    fn __enter__<'py>(&mut self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        if self.used {
            return Err(PyValueError::new_err(
                "a binder's block is entered once: it writes one binder. Recourse: call \
                 `doc.each(…)` again for another",
            ));
        }
        self.used = true;
        let doc = self.doc.bind(py);
        let snapshot = Snapshot::open(&mut doc.borrow_mut());
        let before = doc.borrow().inner.ids();
        let opened = open(
            py,
            &mut doc.borrow_mut(),
            &self.domain,
            self.name.as_deref(),
        );
        let opened = match opened {
            Ok(opened) => opened,
            Err(err) => {
                snapshot.restore(&mut doc.borrow_mut());
                return Err(err);
            }
        };
        let k = match handle(py, &doc.borrow().inner, &opened) {
            Ok(k) => k,
            Err(err) => {
                snapshot.restore(&mut doc.borrow_mut());
                return Err(err);
            }
        };
        self.entered = Some((snapshot, opened, before));
        Ok(k)
    }

    fn __exit__(
        &mut self,
        py: Python<'_>,
        kind: Option<&Bound<'_, PyAny>>,
        value: Option<&Bound<'_, PyAny>>,
        traceback: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<bool> {
        // Only the kind says whether the block raised.
        let _ = (value, traceback);
        let Some((snapshot, opened, before)) = self.entered.take() else {
            return Err(PyValueError::new_err(
                "a binder's block is left once, after it is entered",
            ));
        };
        let doc = self.doc.bind(py);
        if kind.is_some_and(|k| !k.is_none()) {
            snapshot.restore(&mut doc.borrow_mut());
            return Ok(false);
        }
        let added = ends(&doc.borrow().inner, &opened, &before);
        let written = write_yields(py, &mut doc.borrow_mut(), &opened, &added);
        if let Err(err) = written {
            snapshot.restore(&mut doc.borrow_mut());
            return Err(err);
        }
        snapshot.land(&mut doc.borrow_mut());
        Ok(false)
    }

    fn __repr__(&self) -> &'static str {
        "Each(…)"
    }
}

/// Register the binder door's block type on the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Each>()?;
    Ok(())
}
