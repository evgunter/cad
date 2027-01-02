//! Scratch: why a whole-edge reading ended undecided.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, missing_docs)]
use std::cell::RefCell;

std::thread_local! {
    static NOTES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static LAST: RefCell<(String, String)> = const { RefCell::new((String::new(), String::new())) };
}

pub fn clear() {
    NOTES.with(|n| n.borrow_mut().clear());
}

pub fn note(s: impl FnOnce() -> String) {
    NOTES.with(|n| {
        let mut n = n.borrow_mut();
        if n.len() < 40 {
            let s = s();
            if n.last() != Some(&s) {
                n.push(s);
            }
        }
    });
}

/// Settles the walk's tag: `last` is how its final means ended.
pub fn settle(last: String) {
    let notes = NOTES.with(|n| n.borrow().clone());
    let poison = notes.iter().any(|n| n.starts_with("binomials"));
    let contact = notes.iter().find(|n| n.starts_with("contact:")).cloned();
    let sides = notes.iter().rev().find(|n| n.starts_with("sides:")).cloned();
    let head = |s: String| s.split(' ').next().unwrap_or("").to_owned();
    let tag = if poison {
        "degree".to_owned()
    } else if last.starts_with("pairing") {
        sides.map_or(last.clone(), head)
    } else if last.starts_with("contact") {
        contact.map_or(last.clone(), head)
    } else if let (true, Some(c)) = (last.starts_with("noarm") || last.starts_with("turn"), contact) {
        format!("{}+{}", head(last.clone()), head(c))
    } else {
        head(last.clone())
    };
    LAST.with(|l| *l.borrow_mut() = (tag, format!("{last} | {}", notes.join(" ; "))));
}

pub fn last() -> (String, String) {
    LAST.with(|l| l.borrow().clone())
}

pub fn kind<T: geom_core::Real>(s: &geom::Surface<T>) -> String {
    let d = format!("{s:?}");
    d.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("?").to_owned()
}

pub fn carrier<T: geom_core::Real>(s: &geom::Curve3<T>) -> String {
    let d = format!("{s:?}");
    d.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("?").to_owned()
}

/// Whether the environment refuses `tag` at `site`.
pub fn refuses(site: &str, tag: &str) -> bool {
    if std::env::var("CAD_UNREAD_SITE").unwrap_or_else(|_| "rest".into()) != site {
        return false;
    }
    std::env::var("CAD_UNREAD_REFUSE")
        .is_ok_and(|v| v.split(',').any(|p| p == "all" || (!p.is_empty() && tag.starts_with(p))))
}

pub fn log(line: impl FnOnce() -> String) {
    if let Ok(path) = std::env::var("CAD_UNREAD_LOG") {
        use std::io::Write as _;
        let mut args = std::env::args();
        let exe = args.next().unwrap_or_default();
        let exe = exe.rsplit('/').next().unwrap_or("").to_owned();
        let name = args.find(|a| !a.starts_with('-')).unwrap_or_default();
        let thread = std::thread::current().name().unwrap_or("").to_owned();
        let line = format!("{exe}\t{name}\t{thread}\t{}\n", line().replace('\n', " "));
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = f.write_all(line.as_bytes());
        }
    }
}

pub fn f<T: 'static + Copy>(x: T) -> Option<f64> {
    (&x as &dyn std::any::Any).downcast_ref::<f64>().copied()
}
