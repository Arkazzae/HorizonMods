function mountStringLights({cube,shapes,textures}) {
  const {ideas,village,part,metal}=strandDesigns(shapes);
  function draw(canvas,count,pick,on) {
    const faces=[], palette={}, emissive=new Set();
    function add(box,x,y,tint=0xffffff,scale=1,slope=0) {
      const {from,to,texture,glow} = box;
      const colour = box.colour ?? (box.tint ? tint : 0xffffff);
      const brightness = glow ? (on?1:.4) : 1;
      const key = [texture,colour,brightness,glow].join('/');
      if(glow) emissive.add(key);
      palette[key] ??= textures[texture].map(sample=>(texture==='strung_satin'?[255,255,255]:sample).map((c,k)=>c*(colour>>(16-8*k)&255)*brightness/255));
      const lengths = to.map((v,k)=>v-from[k]);
      for(const face of cube) {
        const q=face.map((v,i)=>from[i%3]+v*lengths[i%3]);
        const w=Math.hypot(q[3]-q[0],q[4]-q[1],q[5]-q[2])/2;
        const h=Math.hypot(q[6]-q[0],q[7]-q[1],q[8]-q[2])/2;
        for(let j=0;j<9;j+=3) {
          q[j+1]=y+(q[j+1]+q[j]*slope)*scale;
          q[j]=x+q[j]*scale;
          q[j+2]*=scale;
        }
        faces.push([q,glow&&on,[key,8-w,8-h,8+w,8+h]]);
      }
    }
    const sag=x=>10*((x/48)**2-1);
    for(let x=-48;x<48;x+=4) {
      const slope=(sag(x+4)-sag(x))/4;
      add(part(0,-.32,-.32,4,.64,.64,'strung_cable'),x,sag(x),0xffffff,1,slope);
    }
    for(const x of [-48,48]) {
      add(part(-1.5,-2,-2,3,4,2,metal),x,0);
      add(shapes.hook[0],x,0);
    }
    for(let i=0;i<count;i++) {
      const [name,colour,size]=pick(i);
      const x=96*((i+.5)/count-.5);
      for(const box of shapes[name]) add(box,x,sag(x),colour,size);
    }
    renderModel(canvas,faces,.20,.14,id=>palette[id]);
    if(on) {
      // Only the emissive faces contribute to the halo.
      const light=document.createElement('canvas');
      light.width=canvas.width; light.height=canvas.height;
      const black=Array(256).fill([0,0,0]);
      renderModel(light,faces,.20,.14,id=>emissive.has(id)?palette[id]:black);
      const ctx=canvas.getContext('2d');
      ctx.globalCompositeOperation='lighter';
      ctx.globalAlpha=.46;
      ctx.filter='blur(17px)';
      ctx.drawImage(light,0,0);
      ctx.filter='none'; ctx.globalAlpha=1; ctx.globalCompositeOperation='source-over';
    }
  }
  const controls=[], all=document.getElementById('all');
  function refresh() {
    all.textContent=controls.every(b=>b.ariaPressed==='true')?'Zgaś wszystkie':'Zapal wszystkie';
  }
  for(const [group,entries] of [['ideas',ideas],['village',village]]) {
    for(const [name,note,count,pick] of entries) {
      const b=document.createElement('button');
      b.innerHTML='<span>'+name+'<i></i></span><canvas width="960" height="286"></canvas>'+(note?'<small>'+note+'</small>':'');
      b.setAttribute('aria-label',name);
      document.getElementById(group).append(b);
      controls.push(b);
      b.light=on=>{
        b.ariaPressed=String(on);
        b.querySelector('i').textContent=on?'Wł.':'Wył.';
        draw(b.querySelector('canvas'),count,pick,on);
      };
      b.light(true);
      b.onclick=()=>{b.light(b.ariaPressed!=='true');refresh()};
      b.oncontextmenu=e=>{e.preventDefault();b.click()};
    }
  }
  all.onclick=()=>{
    const on=controls.some(b=>b.ariaPressed!=='true');
    controls.forEach(b=>b.light(on));
    refresh();
  };
}
mountStringLights(/*DATA*/);
