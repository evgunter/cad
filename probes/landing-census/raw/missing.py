import subprocess,os,re,json,glob,collections
S='/tmp/claude-0/s/804891962778/scratchpad/'; D='/home/user/census-bin-brm/'
marks={'sweep::all':'germ_radial_hole::','topo::all':'contact9_side_codes::','mesh::all':'one_division::','step-import::all':'tier_gate::','editor-core::all':'seat7_sweep_lowering::','step-export::all':'m6_6_sense_gate::'}
A=[]
for f in sorted(os.listdir(D)):
    o='\n'+subprocess.run([D+f,'--list'],capture_output=True,text=True).stdout
    b=next((k for k,m in marks.items() if '\n'+m in o),None) if f.startswith('all-') else f.rsplit('-',1)[0].replace('_','-')
    if b: A+=[b+' '+t for t in re.findall(r'^(\S+): test',o,re.M)]
print(len(A),collections.Counter(a.split(' ')[0] for a in A))
old=set(open(S+'fn857.txt').read().split())
seen=set()
for p in glob.glob(S+'*.jsonl')+glob.glob(S+'v1/*.jsonl'):
    for l in open(p,errors='replace'):
        try: seen.add(json.loads(l)[0])
        except Exception: pass
cfg=open('/home/user/census-brm/.config/nextest.toml').read()
m=re.search(r'default-filter = """(.*?)"""',cfg,re.S); slow=set(); cur=None; body=re.sub(r'^\s*#.*$','',m[1],flags=re.M)
for k in re.finditer(r'binary_id\(=?([^)]+)\)|test\(=([^)]+)\)|test\(/([^/]+)/\)|test\(([^=/][^)]*)\)',body):
    if k[1]: cur=k[1]
    elif k[2]: slow.add((cur,k[2]))
    else:
        r=re.compile(k[3] or re.escape(k[4])); slow|={(cur,a.split(' ',1)[1]) for a in A if a.startswith(cur+' ') and r.search(a.split(' ',1)[1])}
print('slow',len(slow),'present',sum(tuple(a.split(' ',1)) in slow for a in A))
new=[a for a in A if a.rsplit('::',1)[-1].split(' ')[-1] not in old]
C=collections.Counter()
N=[]
for a in new:
    b,t=a.split(' ',1); s=(b,t) in slow; C[(b,'slow' if s else 'fast','seen' if a in seen else 'unseen')]+=1
    if a not in seen: N.append((s,a))
for k,v in sorted(C.items()): print(k,v)
open(S+'unseen-slow.txt','w').write(''.join(a+'\n' for s,a in N if s)); open(S+'unseen-fast.txt','w').write(''.join(a+'\n' for s,a in N if not s))
# slow tests that are not new and never seen by any run of mine
O=[a for a in A if a not in seen and tuple(a.split(' ',1)) in slow and a.rsplit('::',1)[-1].split(' ')[-1] in old]; print('old slow, no record of mine',len(O)); open(S+'unseen-oldslow.txt','w').write('\n'.join(O)+'\n')
for k in ('a_boxed_fillets_joints','a_boxed_plates_volume','the_circle_verbs_disc','a_cone_on_its_mirror','a_pin_alone','leaning_along','review_curved_unions'):
    for a in A:
        if k in a: print(k,'new' if a in new else 'old','slow' if tuple(a.split(' ',1)) in slow else 'fast','seen' if a in seen else 'unseen',a)
