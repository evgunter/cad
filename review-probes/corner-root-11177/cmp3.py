import glob,re,collections,sys
S='@S@/out/'
fam,A,B=sys.argv[1:4]
def load(t):
    d={}
    for f in glob.glob(S+f'n-{fam}-{t}-*.txt'):
        for l in open(f):
            m=re.match(r'(\w) (.*?) \| (.*)',l)
            if m:
                h=m[2]; k=h.split(' ')[0]
                if m[1]=='F':
                    x=re.search(r' (end|top|two)\.(\d+) ',h); k+='.'+(x[2] if x else 'x')
                d[k]=(h,m[3])
    return d
def k(s):
    s=re.sub(r'^(SAME|DIFF) ','\\1:',s)
    same=''
    m=re.match(r'REFUSED\(n(\(.*?\))->(\(.*?\))\) (.*)',s)
    if m: return ('=' if m[1]==m[2] else '~')+'REFUSED '+m[3].split()[0]+(' '+x[1] if (x:=re.search(r'verdict: (\w+)',m[3])) else '')
    if 'REFUSED' in s: return ' '.join(s.split()[:2])
    return s.split(' ')[0]+(' census-bad' if 'census Err' in s else '')
a,b=load(A),load(B); ks=sorted(a.keys()&b.keys()); print(len(a),len(b),len(ks))
for x,n in collections.Counter((k(a[q][1]),k(b[q][1])) for q in ks).most_common(): print(n,x)
good=lambda t:t.endswith('OK')
print('LOST',[q for q in ks if good(k(b[q][1])) and not good(k(a[q][1]))]); print('GAINED',sum(good(k(a[q][1])) and not good(k(b[q][1])) for q in ks))
print('ODD'); 
for q in ks:
    x=k(a[q][1])
    if any(w in x for w in('WRONG','CELLS','INVALID','PANIC')): print(q,re.sub(r'st=\[.*?\] ','',a[q][0])[:150],a[q][1][:190],'|| other:',b[q][1][:60])
