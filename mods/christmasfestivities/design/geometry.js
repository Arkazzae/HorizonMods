import * as T from 'three';
import {mergeGeometries} from 'three/addons/utils/BufferGeometryUtils.js';

export const assets=__ASSETS__;
export const maps={};
export function group(parent,x=0,y=0,z=0){
  const g=new T.Group();
  parent.add(g);
  g.position.set(x,y,z);
  return g;
}
export function texture(source){
  const t=new T.Texture(source);
  t.colorSpace=T.SRGBColorSpace;
  t.magFilter=t.minFilter=T.NearestFilter;
  t.generateMipmaps=false;
  t.needsUpdate=true;
  return t;
}
const materials=new Map();
export function box(parent,pos,size,key,uv,bright=false){
  const cache=key+':'+bright;
  if(!materials.has(cache)){
    const params=maps[key]?{map:maps[key],alphaTest:.4}:{color:key};
    materials.set(cache,bright?new T.MeshBasicMaterial(params):new T.MeshLambertMaterial(params));
  }
  const geo=new T.BoxGeometry(...size);
  if(uv){
    const {width:w,height:h}=maps[key].image;
    uv.forEach((face,i)=>{
      if(!face)return;
      const [x,y,X,Y]=face;
      for(let j=0;j<4;j++)geo.attributes.uv.setXY(i*4+j,(j%2?X:x)/w,1-(j>1?Y:y)/h);
    });
  }
  const obj=new T.Mesh(geo,materials.get(cache));
  obj.position.set(...pos);
  parent.add(obj);
  return obj;
}
// Bake the stationary cuboids into one draw call per material.
export function bake(root){
  const byMaterial=new Map();
  root.updateWorldMatrix(true,true);
  const inverse=root.matrixWorld.clone().invert();
  root.traverse(obj=>{
    if(!obj.isMesh)return;
    const geo=obj.geometry;
    geo.applyMatrix4(new T.Matrix4().multiplyMatrices(inverse,obj.matrixWorld));
    if(!byMaterial.has(obj.material))byMaterial.set(obj.material,[]);
    byMaterial.get(obj.material).push(geo);
  });
  root.clear();
  for(const [mat,parts] of byMaterial)root.add(new T.Mesh(mergeGeometries(parts),mat));
}
export function skin(parent,id,at,start=0,len=assets.parts[id].h){
  const {w,d,faces}=assets.parts[id];
  const uv=[5,4,0,1,2,3].map(i=>{
    const [u,v,width,height]=faces[i];
    return i<2?[u,v,u+width,v+height]:[u,v+start,u+width,v+start+len];
  });
  return box(parent,at,[w,len,d],'player',uv);
}
