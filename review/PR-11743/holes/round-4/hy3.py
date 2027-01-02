import sys,collections
L=lambda f:{(a:=l.rstrip('\n').split('\t'))[1]:a for l in open('./'+f)}
m,h=[{**L('hy.%s.tsv'%b),**L('hy2.%s.tsv'%b)} for b in (sys.argv[1],sys.argv[2])]
print(len(m),len(h),'ok',sum(a[0]=='OK' for a in m.values()),sum(a[0]=='OK' for a in h.values()))
print('lost',[k for k in h if m[k][0]=='OK'!=h[k][0]]); print('gained',[k for k in h if m[k][0]!='OK'==h[k][0]])
