import sys
root='/root/.local/share/cad-work/topo-rv8925-R1/cad/crates/topo/src/'
M={
'M2':[('merge_faces.rs','''        let ctx = MergeCtx {
            band: Band::linear(tol).map_err(|error| MergeCoplanarError::Band { error })?,
        };
''','''        let ctx = MergeCtx {
            band: Band::linear(tol).map_err(|error| MergeCoplanarError::Band { error })?,
        };
        if !glued.is_empty() {
            let mut work = self.clone();
            for class in glued {
                if let Some(token) = work
                    .class_token(&[], &[class.as_slice()], ctx.band)
                    .map_err(|refusal| MergeCoplanarError::ClassUnheld { refusal })?
                {
                    work.one_record(crate::policy_lane::KernelSite::OneRecord, &token, tol)
                        .map_err(|error| MergeCoplanarError::OneRecordUncertified { error })?;
                }
            }
            let out = work.merge_coplanar_faces_staged(tol, join, &[])?;
            *self = work;
            return Ok(out);
        }
''')],
'M3':[('boolean/nary.rs','''            Err(unheld) => {
                return Err(NaryRefusal::Class {''','''            Err(unheld) if false => {
                return Err(NaryRefusal::Class {'''),
      ('boolean/nary.rs','''                        refusal: unheld.refusal,
                    }),
                });
            }
        }''','''                        refusal: unheld.refusal,
                    }),
                });
            }
            Err(_) => {}
        }''')],
'M4':[('one_record.rs','    Ok(kept_of(&holding, first))','    let _ = first;\n    Ok(kept_of(&holding, holding.last().map(|h| h.0).unwrap_or(0)))')],
'M5':[('boolean/nary.rs','''                        worn_outside: bodies[m]''','''                        worn_outside: false && bodies[m]''')],
'M6':[('one_record.rs','''                Retired::new(w.record, w.facing == self.facing, wearing)''','''                Retired::new(w.record, w.facing != self.facing, wearing)''')],
}
for f,old,new in M[sys.argv[1]]:
    p=root+f; s=open(p).read()
    assert s.count(old)==1,(sys.argv[1],f,s.count(old))
    open(p,'w').write(s.replace(old,new))
print('applied',sys.argv[1])
