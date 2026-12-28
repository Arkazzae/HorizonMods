import {polarItems} from '../../foodandfestivities/design/food/polar.mjs';
import {polarAssets} from '../../foodandfestivities/design/polar-models.mjs';
import {foods,fillings} from '../../foodandfestivities/design/polar.mjs';
import {pickup} from '../../foodandfestivities/design/meals.mjs';
import {ease} from './motion.mjs';

export const expedition=[...foods,...fillings.map(id=>({
  id:'flask_'+id,style:'bottle',kind:'drink',seconds:1.6,
}))];

// Slice the finished elements, preserving the atlas UVs on each cut.
export function polarSampler(save,texture){
  const files=polarAssets();
  for(const [path,data] of files){
    if(path.startsWith('textures/item/polar/'))texture('polar_'+path.split('/').pop(),data);
  }
  let flask;
  return function sample({id,style,part}){
    if(style==='bottle'&&flask)return flask;
    const source=style==='bottle'?'expedition_flask':id;
    const mesh=JSON.parse(files.get('models/item/'+source+'_held.json'));
    const textures=Object.fromEntries(Object.entries(mesh.textures).map(([k,v])=>
      [k,v.replace('foodandfestivities:item/polar/','betterperspective:block/meal/polar_')]));
    const make=(key,elements)=>save('polar_'+source+'_'+key,{textures,elements});
    let start=0;
    const groups=polarItems[source].parts.map(boxes=>{
      const from=start;
      start+=boxes.length;
      return mesh.elements.slice(from,start);
    });
    const [base,food]=groups;
    if(style==='bottle'){
      const body=make('body',base),lid=make('lid',food);
      flask=(p,m)=>[body,null,[0,0,0],[1,1,1],lid,m.cork];
      return flask;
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
      const stages=[0,1,2].map(n=>make(n,food.filter(e=>e.from[2]<16-4*n)
        .map(e=>({...e,to:[e.to[0],e.to[1],Math.min(e.to[2],16-4*n)]}))));
      return (p,m)=>[stages[m.bitten]];
    }
    const candy=make('drop',food);
    return p=>[p.charge<.82?candy:null];
  };
}
