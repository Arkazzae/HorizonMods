import {stationFor} from './recipes.mjs';
import {book,groups,names,heat,variants,ingredients,createInventory,batchSize} from './crafting.mjs';
import {catalog} from './catalog.mjs';
import {assets} from './geometry.js';

const $=s=>document.querySelector(s);
const image=id=>{
  const img=new Image();
  img.src=assets.images[id];
  img.alt='';
  return img;
};
const normalize=s=>s.toLowerCase().replaceAll('ł','l').normalize('NFD').replace(/\p{M}/gu,'');
const find=(id,vanilla)=>book.find(r=>r.id===id&&(!vanilla||r.group==='vanilla'))??book.find(r=>r.id===id);
const perPage=20;

export function crafting(taste,showStation){
  const dialog=$('#craft'),search=$('#findRecipe'),label=$('#label'),inv=createInventory();
  let current,group,page,pending;
  const tabs=new Map(),history=[];
  $('#bookIcon').src=assets.images.gingerbread_cookie;
  const say=message=>$('#feedback').textContent=message;
  function cancel(){
    clearTimeout(pending);
    pending=null;
    dialog.classList.remove('heating');
    label.hidden=true;
  }
  dialog.onclose=cancel;
  dialog.querySelectorAll('.dismiss').forEach(b=>b.onclick=()=>dialog.close());
  dialog.onclick=e=>{
    if(e.target!==dialog)return;
    const r=dialog.getBoundingClientRect();
    if(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom)dialog.close();
  };
  function slot(id,count,action,hint){
    const c=document.createElement(action?'button':'div');
    c.className='slot';
    if(!id)return c;
    c.dataset.item=id;
    c.append(image(id));
    if(count!==1){
      const n=document.createElement('span');
      n.textContent=count;
      c.append(n);
    }
    const title=names[id]+(hint?' · '+hint:'');
    c.setAttribute('aria-label',title+(count!==1?' × '+count:''));
    const tip=(x,y)=>{
      label.textContent=title;
      label.hidden=false;
      label.style.left=Math.max(6,Math.min(x+10,innerWidth-label.offsetWidth-12))+'px';
      label.style.top=Math.max(4,y-label.offsetHeight-10)+'px';
    };
    c.onpointermove=e=>{if(e.pointerType==='mouse')tip(e.clientX,e.clientY)};
    c.onfocus=()=>{if(c.matches(':focus-visible')){const rect=c.getBoundingClientRect();tip(rect.left,rect.top)}};
    c.onpointerleave=c.onblur=()=>label.hidden=true;
    if(action)c.onclick=()=>{label.hidden=true;action()};
    return c;
  }
  function matches(){
    const term=normalize(search.value.trim());
    if(!term)return book.filter(r=>r.group===group);
    return book.filter(r=>normalize([r.id,names[r.id],names[r.station],...ingredients(r).map(i=>names[i])].join(' ')).includes(term));
  }
  function list(){
    const recipes=matches(),pages=Math.max(1,Math.ceil(recipes.length/perPage));
    for(const [key,btn] of tabs)btn.setAttribute('aria-pressed',!search.value.trim()&&group===key);
    const entries=recipes.slice(page*perPage,(page+1)*perPage);
    $('#entries').replaceChildren(...entries.map(r=>{
      const c=slot(r.id,r.count??1,()=>choose(r),names[r.station]);
      c.setAttribute('aria-pressed',r===current);
      return c;
    }));
    $('#pages').hidden=pages===1;
    $('#prev').disabled=!page;
    $('#next').disabled=page>=pages-1;
    $('#pages span').textContent=(page+1)+' / '+pages;
  }
  function follow(r){
    history.push(current);
    jump(r);
  }
  $('#backRecipe').onclick=()=>jump(history.pop());
  function jump(r){
    group=r.group;
    search.value='';
    page=Math.floor(matches().indexOf(r)/perPage);
    choose(r);
  }
  for(const [key,name] of Object.entries(groups)){
    const btn=document.createElement('button');
    btn.textContent=name;
    btn.onclick=()=>{history.length=0;jump(book.find(r=>r.group===key))};
    $('#bookTabs').append(btn);
    tabs.set(key,btn);
  }
  search.oninput=()=>{page=0;list()};
  search.onkeydown=e=>{
    if(e.key==='Enter'&&matches().length)choose(matches()[page*perPage]);
  };
  $('#prev').onclick=()=>{page--;list()};
  $('#next').onclick=()=>{page++;list()};

  function choose(r){
    cancel();
    current=r;
    inv.select(r);
    list();
    const world=r.group==='world';
    $('#backRecipe').hidden=!history.length;
    $('#dishName').textContent=(r.count>1?r.count+' × ':'')+names[r.id];
    const amounts=$('#amounts');
    amounts.replaceChildren();
    const counts=new Map();
    for(const slot of r.slots){
      if(slot)counts.set(slot,(counts.get(slot)??0)+1);
    }
    for(const [slot,n] of counts){
      if(amounts.childNodes.length)amounts.append(' · ');
      if(n>1)amounts.append(n+' × ');
      for(const [i,id] of variants(slot).entries()){
        if(i)amounts.append(' lub ');
        const recipe=find(id);
        if(recipe){
          const link=document.createElement('button');
          link.textContent=names[id];
          link.onclick=()=>follow(recipe);
          amounts.append(link);
        }else amounts.append(names[id]);
      }
    }
    $('#description').textContent=world?(r.method==='future'?'Mod rybny':'Pozyskiwanie w świecie'):r.source;
    $('#benchIcon').src=assets.images[r.station??r.id];
    $('#benchName').textContent=names[r.station]??(r.method==='future'?'Planowane':'Pozyskiwanie');
    $('#stationPlan').hidden=world||r.station==='crafting_table';
    $('#stationPlan').onclick=()=>follow(find(r.station));
    const showModel={table:'pierogi',stove:'borscht',hotplate:'syrup_pancakes',oven:'gingerbread_cookie'}[r.id];
    const outdoor=stationFor(r.id)?.outdoor;
    const station=showModel??(r.group==='kitchen'||outdoor?r.id:null);
    $('#preview').hidden=!station&&!catalog.some(i=>i.id===r.id);
    $('#preview').textContent=outdoor?'Zobacz zbiór →':station?'Zobacz w kuchni →':'Zobacz animację →';
    $('#preview').onclick=()=>{dialog.close();if(station)showStation(station);else taste(r.id)};
    $('#assembly').hidden=world;
    $('#gather').hidden=!world;
    if(world){
      $('#gather img').src=assets.images[r.id];
      $('#gather h3').textContent=names[r.id];
      $('#gather p').textContent=r.source;
    }
    render();
  }

  function use(id){
    if(pending)return;
    if(inv.put(id)){render();return;}
    const link=find(id);
    if(link&&link!==current)follow(link);
    else say(names[id]+(ingredients(current).includes(id)?' · Składnik już ułożony.':' · Poza tym przepisem.'));
  }
  function render(){
    label.hidden=true;
    const {id,group,slots,station,count,method}=current;
    const hot=heat(station),needed=ingredients(current);
    const ready=inv.ready();
    const canMake=ready&&!pending;
    const stock=inv.stock;
    const bag=[...new Set([...needed,...(hot?['coal']:[]),...book.filter(r=>r.group===(group==='world'?'kitchen':group)).flatMap(ingredients)])].filter(key=>!inv.recent.includes(key));
    $('#bag').replaceChildren(...Array.from({length:27},(_,i)=>{
      const key=bag[i];
      if(!key)return slot();
      const c=slot(key,stock[key],()=>use(key),find(key)?'Pokaż przepis lub dodaj':'Dodaj do przepisu');
      if(!stock[key])c.classList.add('ghost');
      return c;
    }));
    $('#lastMade').replaceChildren(...Array.from({length:9},(_,i)=>{
      const key=inv.recent[i];
      return key?slot(key,stock[key],()=>use(key),'W zapasach'):slot();
    }));
    if(group==='world'){say('Wybierz przepis w książce, żeby wrócić do wytwarzania.');return;}
    $('#pattern').replaceChildren(...slots.map((s,i)=>{
      if(!s)return slot();
      const key=inv.grid[i]??variants(s)[0];
      const c=slot(key,1,()=>{
        if(pending)return;
        if(inv.grid[i])inv.remove(i);
        else variants(s).some(inv.put);
        render();
      },inv.grid[i]?'Wyjmij':'Dodaj');
      c.oncontextmenu=e=>{
        e.preventDefault();
        if(find(key))follow(find(key));
      };
      if(!inv.grid[i])c.classList.add('ghost');
      return c;
    }));
    const result=slot(id,count,make,ready?'Odbierz':'Ułóż składniki');
    result.disabled=!canMake;
    $('#product').replaceChildren(result);
    const action={oven:'Upiecz',stove:'Ugotuj',hotplate:'Usmaż',furnace:group==='gear'?'Wypal':'Upiecz'};
    $('#make').textContent=pending?'Trwa…':action[station]??'Wytwórz';
    $('#make').disabled=!canMake;
    $('#fuel').replaceChildren();
    if(hot)$('#fuel').append(image('coal'),(inv.fire||Math.min(1,stock.coal)*batchSize)+'/'+batchSize);
    const alt=slots.findIndex(Array.isArray);
    $('#swap').hidden=alt<0;
    if(alt>=0){
      const other=slots[alt].find(x=>x!==(inv.grid[alt]??slots[alt][0]));
      $('#swap').replaceChildren(image(other),'Zamień');
      $('#swap').title=names[other];
      $('#swap').onclick=()=>{
        if(!stock[other]){say('Brak składnika · '+names[other]);return;}
        inv.remove(alt);inv.put(other);render();
      };
    }
    for(const key of ['#clearGrid','#fillGrid','#swap'])$(key).disabled=!!pending;
    const missing=slots.find((s,i)=>s&&!inv.grid[i]&&variants(s).every(key=>!stock[key]));
    say(missing?'Brakuje składnika · '+variants(missing).map(key=>names[key]).join(' lub '):
      !ready&&hot&&!stock.coal&&!inv.fire?'Brakuje węgla. Odnów zapasy.':
      !ready?'Klikaj składniki w ekwipunku lub wybierz „Ułóż”.':
      method==='shapeless'?'Dowolny układ  ·  Kliknij wynik, żeby go odebrać.':
      hot?'Jeden węgiel wystarcza na osiem porcji.':'Zachowaj układ składników z siatki.');
  }

  function make(){
    if(pending||!inv.ready())return;
    function finish(){
      cancel();
      if(!dialog.open||!inv.craft())return;
      render();
      const returned=current.returns.map(key=>names[key]);
      const refund=Array.from(new Set(returned),name=>returned.filter(n=>n===name).length+' × '+name);
      say('Gotowe! '+current.count+' × '+names[current.id]+(refund.length?'  ·  Zwrot '+refund.join(', '):''));
    }
    $('#feedback').scrollIntoView({block:'nearest'});
    if(!heat(current.station)||matchMedia('(prefers-reduced-motion: reduce)').matches){finish();return;}
    dialog.classList.add('heating');
    pending=setTimeout(finish,1100);
    render();
    say('Trwa przygotowanie…');
  }
  $('#make').onclick=make;
  $('#fillGrid').onclick=()=>{inv.fill();render()};
  $('#clearGrid').onclick=()=>{inv.clear();render()};
  $('#restock').onclick=()=>{cancel();inv.reset();render();say('Przywrócono początkowe zapasy.')};
  return (id,vanilla=false)=>{
    history.length=0;
    jump(find(id,vanilla));
    dialog.showModal();
    dialog.scrollTop=0;
    $('#bookTabs button[aria-pressed=true]').focus({preventScroll:true});
  };
}
