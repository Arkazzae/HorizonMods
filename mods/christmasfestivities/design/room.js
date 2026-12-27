import * as T from 'three';
import {assets,box,group,bake} from './geometry.js';

export function room(scene,kitchen=false){
  const world=group(scene);
  let seed=127;
  const rand=()=>((seed=seed*16807%2147483647)/2147483647);
  function model(root,name,x,y,z,angle=0){
    const g=group(root,x,y,z);
    g.rotation.y=angle;
    for(const [a,b,c,A,B,C,lit,uv,rot] of assets.models[name]){
      if(rot){
        const flame=box(g,[0,12,8],[14,14,.04],'fire',null,true);
        flame.rotation.y=rot.angle*Math.PI/180;
      }else box(g,[(a+A)/2-8,(b+B)/2,(c+C)/2-8],[A-a,B-b,C-c],name,uv,!!lit);
    }
  }
  function wall(index){
    const g=group(world);
    g.rotation.y=index*Math.PI/2;
    const wood=[0x925c37,0x895333,0x835131,0x79452a,0x855536];
    for(let i=0;i<16;i++){
      for(let x=-80-(i%2)*18;x<80;x+=36){
        const left=Math.max(x,-80),right=Math.min(x+36,80);
        box(g,[(left+right)/2,2+i*4,-81],[right-left-.09,3.88,2],wood[Math.floor(rand()*5)]);
      }
    }
    for(const x of [-76,-32,32,76]){
      box(g,[x,32,-77],[7,64,7],0x492919);
      for(let j=0;j<4;j++)box(g,[x-2+rand()*4,8+j*16,-73.44],[1,8+rand()*6,.15],0x5c3621);
    }
    for(const y of [2,53,61])box(g,[0,y,-76],[156,5,7],0x4f2c1b);
    if(index!==0){
      const w=53;
      box(g,[0,32,-78],[w,36,1],0x556b99,null,true);
      box(g,[0,19,-77],[w,9,1],0xc7ddfc,null,true);
      for(let i=0;i<38;i++)box(g,[rand()*51-25.5,23+rand()*25,-76.3],[.6,.6,.4],0xe8edff,null,true);
      for(const x of [-17,16]){
        for(let i=0;i<4;i++){
          const width=15-i*3;
          box(g,[x,24+i*4,-75],[width,4,.8],0x204542,null,true);
          box(g,[x,26+i*4,-75],[width,1.3,1],0xb4d0ef,null,true);
        }
      }
      for(const x of [-27,-9,9,27])box(g,[x,32,-73],[2,38,3],0x522f1f);
      for(const y of [14,32,50])box(g,[0,y,-73],[56,2,3],0x603825);
      box(g,[0,13,-70],[59,2,10],0xaa7144);
    }
    const cord=x=>56-7*Math.cos(x*Math.PI/64)**2;
    for(let x=-71;x<=71;x+=2){
      const d=(cord(x+1)-cord(x-1))/2;
      box(g,[x,cord(x),-68],[2.25,.48,.48],0x291e1a).rotation.z=Math.atan(d);
      if((x+71)%8===0){
        box(g,[x,cord(x)-1,-68],[.6,2,.6],0x2d2621);
        box(g,[x,cord(x)-2.4,-68],[1.6,2,1.6],[0xff4541,0xffc954,0xffedb5][((x+71)/8)%3],null,true);
      }
    }
    if(index===0||index===2){
      model(g,'brick_fireplace',index?51:0,0,-64);
      const x=index?51:0;
      model(g,'stocking_snowflake',x-11,13,-49);
      model(g,'stocking_fir',x+11,13,-49);
      model(g,'advent_candles',x,32,-64);
      model(g,'simple_wreath',index?0:18,32,-63);
      model(g,'tree_large',-48,16,-56);
      model(g,'gift_cranberry',-36,0,-41);
      model(g,'gift_fir',-53,0,-39);
      model(g,'gift_vanilla',-67,0,-50);
      if(index===0){
        model(g,'table_dining_set',49,0,-62);
        model(g,'spruce_floor_lamp',69,0,-54);
      }
    }else{
      model(g,'table_dining_set',0,0,-58);
      model(g,'spruce_floor_lamp',48,0,-63);
      model(g,'bell_brass',-50,36,-71);
      model(g,'simple_wreath',49,33,-70);
    }
  }
  box(world,[0,-1.2,0],[162,2,162],0x381e14);
  if(kitchen){
    for(let i=-5;i<5;i++)for(let j=-5;j<5;j++)
      box(world,[i*16+8,-.5,j*16+8],[16,1,16],'block_floor');
  }else for(let i=0;i<32;i++)for(let j=0;j<6;j++){
    box(world,[-80+(j+.5)*32-i%2*16,-.5,-77.5+i*5],[31.87,1,4.87],
      [0x96653e,0x99643c,0xa36c42,0x835535][Math.floor(rand()*4)]);
  }
  box(world,[0,65,0],[160,2,160],0x4f2e21);
  for(let i=0;i<4;i++)wall(i);
  if(!kitchen)model(world,'winter_rug_square',0,0,0);
  bake(world);
  scene.add(new T.HemisphereLight(0xfff0d7,0xf1ad94,1.52));
  const sun=new T.DirectionalLight(0xfff3db,1.72);
  sun.position.set(-5,9,6);
  scene.add(sun);
  for(const [x,y,z] of [[0,14,-49],[-51,15,48],[44,31,37]]){
    const lamp=new T.PointLight(0xffae59,48,70,1);
    lamp.position.set(x,y,z);
    scene.add(lamp);
  }
  if(kitchen)return;
  const shadow=new T.Mesh(new T.CircleGeometry(1,16),new T.MeshBasicMaterial({color:0x230f1b,transparent:true,opacity:.43}));
  shadow.rotation.x=-Math.PI/2;
  shadow.position.y=1.05;
  shadow.scale.set(8,5,1);
  scene.add(shadow);
}
