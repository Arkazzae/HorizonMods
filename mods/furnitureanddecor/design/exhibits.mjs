// Where a piece shows the things that players put on it. A place is a point of its block in
// sixteenths and the size of the thing there. The mod and the preview both read this list.
const across=(xs,ys,f)=>ys.flatMap(y=>xs.map(x=>f(x,y)));
const shelves=xs=>across(xs,[0,7],(x,y)=>[[x,y,4.6],.5]);

/** `pose` says how a thing is held:
 * stands: on its base, hangs: by its upper edge, lies: from left to right, faces: by its middle, grows: as a plant. */
export const exhibits=[
  {id:'china_cabinet',state:{segment:'upper'},pose:'stands',places:shelves([5.5,12.5])},
  {id:'china_cabinet',state:{segment:'upper_right'},pose:'stands',places:shelves([3.5,10.5])},
  {id:'coat_rack',pose:'hangs',places:[[[4.5,10,3.2],.56],[[11.5,10,3.2],.56]],
    also:{pose:'stands',places:[[[4.5,13,4.5],.5],[[11.5,13,4.5],.5]]}},
  {id:'weapon_rack',pose:'lies',places:[[[8,14,3.5],.68],[[8,9,3.5],.68],[[8,4,3.5],.68]]},
  {id:'display_stand',pose:'lies',places:[[[8,11,8.5],.85]]},
  {id:'trophy_board',pose:'faces',places:[[[8,9.4,3.2],.6]]},
  {id:'flower_box',state:{mount:'floor'},pose:'grows',places:[3.4,8,12.6].map(x=>[[x,4,8],.7])},
  {id:'flower_box',state:{mount:'wall'},pose:'grows',places:[3.4,8,12.6].map(x=>[[x,14,3],.7])},
];
/** Every place of a piece in one list, each with its own pose. */
export const placesOf=({pose,places,also})=>[...places.map(p=>[pose,...p]),...(also?.places??[]).map(p=>[also.pose,...p])];
/** The storage in one block of a piece. The lower half of the cabinet is a chest. */
export const slotsOf=id=>id==='china_cabinet'?27:Math.max(...exhibits.filter(e=>e.id===id).map(e=>placesOf(e).length));

/** What can be aimed at, where the things reach further than the piece itself. */
export const outlines={
  coat_rack:[0,1,0,16,16,9],weapon_rack:[1,0,0,15,16,4],trophy_board:[1,1,0,15,15,4],display_stand:[1,0,3,15,13,13],mistletoe:[2,2,2,14,16,14],
};
