import sys
name=sys.argv[1]
root='/tmp/claude-0/s/036296655378/scratchpad/wt/crates/topo/src/'
def sub(f, old, new):
    p=root+f; s=open(p).read()
    assert s.count(old)==1, (f, old, s.count(old))
    open(p,'w').write(s.replace(old,new))
PD='clearance/part_distance.rs'
if name=='box':        # author's: the piece read as its box (the merge base's reading)
    sub(PD,'region.part(w, cell, piece.ends, band)','region.part(w, cell, [piece.enc; 2], band)')
elif name=='nopart':   # author's: the plane part read as nothing
    sub('clearance.rs','''    band: Band,
) -> PartGap {
    if w.placed.is_some() {''','''    band: Band,
) -> PartGap {
    if true {
        return PartGap::Unread;
    }
    if w.placed.is_some() {''')
elif name=='oneend':   # one end alone
    sub(PD,'region.part(w, cell, piece.ends, band)','region.part(w, cell, [piece.ends[0]; 2], band)')
elif name=='curved':   # a curved piece called straight
    sub(PD,'let ends = stretch.straight_ends().copied().unwrap_or([enc; 2]);','let ends = *stretch.ends();')
elif name=='noerr':    # the ends' errors left out
    sub(PD,'region.part(w, cell, piece.ends, band)','''region.part(
                w,
                cell,
                piece.ends.map(|p| {
                    Point3::new(
                        Interval::from_f64(place_mid(p.x)),
                        Interval::from_f64(place_mid(p.y)),
                        Interval::from_f64(place_mid(p.z)),
                    )
                }),
                band,
            )''')
elif name=='above':    # the gap read from above
    sub('clearance.rs','PartGap::Low(gap.lo().max(0.0))','PartGap::Low(gap.hi().max(0.0))')
elif name=='trace':    # no mutant: print each gap read, for the offline closed-form check
    sub('clearance.rs','    PartGap::Low(gap.lo().max(0.0))','''    if std::env::var_os("PROBE_GAP").is_some() {
        let m = |p: Point3<Interval>| format!("{:?} {:?} {:?}", mid_of(p.x), mid_of(p.y), mid_of(p.z));
        let wd = |p: Point3<Interval>| {
            (p.x.hi() - p.x.lo()).max(p.y.hi() - p.y.lo()).max(p.z.hi() - p.z.lo())
        };
        let c = |u: f64, v: f64| m(w.surface.point_jet(u, v).point);
        eprintln!(
            "GAP {} {} {:?} {:?} | {} | {} | {} | {} | {:?}",
            m(ends[0]),
            m(ends[1]),
            wd(ends[0]),
            wd(ends[1]),
            c(cell.u.0, cell.v.0),
            c(cell.u.1, cell.v.0),
            c(cell.u.1, cell.v.1),
            c(cell.u.0, cell.v.1),
            gap.lo()
        );
    }
    PartGap::Low(gap.lo().max(0.0))''')
elif name=='x1001':    # the gap a thousandth too large
    sub('clearance.rs','PartGap::Low(gap.lo().max(0.0))','PartGap::Low((gap.lo() * 1.001).max(0.0))')
elif name=='boxlong':  # the author's trace: the box reading, 40 000 cuts and no stall
    sub(PD,'region.part(w, cell, piece.ends, band)','region.part(w, cell, [piece.enc; 2], band)')
    sub(PD,'''        if idle >= stall {
            return Read::AtBand((low, high_at));
        }
        if cuts >= RUN_CUTS {''','''        if cuts >= 40_000 {''')
elif name=='box2':     # the piece read as its box, in piece_of
    sub(PD,'let ends = stretch.straight_ends().copied().unwrap_or([enc; 2]);','let ends = [enc; 2];')
elif name=='oneend2':  # one end alone, in piece_of
    sub(PD,'let ends = stretch.straight_ends().copied().unwrap_or([enc; 2]);','let ends = stretch.straight_ends().map(|e| [e[0]; 2]).unwrap_or([enc; 2]);')
else: raise SystemExit('unknown')
