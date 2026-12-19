import re,glob,os,sys
from decimal import Decimal as D, getcontext
getcontext().prec=50
TAU=D("6.2831853071795864769252867665590057683943387987502")
R=os.path.expanduser("~/.local/share/cad-work/corner-readings/")
lab=re.compile(r'(Holds|Embedded|Refused|Violated|EmbeddingReport|verdict)')
near=re.compile(r'CRNEARLINE face (FaceKey\(\w+\)) axis (\w) window \(([^,]+), ([^)]+)\) line \[([^,]+),([^\]]+)\]')
seam3=re.compile(r'CRSEAM3 face (FaceKey\(\w+\)) axis (\w) was \(([^,]+), ([^)]+)\) now \(([^,]+), ([^)]+)\)')
seama=re.compile(r'CRSEAMA face (FaceKey\(\w+\)) axis (\w) fired: line \[([^,]+),([^\]]+)\] was \(([^,]+), ([^)]+)\)')
def groups(path):
    buf=[];out=[]
    for l in open(path,errors='replace'):
        if l.startswith('CR'):
            buf.append(l.strip()); continue
        if lab.search(l) and not l.startswith('test ') and not l.startswith('thread'):
            out.append((re.split(r'CellReceipt|EmbeddingReport|: f64|: (Holds|Embedded|Refused)',l.strip())[0].strip()[:80],buf)); buf=[]
    if buf: out.append(('(trailing)',buf))
    return out
def strip(lo,hi,a,b):
    lo,hi,a,b=map(D,(lo,hi,a,b))
    s=(lo,hi-TAU); e=(lo+TAU,hi)
    ins = b>=s[0] and a<=s[1]
    ine = b>=e[0] and a<=e[1]
    return ins,ine
rows={}
for f in sorted(glob.glob(R+"p21_N1_*.log")):
    test=f.split("p21_N1_")[1][:-4]
    g1=groups(f); 
    f2=R+"p21_N2_"+test+".log"
    g2=groups(f2) if os.path.exists(f2) else []
    m2={lbl:b for lbl,b in g2}
    for lbl,buf in g1:
        fired={(m.group(1),m.group(2)) for x in buf for m in [seam3.match(x)] if m}
        cand=[]
        for x in buf:
            m=near.match(x)
            if m: cand.append((m.group(1),m.group(2),m.group(3),m.group(4),m.group(5),m.group(6),'near'))
        for x in m2.get(lbl,[]):
            m=seama.match(x)
            if m: cand.append((m.group(1),m.group(2),m.group(5),m.group(6),m.group(3),m.group(4),'holds-end'))
        for fc,ax,lo,hi,a,b,kind in cand:
            ins,ine=strip(lo,hi,a,b)
            key=(test,lbl,fc,ax)
            rows.setdefault(key,{'win':(lo,hi),'lines':[],'fired':(fc,ax) in fired})
            rows[key]['lines'].append((a if a==b else f"[{a},{b}]",kind,'START-STRIP' if ins else ('END-STRIP' if ine else '-')))
bad=[]
for k,v in rows.items():
    instrip=any(s!='-' for _,_,s in v['lines'])
    if instrip and not v['fired']: bad.append(k)
    print(f"{k[0][:40]:40} | {k[1][:55]:55} | {k[2]} {k[3]} | win {v['win'][0]},{v['win'][1]} | {'; '.join(f'{a} {kd} {s}' for a,kd,s in v['lines'])} | N1 seam {'YES' if v['fired'] else 'no'}")
print("\nIN-STRIP AND NOT SEAM-STARTED:",len(bad))
for k in bad: print("  ",k)
