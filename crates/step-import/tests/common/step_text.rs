//! A STEP file written by a test, entity by entity, in millimetres.
//!
//! For a fixture whose edges, senses or splits have to be stated as no
//! exporter of ours states them.
#![allow(dead_code)] // each consumer uses a subset
#![allow(unreachable_pub)] // why: root Cargo.toml, the `unreachable_pub` stanza

type P = [f64; 3];

/// A STEP text under construction: one entity per call, numbered in
/// order, each call answering its number.
#[derive(Default)]
pub struct Text(Vec<String>);

fn flag(b: bool) -> &'static str {
    if b { ".T." } else { ".F." }
}

/// The list of references to `ids`, comma-separated.
pub fn refs(ids: &[usize]) -> String {
    let ids: Vec<String> = ids.iter().map(|i| format!("#{i}")).collect();
    ids.join(",")
}

impl Text {
    pub fn add(&mut self, body: impl Into<String>) -> usize {
        self.0.push(body.into());
        self.0.len()
    }
    pub fn point(&mut self, [x, y, z]: P) -> usize {
        self.add(format!("CARTESIAN_POINT('',({x:?},{y:?},{z:?}))"))
    }
    pub fn dir(&mut self, [x, y, z]: P) -> usize {
        self.add(format!("DIRECTION('',({x:?},{y:?},{z:?}))"))
    }
    pub fn frame(&mut self, o: P, z: P, x: P) -> usize {
        let (o, z, x) = (self.point(o), self.dir(z), self.dir(x));
        self.add(format!("AXIS2_PLACEMENT_3D('',#{o},#{z},#{x})"))
    }
    pub fn vertex(&mut self, p: P) -> usize {
        let p = self.point(p);
        self.add(format!("VERTEX_POINT('',#{p})"))
    }
    pub fn circle(&mut self, o: P, z: P, x: P, r: f64) -> usize {
        let f = self.frame(o, z, x);
        self.add(format!("CIRCLE('',#{f},{r:?})"))
    }
    /// The line through `o` along the unit direction `d`.
    pub fn line(&mut self, o: P, d: P) -> usize {
        let (o, d) = (self.point(o), self.dir(d));
        let v = self.add(format!("VECTOR('',#{d},1.)"));
        self.add(format!("LINE('',#{o},#{v})"))
    }
    pub fn edge(&mut self, a: usize, b: usize, curve: usize) -> usize {
        self.add(format!("EDGE_CURVE('',#{a},#{b},#{curve},.T.)"))
    }
    /// A face on `surface` bounded by one loop of `(edge, forward)` uses.
    pub fn face(&mut self, surface: usize, uses: &[(usize, bool)]) -> usize {
        self.face_sensed(surface, uses, true)
    }
    /// [`Self::face`] with its `same_sense` stated.
    pub fn face_sensed(&mut self, surface: usize, uses: &[(usize, bool)], sense: bool) -> usize {
        self.face_loops(surface, &[uses], sense)
    }
    /// [`Self::face_sensed`] with further loops after its outer one.
    pub fn face_loops(&mut self, surface: usize, loops: &[&[(usize, bool)]], sense: bool) -> usize {
        let mut bounds = Vec::new();
        for (i, uses) in loops.iter().enumerate() {
            let uses: Vec<usize> = uses
                .iter()
                .map(|&(e, fwd)| self.add(format!("ORIENTED_EDGE('',*,*,#{e},{})", flag(fwd))))
                .collect();
            let lp = self.add(format!("EDGE_LOOP('',({}))", refs(&uses)));
            let kind = if i == 0 {
                "FACE_OUTER_BOUND"
            } else {
                "FACE_BOUND"
            };
            bounds.push(self.add(format!("{kind}('',#{lp},.T.)")));
        }
        self.add(format!(
            "ADVANCED_FACE('',({}),#{surface},{})",
            refs(&bounds),
            flag(sense)
        ))
    }

    /// The file: these entities, `faces` closed into one solid, at the
    /// declared uncertainty `eps` (mm, as STEP writes it).
    pub fn solid(mut self, faces: &[usize], eps: &str) -> String {
        let shell = self.add(format!("CLOSED_SHELL('',({}))", refs(faces)));
        let brep = self.add(format!("MANIFOLD_SOLID_BREP('',#{shell})"));
        let place = self.frame([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        let mm = self.add("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )");
        let rad = self.add("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )");
        let sr = self.add("( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )");
        let eps = self.add(format!(
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({eps}),#{mm},'distance_accuracy_value','')"
        ));
        let context = self.add(format!(
            "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{eps})) \
             GLOBAL_UNIT_ASSIGNED_CONTEXT((#{mm},#{rad},#{sr})) REPRESENTATION_CONTEXT('','3D') )"
        ));
        let shape = self.add(format!(
            "ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{place},#{brep}),#{context})"
        ));
        let app = self.add("APPLICATION_CONTEXT('automotive design')");
        let made = self.add(format!("PRODUCT_CONTEXT('',#{app},'mechanical')"));
        let product = self.add(format!("PRODUCT('solid','solid','',(#{made}))"));
        let formation = self.add(format!("PRODUCT_DEFINITION_FORMATION('','',#{product})"));
        let part = self.add(format!(
            "PRODUCT_DEFINITION_CONTEXT('part definition',#{app},'design')"
        ));
        let design = self.add(format!(
            "PRODUCT_DEFINITION('design','',#{formation},#{part})"
        ));
        let of = self.add(format!("PRODUCT_DEFINITION_SHAPE('','',#{design})"));
        self.add(format!("SHAPE_DEFINITION_REPRESENTATION(#{of},#{shape})"));

        let mut out = String::from(
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('a test solid'),'2;1');\n\
             FILE_NAME('solid','2026-01-01T00:00:00',(''),(''),'','','');\n\
             FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n",
        );
        for (i, body) in self.0.iter().enumerate() {
            out += &format!("#{} = {body};\n", i + 1);
        }
        out + "ENDSEC;\nEND-ISO-10303-21;\n"
    }
}

/// `text` with each real number printed to `digits` significant digits, as a
/// tool that rounds prints it.
pub fn rounded(text: &str, digits: usize) -> String {
    let mut out = String::new();
    let mut number = String::new();
    let flush = |number: &mut String, out: &mut String| {
        match number.parse::<f64>() {
            Ok(v) if number.contains('.') => {
                let v: f64 = format!("{v:.*e}", digits - 1).parse().unwrap();
                *out += &format!("{v:?}").replace('e', "E");
            }
            _ => *out += number,
        }
        number.clear();
    };
    for c in text.chars() {
        let goes_on = c.is_ascii_digit()
            || c == '.'
            || (matches!(c, '-' | '+') && (number.is_empty() || number.ends_with('E')))
            || (c == 'E' && number.contains('.'));
        if !goes_on || (c == '-' && !number.is_empty() && !number.ends_with('E')) {
            flush(&mut number, &mut out);
        }
        if goes_on {
            number.push(c);
        } else {
            out.push(c);
        }
    }
    flush(&mut number, &mut out);
    out
}
