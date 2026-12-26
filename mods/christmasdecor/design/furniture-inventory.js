// One player inventory shared by all the storage blocks on the offline board.
const storageBoard=(()=>{
  const dialog=document.getElementById('inventory');
  const label=dialog.querySelector('h2'), info=dialog.querySelector('.hint');
  const container=dialog.querySelector('.container-slots'), pack=dialog.querySelector('.pack-slots');
  const key='christmasdecor.furniture.inventory.v1';
  const empty=n=>Array(n).fill(null);
  const stack=(item,count=1)=>({item,count});
  const capacity=item=>item===0||item===2?64:1;
  const initial={
    player:[...empty(27),stack(0,12),stack(1),stack(2,8),stack(3),stack(4),stack(5),stack(6),null,null],
    spruce_trunk:empty(27),
    stocking_fir:[stack(0)],
    stocking_diamond:[null],
    stocking_snowflake:[null],
  };
  function load(){
    try{
      const data=JSON.parse(localStorage.getItem(key));
      if(data && Object.keys(initial).every(id=>{
        const slots=data[id];
        return Array.isArray(slots)&&slots.length===initial[id].length&&slots.every(s=>s===null||
          (Number.isInteger(s.item)&&loot[s.item]&&Number.isInteger(s.count)&&s.count>0&&s.count<=capacity(s.item)));
      }))return data;
    }catch{} // Local files may lack persistent storage.
    return initial;
  }
  const bags=load();
  let active, selected, notify;
  const hint='Wybierz przedmiot, potem miejsce. Shift + klik przenosi od razu. PPM dzieli stos.';
  function draw(){
    for(const [grid,slots] of [[container,active],[pack,bags.player]]){
      slots.forEach((s,i)=>{
        const btn=grid.children[i];
        const picked=selected?.slots===slots&&selected.i===i;
        btn.classList.toggle('picked',picked);
        btn.replaceChildren();
        btn.draggable=!!s;
        btn.title=s?loot[s.item].name+(s.count>1?' × '+s.count:''):'Pusty slot';
        btn.setAttribute('aria-label',(i+1)+'. '+btn.title);
        if(!s)return;
        const icon=new Image();
        icon.alt='';
        icon.src='data:image/png;base64,'+loot[s.item].png;
        btn.append(icon);
        if(s.count>1){
          const count=document.createElement('span');
          count.textContent=s.count;
          btn.append(count);
        }
      });
    }
    info.textContent=selected?'Przenieś '+loot[selected.slots[selected.i].item].name+' × '+selected.count+' · Wybierz slot':hint;
  }
  function save(){
    selected=null;
    try{localStorage.setItem(key,JSON.stringify(bags))}catch{}
    notify();
    draw();
  }
  // Selection reserves a quantity in its source slot. Closing never loses an item.
  function move(slots,i,amount){
    const src=selected.slots, from=src[selected.i], to=slots[i];
    if(to && to.item!==from.item){
      if(amount!==from.count)return;
      [src[selected.i],slots[i]]=[to,from];
    }else{
      const n=Math.min(amount,capacity(from.item)-(to?.count||0));
      if(!n)return;
      slots[i]=stack(from.item,(to?.count||0)+n);
      from.count-=n;
      if(!from.count)src[selected.i]=null;
    }
    save();
  }
  function choose(slots,i,half=false,quick=false){
    const s=slots[i];
    if(quick && s){
      const other=slots===active?bags.player:active;
      let j=other.findIndex(t=>t?.item===s.item&&t.count<capacity(s.item));
      if(j<0)j=other.indexOf(null);
      if(j>=0){
        selected={slots,i,count:s.count};
        move(other,j,s.count);
      }else info.textContent='Brak miejsca w drugim ekwipunku.';
      return;
    }
    if(!selected){
      if(s)selected={slots,i,count:half?Math.ceil(s.count/2):s.count};
    }else if(slots===selected.slots&&selected.i===i)selected=null;
    else return move(slots,i,half?1:selected.count);
    draw();
  }
  function build(grid,slots){
    grid.replaceChildren();
    slots.forEach((_,i)=>{
      const btn=document.createElement('button');
      btn.onclick=e=>choose(slots,i,false,e.shiftKey);
      btn.oncontextmenu=e=>{e.preventDefault();choose(slots,i,true)};
      btn.ondragstart=e=>{
        selected={slots,i,count:slots[i].count};
        e.dataTransfer.setData('text/plain',btn.title);
      };
      btn.ondragover=e=>{if(selected)e.preventDefault()};
      btn.ondrop=e=>{e.preventDefault();if(selected)choose(slots,i)};
      btn.ondragend=()=>{selected=null;draw()};
      grid.append(btn);
    });
  }
  build(pack,bags.player);
  dialog.querySelector('.close').onclick=()=>dialog.close();
  dialog.onclick=e=>{if(e.target===dialog)dialog.close()};
  function show(id,title,onChange,onClose){
    active=bags[id];
    notify=onChange;
    selected=null;
    label.textContent=title;
    container.classList.toggle('single',active.length===1);
    build(container,active);
    draw();
    dialog.onclose=onClose;
    dialog.showModal();
  }
  return {show,slots:id=>bags[id]};
})();
