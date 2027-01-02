import {polarItems} from '../../foodandfestivities/design/food/polar.mjs';
import {polarAssets} from '../../foodandfestivities/design/polar-models.mjs';
import {foods} from '../../foodandfestivities/design/polar.mjs';
import {pickup} from '../../foodandfestivities/design/meals.mjs';
import {ease} from './motion.mjs';

export const expedition=[...foods,{id:'expedition_flask',style:'bottle',kind:'drink',seconds:1.6}];

// Slice the finished elements, preserving the atlas UVs on each cut.
export function polarSampler(save,texture){
  const files=polarAssets();
  for(const [path,data] of files){
    if(path.startsWith('textures/item/polar/'))texture('polar_'+path.split('/').pop(),data);
  }
  return function sample({id,style,part}){
    const mesh=JSON.parse(files.get('models/item/'+id+'_held.json'));
    const textures=Object.fromEntries(Object.entries(mesh.textures).map(([k,v])=>
      [k,v.replace('foodandfestivities:item/polar/','betterperspective:block/meal/polar_')]));
    const make=(key,elements)=>save('polar_'+id+'_'+key,{textures,elements});
    let start=0;
    const groups=polarItems[id].parts.map(boxes=>{
      const from=start;
      start+=boxes.length;
      return mesh.elements.slice(from,start);
    });
    const [base,food]=groups;
    if(id==='expedition_flask'){
      const body=make('body',base),lid=make('lid',food);
      return (p,m)=>[body,null,[0,0,0],[1,1,1],lid,m.cork];
    }
    if(style==='bottle'){
      const [,,cork,panes]=groups;
      const glass=make('glass',[...base,...panes]),liquid=make('liquid',food),lid=make('cork',cork);
      return (p,m)=>{
        // The drink sinks to the bottom, which is one pixel thick.
        const h=1-.98*ease(p.charge,.12,1);
        return [glass,liquid,[0,1-h,0],[1,h,1],lid,m.cork];
      };
    }
    if(style==='mug'||style==='bowl'){
      const pot=make('pot',base),top=make('top',food);
      const depth=style==='mug'?5:2.7;
      return p=>[pot,p.charge<.95?top:null,[0,-depth*ease(p.charge,.12,.96),0]];
    }
    if(style==='plate'){
      const dumplings=part==='pierog';
      const portions=dumplings?groups.slice(1):[0,1,2].map(n=>food.filter(e=>
        Math.max(0,Math.floor((7-e.from[1])/2))===n));
      const stages=[0,1,2,3].map(n=>make(n,[...base,...portions.slice(n).flat()]));
      const bites=portions.map((boxes,n)=>{
        const shift=[0,1,2].map(i=>8-(Math.min(...boxes.map(e=>e.from[i]))+Math.max(...boxes.map(e=>e.to[i])))/2);
        const center=v=>v.map((q,i)=>8+(q+shift[i]-8)*(dumplings?1:.42));
        return make('bite'+n,boxes.map(e=>({...e,from:center(e.from),to:center(e.to)})));
      });
      return (p,m,lips)=>{
        const pick=pickup(part,p.charge,p.lift,lips);
        if(p.lift>.02)m.other=pick.hand;
        return [stages[pick.stuck],pick.full?bites[pick.n]:null,pick.at.map(x=>x-8)];
      };
    }
    if(style==='snack'){
      // Each bite takes a slice off the front. A small thing is cut closer.
      const [back,front]=[Math.min(...food.map(e=>e.from[2])),Math.max(...food.map(e=>e.to[2]))];
      const cut=n=>front>12?16-4*n:front-(front-back)*.3*n;
      const stages=[0,1,2].map(n=>make(n,food.filter(e=>e.from[2]<cut(n))
        .map(e=>({...e,to:[e.to[0],e.to[1],Math.min(e.to[2],cut(n))]}))));
      return (p,m)=>[stages[m.bitten]];
    }
    const candy=make('drop',food);
    return p=>[p.charge<.82?candy:null];
  };
}
