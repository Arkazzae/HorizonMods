// Hand bells with a ribbon. Like the bell of the game they are a few solid boxes, with the light
// in upright bands and the hollow painted on the underside.
import {block,cross,publish,sheet} from './paint.mjs';

// The hollow, its rim, four tones of the metal and the shine.
const metals={
  brass:'7b5e0d a8741c d39632 f2bb4a fed639 fff68d',
  silver:'4e5559 7d858a a3abaf c1c1c1 dcdcdc f7f7f7',
  copper:'5c2a1c 84412b 9a5038 b26247 c87456 e99a7c',
};
const ribbons={
  brass:'6b1213 902120 ac2922 bf3b33 ed302c',
  silver:'202b61 2c3b85 35479a 3f53b3 5a78cf',
  copper:'1c3020 294a2c 38623a 4d7d4b 659a5e',
};
const body=['34543323','35544332','34544332','34544332','34543322','23433221'];
const lip=['4555444433','2333322221'];
const shoulder=['345432','344332'],crown=['345433','455443','354432','344332','334322','232221'];
// From above: the ledge around the body, light along two sides.
const ledge=['4444444443','4333333332','4333333332','4333333332','4333333332','4333333332','4333333332','4333333332','4333333332','3222222221'];
const top=['44444443','43333332','43333332','43333332','43333332','43333332','43333332','32222221'];
const under=['2333333332','3111111113','3100000013','3100000013','3100000013','3100000013','3100000013','3100000013','3111111113','2333333332'];
const bow=['.33..33.','32433423','31244213','.32..23.','.21..12.','32....23'];

export function bells(emit,skin){
  const models={};
  for(const key of Object.keys(metals)){
    const [metal,ribbon]=[metals,ribbons].map(set=>set[key].split(' ').map(c=>'#'+c));
    const paint=(tones,rows)=>()=>rows.map(row=>[...row].map(c=>c==='.'?null:tones[c]));
    const m=rows=>paint(metal,rows);
    models['bell_'+key]=[
      block(3,3,3,10,2,10,m(lip),{up:m(ledge),down:m(under)}),
      block(4,5,4,8,6,8,m(body),{up:m(top),down:null}),
      block(5,11,5,6,2,6,m(shoulder),{up:m(crown),down:null}),
      // The clapper hangs out below the rim.
      block(7,1,7,2,2,2,m(['43','21']),{down:m(['11','11']),up:null}),
      ...cross(8,13,8,m(['.43.','4..2','3..2'])),
      sheet(4,7,12.4,paint(ribbon,bow)),
    ];
  }
  publish('bell',models,emit,skin);
}
