"""Build a compact game rig from approved CC0 VRM 0.x sources and custom tunics."""
from pathlib import Path
import io
import json
import struct

import meshoptimizer
import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
CACHE = ROOT / 'target/studio'
OUTPUT = ROOT / 'assets/heroes'


class Avatar:
    def __init__(self, name):
        data = (CACHE / (name + '.vrm')).read_bytes()
        length, = struct.unpack_from('<I', data, 12)
        self.doc = json.loads(data[20:20+length])
        self.data = data[28+length:]
        self.vrm = self.doc['extensions']['VRM']
        assert self.vrm['meta']['licenseName'] == 'CC0'
        self.nodes = self.doc['nodes']
        self.parent = {j:i for i,n in enumerate(self.nodes) for j in n.get('children', [])}
        self.bones = {b['bone']:b['node'] for b in self.vrm['humanoid']['humanBones']}
        self.blink = next(g['binds'][0] for g in self.vrm['blendShapeMaster']['blendShapeGroups']
                          if g['presetName'].lower() == 'blink')

    def position(self, index):
        if isinstance(index, str):
            index = self.bones[index]
        n = self.nodes[index]
        assert abs(n.get('rotation',[0,0,0,1])[-1]-1)<0.001
        p = np.array(n.get('translation',[0,0,0])) * [-1,1,-1]
        return self.position(self.parent[index])+p if index in self.parent else p

    def view(self, index):
        view = self.doc['bufferViews'][index]
        i = view.get('byteOffset',0)
        return memoryview(self.data)[i:i+view['byteLength']]

    def array(self, index):
        a = self.doc['accessors'][index]
        types = {5121:'u1',5123:'<u2',5125:'<u4',5126:'<f4'}
        return np.frombuffer(self.view(a['bufferView']), types[a['componentType']],
                             offset=a.get('byteOffset',0)).reshape(a['count'],-1)

    def image(self, index):
        prop = self.vrm['materialProperties'][index]
        i = prop['textureProperties']['_MainTex']
        image = self.doc['images'][self.doc['textures'][i]['source']]
        return Image.open(io.BytesIO(self.view(image['bufferView']))).convert('RGBA')

BONES = ['hips','chest','head','leftUpperArm','leftLowerArm','leftUpperLeg',
         'leftLowerLeg','leftFoot','rightUpperArm','rightLowerArm',
         'rightUpperLeg','rightLowerLeg','rightFoot','leftHand','rightHand']
VERTEX = np.dtype([('p','<f4',3), ('n','i1',3), ('kind','u1'), ('uv','<u2',2),
                   ('j','u1',4), ('w','u1',4), ('blink','i1',3), ('lock','u1')])
ATLAS = Image.new('RGBA',(4096,4096))


def surface(a, i, row, small):
    label = a.doc['materials'][i]['name']
    im = a.image(i)
    kind = 0
    if 'Shoes' in label and row==0:
        kind = 2
    elif 'EyeIris' in label:
        kind = 5
    elif 'SKIN' in label:
        kind = 4
    elif 'HAIR' in label:
        kind = 1
    elif 'Brow' in label or 'Eyeline' in label or 'Eyelash' in label:
        kind = 6
    elif i == 10:
        im = Image.open(Path(__file__).with_name('gown.png' if row==0 else 'tunic.png'))
        kind = 7
    wide = 'Hair_' in label
    w = 1024
    if i == 10:
        x,y = 0,0
    elif 'Face_00_SKIN' in label:
        x,y = 1024,0
    elif wide:
        x,y = 2048+1024*(i-12 if row==0 else 0),0
    elif i == 9:
        x,y = 0,1024
    else:
        w = 512
        x,y = 1024+512*(len(small)%6),1024+512*(len(small)//6)
        small.append(i)
        assert len(small)<=12
    y += row*2048
    width = w//2 if wide else w
    # Repeat hair U before packing. The source UVs cross the wrap boundary.
    tile = im.resize((width,w),Image.Resampling.LANCZOS)
    ATLAS.paste(tile,(x,y))
    if wide:
        ATLAS.paste(tile,(x+width,y))
    return kind, np.array([x+0.5,y+0.5]), np.array([width-int(not wide),w-1])


def joint_lut(a, node):
    joints = {a.bones[k]:j for j,k in enumerate(BONES)}
    def remap(i):
        while i not in joints:
            if i not in a.parent:
                return 0
            i = a.parent[i]
        return joints[i]
    return np.array([remap(j) for j in a.doc['skins'][node['skin']]['joints']])


def geometry(a, node, row, scale, small):
    face = node['name']=='Face'
    hair = node['name'].startswith('Hair')
    lut = joint_lut(a, node)
    materials = {}
    tails = 0
    fringes = {}
    for part, p in enumerate(a.doc['meshes'][node['mesh']]['primitives']):
        if hair and not row and part<6:
            continue  # Replace sample ear accessories with the guild diadem.
        i = p['material']
        if row and node['name']=='Body' and i==11:
            continue  # No necktie over the fitted breastplate.
        if i not in materials:
            materials[i] = surface(a,i,row,small)
        kind, origin, size = materials[i]
        att = p['attributes']
        used, idx = np.unique(a.array(p['indices']).ravel(),return_inverse=True)
        v = np.zeros(len(used),VERTEX)
        v['p'] = a.array(att['POSITION'])[used]*[-scale,scale,-scale]
        v['n'] = np.rint(a.array(att['NORMAL'])[used]*[-127,127,-127])
        v['uv'] = np.rint((origin+size*a.array(att['TEXCOORD_0'])[used])*(65535/4096))
        v['kind'] = kind
        if hair:
            # The last byte of each MHV2 vertex identifies the strand. Retain
            # the VRM spring groups on the fringe, but let each long ribbon
            # swing independently. Points with only head weights stay pinned.
            joints = a.array(att['JOINTS_0'])[used]
            weights = a.array(att['WEIGHTS_0'])[used]
            group = tuple(np.unique(joints[weights>0]))
            x,y,z = v['p'].T
            if not row and np.abs(x).max()>0.119*scale and y.min()<1.4*scale:
                tails += 1
                assert tails <= 16
                v['lock'] = tails
                # Curl each elongated lock behind the pauldrons. Apply the
                # inverse transpose of this bend to the original soft normals.
                t = np.clip((1.56*scale-y)/(.25*scale),0,1)
                slope = np.where((t>0)&(t<1),-1/(.25*scale),0.)
                dx = np.sign(x)*(.085+.037*6.3*np.cos(t*6.3))*slope
                dz = -(.235+.172*t)*slope
                normal = a.array(att['NORMAL'])[used]*[-1,1,-1]
                nx,ny,nz = normal.T
                ny[:] = (ny-dx*nx-dz*nz)/(1-.74*t*slope)
                v['n'] = np.rint(127*normal/np.linalg.norm(normal,axis=1,keepdims=True))
                x += np.sign(x)*(.085*t+.037*np.sin(t*6.3))
                z -= (0.235*t+0.086*t*t)
                y -= .37*t*t
            elif len(group)>1:
                v['lock'] = fringes.setdefault(group,17+len(fringes))
                assert len(fringes) <= 8
        if face or hair:
            v['j'][:,0] = 2
            v['w'][:,0] = 255
            if face:
                delta = a.array(p['targets'][a.blink['index']]['POSITION'])[used]
                v['blink'] = np.rint(delta*[-1800,1800,-1800]*np.array(scale)).clip(-127,127)
        else:
            if kind==4:
                # Bend digits around a 36 mm grip and relax the casting hand.
                # The curved parameter is distance along the finger from the MCP.
                x,y,z=v['p'].T
                for side,hand in [(-1,'rightHand'), (1,'leftHand')]:
                    wrist=a.position(hand)*scale
                    reach=side*(x-wrist[0])
                    radius=.022 if side<0 else .115
                    start=(.070 if row else .064)*scale
                    mask=(reach>start)&(np.abs(y-wrist[1])<.055)
                    theta=(reach[mask]-start)/radius
                    delta=(y[mask]-wrist[1])+radius
                    x[mask]=wrist[0]+side*(start+delta*np.sin(theta))
                    y[mask]=wrist[1]-radius+delta*np.cos(theta)

            weights = a.array(att['WEIGHTS_0'])[used]
            joints = lut[a.array(att['JOINTS_0'])[used]]
            merged = np.zeros((len(v),len(BONES)))
            for j in range(4):
                merged[np.arange(len(v)),joints[:,j]] += weights[:,j]
            # A continuous hem spans both thighs. Let the runtime drape solver
            # pull the front forward instead of splitting the skirt in two.
            if not row and kind==7:
                skirt = v['p'][:,1] < 0.986*scale
                merged[skirt] = 0
                merged[skirt,0] = 1
                v['kind'][skirt] = 8
            v['j'] = (-merged).argsort(axis=1)[:,:4]
            v['w'] = np.rint(np.take_along_axis(merged,v['j'],axis=1)*255)
            assert np.min(v['w'].sum(axis=1))>0
        yield v, idx.astype(np.uint32).ravel()


def write_lod(f, shapes, low):
    vertices, triangles = [], []
    count = 0
    for v, idx in shapes:
        if low and idx.size>120:
            reduced = np.empty_like(idx)
            pos = np.ascontiguousarray(v['p'])
            target = int(idx.size * (0.10 if v['kind'][0]==1 else 0.21))
            n = meshoptimizer.simplify(reduced,idx,pos,target_index_count=target,target_error=0.3)
            if n>target*1.8 and v['kind'][0]==1:
                n = meshoptimizer.simplify_sloppy(reduced,idx,pos,target_index_count=target,target_error=0.2)
            if n:
                ids,idx = np.unique(reduced[:n],return_inverse=True)
                v = v[ids]
        vertices.append(v)
        triangles.append(idx.ravel()+count)
        count += len(v)
    v = np.concatenate(vertices)
    t = np.concatenate(triangles)
    assert len(v)<65536 and t.max()<len(v) and len(t)%3==0
    print('distant' if low else 'near',len(v),'points',len(t)//3,'triangles')
    f.write(struct.pack('<II',len(v),len(t)))
    f.write(v.tobytes())
    f.write(t.astype('<u2').tobytes())


def build(f, row):
    a = Avatar('base-male' if row else 'hair-sample-female')
    scale = 1.052 if row else 1.062
    small = []
    pivots = np.array([a.position(k) for k in BONES])*scale
    f.write(pivots.astype('<f4').tobytes())
    shapes = []
    for model in ([a,Avatar('hair-sample-male')] if row else [a]):
        for n in model.nodes:
            if 'mesh' not in n or (model!=a and not n['name'].startswith('Hair')):
                continue
            shapes.extend(geometry(model,n,row,scale,small))
    write_lod(f, shapes, False)
    write_lod(f, shapes, True)


if __name__=='__main__':
    cape = Image.open(Path(__file__).with_name('mantle.png'))
    ATLAS.paste(cape.resize((1024,1024),Image.Resampling.LANCZOS),(3072,2048))
    with (OUTPUT/'vanguard.mhb').open('wb') as f:
        f.write(b'MHV2')
        build(f,0)
        build(f,1)
    ATLAS.save(OUTPUT/'vanguard.png')
