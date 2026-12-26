'use strict';
// Orthographic rendering of the actual textured quads. Each visible face is a
// parallelogram, so its two edge vectors give both depth and UV at each pixel.
function renderModel(canvas, quads, angle, elevation, pixels, icon = false, previous = false, frame = null) {
  const clamp = (x, a, b) => Math.max(a, Math.min(b, x));
  const w = canvas.width, h = canvas.height, ctx = canvas.getContext('2d');
  const img = ctx.createImageData(w,h), data = img.data, depth = new Float32Array(w*h).fill(-Infinity);
  const c = Math.cos(angle), s = Math.sin(angle), a = Math.cos(elevation), b = Math.sin(elevation);
  function point(x,y,z) {
    const d = z*c-x*s;
    return [x*c+z*s, d*b-y*a, d*a+y*b];
  }
  let x0=Infinity, x1=-Infinity, y0=Infinity, y1=-Infinity;
  const faces = [];
  for (const [q,light,now,old] of quads) {
    const [x,y,z] = point(q[0],q[1],q[2]);
    const [u,v,r] = point(q[3]-q[0],q[4]-q[1],q[5]-q[2]);
    const [i,j,k] = point(q[6]-q[0],q[7]-q[1],q[8]-q[2]);
    const area = u*j-i*v;
    if (area < .000001) continue;
    const minX=x+Math.min(0,u)+Math.min(0,i), maxX=x+Math.max(0,u)+Math.max(0,i);
    const minY=y+Math.min(0,v)+Math.min(0,j), maxY=y+Math.max(0,v)+Math.max(0,j);
    x0=Math.min(x0,minX); x1=Math.max(x1,maxX); y0=Math.min(y0,minY); y1=Math.max(y1,maxY);
    const nx=v*k-r*j, ny=r*i-u*k;
    const sun = (-nx*.42-ny*.81+area*.43)/Math.hypot(nx,ny,area);
    const shade = icon ? 1 : Math.max(.54+.52*Math.max(0,sun), light ? 1.06 : 0);
    faces.push({ x,y,z,u,v,r,i,j,k,area,minX,maxX,minY,maxY,shade, sample: previous && old || now });
  }
  // A fixed camera keeps paired models at the same scale while they swing.
  if(frame){
    const [x,y]=point(...frame.center), r=frame.span/2;
    x0=x-r; x1=x+r; y0=y-r; y1=y+r;
  }
  const scale = Math.min(w/(x1-x0),h/(y1-y0)) * (icon ? .74 : .88);
  const dx = (w-(x1+x0)*scale)/2, dy = (h-(y1+y0)*scale)/2;
  for (const {x,y,z,u,v,r,i,j,k,area,minX,maxX,minY,maxY,shade,sample} of faces) {
    const [id,l,t,right,bottom] = sample, tex = pixels(id);
    const startX=Math.max(0,Math.floor(minX*scale+dx)), endX=Math.min(w,Math.ceil(maxX*scale+dx));
    const startY=Math.max(0,Math.floor(minY*scale+dy)), endY=Math.min(h,Math.ceil(maxY*scale+dy));
    for(let py=startY;py<endY;py++) {
      const yy = ((py+.5-dy)/scale-y)/area;
      for(let px=startX;px<endX;px++) {
        const xx = ((px+.5-dx)/scale-x)/area;
        const f=xx*j-yy*i, g=yy*u-xx*v;
        if(f<0 || g<0 || f>1 || g>1) continue;
        const d=z+r*f+k*g, idx=py*w+px;
        if(d<depth[idx]-.0001) continue;
        const colour=tex[clamp(Math.floor(t+(bottom-t)*g),0,15)*16+clamp(Math.floor(l+(right-l)*f),0,15)];
        if(!colour) continue;
        depth[idx]=d;
        data[idx*4]=colour[0]*shade;
        data[idx*4+1]=colour[1]*shade;
        data[idx*4+2]=colour[2]*shade;
        data[idx*4+3]=255;
      }
    }
  }
  // Contact shadows at the lips of shelves, upholstery seams and joints.
  const step=Math.max(2,Math.round(h/64));
  for(let n=0;n<depth.length;n++) {
    if(depth[n]===-Infinity) continue;
    let occlusion = 0;
    for(const delta of [-step*w, -step, step, step*w]) {
      const diff = (depth[n+delta]-depth[n])*scale/step;
      if(diff>1.3 && diff<18) occlusion+=.105;
    }
    if (occlusion) for(let k=0;k<3;k++) data[n*4+k]*=1-occlusion;
  }
  ctx.putImageData(img,0,0);
}
