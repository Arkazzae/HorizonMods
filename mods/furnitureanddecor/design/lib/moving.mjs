// How the moving parts of a piece are written down: once here, for the mod, for the preview and for
// the tests. Points and lengths are sixteenths of a block in a piece that looks south.

/** A part that turns about a hinge or slides when its piece opens. */
export const leaf=(part,{hinge=[0,0,0],axis='y',degrees=0,slide=[0,0,0]})=>({part,hinge,axis,degrees,slide});
/** Two doors that meet in the middle, hung on both sides at the depth `z`. */
export const doors=z=>[leaf('left',{hinge:[1,0,z],degrees:-90}),leaf('right',{hinge:[15,0,z],degrees:90})];
/** Places for things. `lies` puts them on their back, and `leaf` is the number of the part that carries them. */
export const spots=(scale,points,more={})=>points.map(at=>({at,scale,...more}));

const axes={x:[1,0,0],y:[0,1,0],z:[0,0,1]};
const list=values=>'['+values.map(v=>Number.isInteger(v)?v+'.0':String(+v.toFixed(5))).join(', ')+']';
const blocks=point=>list(point.map(v=>v/16));
/** The constant `PIECES` and the names of all models to load. `extra` parts are drawn by code of their own. */
export function rust(mod,pieces,extra=[],folder='hanging'){
  const model=(id,part)=>mod+':'+folder+'/'+id+'_'+part;
  const names=[...Object.entries(pieces).flatMap(([id,{leaves=[]}])=>leaves.map(({part})=>model(id,part))),...extra];
  return 'pub const PARTS: &[&str] = &'+JSON.stringify([...new Set(names)])+';\n'+
    'pub const PIECES: &[Piece] = &[\n'+Object.entries(pieces).map(([id,{leaves=[],spots=[],hides=false}])=>
      '    Piece {\n        name: "'+id+'",\n        leaves: &['+leaves.map(({part,hinge,axis,degrees,slide})=>
        'Leaf { model: "'+model(id,part)+'", hinge: '+blocks(hinge)+', axis: '+list(axes[axis])+', degrees: '+degrees.toFixed(1)+', slide: '+blocks(slide)+' }').join(', ')+'],\n        spots: &['+
      spots.map(({at,scale,leaf,lies=false})=>'Spot { at: '+blocks(at)+', scale: '+scale.toFixed(3)+', lies: '+lies+', leaf: '+(leaf==null?'None':'Some('+leaf+')')+' }').join(', ')+
      '],\n        hides: '+hides+',\n    },').join('\n')+'\n];\n';
}

const turning=(axis,degrees)=>{
  const [s,c]=[Math.sin(degrees*Math.PI/180),Math.cos(degrees*Math.PI/180)];
  return {x:[[1,0,0],[0,c,-s],[0,s,c]],y:[[c,0,s],[0,1,0],[-s,0,c]],z:[[c,-s,0],[s,c,0],[0,0,1]]}[axis];
};
/** Where a part stands when its piece is open: a 3 × 3 matrix and a move, as the preview takes them. */
export function pose({hinge,axis,degrees,slide},open=1){
  const m=turning(axis,degrees*open);
  return [m,m.map((row,i)=>slide[i]*open+hinge[i]-row.reduce((sum,v,j)=>sum+v*hinge[j],0))];
}
