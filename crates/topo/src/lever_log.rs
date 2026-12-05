//! **Instrument only, never merged** (`oneround/link-departure`'s base
//! measurement): where `CAD_LINK_LEVER_LOG` names a file, every ray
//! decision of the link logs the lever it is read at today beside the
//! departure record's bounds. One line per decision, tab-separated:
//! test, reader, carrier kinds, old lever, bounds below and above, and
//! the reading's sign at each.
#![allow(clippy::all, clippy::pedantic, missing_docs, dead_code)]

use core::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write;

/// What the seam knew of a ray: its carrier kind, the length it placed
/// it at, and the record's reach.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Info<T> {
    pub kind: &'static str,
    pub old: T,
    pub below: T,
    pub above: T,
}

thread_local! {
    static REG: RefCell<HashMap<String, Box<dyn Any>>> = RefCell::new(HashMap::new());
}

pub(crate) fn on() -> bool {
    std::env::var_os("CAD_LINK_LEVER_LOG").is_some()
}

pub(crate) fn register<T: 'static + Copy, K: core::fmt::Debug>(key: K, info: Info<T>) {
    if on() {
        REG.with(|r| r.borrow_mut().insert(format!("{key:?}"), Box::new(info)));
    }
}

pub(crate) fn lookup<T: 'static + Copy, K: core::fmt::Debug>(key: K) -> Option<Info<T>> {
    REG.with(|r| {
        r.borrow()
            .get(&format!("{key:?}"))
            .and_then(|b| b.downcast_ref::<Info<T>>().copied())
    })
}

pub(crate) fn line(fields: &[String]) {
    let Some(path) = std::env::var_os("CAD_LINK_LEVER_LOG") else {
        return;
    };
    let test = std::env::var("NEXTEST_TEST_NAME")
        .ok()
        .or_else(|| std::thread::current().name().map(str::to_owned))
        .unwrap_or_default();
    let ty = core::any::type_name::<()>();
    let _ = ty;
    let mut s = test;
    for f in fields {
        s.push('\t');
        s.push_str(f);
    }
    s.push('\n');
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(s.as_bytes());
    }
}
