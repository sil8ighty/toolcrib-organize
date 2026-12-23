import sys; sys.path[:0]=[sys.argv[1]]
import numpy as np
rng=np.random.default_rng(1)
# Phone camera model, 26 mm-equivalent main lens, 4032x3024. Plane rectified by homography from a sheet's corners.
f=4032*26/36; W,HH=4032,3024
def cam(h,tilt):
    t=np.radians(tilt); C=np.array([0,-h*np.tan(t),h]); z=-C/np.linalg.norm(C); x=np.array([1,0,0.]); y=np.cross(z,x)
    R=np.stack([x,y,z]); return R,C
def proj(P,R,C,noise=0):
    q=(np.asarray(P)-C)@R.T; uv=np.c_[f*q[:,0]/q[:,2],f*q[:,1]/q[:,2]]; return uv+rng.normal(0,noise,uv.shape) if noise else uv
def homog(a,b):
    A=[]
    for (x,y),(u,v) in zip(a,b): A+=[[x,y,1,0,0,0,-u*x,-u*y,-u],[0,0,0,x,y,1,-v*x,-v*y,-v]]
    a_=np.linalg.svd(np.array(A))[2][-1]; return a_.reshape(3,3)
def ap(H,p): q=np.c_[p,np.ones(len(p))]@H.T; return q[:,:2]/q[:,2:]
L=200.; marks=np.array([[x,y,0.] for x in(-148.5,0,148.5) for y in(-105,0,105)])
print('Measured length of a true 200.00 mm tool, outline at half its thickness, 0.5 px corner noise, mean of 60 shots')
print('camera  tilt  tool    rectified   error     +height corrected  error (sd)')
for h in(400,600,1000,1500):
  for tilt in(0,10):
    for th in(5,15,30):
      a,b=[],[]
      for _ in range(60):
        R,C=cam(h,tilt); z=th/2; ends=np.array([[-L/2,0,z],[L/2,0,z]])
        im=proj(marks,R,C,.5); H=homog(im/1000,marks[:,:2]/100); g=ap(H,proj(ends,R,C,.5)/1000)*100
        a.append(np.linalg.norm(g[1]-g[0]))
        # camera centre recovered to 2 % error; slide each point back along its ray to the silhouette height
        Ce=C*(1+rng.normal(0,.02)); c=g+(Ce[:2]-g)*(z/Ce[2]); b.append(np.linalg.norm(c[1]-c[0]))
      if tilt==0 or th==30: print(f'{h:5d}  {tilt:3d}  {th:4d} mm  {np.mean(a):8.2f}  {np.mean(a)-L:+7.2f} mm   {np.mean(b):8.2f}  {np.mean(b)-L:+6.2f} ({np.std(b):.2f}) mm')
