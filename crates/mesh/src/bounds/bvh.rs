//! **Which triangles' boxes meet**: a bounding-volume hierarchy over
//! closed boxes of the file's coordinates, so the read asks the exact
//! predicates only of triangles that can touch.

/// A closed box.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Aabb {
    pub(crate) lo: [f64; 3],
    pub(crate) hi: [f64; 3],
}

impl Aabb {
    pub(crate) fn of(points: &[[f64; 3]]) -> Self {
        let mut b = Self {
            lo: [f64::INFINITY; 3],
            hi: [f64::NEG_INFINITY; 3],
        };
        for p in points {
            for (i, &c) in p.iter().enumerate() {
                b.lo[i] = b.lo[i].min(c);
                b.hi[i] = b.hi[i].max(c);
            }
        }
        b
    }

    fn union(self, o: Self) -> Self {
        let mut b = self;
        for i in 0..3 {
            b.lo[i] = b.lo[i].min(o.lo[i]);
            b.hi[i] = b.hi[i].max(o.hi[i]);
        }
        b
    }

    pub(crate) fn meets(&self, o: &Self) -> bool {
        (0..3).all(|i| self.lo[i] <= o.hi[i] && o.lo[i] <= self.hi[i])
    }
}

enum Node {
    Leaf(Vec<usize>),
    Split(Box<(Aabb, Node, Aabb, Node)>),
}

/// The hierarchy over a list of boxes, each answered by its index.
pub(crate) struct Bvh {
    root: Option<(Aabb, Node)>,
}

const LEAF: usize = 8;

impl Bvh {
    pub(crate) fn new(boxes: &[Aabb], items: Vec<usize>) -> Self {
        Self {
            root: (!items.is_empty()).then(|| build(boxes, items)),
        }
    }

    /// Every item whose box meets `q`, in no promised order.
    pub(crate) fn query(&self, q: &Aabb, out: &mut Vec<usize>, boxes: &[Aabb]) {
        let Some((b, node)) = &self.root else { return };
        if b.meets(q) {
            visit(node, q, out, boxes);
        }
    }
}

fn build(boxes: &[Aabb], mut items: Vec<usize>) -> (Aabb, Node) {
    let bound = items
        .iter()
        .map(|&i| boxes[i])
        .reduce(Aabb::union)
        .unwrap_or(Aabb {
            lo: [0.0; 3],
            hi: [0.0; 3],
        });
    if items.len() <= LEAF {
        return (bound, Node::Leaf(items));
    }
    let extent = |i: usize| bound.hi[i] - bound.lo[i];
    let axis = (0..3)
        .max_by(|&a, &b| extent(a).total_cmp(&extent(b)))
        .unwrap_or(0);
    let centre = |i: usize| boxes[i].lo[axis] + boxes[i].hi[axis];
    let mid = items.len() / 2;
    items.select_nth_unstable_by(mid, |&a, &b| {
        centre(a).total_cmp(&centre(b)).then(a.cmp(&b))
    });
    let right = items.split_off(mid);
    let (lb, ln) = build(boxes, items);
    let (rb, rn) = build(boxes, right);
    (bound, Node::Split(Box::new((lb, ln, rb, rn))))
}

fn visit(node: &Node, q: &Aabb, out: &mut Vec<usize>, boxes: &[Aabb]) {
    match node {
        Node::Leaf(items) => out.extend(items.iter().copied().filter(|&i| boxes[i].meets(q))),
        Node::Split(s) => {
            let (lb, ln, rb, rn) = &**s;
            if lb.meets(q) {
                visit(ln, q, out, boxes);
            }
            if rb.meets(q) {
                visit(rn, q, out, boxes);
            }
        }
    }
}
