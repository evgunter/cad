// Truth of a stored spheroid face at 33 digits, by the README's definition
// (geom-brep.face-anchored.strip, .closed): the area inside the feet of the
// boundary, the flux of that surface with the ruled strip out to the boundary.
// Feet by Newton's method on the Lagrange equation, integrals by adaptive
// Gauss-Legendre along the stored conics and the joins. Reads the harness's
// F/E/L lines and appends a T line before END.
#include <quadmath.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
typedef __float128 Q;
typedef struct { Q x, y, z; } V;
static V ad(V a, V b){ return (V){a.x+b.x,a.y+b.y,a.z+b.z}; }
static V su(V a, V b){ return (V){a.x-b.x,a.y-b.y,a.z-b.z}; }
static V sc(V a, Q s){ return (V){a.x*s,a.y*s,a.z*s}; }
static Q dt(V a, V b){ return a.x*b.x+a.y*b.y+a.z*b.z; }
static V cr(V a, V b){ return (V){a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x}; }
static V un(V a){ return sc(a, 1/sqrtq(dt(a,a))); }
#define N 20
static Q gx[N], gw[N];
static void gl(void){ for(int i=0;i<N;i++){ Q x=cosq(M_PIq*(i+0.75Q)/(N+0.5Q)),dp=0; for(int it=0;it<60;it++){ Q p0=1,p1=x; for(int k=2;k<=N;k++){Q p2=((2*k-1)*x*p1-(k-1)*p0)/k;p0=p1;p1=p2;} dp=N*(x*p1-p0)/(x*x-1); Q d=p1/dp; x-=d; if(fabsq(d)<1e-32Q)break;} gx[i]=x; gw[i]=2/((1-x*x)*dp*dp);} }
static Q A,C,K,M; // radii, ratio, mean
static Q Wi(Q s){ // int_0^s w
  Q e2=1-K*K; Q w=sqrtq(K*K+e2*s*s); if(e2==0) return s;
  Q e=sqrtq(fabsq(e2)); Q t= e2>0? asinhq(e*s/K)/e : asinq(e*s/K)/e; return 0.5Q*(s*w+K*K*t); }
static Q G(Q s, Q c2){ if(c2<1e-14Q){ Q r=c2/(1+fabsq(s)),e=1-K*K; Q m=1-e*r/2+(e/2-e*e/2)*r*r/3; Q g=(M-m)/(1+fabsq(s)); return s<0?-g:g;} return (Wi(s)-M*s)/c2; }
typedef struct { int arc; V c,p,q; Q t0,t1; } P; // x = c+p cos+q sin, or c+p t; run t0->t1 (may descend)
static V O_,U_,V_,Kx; static V ax; // omega axis
static V loc(V x){ V r=su(x,O_); return (V){dt(r,U_),dt(r,V_),dt(r,Kx)}; }
static V locd(V r){ return (V){dt(r,U_),dt(r,V_),dt(r,Kx)}; }
static void at(const P*p, Q t, V*x, V*d){ if(p->arc){Q s,c; sincosq(t,&s,&c); *x=ad(p->c,ad(sc(p->p,c),sc(p->q,s))); *d=su(sc(p->q,c),sc(p->p,s));} else {*x=ad(p->c,sc(p->p,t));*d=p->p;} }
static void foot(V x, V d, V*y, V*yd, Q*off){ Q l=0,a2=A*A,c2=C*C; Q rr=x.x*x.x+x.y*x.y,zz=x.z*x.z; Q g1=0;
  for(int i=0;i<50;i++){ Q a=a2+l,c=c2+l; Q g=a2*rr/(a*a)+c2*zz/(c*c)-1; g1=-2*(a2*rr/(a*a*a)+c2*zz/(c*c*c)); Q s=g/g1; l-=s; if(fabsq(s)<1e-33Q*(a2<c2?a2:c2))break; }
  Q a=a2+l,c=c2+l; g1=-2*(a2*rr/(a*a*a)+c2*zz/(c*c*c));
  Q gd=2*(a2*(x.x*d.x+x.y*d.y)/(a*a)+c2*x.z*d.z/(c*c)); Q ld=-gd/g1;
  *y=(V){a2*x.x/a,a2*x.y/a,c2*x.z/c};
  *yd=(V){a2*d.x/a-a2*x.x*ld/(a*a),a2*d.y/a-a2*x.y*ld/(a*a),c2*d.z/c-c2*x.z*ld/(c*c)}; V o=su(x,*y); *off=sqrtq(dt(o,o)); }
static Q maxoff=0;
#define I 7
static void f(const P*p, Q t, Q*r){ V x,d,y,yd; Q off; at(p,t,&x,&d); foot(x,d,&y,&yd,&off); if(off>maxoff)maxoff=off;
  V s={y.x/A,y.y/A,y.z/C}, sd={yd.x/A,yd.y/A,yd.z/C};
  Q c2=s.x*s.x+s.y*s.y; r[0]=G(s.z,c2)*(s.x*sd.y-s.y*sd.x);
  V e=su(x,y), ed=su(d,yd); r[1]=dt(cr(s,sd),ax)/(1+dt(s,ax));
  r[2]=dt(y,cr(e,yd))+dt(y,cr(e,ed))/2; V a=cr(x,d); r[3]=a.x/2;r[4]=a.y/2;r[5]=a.z/2; r[6]=sqrtq(dt(d,d)); }
static void gq(const P*p,Q a,Q b,Q*r){ for(int k=0;k<I;k++)r[k]=0; Q m=(a+b)/2,h=(b-a)/2,v[I]; for(int i=0;i<N;i++){f(p,m+h*gx[i],v); for(int k=0;k<I;k++)r[k]+=gw[i]*h*v[k];} }
static void rec(const P*p,Q a,Q b,const Q*w,int dep,Q*out){ Q l[I],r[I]; Q m=(a+b)/2; gq(p,a,m,l); gq(p,m,b,r); int ok=1; for(int k=0;k<I-1;k++) if(fabsq(l[k]+r[k]-w[k])>1e-22Q*(1+fabsq(w[k]))) ok=0;
  if(ok||dep>40){ if(!ok) fprintf(stderr,"depth\n"); for(int k=0;k<I;k++)out[k]+=l[k]+r[k]; return;} rec(p,a,m,l,dep+1,out); rec(p,m,b,r,dep+1,out); }
static Q rd(void){ static char w[64]; if(scanf("%63s",w)!=1)exit(1); uint64_t u=strtoull(w,0,16); double x; memcpy(&x,&u,8); return x; }
static V rv(void){ V v; v.x=rd();v.y=rd();v.z=rd(); return v; }
int main(void){ gl(); char w[1024]; static P ps[4000]; int n=0; char id[128]; int sense=0; int first=0; V v[200]; P arcs[200]; int ne=0; (void)first;
 while(scanf("%1023s",w)==1){
  if(!strcmp(w,"F")){ scanf("%127s",id); O_=rv(); V k=rv(),u=rv(); A=rd();C=rd(); Kx=un(k); u=su(u,sc(Kx,dt(u,Kx))); U_=un(u); V_=cr(Kx,U_); K=C/A; M=Wi(1); n=0; ne=0; maxoff=0; printf("F %s\n",id); }
  else if(!strcmp(w,"E")){ V c=rv(),nn=rv(),u=rv(); Q r1=rd(),r2=rd(),t0=rd(),t1=rd(); int fw; scanf("%d",&fw); V vv=rv(); nn=un(nn); u=un(su(u,sc(nn,dt(u,nn)))); V q=cr(nn,u); P p={1,loc(c),sc(locd(u),r1),sc(locd(q),r2),fw?t0:t1,fw?t1:t0}; arcs[ne]=p; v[ne]=loc(vv); ne++; }
  else if(!strcmp(w,"L")){ for(int i=0;i<ne;i++){ V a,b,d; at(&arcs[i],arcs[i].t0,&a,&d); at(&arcs[i],arcs[i].t1,&b,&d); P j={0,v[i],su(a,v[i]),{0,0,0},0,1}; V e=v[(i+1)%ne]; P l={0,b,su(e,b),{0,0,0},0,1}; if(dt(j.p,j.p)>0)ps[n++]=j; ps[n++]=arcs[i]; if(dt(l.p,l.p)>0)ps[n++]=l; } ne=0; }
  else if(!strcmp(w,"R")){ int a,b; scanf("%d %d",&a,&b); printf("R %d %d\n",a,b);
    // the axis farthest from having its antipode on the boundary
    Q best=-1; V bx={0,0,1}; for(int i=0;i<60;i++){ Q z=1-(2*i+1)/60.0Q,ph=i*2.399963229728653Q,rr=sqrtq(1-z*z); V m={rr*cosq(ph),rr*sinq(ph),z}; Q mn=9; for(int j=0;j<n;j++)for(int k=0;k<=24;k++){V x,d; at(&ps[j],ps[j].t0+(ps[j].t1-ps[j].t0)*k/24,&x,&d); V s=un((V){x.x/A,x.y/A,x.z/C}); Q g=1+dt(s,m); if(g<mn)mn=g;} if(mn>best){best=mn;bx=m;} } ax=bx;
    Q s[I]={0}; for(int j=0;j<n;j++){ int m= ps[j].arc?8:1; for(int k=0;k<m;k++){ Q a=ps[j].t0+(ps[j].t1-ps[j].t0)*k/m,b=ps[j].t0+(ps[j].t1-ps[j].t0)*(k+1)/m,wq[I]; gq(&ps[j],a,b,wq); rec(&ps[j],a,b,wq,0,s);} }
    char bb[7][64]; Q o[7]={s[0],s[1],s[2],s[3],s[4],s[5],fabsq(s[6])}; for(int k=0;k<7;k++)quadmath_snprintf(bb[k],64,"%.33Qe",o[k]);
    char mm[64],mo[64],l3[3][64]; quadmath_snprintf(mm,64,"%.33Qe",M); quadmath_snprintf(mo,64,"%.10Qe",maxoff);
    V ow={dt(O_,U_),dt(O_,V_),dt(O_,Kx)}; quadmath_snprintf(l3[0],64,"%.33Qe",ow.x);quadmath_snprintf(l3[1],64,"%.33Qe",ow.y);quadmath_snprintf(l3[2],64,"%.33Qe",ow.z);
    char aa[64],cc[64]; quadmath_snprintf(aa,64,"%.33Qe",A); quadmath_snprintf(cc,64,"%.33Qe",C);
    printf("T %s %s %s %s %s %s %s %s %s %s %s %s %s %s\n",bb[0],bb[1],bb[2],bb[3],bb[4],bb[5],bb[6],mm,mo,l3[0],l3[1],l3[2],aa,cc); }
  else { // a reading: copied through
    char line[2048]; if(!fgets(line,2048,stdin))line[0]=0; printf("%s%s",w,line[0]?line:"\n"); } }
 return 0; }
