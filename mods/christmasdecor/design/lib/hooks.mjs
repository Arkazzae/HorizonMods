// Face of the block that supports the hook. The shape lies just outside that face.
const boxes={
  row:[0,0,6,16,16,10],up:[4,0,4,12,5,12],down:[4,11,4,12,16,12],
  east:[0,4,4,5,12,12],west:[11,4,4,16,12,12],
  south:[4,4,0,12,12,5],north:[4,4,11,12,12,16],
};
export function mounts(block,dirs){
  const values={};
  for(const [name,box] of Object.entries(boxes)){
    for(const dir of dirs){
      const shape=name==='row'&&['east','west'].includes(dir)?[6,0,0,10,16,16]:box;
      values[dir+','+name]=[shape.map(v=>v/16)];
    }
  }
  block.state_properties.mount={type:'enum',values:Object.keys(boxes)};
  block.default_state.mount='row';
  block.shapes={properties:['facing','mount'],values};
}
export const maxSpan=64;
export const messages={
  start:[`Start attached. Choose a second support within ${maxSpan} blocks.`,`Początek zaznaczony. Wybierz drugi punkt do ${maxSpan} bloków.`],
  cancel:['Strand cancelled.','Anulowano rozwieszanie.'],
  blocked:['Leave space for both hooks and the sagging cable.','Zostaw wolne miejsce na zaczepy i zwisający sznur.'],
  length:[`Choose a second point 1–${maxSpan} blocks away.`,`Wybierz drugi punkt w odległości 1–${maxSpan} bloków.`],
  done:['Strand attached. Use either hook to switch the lights.','Sznur zawieszony. Kliknij jeden z zaczepów, aby przełączyć światło.'],
};
