// Original 64 x 64 classic skin. Front, sides and back are laid out once
// for both the PNG and the animated player on the furniture board.
import { encodePng, rgb } from './png.mjs';

export function playerSkins() {
  // Hair, skin, eyes, shirt, trousers, boots. All colours are original.
  return [
    draw('Julek','3e2318 673b24 865333 efb388 ffc69a c88560 36604f 426b9e 305381 1c3456 2c333b 434c59 546070 6a452d 966347'),
    draw('Mira','1a131d 312332 53383c ad6642 c88054 87442b 3c2729 3d9b84 287967 165349 452d4b 5e4165 785379 3e2921 855239'),
    draw('Nela','814221 b46431 df954c f1c094 ffce9c d48f69 416895 a05361 803448 602439 223146 354f68 436284 704032 965b38'),
  ];
}

function draw(name,tones) {
  const colours = {
    h:'42231e', H:'653524', b:'8a4c30', f:'ecb98b', F:'ffd09c', s:'cf8769',
    w:'fff8df', o:'253637', g:'3a9380', k:'191820', l:'aa604b',
    d:'711c27', r:'ac2630', R:'d13e3a', a:'f6c468', A:'cc853b',
    C:'fff2cd', c:'d6b991', G:'3e8163', v:'29614d', V:'1b463b',
    p:'29324b', P:'394460', u:'445471', t:'653e2b', T:'895635', i:'301f19',
  };
  tones.split(' ').forEach((value,i)=>colours['hHbfFsgGvVpPutT'[i]]=value);
  const rgba = new Uint8Array(64*64*4);
  const parts={};
  function part(name,u,v,w,h,d,front,side,back,top,bottom){
    const faces=[];
    function face(x,y,width,height,rows){
      if(typeof rows==='string')rows=Array(height).fill(rows);
      if(rows.length!==height || rows.some(row=>row.length!==width))throw Error(name+' skin size');
      for(const [j,row] of rows.entries())for(const [i,key] of [...row].entries()){
        rgba.set([...rgb('#'+colours[key]),255],((y+j)*64+x+i)*4);
      }
      faces.push([x,y,width,height]);
    }
    face(u+d,v,w,d,top);
    face(u+d+w,v,w,d,bottom);
    face(u+d,v+d,w,h,front);
    face(u+d+w+d,v+d,w,h,back);
    face(u,v+d,d,h,side);
    face(u+d+w,v+d,d,h,side.map(line=>[...line].reverse().join('')));
    parts[name]={w,h,d,faces};
  }
  const fringe = name==='Julek' ? ['HHbbHHbH','hHHHHHbH','HhfHhhHH','hsffffsh'] :
    name==='Mira' ? ['HhHHhHHh','bhHHbHHH','HHhhHHbh','hHsfssHH'] :
    ['bHbHHbHb','HbbHbHHH','HhHHHfhH','hHfHffsh'];
  part('head',0,0,8,8,8,
    [...fringe,'HwgffgwH','hffssffh','sffllffs','sffFFffs'],
    ['HhHHbHHH','HHbbHHhH','HhHHHHbH','bHHhHbHh','hHHbHHhh','hhHffhHf','hhHsshff','hhhhsffs'],
    ['HhHbbHHH','HHbHHHbH','HbHHhHHh','HHHHHbHh','HhbHHHHH','HhHHHHhH','hHHhhHhh','hhhHhhhh'],
    ['HhHbHHhH','HHhbHHbb','HbbHbHHH','hHHHhHbH','HbHHHhHH','HhHHbbHH','HHbHHHHH','bHHhHbHH'],'hhffffhh');
  const fronts = {
    Julek:['GvVssVvG','vvVffVvv','GvvCCvvG','vGvCCvGv','vvVCCVvv','vvVccVvv','vGVCCVvv','vvVCCVGv','VGvCCvvV','vvVccVvv','VVVpptVV','pppppppp'],
    Mira:['VvsffsVV','vGVssVGv','vvCVVCvv','GvCvvCvv','vvCvvCGv','vvvGGvvv','GvvvvvvG','vvvVVvvv','vvVvvVvv','VvvvvvvV','vVVVVVVv','VVVVVVVV'],
    Nela:['VvVssVvV','vvvffvvv','vGvvvvGv','VvGGGGvV','GVCvvCVG','vvvCCvvv','vGvvvvGv','vvvGGvvv','vvGvvGvv','vvvvvvvV','ttttAAtt','pppppppp'],
  };
  part('body',16,16,8,12,4,fronts[name],
    ['vGGv','vGGv','vvvv','GvvG','vGGv','vvvv','vvGv','vvVv','GvvG','vvGv','VvvV','VVVV'],
    ['vVVVVVVv','vGvVVvGv','VvvvvvvV','vGvGGvGv','GvvvvvvG','vvvGvvVv','vGvGGvvv','vvvvvGvv','GvGvvGvG','vvvVVvvv','VvvvvvvV','VVVVVVVV'],
    'vGGvvGGv','VVVVVVVV');
  const sleeve=['vGGv','GGGv','vGvv','vGvv','vvvv','vvGv','VvvV','cvvc','ssss','ffFf','fFff','fffs'];
  if(name==='Mira')sleeve.splice(6,4,'Gvvv','vGGv','vvvv','VVVV');
  const leg=['pppp','PuuP','PPPP','PuPP','PPuP','PPPP','pPPp','PuuP','pPPp','tTTt','tttt','iiii'];
  for(const [side,u,v] of [['right',40,16],['left',32,48]]){
    part(side+'Arm',u,v,4,12,4,sleeve,sleeve,sleeve,'vGGv','sffs');
    part(side+'Leg',side==='right'?0:16,v,4,12,4,leg,leg,leg,'pppp','iiii');
  }
  return {name,parts,png:encodePng(64,64,rgba).toString('base64')};
}
