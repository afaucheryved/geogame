(() => {
  const byId=id=>document.getElementById(id);
  const canvas=byId('island');
  const viewport=byId('map-window');
  const map=new CarteGeo(canvas);
  const input=byId('command');
  const messages=byId('messages');
  const siteList=byId('sites');
  const pause=byId('toggle-play');
  const restart=byId('restart');
  const send=byId('send');
  const speeds=[...document.querySelectorAll('[data-speed]')];
  const format=new Intl.NumberFormat('fr-FR');
  const resourceNames=['Charbon','Minerai de fer','Poutrelles','Électricité','Blé','Viande'];
  const resourceColors=['#848e8a','#c98e75','#bbb9a5','#e7c877','#d5b875','#a06d57'];
  const types={
    mine:'Puits de charbon',carriere:'Carrière de fer',centrale:'Centrale',acierie:'Aciérie',
    gare:'Gare',port:'Terminal',ponton:'Ponton','grue-rail':'Grue ferroviaire',
    'grue-port':'Grue portuaire',train:'Train',cargo:'Cargo',
    champ:'Champ de blé',elevage:'Élevage',machine:'Batteuse à vapeur',
  };
  const displayName=s=>s.name===s.kind ? types[s.kind] : s.name;
  let state;
  let selected=null;
  let lastRevision;
  let busy=false;
  const siteNodes=new Map();

  function ele(tag,className,text) {
    const node=document.createElement(tag);
    if (className) node.className=className;
    if (text!==undefined) node.textContent=text;
    return node;
  }

  const cells=resourceNames.map((name,i)=>{
    const row=ele('tr');
    const label=ele('th');
    label.scope='row';
    const mark=ele('span','resource-mark');
    mark.style.color=resourceColors[i];
    mark.setAttribute('aria-hidden','true');
    label.append(mark,document.createTextNode(name));
    row.append(label);
    const record={};
    for (const key of ['stock','made','used','exported']) {
      const field=ele('td','','0');
      field.dataset.index=key;
      record[key]=field;
      row.append(field);
    }
    byId('ledger-body').append(row);
    return record;
  });

  function select(selection) {
    selected=selection;
    map.selected=selection;
    map.changed=true;
    if (selection.id) byId("audit").open=true;
    updateInspection();
  }

  function clock(t) {
    const mins=Math.floor(t/60);
    return String(mins).padStart(2,'0')+':'+String(Math.floor(t%60)).padStart(2,'0');
  }

  function updateInspection() {
    const panel=byId('inspection');
    const coord=byId('coord');
    if (!selected || !state) return;
    const site=state.sites.find(s=>s.id===selected.id);
    const [x,y]=selected.pos;
    const coordinate=x+' / '+y;
    coord.textContent='CASE '+coordinate;
    coord.disabled=false;
    for (const [id,entry] of siteNodes) {
      if (id===site?.id) entry.button.setAttribute('aria-current','true');
      else entry.button.removeAttribute('aria-current');
    }
    const selectedStock=site?.kind==='train' ? state.trains.find(t=>t.id===site.id)?.stock : site?.stock;
    const resources=selectedStock?.flatMap((q,i)=>q ? [resourceNames[i]+' '+format.format(q)] : [])??[];
    const path=state.rail[y*state.width+x]==='1' ? 'voie ferrée' :
      ({'~':'eau',g:'plaine',f:'forêt',s:'plage',r:'roche',b:'champ',v:'pâturage'}[state.terrain[y*state.width+x]]??'');
    const title=site ? displayName(site)+' · '+coordinate : 'Case '+coordinate;
    const details=site ? site.status+(resources.length?' · '+resources.join(' · '):'') : path;
    if (panel.dataset.summary===title+'|'+details) return;
    panel.dataset.summary=title+'|'+details;
    panel.replaceChildren(ele('strong','',title),ele('p','',details));
  }

  function updateSites() {
    if (lastRevision!==state.revision) {
      siteList.replaceChildren();
      siteNodes.clear();
      const last=['ponton','grue-port','grue-rail'];
      const ordered=[...state.sites].sort((a,b)=>Number(last.includes(a.kind))-Number(last.includes(b.kind)));
      for (const site of ordered) {
        const li=ele('li');
        const button=ele('button');
        button.type='button';
        const lamp=ele('span','lamp');
        lamp.setAttribute('aria-hidden','true');
        const title=ele('span','site-name',displayName(site));
        const status=ele('span','site-status');
        button.append(lamp,title,status);
        li.append(button);
        siteList.append(li);
        siteNodes.set(site.id,{lamp,status,button});
        button.addEventListener('click',()=>{
          const current=state.sites.find(s=>s.id===site.id);
          if (current) select({id:current.id,pos:[current.x,current.y]});
        });
      }
      lastRevision=state.revision;
    }
    for (const site of state.sites) {
      const node=siteNodes.get(site.id);
      if (!node) continue;
      if (node.status.textContent!==site.status) node.status.textContent=site.status;
      const warn=/^(Attend|attend|voie|chargement en attente|Stock|Réserve|Quai|Grue)/.test(site.status);
      node.lamp.className='lamp '+(!site.enabled||!site.linked?'off':warn?'warn':'on');
    }
  }

  function refresh(data) {
    state=data;
    const resized=canvas.width!==data.width*10||canvas.height!==data.height*10;
    map.update(data);
    if(resized) fit();
    byId('connection').textContent='';
    byId('run-state').textContent=data.playing?'En marche':'En pause';
    byId('run-lamp').className='lamp '+(data.playing?'on':'warn');
    byId('clock').textContent=clock(data.time);
    pause.textContent=data.playing?'Ⅱ Pause':'▶ Reprendre';
    pause.disabled=false;
    restart.disabled=false;
    send.disabled=busy;
    for (const button of speeds) {
      button.disabled=false;
      button.setAttribute('aria-pressed',String(Number(button.dataset.speed)===data.speed));
    }
    const capacityFor=[
      ['mine','centrale','acierie','train'], ['carriere','acierie','train'],
      ['acierie','port','cargo','train'], ['centrale'],
      ['champ','gare','train'],['elevage','gare','train'],
    ];
    const scaleMade=Math.max(1,...data.ledger.made);
    for (const [i,row] of cells.entries()) for (const [key,field] of Object.entries(row)) {
      const current=data.ledger[key][i];
      const denom=key==='stock' ? data.sites.filter(s=>capacityFor[i].includes(s.kind))
        .reduce((n,s)=>n+s.capacity,0) : key==='made' ? scaleMade : data.ledger.made[i];
      const value=format.format(current);
      if (field.textContent!==value) field.textContent=value;
      field.style.setProperty('--gauge',Math.min(1,current/Math.max(1,denom)).toFixed(3));
      if (key==='stock') field.title=value+' / '+format.format(denom)+' unités';
    }
    byId('exported-total').textContent=format.format(data.ledger.exported[2]);
    const ship=data.ships[0];
    const capacity=data.sites.find(s=>s.id===ship?.id)?.capacity;
    const filling=ship?.stock??0;
    byId('ship-fill').textContent=ship?format.format(filling)+' / '+format.format(capacity):'—';
    byId('ship-phase').textContent=({sortie:'En mer · chargé',arrivée:'Cargo suivant · soute vide','à quai':'Amarré au ponton'})[ship?.phase]??'Aucun cargo';
    const meter=byId('ship-meter');
    meter.max=capacity??1;
    meter.value=filling;
    updateSites();
    updateInspection();
  }

  let readCount=0, appliedRead=0;
  async function fetchState() {
    const serial=++readCount;
    const response=await fetch('/api/etat',{cache:'no-store'});
    if (!response.ok) throw new Error('Bilan indisponible');
    const data=await response.json();
    if (serial>appliedRead) {
      appliedRead=serial;
      refresh(data);
    }
  }

  async function sendAction(path, text) {
    const reply=await fetch(path,{method:'POST',headers:{'X-GeoGame':'1','Content-Type':'text/plain; charset=utf-8'},body:text});
    if (!reply.ok) throw new Error('Commande indisponible.');
    return reply.json();
  }

  function announceError() {
    byId('connection').textContent='Connexion au moteur Rust interrompue. Nouvelle tentative en cours…';
    byId('run-state').textContent='Déconnecté';
    byId('run-lamp').className='lamp off';
    if (map.state) { map.state.playing=false; map.changed=true; }
    pause.disabled=restart.disabled=send.disabled=true;
    for (const button of speeds) button.disabled=true;
  }

  async function poll() {
    try { await fetchState(); }
    catch { announceError(); }
    finally { setTimeout(poll,120); }
  }

  async function control(command) {
    try {
      await sendAction('/api/controle',command);
      await fetchState();
    } catch { announceError(); }
  }

  function log(author,text,className='') {
    const entry=ele('div','message '+className);
    entry.append(ele('span','speaker',author),ele('p','',text));
    messages.append(entry);
    while (messages.children.length>70) messages.firstElementChild.remove();
    messages.scrollTop=messages.scrollHeight;
  }

  byId('chat-form').addEventListener('submit',async event=>{
    event.preventDefault();
    const text=input.value.trim();
    if (!text || busy) return;
    busy=true;
    send.disabled=true;
    send.textContent="Le MJ réfléchit…";
    input.value='';
    log('JOUEUR',text,'user');
    try {
      const result=await sendAction('/api/mj',text);
      log('MJ',result.message,result.ok?'':'error');
      await fetchState();
    } catch {
      log('MJ','Le moteur ne répond pas. La commande peut être réessayée.','error');
      input.value=text;
    } finally { busy=false; send.textContent="Envoyer ↵"; send.disabled=!state; input.focus({preventScroll:true}); }
  });

  for (const button of document.querySelectorAll('[data-command]')) {
    button.addEventListener('click',()=>{
      input.value=button.dataset.command;
      input.focus({preventScroll:true});
    });
  }
  byId('coord').addEventListener('click',()=>{
    if (!selected) return;
    const space=input.value && !input.value.endsWith(' ') ? ' ' : '';
    input.value+=space+selected.pos.join(' ');
    input.focus({preventScroll:true});
  });
  pause.addEventListener('click',()=>state&&control(state.playing?'pause':'play'));
  restart.addEventListener('click',()=>control('restart'));
  for (const button of speeds) button.addEventListener('click',()=>control('speed '+button.dataset.speed));
  canvas.addEventListener('click',event=>{ if (!suppressClick) select(map.pick(event)); });
  byId('labels').addEventListener('click',event=>{
    map.labels=!map.labels;
    map.changed=true;
    event.currentTarget.setAttribute('aria-pressed',String(map.labels));
  });

  let scale=0,targetScale=0,offsetX=0,offsetY=0,pivot=null,lastFrame=0;
  let drag=null,suppressClick=false;
  const zoomLabel=byId('zoom-label');

  function transform() {
    canvas.style.transform='translate('+offsetX.toFixed(2)+'px,'+offsetY.toFixed(2)+'px) scale('+scale.toFixed(4)+')';
    zoomLabel.textContent=Math.round(scale*100)+'%';
    byId('zoom-out').disabled=targetScale<=.46;
    byId('zoom-in').disabled=targetScale>=5.99;
  }
  function fit() {
    const frame=viewport.getBoundingClientRect();
    scale=targetScale=Math.max(.48,Math.min(frame.width/canvas.width,frame.height/canvas.height)*.98);
    offsetX=(frame.width-canvas.width*scale)*.5;
    offsetY=(frame.height-canvas.height*scale)*.5;
    pivot=null;
    transform();
  }
  function requestZoom(multiplier,event) {
    const frame=viewport.getBoundingClientRect();
    const x=(event?.clientX??frame.left+frame.width*.5)-frame.left;
    const y=(event?.clientY??frame.top+frame.height*.5)-frame.top;
    pivot={x,y,wx:(x-offsetX)/scale,wy:(y-offsetY)/scale};
    targetScale=Math.max(.45,Math.min(6,targetScale*multiplier));
  }
  function cameraStep(time) {
    const interval=Math.min(45,time-lastFrame);
    lastFrame=time;
    if (!pivot || scale===targetScale) return;
    const mix=1-Math.exp(-interval/60);
    scale+= (targetScale-scale)*mix;
    if (Math.abs(scale-targetScale)<.0008) scale=targetScale;
    offsetX=pivot.x-pivot.wx*scale;
    offsetY=pivot.y-pivot.wy*scale;
    transform();
  }
  fit();
  window.addEventListener('resize',fit);
  byId('zoom-out').addEventListener('click',()=>requestZoom(1/1.26));
  byId('zoom-in').addEventListener('click',()=>requestZoom(1.26));
  viewport.addEventListener('wheel',event=>{
    if (event.ctrlKey) return;
    event.preventDefault();
    const unit=event.deltaMode===1?17:event.deltaMode===2?130:1;
    const delta=Math.max(-120,Math.min(120,event.deltaY*unit));
    requestZoom(Math.exp(-delta*.0018),event);
  },{passive:false});

  viewport.addEventListener('pointerdown',event=>{
    if (event.button!==0) return;
    drag={id:event.pointerId,x:event.clientX,y:event.clientY,originX:offsetX,originY:offsetY,moved:false};
    suppressClick=false;
  });
  viewport.addEventListener('pointermove',event=>{
    if (!drag || drag.id!==event.pointerId) return;
    const dx=event.clientX-drag.x,dy=event.clientY-drag.y;
    if (!drag.moved && Math.abs(dx)+Math.abs(dy)<5) return;
    if (!drag.moved) viewport.setPointerCapture(event.pointerId);
    drag.moved=true;
    pivot=null;
    targetScale=scale;
    offsetX=drag.originX+dx;
    offsetY=drag.originY+dy;
    canvas.classList.add('grabbing');
    transform();
  });
  function stopDrag() {
    suppressClick=Boolean(drag?.moved);
    drag=null;
    canvas.classList.remove('grabbing');
  }
  viewport.addEventListener('pointerup',stopDrag);
  viewport.addEventListener('pointercancel',stopDrag);
  window.addEventListener('pointerup',()=>{ if (drag) stopDrag(); });
  viewport.addEventListener('keydown',event=>{
    const deltas={ArrowLeft:[27,0],ArrowRight:[-27,0],ArrowUp:[0,27],ArrowDown:[0,-27]};
    if (!deltas[event.key]) return;
    event.preventDefault();
    const [dx,dy]=deltas[event.key];
    pivot=null;
    targetScale=scale;
    offsetX+=dx;
    offsetY+=dy;
    transform();
  });

  function animate(time) {
    cameraStep(time);
    map.draw(time);
    requestAnimationFrame(animate);
  }
  requestAnimationFrame(animate);
  poll();
})();
