import subprocess,re
src=open('../rows/mut.py').read(); i=src.index('M = {'); j=src.index('\n}\n',i)+2
ns={}; exec(src[i:j],ns); M=ns['M']
o=open('one_sheet.orig').read()
M['M1+M2 the second direction not asked at all']=('du.iter().all(|&d| leans(d, both) && leans(d, one))\n                    && dv.iter().all(|&d| leans(d, both) && leans(-d, one))','du.iter().all(|&d| leans(d, both))\n                    && dv.iter().all(|&d| leans(d, both))')
for name in M:
    if name.split()[0] not in ('M1+M2','M8','M10','M14','M15','M16','M4','M13','M20'): continue
    m=M[name]; s=o.replace(*m) if m else o
    open('src/one_sheet.rs','w').write(s)
    r=subprocess.run('CARGO_TARGET_DIR=t-unit cargo build --release 2>&1',shell=True,capture_output=True,text=True).stdout
    if 'error' in r: print(name,'BUILD',r[-200:]); continue
    ps=[subprocess.Popen(f'timeout 40 t-unit/release/b {a} 2>&1',shell=True,stdout=subprocess.PIPE,text=True,env={**__import__("os").environ,'KIND':k,'DRAWS':'10','SEED':'5'}) for a,k in (('diagonal','9'),('fuzz_cleared','0'),('fuzz_cleared','1'))]
    out=[p.communicate()[0] for p in ps]
    print(name,'-> diagonal false clearances:',out[0].count('FALSE'),'; fuzz bad:',out[1].count('BAD'),out[2].count('BAD'),flush=True)
open('src/one_sheet.rs','w').write(o)
