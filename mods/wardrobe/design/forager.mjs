// Forager's outfit for Mushroom Halls in Deepwild. Caplings take whoever wears the hat for one of them.
import {box,outfit,pair,part} from './outfit.mjs';
const ink={k:'2a1a1c',r:'8c2734',R:'b8323a',s:'d94b42',S:'f27a5f',w:'f7ead0',W:'fffaf0',v:'d9c39c',V:'b39a74',
  g:'2f4a26',G:'456a2d',l:'5f8a37',L:'82ad48',m:'a3c864',b:'4a2f20',B:'6b4629',c:'8c6038',C:'b08250',D:'d3a86c',
  n:'39452f',N:'4f6040',o:'6d8156',O:'92a678',y:'d98f24',Y:'f5bd48',i:'5c7aa0',I:'8fb0cf',t:'23303f'};
const icons={
  hat:['....kkkkkk....','..kkRssSSskk..','.kRswwsssSSsk.','.kRwWWwsswWsk.','kRsswwssswwssk','kRRwsssWwssssk','krRRwsswwwsRRk','.krrRRRRRRRrk.','..kvVvVvVvVk..','...kkwwwwkk...'],
  scarf:['.kkkkkkkkkk.','kSwSwSwSwSwk','kwRwRwRwRwRk','.kSwSwSwSwk.','..kwRwRwRk..','...kSwSwk...','....kwRk....','.....kk.....'],
  sweater:['...kk..kk...','..klLkkLlk..','.klLLwwLLlk.','klLmLwwLmLlk','kGLLLCwLLLGk','kGlkLwwLkLGk','kGlkLCwLklGk','kgGklwwlkGgk','kbbkGCwGkbbk','.kkkGwwGkkk.','...kggggk...','....kkkk....'],
  pants:['.kkkkkkkkkk.','.kbbbCCbbbk.','.kcCccccCck.','.kccccccCck.','.kcCckkcCck.','.kRSckkcCck.','.kSRckkccck.','.kcCckkcCck.','.kBcckkccBk.','.kBBBkkBBBk.','.kkkkkkkkkk.'],
  boots:['.kkkk..kkkk.','.kOOk..kOOk.','.kNok..koNk.','.kNok..koNk.','.kNok..koNk.','kNNok..koNNk','knnNk..kNnnk','kvvvk..kvvvk','kkkkk..kkkkk'],
  mittens:['.kDkDk.kDkDk.','.kDkDk.kDkDk.','kkDDDk.kDDDkk','kDcCCk.kCCcDk','kccCCk.kCCcck','.kccck.kccck.','.kbBbk.kbBbk.','.kkkkk.kkkkk.'],
  ornament:['....kkkkk....','...kC...Ck...','..kC.....Ck..','..kCkkk.kCk..','.kkRwRkYYkkk.','.kRwRRSkYyYk.','kDCDCDCDCDCDk','kCbCbCbCbCbCk','kbCbCbCbCbCbk','kCbCbCbCbCbCk','.kBBBBBBBBBk.','..kkkkkkkkk..'],
};
const cap=[
  'SssssSSsssssSsss','sswwssssssswwwss','swWWwssssswWWWws','swWWwsssRswWWWws','sswwsssssswwwwss','ssssssswwsssssss',
  'sRssssswwssRssss','sssswwssssssswws','RsswWWwsssRswWWw','ssswWWwssssswWWw','sRsswwssssssswws','RsssssswwwssssRs',
  'sRRssRswwwsRssss','RRsRRsssssRsRRsR','RRRRRRRsRRRRRRRR','rRrRRrRRRrRRrRRr'];
const gills=Array.from({length:16},(_,y)=>(y%5===4?'VvVvVvVvVvVvVvVv':'vwvWvwvWvwvWvwvW'));
const knit=[
  'GlLlGlLlGlLlGlLl','GlLlGlLmGlLlGlLl','GlLlGlLlGlLlGmLl','GlmlGlLlGlLlGlLl',
  'GlLlGlLlGlmlGlLl','GlLlGmLlGlLlGlLl','GlLlGlLlGlLlGlLm','GlLlGlLlgmLlGlLl',
  'GmLlGlLlGlLlGlLl','GlLlGlmlGlLlGlLl','GlLlGlLlGlLmGlLl','gmLlGlLlGlLlGlLl',
  'GlLlGlLlGlLlGlml','GlLlGmLlGlLlGlLl','gGlGgGlGgGlGgGlG','gGGGgGGGgGGGgGGG'];
const check=Array.from({length:16},(_,y)=>['RRwwRRwwRRwwRRww','RsWwRsWwRsWwRsWw','wwSswwSswwSswwSs','wWsswWsswWsswWss'][y%4]);
const cloth=[
  'cCcccCcccccCcccc','cccccccCcccccccC','ccBcccccccBccccc','cccccCcccccccCcc','CcccccccCccccccc','cccBccccccccBccc',
  'ccccccCccccccccc','cCccccccccCccccc','cccccBccccccccBc','cccCccccccCccccc','Bccccccccccccccc','ccccccBcccCccccc',
  'cBcccccccccccBcc','ccccBccccBcccccc','BcBcccBcccBcccBc','BBBBbBBBBBbBBBBB'];
const wicker=Array.from({length:16},(_,y)=>['DCCBDCCBDCCBDCCB','CDbBCDbBCDbBCDbB','CBDCCBDCCBDCCBDC','bBCDbBCDbBCDbBCD'][y%4]);
const patch=Array.from({length:16},(_,y)=>['vRSRvRSRvRSRvRSR','RsRSRsRSRsRSRsRS','SRvRSRvRSRvRSRvR','RSRsRSRsRSRsRSRs'][y%4]);
const [CAP,GILLS,KNIT,CHECK,CLOTH,WICKER,PATCH,SHIRT,LEATHER,RUBBER,SOLE,BAND,WOOD,GOLD,GLOVE]=Array(15).keys();
const tiles=[cap,gills,knit,check,cloth,wicker,patch,'vwW','bBc','nNo','VvV','oOo','BcC','yYY','cCD'];
/** One toadstool: a stem and a cap that is wider. */
const toadstool=([x,y,z],tile,wide)=>[box(GILLS,[x-.4,y,z-.4],[x+.4,y+1,z+.4]),box(tile,[x-wide,y+1,z-wide],[x+wide,y+1.9,z+wide])];
const kit={
  hat:[part('Head',box(GILLS,[-6.2,29,-6.2],[6.2,29.8,6.2]),box(CAP,[-7,29.7,-7],[7,32.2,7]),
    box(CAP,[-5.6,32.2,-5.6],[5.6,34.2,5.6]),box(CAP,[-3.2,34.2,-3.2],[3.2,35.4,3.2]))],
  scarf:[part('Body',box(CHECK,[-4.7,22.2,-3],[4.7,24.3,3]),box(CHECK,[-3.4,20.8,2.7],[3.4,22.4,3.35]),
    box(CHECK,[-2,19.6,2.7],[2,20.8,3.3]),box(CHECK,[-.8,18.8,2.7],[.8,19.6,3.25]))],
  sweater:[part('Body',box(KNIT,[-4,12,-2],[4,24,2],.59),box(SHIRT,[-.9,12.6,2.6],[.9,23,2.78]),
    ...[14,17,20].map(y=>box(WOOD,[-1.2,y,2.79],[1.2,y+.7,3.1])),
    box(LEATHER,[1.5,13.2,2.6],[4.1,15.8,3]),...toadstool([2.8,15.3,2.9],CAP,.9)),
    ...pair('Arm',box(KNIT,[4,15,-2],[8,24,2],.62),box(LEATHER,[4.8,17.4,-2.85],[7.2,20,-2.6]),box(BAND,[4,14.8,-2],[8,15.5,2],.68))],
  pants:[part('LeftLeg',box(CLOTH,[0,3,-2],[4,12,2],.36),box(PATCH,[.7,5.4,2.3],[3.4,8,2.6])),
    part('RightLeg',box(CLOTH,[-4,3,-2],[0,12,2],.36),box(LEATHER,[-3.2,8.4,-2.6],[-.8,10.6,-2.3]))],
  boots:pair('Leg',box(SOLE,[0,0,-2],[4,1,3.3],.15),box(RUBBER,[0,1,-2],[4,4,2],.17),box(RUBBER,[0,1,2.17],[4,2.1,3.2],.1),
    box(BAND,[0,3.9,-2],[4,4.6,2],.22)),
  mittens:pair('Arm',box(GLOVE,[4,13.2,-2],[8,15,2],.67),box(LEATHER,[4,14.9,-2],[8,15.5,2],.74)),
  ornament:[part('Body',box(LEATHER,[-4.8,13,-2.85],[4.8,14.2,2.85]),box(GOLD,[-1,12.9,2.9],[1,14.3,3.2])),
    {...part('Body',box(WICKER,[-4.9,10.6,2.95],[-.9,13,5.7]),box(LEATHER,[-5.05,12.7,2.9],[-.75,13.2,5.85]),
      box(WOOD,[-4.9,13.2,4.1],[-4.4,15.4,4.6]),box(WOOD,[-1.4,13.2,4.1],[-.9,15.4,4.6]),box(WOOD,[-4.9,15.2,4.1],[-.9,15.7,4.6]),
      ...toadstool([-3.8,12.6,3.9],CAP,.8),...toadstool([-2.1,12.4,4.9],GOLD,.7)),pivot:[-2.9,14.2,3.1],sway:'Bell'}],
};
outfit('forager',{ink,icons,tiles,kit});
