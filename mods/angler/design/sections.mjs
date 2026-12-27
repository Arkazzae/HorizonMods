// Recess fins and taper the edges, keeping the markings of the item on each flank.
export function fishSolid(rows,palette,radius) {
  const faces=[], h=rows.length, w=Math.max(...rows.map(r=>r.length));
  const color=(x,y)=>palette[rows[y]?.[x]];
  for(let y=0;y<h;y++)for(let x=0;x<w;x++){
    const col=color(x,y);
    if(!col)continue;
    let r=1;
    while(r<radius && color(x-r,y)&&color(x+r,y)&&color(x,y-r)&&color(x,y+r))r++;
    const half=r===1?0.48:Math.sqrt((r-1)*radius)*0.82;
    for(const sign of [-1,1])faces.push({
      xyz:[x+0.5-w/2,h/2-y-0.5,sign*half], axis:2,sign,col
    });
  }
  return {faces,dims:[w,h,radius*2]};
}
