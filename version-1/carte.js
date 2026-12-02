(() => {
  const TILE = 10;
  const sketches = '/esquisses/desserte/';
  const pictures = {
    mine: sketches + 'chevalement-mine_1x.png',
    pelle: sketches + 'pelle-vapeur_1x.png',
    pelleCycle: '/version-1/assets/animations/pelle-cycle_1x.png',
    mineAnime: '/version-1/assets/animations/chevalement-anime_1x.png',
    carriere: '/version-1/assets/carriere_1x.png',
    centrale: sketches + 'centrale-charbon-etendue_1x.png',
    acierie: sketches + 'acierie-etendue_1x.png',
    gare: sketches + 'gare-saline_1x.png',
    ponton: sketches + 'ponton-module_1x.png',
    'grue-rail': sketches + 'grue-train_1x.png',
    'grue-port': sketches + 'grue-port-haute_1x.png',
    train: sketches + 'loco-saline_1x.png',
    couvert: sketches + 'wagon-ferme-saline_1x.png',
    ouvert: sketches + 'wagon-charbon-saline_1x.png',
    cargo: '/esquisses/grands-formats/cargo-dessus_1x.png',
    silo: sketches + 'silo-cereales_1x.png',
    charbon: sketches + 'cargaison-charbon_1x.png',
    fer: sketches + 'cargaison-minerai_1x.png',
    poutrelles: sketches + 'cargaison-poutres_1x.png',
    caisses: sketches + 'cargaison-caisses_1x.png',
    champ: '/esquisses/agriculture/champ-ble_1x.png',
    elevage: '/esquisses/agriculture/elevage-cloture_1x.png',
    machine: '/esquisses/agriculture/batteuse-vapeur_1x.png',
    canon: '/esquisses/agriculture/canon-ferroviaire_1x.png',
    corvette: '/esquisses/agriculture/corvette-ennemie_1x.png',
    cuirasse: '/esquisses/agriculture/cuirasse-patrouille_1x.png',
  };
  for (let frame = 1; frame <= 12; frame++) {
    pictures['vapeur-' + frame] = sketches + 'vapeur-' + String(frame).padStart(2, '0') + '_1x.png';
  }

  const captions = {
    mine: 'PUITS DE CHARBON', carriere: 'CARRIÈRE DE FER', centrale: 'CENTRALE',
    acierie: 'ACIÉRIE', gare: 'GARE', port: 'TERMINAL',
    champ: 'CHAMP DE BLÉ', elevage: 'ÉLEVAGE', machine: 'BATTEUSE À VAPEUR',
  };

  function noise(x, y, seed = 0) {
    let n = Math.imul(x + 191, 1103515245) ^ Math.imul(y + 317, 1234567) ^ Math.imul(seed + 47, 134775813);
    n = Math.imul(n ^ (n >>> 16), 0x45d9f3b);
    return ((n ^ (n >>> 15)) >>> 0) / 4294967296;
  }

  function rect(ctx, x, y, width, height, color) {
    ctx.fillStyle = color;
    ctx.fillRect(Math.round(x), Math.round(y), width, height);
  }

  function line(ctx, x0, y0, x1, y1, color, dash = 0) {
    x0 = Math.round(x0);
    y0 = Math.round(y0);
    x1 = Math.round(x1);
    y1 = Math.round(y1);
    const dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0);
    const sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1;
    let err = dx + dy, step = 0;
    ctx.fillStyle = color;
    for (;;) {
      if (!dash || step % (dash + 3) < dash) ctx.fillRect(x0, y0, 1, 1);
      if (x0 === x1 && y0 === y1) break;
      const twice = 2 * err;
      if (twice >= dy) { err += dy; x0 += sx; }
      if (twice <= dx) { err += dx; y0 += sy; }
      step++;
    }
  }

  function tileValue(state, x, y) {
    if (x < 0 || y < 0 || x >= state.width || y >= state.height) return '~';
    return state.terrain[y * state.width + x];
  }

  function ground(ctx, state) {
    const palettes = {
      g: ['#647a69','#6b826c','#687e6a','#617969'],
      f: ['#536b5e','#576d5d','#597260','#50685d'],
      r: ['#777e71','#7d8272','#747e74','#767d70'],
      s: ['#a59577','#a89a7b','#9c9074','#a39277'],
    };
    for (let y = 0; y < state.height; y++) {
      for (let x = 0; x < state.width; x++) {
        const value = tileValue(state, x, y);
        const px = x * TILE, py = y * TILE;
        const roll = noise(x, y);
        if (value === '~') {
          const close = [[1,0],[-1,0],[0,1],[0,-1]].some(([dx,dy]) => tileValue(state,x+dx,y+dy)!=='~');
          const shoal = close || [[2,0],[-2,0],[0,2],[0,-2],[1,1],[1,-1],[-1,1],[-1,-1]]
            .some(([dx,dy]) => tileValue(state,x+dx,y+dy)!=='~');
          const water = close ? ['#315a5d','#335e61','#2c565b'] : shoal
            ? ['#244952','#274e54','#254b54'] : ['#173941','#193c44','#1a3b43'];
          rect(ctx,px,py,TILE,TILE,water[Math.floor(roll*3)]);
          if (roll > .57) {
            const waveX = px + 1 + Math.floor(noise(x,y,5)*4);
            const waveY = py + 1 + Math.floor(noise(x,y,6)*7);
            rect(ctx,waveX,waveY,close ? 5 : 4,1,close ? '#537377' : '#2c535b');
            if (roll > .88) rect(ctx,waveX+1,waveY+2,3,1,close ? '#40666d' : '#254a52');
          }
          continue;
        }
        rect(ctx,px,py,TILE,TILE,palettes[value][Math.floor(roll*4)]);
        const left=tileValue(state,x-1,y)==='~';
        const right=tileValue(state,x+1,y)==='~';
        const top=tileValue(state,x,y-1)==='~';
        const bottom=tileValue(state,x,y+1)==='~';
        if (left) rect(ctx,px,py,2,TILE,'#b3a083');
        if (right) rect(ctx,px+8,py,2,TILE,'#ab9a7e');
        if (top) rect(ctx,px,py,TILE,2,'#b9a98a');
        if (bottom) {
          rect(ctx,px,py+8,TILE,2,'#a3987c');
          rect(ctx,px,py+9,TILE,1,'#c9b797');
        }
        if (value==='r' && roll>.18) {
          const m=1+Math.floor(noise(x,y,3)*4);
          rect(ctx,px+2,py+m+1,6,2,'#626d65');
          rect(ctx,px+3,py+m,4,1,'#a0a28e');
          rect(ctx,px+5,py+m-1,2,1,'#9b9d88');
        } else if (value==='f' && roll>.13) {
          const a=px+2+Math.floor(noise(x,y,2)*5);
          const b=py+2+Math.floor(noise(x,y,1)*4);
          rect(ctx,a,b+4,5,2,'#46594f');
          rect(ctx,a+2,b+1,1,5,'#485c4c');
          rect(ctx,a+1,b+1,3,3,'#3b5a50');
          rect(ctx,a+2,b,1,2,'#83a178');
          rect(ctx,a,b+3,4,1,'#53735d');
        } else if (roll>.52) {
          rect(ctx,px+2,py+4,2,1,value==='s'?'#beb193':'#82917b');
          rect(ctx,px+7,py+7,1,1,value==='s'?'#8f876f':'#526958');
        }
      }
    }
  }

  function rails(ctx,state) {
    function segment(x,y,vertical) {
      if (vertical) {
        rect(ctx,x-4,y,8,TILE+1,'#797563');
        for (let i=0;i<TILE;i+=3) rect(ctx,x-4,y+i,8,1,'#5b4940');
        rect(ctx,x-2,y,1,TILE+1,'#b6b5a2');
        rect(ctx,x+2,y,1,TILE+1,'#c1c0ae');
      } else {
        rect(ctx,x,y-4,TILE+1,8,'#797563');
        for (let i=0;i<TILE;i+=3) rect(ctx,x+i,y-4,1,8,'#5b4940');
        rect(ctx,x,y-2,TILE+1,1,'#c1c0ae');
        rect(ctx,x,y+2,TILE+1,1,'#adad9f');
      }
    }
    const on=(x,y)=>x>=0 && y>=0 && x<state.width && y<state.height && state.rail[y*state.width+x]==='1';
    for (let y=0;y<state.height;y++) for (let x=0;x<state.width;x++) {
      if (!on(x,y)) continue;
      const px=x*TILE+5, py=y*TILE+5;
      const right=on(x+1,y), down=on(x,y+1), left=on(x-1,y), top=on(x,y-1);
      if (right) segment(px,py,false);
      if (down) segment(px,py,true);
      if (!(right||down) && !(left||top)) {
        rect(ctx,px-4,py-4,8,8,'#797563');
        rect(ctx,px-3,py-2,6,1,'#c4b8a2');
        rect(ctx,px-3,py+2,6,1,'#aaac9d');
      }
      if ([right,left,top,down].filter(Boolean).length===1) rect(ctx,px-1,py-1,3,3,'#a95943');
    }
  }

  class Carte {
    constructor(canvas) {
      this.canvas=canvas;
      this.ctx=canvas.getContext('2d',{alpha:false});
      this.ctx.imageSmoothingEnabled=false;
      this.layer=document.createElement('canvas');
      this.images={};
      this.hit=[];
      this.selected=null;
      this.labels=true;
      this.changed=true;
      for (const [name,src] of Object.entries(pictures)) {
        const image=new Image();
        image.addEventListener('load',()=>{ this.changed=true; });
        image.src=src;
        this.images[name]=image;
      }
    }

    update(state) {
      this.before=this.state;
      this.state=state;
      this.received=performance.now();
      this.changed=true;
      if (state.revision!==this.revision) {
        this.revision=state.revision;
        this.canvas.width=state.width*TILE;
        this.canvas.height=state.height*TILE;
        this.ctx.imageSmoothingEnabled=false;
        this.layer.width=state.width*TILE;
        this.layer.height=state.height*TILE;
        const ctx=this.layer.getContext('2d');
        ground(ctx,state);
        rails(ctx,state);
      }
    }

    sprite(name, x, y, width, height) {
      const image=this.images[name];
      if (!image?.naturalWidth) return;
      this.ctx.drawImage(image,Math.round(x),Math.round(y),width??image.naturalWidth,height??image.naturalHeight);
    }

    body(site,name,x,y,width,height) {
      this.sprite(name,x,y,width,height);
      this.hit.push({site,x,y,width,height});
    }

    rolling(name,x,y,heading=[1,0],width,height) {
      const image=this.images[name];
      if (!image?.naturalWidth) return;
      const w=width??image.naturalWidth,h=height??image.naturalHeight;
      const ctx=this.ctx;
      ctx.save();
      ctx.translate(Math.round(x),Math.round(y));
      if (heading[1]) ctx.rotate(Math.PI*heading[1]/2);
      else if (heading[0]<0) ctx.scale(-1,1);
      this.sprite(name,-Math.floor(w/2),-Math.floor(h/2),w,h);
      ctx.restore();
    }

    fadePosition(item,list,factor) {
      if (!this.before || this.before.revision!==this.state.revision || !this.state.playing) return item;
      const last=list.find(x=>x.id===item.id);
      if (!last || Math.abs(last.x-item.x)+Math.abs(last.y-item.y)>5) return item;
      const blend=(a,b)=>a+(b-a)*factor;
      return {...item,x:blend(last.x,item.x),y:blend(last.y,item.y),wagons:item.wagons?.map(([x,y],i) =>
        [blend(last.wagons[i][0],x),blend(last.wagons[i][1],y)])};
    }

    steam(x,y,time,offset=0,size=18) {
      const frame=1+Math.floor(((time*6+offset)%12+12)%12);
      this.sprite('vapeur-'+frame,x-size*.24,y-size*.78,size,Math.round(size*.86));
    }

    plume(x,y,time,offset=0,dark=false,fade=1) {
      if (fade<=0) return;
      const ctx=this.ctx, span=dark?4.7:6.4, count=dark?10:17;
      for (let i=count-1;i>=0;i--) {
        const phase=(time+i*span/count+offset)%span;
        const age=(phase+span)%span/span;
        const variation=noise(i,Math.floor((time+i*span/count+offset)/span),31);
        const px=x+age*(dark?34:66)+Math.round(Math.sin(i*2.7+age*7)*age*3);
        const py=y-age*(dark?19:27)-variation*age*6;
        ctx.globalAlpha=fade*(1-age)**1.15*(dark?.64:.88);
        if (dark) {
          const diameter=age<.3?2:age<.68?3:4;
          rect(ctx,px,py,diameter,1,'#20272a');
          rect(ctx,px+1,py-1,diameter,1,'#313b3d');
          if (age>.36) rect(ctx,px-1,py+1,diameter+1,1,'#3b4547');
        } else {
          const radius=Math.round(9+age*17);
          const frame=2+((i*3+Math.floor(age*9))%11);
          this.sprite('vapeur-'+frame,px-radius*.30,py-radius*.68,radius,Math.round(radius*.86));
          ctx.globalAlpha=fade*(1-age)**1.17*.68;
          const spread=1+Math.floor(age*3);
          rect(ctx,px,py,spread+1,1,'#e1e9e5');
          rect(ctx,px+(i%3)-1,py-1,spread,1,'#cbdad6');
          if (i%3!==0) rect(ctx,px-1,py+1,spread,1,'#c5d5d0');
        }
      }
      ctx.globalAlpha=1;
    }

    sheave(x,y,r,time) {
      const ctx=this.ctx;
      for (let row=-r;row<=r;row++) for (let col=-r;col<=r;col++) {
        const length=Math.hypot(row,col);
        if (length>=r-.64 && length<=r+.38) {
          rect(ctx,x+col,y+row,1,1,col+row<0?'#99a5a0':'#3e4c4e');
        }
      }
      const angle=Math.floor(time*15)*Math.PI/21;
      for (let i=0;i<6;i++) {
        const a=angle+i*Math.PI/3;
        line(ctx,x,y,x+Math.cos(a)*(r-1),y+Math.sin(a)*(r-1),'#778681');
      }
      rect(ctx,x-1,y,3,1,'#bcc0ac');
      rect(ctx,x,y-1,1,3,'#9bada3');
    }

    excavator(x,y,s,time) {
      const image=this.images.pelleCycle;
      const active=s.enabled&&s.linked;
      const phase=(time+s.id*.23)%5.2/5.2;
      if (!image?.naturalWidth) return this.sprite('pelle',x,y);
      const frame=active?Math.floor(phase*8):0;
      this.ctx.drawImage(image,frame*22,0,22,27,Math.round(x),Math.round(y),22,27);
      if (active) {
        this.plume(x+3,y+12,time,1.3,true,.92);
        if (frame>=4 && frame<=6) {
          const age=phase*8-4;
          for (let i=0;i<5;i++) {
            const fall=(age+i*.29)%1.3;
            rect(this.ctx,x+13+(i%3)-fall*2,y+15+fall*fall*7,1,1,
              i%2?'#a49372':'#716350');
          }
        }
      }
    }

    turnedCrane(site,name,x,y,time) {
      const image=this.images[name];
      if (!image?.naturalWidth) return;
      const port=name==='grue-port', pivot=port?10:7;
      const edge=port?20:9;
      const boomStart=port?10:1;
      const rw=port?22:26, rh=port?27:22;
      const ctx=this.ctx;
      if (port) {
        ctx.drawImage(image,0,edge,rw,rh-edge,x,y+edge,rw,rh-edge);
        ctx.drawImage(image,0,15,10,5,x,y+15,10,5);
      } else {
        ctx.drawImage(image,0,edge,15,rh-edge,x,y+edge,15,rh-edge);
      }
      const effect=this.state.effects.find(e=>e.at[0]===site.x&&e.at[1]===site.y);
      const raw=site.enabled ? effect
        ? Math.cos(effect.progress*Math.PI*2)
        : Math.cos(time*.35+site.id*.2) : 1;
      const yaw=(Math.round(raw*4)||Math.sign(raw)*.65||.65)/4;
      const width=Math.max(2,Math.round((rw-boomStart)*Math.abs(yaw)));
      const start=Math.round((boomStart-pivot)*Math.abs(yaw));
      ctx.save();
      ctx.translate(x+pivot,y);
      if (yaw<0) ctx.scale(-1,1);
      const height=port?20:9;
      ctx.drawImage(image,boomStart,0,rw-boomStart,height,start,0,width,height);
      ctx.restore();
      const tip=[x+pivot+Math.round(yaw*(port?10:14)),y+(port?4:8)];
      this.hooks.set(site.x+','+site.y,tip);
      if (!effect) {
        line(ctx,...tip,tip[0],tip[1]+(port?14:7),'#747f7c');
        rect(ctx,tip[0]-1,tip[1]+(port?14:7),2,1,'#b3b3a5');
      }
      this.hit.push({site,x:x-5,y,width:rw+7,height:rh});
      if (port&&site.enabled) this.plume(x+2,y+15,time,2.1,true,.83);
    }

    atmosphere(time,width,height) {
      const ctx=this.ctx;
      for (let i=0;i<7;i++) {
        const x=((noise(i,9,13)*(width+230)+time*(1.9+i*.12))%(width+230))-120;
        const y=(noise(i,11,13)*height+Math.sin(time*.06+i)*14);
        ctx.globalAlpha=.023;
        for (const [left,top,w,h] of [[-36,-8,89,17],[-24,-14,70,25],[-53,-3,122,13],[-9,-19,43,29]]) {
          rect(ctx,x+left,y+top,w,h,'#101d23');
        }
      }
      ctx.globalAlpha=1;
      for (let i=0;i<39;i++) {
        const x=(noise(i,19,23)*width+time*(4+i%4))%width;
        const y=(noise(i,20,23)*height-time*1.1+36000*height)%height;
        const fade=(.5+.5*Math.sin(time*(.8+i%4*.11)+i))*.29;
        ctx.globalAlpha=fade;
        rect(ctx,x,y,1+i%3,1,'#d6e4d7');
      }
      ctx.globalAlpha=1;
    }

    drawSite(s,time) {
      const ctx=this.ctx, x=s.x*TILE+5, y=s.y*TILE+5;
      const plantRunning=s.enabled&&s.linked&&s.stock[0]>0;
      const workAge=time-s.worked;
      const steelFade=s.enabled&&s.linked ? Math.max(0,1-Math.max(0,workAge-s.period)/5.5) : 0;
      switch (s.kind) {
        case 'mine':
          const mx=x-24,my=y-73;
          if (this.images.mineAnime.naturalWidth) {
            this.body(s,'mineAnime',mx,my,52,69);
            this.sheave(mx+35,my+21,8,s.enabled&&s.linked?time:0);
            this.sheave(mx+34,my+40,6,s.enabled&&s.linked?-time:0);
          } else this.body(s,'mine',mx,my,52,69);
          if (s.stock[0]>0) this.sprite('charbon',x+20,y-12);
          break;
        case 'carriere':
          this.body(s,'carriere',x-48,y-61,96,60);
          this.excavator(x-10,y-36,s,time);
          if (s.stock[1]>0) this.sprite('fer',x+18,y-13);
          break;
        case 'centrale':
          this.body(s,'centrale',x-54,y-94,108,90);
          const fade=plantRunning?1:s.enabled&&s.linked?Math.max(0,1-workAge/6.4):0;
          this.plume(x-30,y-85,time,1,false,fade);
          if (s.stock[0]>0) this.sprite('charbon',x+15,y-11);
          break;
        case 'acierie':
          this.body(s,'acierie',x-54,y-94,108,90);
          this.plume(x-33,y-86,time,3,false,steelFade);
          this.plume(x+14,y-84,time,1,false,steelFade*.89);
          this.plume(x+33,y-70,time,6,false,steelFade*.76);
          if (s.stock[2]>0) this.sprite('poutrelles',x+29,y-13);
          break;
        case 'champ':
          this.body(s,'champ',x-35,y-26,70,43);
          break;
        case 'elevage':
          this.body(s,'elevage',x-34,y-26,68,43);
          if (s.enabled) for (const [i,p] of [[-18,-9],[7,-2],[-4,12]].entries()) {
            const wag=Math.round(Math.sin(time*.7+i*2.7)*2);
            rect(ctx,x+p[0]+wag,y+p[1],3,2,'#725444');
            rect(ctx,x+p[0]+wag+3,y+p[1],1,1,'#c7b9a2');
            rect(ctx,x+p[0]+wag,y+p[1]+2,1,1,'#3f3c35');
            rect(ctx,x+p[0]+wag+2,y+p[1]+2,1,1,'#3f3c35');
          }
          break;
        case 'machine': {
          const station=this.state.sites.find(v=>v.name==='gare-agricole');
          const field=this.state.sites.find(v=>v.kind==='champ'&&Math.abs(v.x-s.x)+Math.abs(v.y-s.y)<=4);
          const active=s.enabled&&Boolean(field)&&station?.linked&&station.stock[0]>0;
          this.body(s,'machine',x-25,y-18,51,30);
          if (active) {
            this.plume(x-20,y-16,time,2,false,.9);
            const p=Math.floor(time*6)%5;
            for(let i=0;i<5;i++) rect(ctx,x+5+i*3,y+10+(p+i)%3,2,1,'#dec582');
          }
          break;
        }
        case 'gare':
          rect(ctx,x-24,y-6,48,3,'#b4a890');
          this.body(s,'gare',x-22,y-28,44,24);
          break;
        case 'port':
          rect(ctx,x-29,y+7,58,14,'#5c7067');
          rect(ctx,x-29,y+20,58,1,'#9d9a85');
          this.sprite('caisses',x-25,y+9);
          this.sprite('silo',x+16,y+7);
          this.sprite('silo',x+26,y+7);
          for (let i=0;i<Math.min(3,Math.ceil(s.stock[2]/3));i++) this.sprite('poutrelles',x-8+i*8,y+12,9,5);
          this.hit.push({site:s,x:x-29,y:y+6,width:58,height:15});
          break;
        case 'ponton':
          for (const dx of [-24,-8,8]) this.sprite('ponton',x+dx,y-4);
          this.hit.push({site:s,x:x-24,y:y-4,width:48,height:10});
          break;
        case 'grue-rail': this.turnedCrane(s,'grue-rail',x-9,y-16,time); break;
        case 'grue-port': this.turnedCrane(s,'grue-port',x-8,y-20,time); break;
      }
    }

    wake(x,y,heading,time) {
      const [dx,dy]=heading;
      const stern=[x-dx*19,y-dy*19];
      const tail=[x-dx*45,y-dy*45];
      const pulse=Math.floor(time*5)%4;
      for (const sign of [-1,1]) {
        const start=[stern[0]-dy*sign*3,stern[1]+dx*sign*3];
        const end=[tail[0]-dy*sign*12,tail[1]+dx*sign*12];
        line(this.ctx,...start,...end,'#678e8e',5);
        line(this.ctx,start[0]-dx*pulse,start[1]-dy*pulse,
          end[0]+dx*3,end[1]+dy*3,'#aec7bd',3);
      }
      for (let j=0;j<4;j++) {
        const offset=22+j*4+pulse;
        rect(this.ctx,x-dx*offset-dy*(j%3-1),y-dy*offset+dx*(j%3-1),2,1,'#759f9c');
      }
    }

    drawShip(ship,time) {
      const x=ship.x*TILE+5,y=ship.y*TILE+5;
      const heading=ship.heading.some(Boolean)?ship.heading:[1,0];
      if (ship.phase!=='à quai') this.wake(x,y,heading,time);
      this.rolling('cargo',x,y,heading);
      const ctx=this.ctx;
      ctx.save();
      ctx.translate(Math.round(x),Math.round(y));
      if (heading[1]) ctx.rotate(Math.PI*heading[1]/2);
      else if (heading[0]<0) ctx.scale(-1,1);
      for (let i=0;i<Math.min(6,Math.ceil(ship.stock/2));i++) {
        const offset=-6+i*2;
        rect(ctx,offset,-4,1,8,'#b4b8a3');
        rect(ctx,offset+1,-4,1,8,'#686d64');
      }
      ctx.restore();
      const site=this.state.sites.find(s=>s.id===ship.id);
      if (site) this.hit.push({site,x:x-21,y:y-11,width:42,height:22});
    }

    drawTrain(train,time) {
      const [x,y]=[train.x*TILE+5,train.y*TILE+5];
      let lead=[train.x,train.y];
      for (const [wx,wy] of train.wagons) {
        const dx=lead[0]-wx,dy=lead[1]-wy;
        const heading=Math.abs(dx)>=Math.abs(dy)?[Math.sign(dx)||1,0]:[0,Math.sign(dy)||1];
        this.rolling(train.stock[0]||train.stock[1]||train.stock[2]?'ouvert':'couvert',wx*TILE+5,wy*TILE+5,heading);
        if (train.stock[2]) rect(this.ctx,wx*TILE+3,wy*TILE+4,4,2,'#b8b8a5');
        lead=[wx,wy];
      }
      this.rolling('train',x,y,train.heading);
      this.steam(x+train.heading[0]*2-2,y-2,time,2,12);
      if (train.puff>0) {
        const intensity=Math.min(1,train.puff/1.1);
        for (const side of [-1,1]) {
          const spread=Math.round((2.8-train.puff)*3);
          const sx=x-train.heading[1]*side*(4+spread);
          const sy=y+train.heading[0]*side*(4+spread);
          this.plume(sx,sy,time,side*1.5,false,intensity*.86);
          this.steam(sx,sy,time,side,15);
        }
      }
      const site=this.state.sites.find(s=>s.id===train.id);
      if (site) this.hit.push({site,x:x-7,y:y-7,width:14,height:14});
    }

    drawCombat(time) {
      const c=this.state.combat;
      const patrolX=(15+(Math.sin(time*.075)+1)*22)*TILE+5;
      const patrolHeading=Math.cos(time*.075)>=0?[1,0]:[-1,0];
      const patrolY=39*TILE+5;
      this.wake(patrolX,patrolY,patrolHeading,time);
      this.rolling('cuirasse',patrolX,patrolY,patrolHeading);
      if (!c) return;
      if (c.stage!=='attente') {
        const x=c.position[0]*TILE+5,y=c.position[1]*TILE+5;
        const [dx,dy]=c.direction;
        const gx=x-dx*19,gy=y-dy*19;
        this.rolling('canon',gx,gy,c.direction,28,12);
        if (['visée','tir'].includes(c.stage)) {
          const targetAngle=Math.atan2(c.enemy[1]*TILE+5-gy,c.enemy[0]*TILE+5-gx);
          const aim=targetAngle*Math.min(1,Math.max(0,(time-(c.aim_since??time))/1.4));
          const tipX=gx+Math.cos(aim)*16,tipY=gy+Math.sin(aim)*16;
          line(this.ctx,gx,gy,tipX,tipY,'#303a3d');
          line(this.ctx,gx,gy-1,tipX,tipY-1,'#aeb4ae');
          rect(this.ctx,gx-2,gy-2,5,4,'#59696b');
        }
        this.rolling('train',x,y,c.direction);
        this.plume(x-3,y-7,time,1,false,.65);
      }
      if (['visée','tir','naufrage'].includes(c.stage)) {
        const ex=c.enemy[0]*TILE+5,ey=c.enemy[1]*TILE+5;
        if (c.stage!=='naufrage') this.rolling('corvette',ex,ey,[0,1]);
        if (c.stage==='tir') {
          const age=time-c.shot_at,p=Math.min(1,age/1.25);
          const sx=83*TILE+15,sy=24*TILE+5;
          const bx=sx+(ex-sx)*p,by=sy+(ey-sy)*p-Math.sin(p*Math.PI)*18;
          rect(this.ctx,bx-1,by-1,2,2,'#b3b7b1');
          rect(this.ctx,bx+1,by-1,2,2,'#747f80');
          rect(this.ctx,bx-4,by+1,2,1,'#e1c573');
          rect(this.ctx,bx-6,by+2,1,1,'#efcf83');
          if(age<.24) {this.plume(sx,sy,time,4,false,1);rect(this.ctx,sx,sy,7,3,'#e9d8a2')}
        }
        if (c.stage==='naufrage') {
          for(let i=0;i<14;i++){const a=i*6.28/14;rect(this.ctx,ex+Math.cos(a)*(5+time%2*4),ey+Math.sin(a)*(3+time%2*3),2,1,i%3?'#aabcb5':'#e2cb8e')}
          this.plume(ex,ey,time,3,true,.95);
        }
      }
    }

    transfer(effect) {
      const kind=effect.kind, naval=kind==='port', unload=kind==='rail-decharge';
      const [ax,ay]=effect.at.map(i=>i*TILE+5);
      const [tx,ty]=effect.to.map(i=>i*TILE+5);
      const tip=this.hooks.get(effect.at.join(','))??[ax+(naval?11:12),ay-(naval?19:8)];
      const same=ax===tx&&ay===ty;
      let start=[ax-3,ay+(naval?-7:-5)];
      let end=[tx+(same?4:0),ty+(naval?-3:0)];
      if (unload) [start,end]=[end,[ax+7,ay+9]];
      const p=effect.progress;
      const x=start[0]+(end[0]-start[0])*p;
      const y=start[1]+(end[1]-start[1])*p-Math.sin(p*Math.PI)*8;
      line(this.ctx,...tip,x,y,'#b2b5a4');
      rect(this.ctx,x-2,y,5,2,['#343b3c','#ad7666','#c3bcaa','#e1b06d'][effect.resource]);
      rect(this.ctx,x-2,y+2,4,1,'#485654');
    }

    badge(s,x,y) {
      const ctx=this.ctx;
      ctx.font='9px monospace';
      ctx.textBaseline='top';
      const label=captions[s.kind];
      const w=Math.ceil(ctx.measureText(label).width)+13;
      const left=Math.round(x-w/2);
      rect(ctx,left,y,w,12,'#23393a');
      rect(ctx,left,y,1,12,'#9c8b73');
      const active=s.enabled&&s.linked;
      rect(ctx,left+4,y+4,3,3,active ? '#96b796' : '#d27d64');
      ctx.fillStyle='#efe4c9';
      ctx.fillText(label,left+10,y+2);
    }

    highlight() {
      if (!this.selected) return;
      const [x,y]=this.selected.pos.map(i=>i*TILE);
      const ctx=this.ctx;
      for (const [a,b] of [[x,y],[x+9,y],[x,y+9],[x+9,y+9]]) {
        rect(ctx,a,b,1,1,'#ffe0a4');
        rect(ctx,a+(a===x?1:-1),b,1,1,'#ffe0a4');
        rect(ctx,a,b+(b===y?1:-1),1,1,'#ffe0a4');
      }
    }

    draw(now) {
      const state=this.state;
      if (!state || (!state.playing&&!this.changed)) return;
      this.changed=false;
      const factor=Math.min(1,(now-this.received)/108);
      const time=state.playing&&this.before?.revision===state.revision&&this.before?.time<=state.time
        ? this.before.time+(state.time-this.before.time)*factor : state.time;
      this.ctx.drawImage(this.layer,0,0);
      this.hit=[];
      this.hooks=new Map();
      const sites=[...state.sites].sort((a,b)=>
        (Number(!['champ','elevage'].includes(a.kind))-Number(!['champ','elevage'].includes(b.kind))) || a.y-b.y);
      for (const s of sites) this.drawSite(s,time);
      for (const ship of state.ships) this.drawShip(this.fadePosition(ship,this.before?.ships??[],factor),time);
      for (const train of state.trains) this.drawTrain(this.fadePosition(train,this.before?.trains??[],factor),time);
      this.drawCombat(time);
      this.atmosphere(time,state.width*TILE,state.height*TILE);
      for (const e of state.effects) this.transfer(e);
      if (this.labels) for (const s of sites) {
        if (!captions[s.kind]) continue;
        const offsets={mine:[-35,3],carriere:[2,12],centrale:[31,9],acierie:[22,-96],gare:[5,9],port:[0,-34],champ:[0,-32],elevage:[0,-32],machine:[0,-30]};
        const [dx,dy]=offsets[s.kind];
        this.badge(s,s.x*TILE+5+dx,s.y*TILE+5+dy);
      }
      this.highlight();
    }

    pick(event) {
      const box=this.canvas.getBoundingClientRect();
      const x=(event.clientX-box.left)*this.canvas.width/box.width;
      const y=(event.clientY-box.top)*this.canvas.height/box.height;
      const hit=[...this.hit].reverse().find(b=>x>=b.x&&x<b.x+b.width&&y>=b.y&&y<b.y+b.height);
      const pos=[Math.floor(x/TILE),Math.floor(y/TILE)];
      if (hit && !['cargo','train'].includes(hit.site.kind)) {
        pos[0]=hit.site.x;
        pos[1]=hit.site.y;
      }
      return {id:hit?.site.id,pos};
    }
  }

  globalThis.CarteGeo=Carte;
})();
