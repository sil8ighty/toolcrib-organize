import sys,time,os,collections,math,random
FC=sys.argv[1]; OUT=sys.argv[2]; sys.path[:0]=[FC]
import FreeCAD,Part
V=FreeCAD.Vector
def T(label,f):
    t=time.perf_counter(); r=f(); print(f"{label:46s}{(time.perf_counter()-t)*1000:9.1f} ms"); return r
def wrench(L,w,r1,r2,cx,cy,n):
    # combination-wrench-like outline: two discs + shank, resampled to n points as a raw trace would be
    pts=[]
    x1,x2=-L/2,L/2; a1=math.asin(w/2/r1); a2=math.asin(w/2/r2)
    seg=[]
    for i in range(400): t=a1+(2*math.pi-2*a1)*i/399; seg.append((x1+r1*math.cos(t),r1*math.sin(t)))
    for i in range(1,200): f=i/200; seg.append((x1+r1*math.cos(a1)+f*(x2-r2*math.cos(a2)-x1-r1*math.cos(a1)),-w/2))
    for i in range(400): t=math.pi+a2+(2*math.pi-2*a2)*i/399; seg.append((x2+r2*math.cos(t),r2*math.sin(t)))
    for i in range(1,200): f=i/200; seg.append((x2-r2*math.cos(a2)-f*(x2-r2*math.cos(a2)-x1-r1*math.cos(a1)),w/2))
    st=len(seg)/n; return [(cx+seg[int(i*st)][0],cy+seg[int(i*st)][1]) for i in range(n)]
def arcs(L,w,r1,r2,cx,cy,z):
    x1,x2=-L/2,L/2; c1=math.sqrt(r1*r1-w*w/4); c2=math.sqrt(r2*r2-w*w/4); P=lambda x,y:V(cx+x,cy+y,z)
    return Part.Wire([Part.Arc(P(x1+c1,w/2),P(x1-r1,0),P(x1+c1,-w/2)).toShape(),Part.LineSegment(P(x1+c1,-w/2),P(x2-c2,-w/2)).toShape(),Part.Arc(P(x2-c2,-w/2),P(x2+r2,0),P(x2-c2,w/2)).toShape(),Part.LineSegment(P(x2-c2,w/2),P(x1+c1,w/2)).toShape()])
W,D,H=560,400,30
spec=[]
for k in range(20):
    L=90+k*6; spec.append((L,8+k*.35,9+k*.45,8+k*.4,(-130 if k%2 else 130),-185+k*19.4))

method,mode,n=sys.argv[3],sys.argv[4],int(sys.argv[5])
z=12
def wires(at):
    o=[]
    for L,w,r1,r2,cx,cy in spec:
        if mode=='arcs': o.append(arcs(L,w,r1,r2,cx,cy,at))
        else:
            p=wrench(L,w,r1,r2,cx,cy,n); o.append(Part.makePolygon([V(x,y,at) for x,y in p+p[:1]]))
    return o
def boolean3d():
    return Part.makeBox(W,D,H,V(-W/2,-D/2,0)).cut([Part.Face(w).extrude(V(0,0,H)) for w in wires(z)])
tag=f'{method}/{mode}{n or ""}'
t=time.perf_counter(); s=boolean3d(); dt=time.perf_counter()-t
p=os.path.join(OUT,f'foam_{method}_{mode}{n}.step'); s.exportStep(p)
print(f"{tag:22s} build={dt*1000:8.0f} ms valid={s.isValid()} solids={len(s.Solids)} faces={len(s.Faces)} vol={s.Volume/1000:.1f} cm3 STEP={os.path.getsize(p)/1024:.0f} KB",flush=True)
