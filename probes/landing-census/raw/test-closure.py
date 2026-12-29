import re,sys,os
root,crate,seeds=sys.argv[1],sys.argv[2],sys.argv[3].split(',')
import subprocess
D=f'{root}/crates/{crate}/tests/'
al=subprocess.run(['git','-C',root,'show',f'HEAD:crates/{crate}/tests/all.rs'],capture_output=True,text=True).stdout
paths=dict((m,f) for f,m in re.findall(r'#\[path = "([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*mod (\w+);',al))
plain=[h for h in re.findall(r'^mod (\w+);',al,re.M) if h not in paths]
uses=[l for l in al.split('\n') if l.startswith('use ')]
def src(m):
    out=''
    for p in ([D+paths[m]] if m in paths else [D+m+'.rs',D+m]):
        if os.path.isfile(p): out+=open(p).read()
        elif os.path.isdir(p): out+=''.join(open(os.path.join(r,f)).read() for r,_,fs in os.walk(p) for f in fs if f.endswith('.rs'))
    return out
todo=seeds+plain; keep=set(); seen=set()
while todo:
    m=todo.pop()
    if m in seen: continue
    seen.add(m)
    if m in paths: keep.add(m)
    s=src(m); refs=set(re.findall(r'crate::(\w+)',s))
    for g in re.findall(r'crate::\{([^}]*)\}',s): refs|=set(re.findall(r'\w+',g))
    todo+=[x for x in refs if x in paths or x in plain]
open(D+'all.rs','w').write('#![allow(dead_code, unused_imports, unused_macros)]\n'+'\n'.join(uses)+'\n'+''.join(f'mod {h};\n' for h in plain)+''.join(f'#[path = "{paths[m]}"]\nmod {m};\n' for m in sorted(keep)))
print(crate,'plain',plain,'kept',len(keep),sorted(keep)[:12])
