"""Sample CC0 Quaternius locomotion in model space for the 15-joint rig."""
import json
import struct
from pathlib import Path
import numpy as np
from scipy.spatial.transform import Rotation, Slerp

raw = Path("target/studio/UAL1.glb").read_bytes()
length = struct.unpack_from("<I", raw, 12)[0]
gltf = json.loads(raw[20:20+length])
nodes = gltf["nodes"]
parents = {child:i for i,n in enumerate(nodes) for child in n.get("children", [])}


def read(i):
    a = gltf["accessors"][i]
    v = gltf["bufferViews"][a["bufferView"]]
    pos = 28+length+v.get("byteOffset",0)+a.get("byteOffset",0)
    size = dict(VEC3=3,VEC4=4,SCALAR=1)[a["type"]]
    return np.frombuffer(raw,"<f4",a["count"]*size,pos).reshape(-1,size)


def sample(name):
    clip = next(a for a in gltf["animations"] if a["name"] == name)
    count=32
    tracks={}
    for c in clip["channels"]:
        s=clip["samplers"][c["sampler"]]
        times=read(s["input"]).flatten()
        values=read(s["output"])
        t=np.linspace(times[0],times[-1],count,endpoint=False)
        path=c["target"]["path"]
        if len(times)==1:
            data=np.tile(values,(count,1))
        elif path=="rotation":
            data=Slerp(times,Rotation.from_quat(values))(t).as_quat()
        else:
            data=np.stack([np.interp(t,times,v) for v in values.T],axis=1)
        tracks[c["target"]["node"],path]=data
    mats={}
    def frame(i):
        if i not in mats:
            def get(key,default):
                return tracks.get((i,key),np.tile(nodes[i].get(key,default),(count,1)))
            m=np.tile(np.eye(4),(count,1,1))
            m[:,:3,:3]=Rotation.from_quat(get("rotation",[0,0,0,1])).as_matrix()*get("scale",[1]*3)[:,None,:]
            m[:,:3,3]=get("translation",[0]*3)
            mats[i]=frame(parents[i])@m if i in parents else m
        return mats[i]
    return np.stack([frame(i)[:,:3,3] for i in range(len(nodes))],axis=1)

# Phase zero is the left sole strike. Keep the left and right limb
# asymmetry. Values are positions relative to the pelvis, not joint angles
# in the source skeleton's bind axes.
clips = []
for name, start in [("Sprint_Loop", 0), ("Jog_Bwd_Loop", 10),
                    ("Jog_Left_Loop", 0), ("Jog_Right_Loop", 0)]:
    p=np.roll(sample(name),-start,axis=0)
    def unit(v):
        return v/np.maximum(np.linalg.norm(v,axis=1,keepdims=True),1e-6)
    def bend(a,b,c):
        return np.arccos((unit(p[:,b]-p[:,a])*unit(p[:,c]-p[:,b])).sum(1).clip(-1,1))
    values=[p[:,63,1]-p[:,63,1].mean()]
    for ankle,upper in [(55,24),(60,48)]:
        v=p[:,ankle]-p[:,63]
        toe=p[:,ankle-1]-p[:,ankle]
        arm=p[:,upper-1]-p[:,upper]
        values.extend([v[:,0],p[:,ankle,1]-p[:,ankle,1].min(),v[:,2],
                       np.arctan2(-toe[:,1],np.hypot(toe[:,0],toe[:,2])),
                       np.arctan2(-arm[:,2],-arm[:,1]),bend(upper,upper-1,upper-2)])
    data=np.stack(values,axis=1)
    print(name,data[::4,:7].round(2))
    clips.append(data)
np.asarray(clips,dtype="<f4").tofile("assets/heroes/locomotion.bin")
