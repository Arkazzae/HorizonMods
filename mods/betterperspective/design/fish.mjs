// Take the same sections and UVs as the Angler held item. The client can
// then reload these standalone meshes without an Angler resource pack.
import {readFileSync} from 'node:fs';
import {fish, encodePng} from '../../angler/design/assets.mjs';
import {fishSolid} from '../../angler/design/sections.mjs';
import {heldItem} from '../../angler/design/held.mjs';

const wildlife=JSON.parse(readFileSync(new URL('../../angler/design/wildlife/items.json',import.meta.url)));
export const catches=[
  ...fish.flat().map(species=>({id:species.id, species})),
  ...Object.entries(wildlife).map(([id,{rows,palette}])=>({id,species:{},shape:fishSolid(rows,palette,3)})),
];

export function fillet({id,species,shape}) {
  const {samples,json:{elements}}=heldItem(species,id,shape);
  const left=Math.min(...elements.map(e=>e.from[0]));
  const right=Math.max(...elements.map(e=>e.to[0]));
  const width=right-left;
  const unit=13/width;
  const at=(p,axis)=>Number((8+(p-(axis?8:(left+right)/2))*unit).toFixed(4));
  function portion(n) {
    const cut=left+Math.round(width*n/3);
    const piece=[];
    for(const box of elements) {
      if(box.to[0]<=cut)continue;
      // Angler reuses a UV object for several faces. Clone each one
      // separately so trimming the top does not trim the flank twice.
      const from=box.from.slice(), faces={};
      for(const [side,face] of Object.entries(box.faces))faces[side]=structuredClone(face);
      if(n&&box.from[0]<=cut){
        from[0]=cut;
        // Front and back UVs run in opposite directions. Close the exposed
        // section with the first surviving texel of the flank.
        const removed=(cut-box.from[0])/4;
        for(const [side,{uv}] of Object.entries(faces)) {
          if(side==='north')uv[2]+=removed;
          if(['up','down','south'].includes(side))uv[0]+=removed;
        }
        const [u,v,,V]=faces.south.uv;
        faces.west={texture:'#skin',uv:[u,v,u+.25,V]};
      }
      piece.push({from:from.map(at),to:box.to.map(at),faces});
    }
    if(!piece.length)throw Error('Missing bite stage for '+id);
    return {textures:{skin:'betterperspective:block/meal/angler_'+id,particle:'#skin'},elements:piece};
  }
  return {png:encodePng(samples,64,64),stages:[0,1,2].map(portion)};
}
