import re,sys
p='crates/topo/src/injective.rs'
s=open(p).read()
def rep(old,new,count=1):
    global s
    assert s.count(old)==count, (old, s.count(old))
    s=s.replace(old,new)

# helper
rep('''/// Whether the first-order arms left a pair open: split, or stuck where no
/// first-order separator reads it.
fn unparted(got: &Outcome) -> bool {''','''/// r10600 scratch: mutant switches.
fn r10600(m: &str) -> bool {
    static M: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    M.get_or_init(|| {
        std::env::var("R10600_M")
            .map(|v| v.split(',').map(str::to_owned).collect())
            .unwrap_or_default()
    })
    .iter()
    .any(|x| x == m)
}
/// r10600 scratch: trace.
fn r10600_trace(what: &str) {
    use std::io::Write;
    static F: std::sync::OnceLock<Option<std::sync::Mutex<std::fs::File>>> =
        std::sync::OnceLock::new();
    let f = F.get_or_init(|| {
        std::env::var("R10600_TRACE").ok().and_then(|p| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(p)
                .ok()
                .map(std::sync::Mutex::new)
        })
    });
    if let Some(f) = f {
        let t = std::thread::current();
        if let Ok(mut f) = f.lock() {
            let _ = writeln!(f, "{}\\t{}", t.name().unwrap_or("?"), what);
        }
    }
}
thread_local! {
    static R10600_WAY: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// Whether the first-order arms left a pair open: split, or stuck where no
/// first-order separator reads it.
fn unparted(got: &Outcome) -> bool {''')

# bowed: record which
rep('''            match bowed_across(&psi, sep, face, across, band) {
                Bowed::Off => return Bowed::Off,''','''            match bowed_across(&psi, sep, face, across, band) {
                Bowed::Off => {
                    R10600_WAY.with(|w| {
                        let kind = |p: &Piece<'_>| format!("{:?}", core::mem::discriminant(p.surface));
                        let prev = w.borrow().clone();
                        *w.borrow_mut() = format!(
                            "face={} sep={} across={:?} ways={} cell={:?}",
                            kind(face), kind(sep), across, prev, face.rect()
                        );
                    });
                    return Bowed::Off;
                }''')

# bowed_across
rep('''    let bounded = extent[across.index()];
    if bounded.is_some_and(|whole| read(Ways::Both, whole)) {
        return Bowed::Off;
    }
    let hull = || {
        (turns && b.closes)''','''    let bounded = extent[across.index()];
    if bounded.is_some_and(|whole| read(Ways::Both, whole)) {
        R10600_WAY.with(|w| *w.borrow_mut() = "Both".to_owned());
        return Bowed::Off;
    }
    let hull = || {
        (turns && (b.closes || r10600("closes")))''')
rep('''        let part = (cell.0.max(lo), cell.1.min(hi));
        if read(Ways::Down, (lo, part.1)) || read(Ways::Up, (part.0, hi)) {
            continue;
        }''','''        let part = if r10600("nocut") {
            cell
        } else {
            (cell.0.max(lo), cell.1.min(hi))
        };
        let (dn, up) = if r10600("ways") {
            (Ways::Up, Ways::Down)
        } else {
            (Ways::Down, Ways::Up)
        };
        if read(dn, (lo, part.1)) || read(up, (part.0, hi)) {
            if r10600("firstpart") {
                R10600_WAY.with(|w| *w.borrow_mut() = "OneEnd".to_owned());
                return Bowed::Off;
            }
            continue;
        }''')
rep('''        (_, true) => Bowed::InSmaller(None),
        (_, false) => Bowed::Off,
    }''','''        (_, true) => Bowed::InSmaller(None),
        (_, false) => {
            R10600_WAY.with(|w| *w.borrow_mut() = "OneEnd".to_owned());
            Bowed::Off
        }
    }''')
# bows_off
rep('''    let (b, along) = (face.boundary, across.other());
    let Ok(Extent::Known(extent)) = face_extent(face.surface, b, band) else {
        return false;
    };
    let cell = along.of(face.rect());''','''    let (b, along) = (face.boundary, across.other());
    if let Ok(off) = std::env::var("R10600_OFF") {
        let hit = match ways {
            Ways::Both => off.contains("both"),
            Ways::Down | Ways::Up => off.contains("oneend"),
        };
        if hit || off.contains("all") {
            return false;
        }
    }
    let Ok(Extent::Known(extent)) = face_extent(face.surface, b, band) else {
        return false;
    };
    let cell = along.of(face.rect());''')
rep('''            if !(lo <= cell.0 && cell.1 <= hi) {
                return false;
            }
            cell''','''            if !(lo <= cell.0 && cell.1 <= hi) && !r10600("sheet") {
                return false;
            }
            cell''')
rep('''        .then(|| face_nappe(face.surface, b, band))
        .flatten();
    let run = match nappe {''','''        .then(|| face_nappe(face.surface, b, band))
        .flatten();
    let nappe = if r10600("nonappeclip") {
        nappe.map(|(_, a)| (run.0.abs() < run.1.abs(), a))
    } else {
        nappe
    };
    let run = match nappe {''')
rep('''    if b.collapsed()
        .iter()
        .any(|v| !sep.boundary.vertices.contains_key(v))
    {
        return false;
    }
    let rect = |w''','''    if b.collapsed()
        .iter()
        .any(|v| !sep.boundary.vertices.contains_key(v))
        && !r10600("collapsed")
    {
        return false;
    }
    let rect = |w''')
rep('''        Ways::Both => flip(bend),
        Ways::Down | Ways::Up => {''','''        Ways::Both if r10600("bothside") => bend,
        Ways::Both => flip(bend),
        Ways::Down | Ways::Up => {''')
rep('''            let leaving = if (ways == Ways::Down) == (bend == Sign::Positive) {''','''            let leaving = if ((ways == Ways::Down) == (bend == Sign::Positive)) || r10600("leaving") {''')
rep('''            let wrong = certified_lo(leaving).min(0.0).abs();
            if wrong > 0.0 {''','''            let wrong = certified_lo(leaving).min(0.0).abs();
            if wrong > 0.0 && !r10600("depth") {''')
rep('''                let deep = at(wrong).powi(2) / (second.abs() * at(2.0));
                if !off.is_some_and(|off| is_zero(at(certified_hi(off)) + deep, band)) {
                    return false;
                }''','''                let deep = at(wrong).powi(2) / (second.abs() * at(2.0));
                let ok = if r10600("nooff") {
                    is_zero(deep, band)
                } else if r10600("nodeep") {
                    off.is_some_and(|off| is_zero(at(certified_hi(off)), band))
                } else if r10600("twoeps") {
                    off.is_some_and(|off| is_zero(at(certified_hi(off)), band)) && is_zero(deep, band)
                } else {
                    off.is_some_and(|off| is_zero(at(certified_hi(off)) + deep, band))
                };
                if !ok {
                    return false;
                }''')
rep('''        if e.arc.is_none() {
            return false;
        }
        if shared_edge(e.key) {''','''        if e.arc.is_none() {
            if r10600("noarc") {
                continue;
            }
            return false;
        }
        if shared_edge(e.key) {''')
rep('''            if matches!(named(face, sep, e.key), Named::Tie | Named::Slit) {
                return false;
            }''','''            if matches!(named(face, sep, e.key), Named::Tie | Named::Slit) && !r10600("tie") {
                return false;
            }''')
rep('''                    decided |= on == Some(side);
                    on == Some(side)
                }''','''                    decided |= on == Some(side);
                    on == Some(side) || r10600("decided")
                }''')
rep('''                (None, Some(curve), _) if !turns => clear(curve.on(along, iv(curve.span()))),''','''                (None, Some(_), _) if r10600("clear") => true,
                (None, Some(curve), _) if !turns || r10600("turnsclear") => clear(curve.on(along, iv(curve.span()))),''')
rep('''            if !read {
                return false;
            }
        }
    }
    let crossed = |class: &Option<crate::EdgeClass>| match class {
        Some(crate::EdgeClass::Crease(_)) => true,
        // Zero at two ends, the bend leaves `ψ` a slope at each.
        None => ways == Ways::Both,
        Some(_) => false,
    };
    // A line that leaves by none of them is a boundary with an edge missing.
    (decided || !classes.is_empty())
        && classes.iter().all(|(_, class)| crossed(class))
        && held_to_turns(&classes, |_| true, psi, sep, side).is_ok()''','''            if !read {
                return false;
            }
        }
    }
    let crossed = |class: &Option<crate::EdgeClass>| match class {
        _ if r10600("crease") => true,
        Some(crate::EdgeClass::Crease(_)) => true,
        // Zero at two ends, the bend leaves `ψ` a slope at each.
        None => ways == Ways::Both && !r10600("noneboth"),
        Some(_) => false,
    };
    // A line that leaves by none of them is a boundary with an edge missing.
    ((decided || !classes.is_empty()) || r10600("nonempty"))
        && classes.iter().all(|(_, class)| crossed(class))
        && (held_to_turns(&classes, |_| true, psi, sep, side).is_ok() || r10600("held"))''')
# far
rep('''    let far = if nappe.is_some() && psi.linear().is_some() {''','''    let far = if nappe.is_some() && psi.linear().is_some() && !r10600("nofar") {''')
# departure_of
rep('''    if two && unparted(&got) {
        match (bowed(x, y, band), &got) {
            (Bowed::Off, _) => return Outcome::Certified { corner: false },''','''    if (two || r10600("two")) && unparted(&got) {
        let read = if std::env::var("R10600_OFF").is_ok_and(|o| o.contains("all")) {
            Bowed::Unread
        } else {
            bowed(x, y, band)
        };
        let read = match read {
            Bowed::InSmaller(_) if std::env::var("R10600_OFF").is_ok_and(|o| o.contains("insmaller")) => Bowed::Unread,
            r => r,
        };
        match (read, &got) {
            (Bowed::Off, _) => {
                R10600_WAY.with(|w| r10600_trace(&format!("OFF was={} {}", if matches!(got, Outcome::Split{..}) {"split"} else {"refuse"}, w.borrow())));
                return Outcome::Certified { corner: false };
            }
            (Bowed::InSmaller(_), &Outcome::Refuse(EngineRefusal::Uncertified { .. })) if { r10600_trace("INSMALLER refuse->split"); false } => {}''')
open(p,'w').write(s)
