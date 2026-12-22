// Bind the original technique registry to the map clock, independently of AMV add-ons.
const groups={layout:'Bố cục',enter:'Đi vào',hold:'Đứng',exit:'Đi ra',decor:'Trang trí',treat:'Hiệu ứng văn bản',bg:'Nền',cam:'Camera',fx:'Hiệu ứng màn hình',trans:'Chuyển tiếp'};
const catalog={}, plans=new Map(), renderer=new J.Renderer();
renderer.noAMV=renderer.isTechPreview=renderer.noPost=true;
let group='layout',editing=-1,lastDoc,lastList,previewFrame,previewStart=0,lastPaint=-100;
for(const [g,label] of Object.entries(groups)){
 const ids=catalog[g]=J.order(g).filter(k=>J.registry(g)[k]&&!J.registry(g)[k].special);
 const b=document.createElement('button');b.dataset.group=g;b.textContent=label;
 const n=document.createElement('small');n.textContent=ids.length;b.append(n);
 b.onclick=()=>{group=g;$('findTech').value='';refresh()};$('categories').append(b);
}
$('total').textContent=Object.values(catalog).flat().length+' kỹ thuật · Xem thử tự lặp';
for(const [k,v] of Object.entries(J.STYLES))$('palette').add(new Option(v.name||k,k));
$('palette').value='ocean';
function refresh(key){
 const q=$('findTech').value.toLowerCase(),s=$('choices');s.replaceChildren();
 for(const k of catalog[group]){
  const name=J.registry(group)[k].name||k;
  if((name+' '+k).toLowerCase().includes(q))s.add(new Option((nativeEffects.has(group+'/'+k)?'Rust · ':'')+name,k));
 }
 for(const b of $('categories').children)b.classList.toggle('on',b.dataset.group===group);
 if(key)s.value=key;else s.selectedIndex=0;
 $('choices').onchange();
}
$('findTech').oninput=()=>refresh();
$('choices').onchange=()=>{previewStart=performance.now();$('keyLabel').textContent=$('choices').value;$('note').textContent=''};
function spec(){
 return {g:group,k:$('choices').value,text:$('caption').value.trim()||'SOLACE',style:$('palette').value,
 room:+$('roomCue').value,t:+$('startCue').value,d:+$('spanCue').value/(rate||2)};
}
function renderTechnique(cv,a,p){
 if(!catalog[a.g]?.includes(a.k))throw Error('Kỹ thuật không tồn tại');
 const id=JSON.stringify([a.g,a.k,a.style,a.text,a.prev]);
 let plan=plans.get(id);
 if(!plan){
  const project=Object.assign(J.defaultProject(),{aspect:'16:9',style:a.style,wdText:a.text,wdPrev:a.prev});
  plan=J.previewPlan(project,a.g,a.k);
  if(plans.size>=24)plans.delete(plans.keys().next().value);
  plans.set(id,plan);
 }
 const c=plan.cuts.at(-1);let t=c.start+p*c.dur*.96;
 if(a.g==='enter')t=c.start+p*Math.max(.3,c.inDur);
 if(a.g==='exit')t=c.end-(1-p)*Math.max(.3,c.outDur||.5);
 if(a.g==='trans')t=c.start+p*(c.transDur||.35);
 if(a.g==='fx')t=p*.85;
 const ctx=cv.getContext('2d');ctx.save();
 try{
  renderer.frame(ctx,plan,t,{scale:cv.width/plan.W,fast:true,noHud:true,noGhost:a.g!=='fx',
    noCustomBg:true,noPost:true,noAMV:true,isTechPreview:true,lyricsOnly:!['bg','trans','decor'].includes(a.g)});
 }finally{ctx.restore()}
}
function previewLoop(now){
 if(!$('lib').open)return;
 if(now-lastPaint>=41){
  lastPaint=now;
  try{renderTechnique($('preview'),spec(),((now-previewStart)%1800)/1800)}
  catch(e){$('note').textContent=e.message}
 }
 previewFrame=requestAnimationFrame(previewLoop)
}
function browse(i=-1){
 audio.pause();editing=i;
 const a=doc?.techniques?.[i];group=a?.g||group;
 $('caption').value=a?.text||doc?.title?.toUpperCase()||'SOLACE';
 $('startCue').value=a?.t??+audio.currentTime.toFixed(3);
 $('spanCue').value=a?+(a.d*rate).toFixed(4):4;
 $('roomCue').value=a?.room??1;$('palette').value=a?.style||'ocean';
 $('attach').textContent=a?'Lưu cue':'＋ Thêm vào timeline';
 $('findTech').value='';refresh(a?.k);$('lib').showModal();
 cancelAnimationFrame(previewFrame);
 previewFrame=requestAnimationFrame(previewLoop)
}
$('browse').onclick=()=>browse();$('closeLib').onclick=()=>$('lib').close();
$('attach').onclick=()=>{
 const a={...doc?.techniques?.[editing],...spec()};
 try{
  if(!doc)throw Error('Mở map trước khi thêm cue.');
  const original=doc.techniques?.[editing];
  if(original && +$('spanCue').value===+(original.d*rate).toFixed(4))a.d=original.d;
  if(!(a.d>0&&a.t>=0&&a.t+a.d<=lengthSec+1e-6&&a.d*rate<=64+1e-6))throw Error('Kiểm tra thời lượng và mốc cuối.');
  if((doc.techniques||[]).some((b,i)=>i!==editing&&a.t<b.t+b.d-1e-6&&b.t<a.t+a.d-1e-6))throw Error('Mốc này đã có cue. Dời thời điểm hoặc rút ngắn cue.');
  renderTechnique($('preview'),a,.5);
  const next=[...(doc.techniques||[])];
  if(editing>=0)next.splice(editing,1);
  next.push(a);
  next.sort((x,y)=>x.t-y.t);
  validateCues(next);
  if(!commit(()=>{doc.techniques=next}))throw Error($('toast').textContent);
  $('lib').close();seek(a.t);$('cueList').value=doc.techniques.indexOf(a);
 }catch(e){$('note').textContent=e.message}
};
$('cueList').onchange=()=>{const a=doc?.techniques?.[+$('cueList').value];if(a){audio.pause();seek(a.t)}};
$('editCue').onclick=()=>{if($('cueList').selectedIndex>=0)browse(+$('cueList').value)};
$('removeCue').onclick=()=>{if(doc?.techniques?.length && $('cueList').selectedIndex>=0)commit(()=>{doc.techniques=doc.techniques.filter((_,i)=>i!==+$('cueList').value)})};
function paintCue(t){
 const list=doc.techniques||[],s=$('cueList');
 if(lastDoc!==doc||lastList!==doc.techniques){
  lastDoc=doc;lastList=doc.techniques;
  s.replaceChildren(...list.map((a,i)=>new Option(fmt(a.t)+' · '+groups[a.g]+' / '+a.k+(nativeTimeline([a])?' · Rust':' · WDJ'),i)));
  if(list.length)s.selectedIndex=0;
 }
 const a=list.find(a=>t>=a.t&&t<a.t+a.d);
 if(a && !doc.hideJizuraText)renderTechnique($('live'),a,(t-a.t)/a.d);
 else $('live').getContext('2d').clearRect(0,0,704,396)
}
const u32=(...v)=>new Uint8Array(new Uint32Array(v).buffer);
// Quantize shared boundaries once. The Rust reader rejects a whole track
// if even one frame overlaps its predecessor or has zero duration.
function validateCues(list=[]){
 if(!Array.isArray(list))throw Error('Danh sách cue không hợp lệ.');
 let last=0,end=0,count=0;
 return list.map((a,i)=>{
  if(!a || !Object.hasOwn(catalog,a.g) || !catalog[a.g].includes(a.k) ||
     !Number.isFinite(a.t) || a.t<0 || a.t<last-1e-6 ||
     !Number.isFinite(a.d) || a.d<=0 || a.d>=300 ||
     !Number.isInteger(a.room) || a.room<0 || a.room>3)
   throw Error('Cue '+(i+1)+' không hợp lệ.');
  last=a.t+a.d;
  const start=Math.max(end,Math.round(a.t*1000)),n=Math.ceil(a.d*24);
  end=Math.round(last*1000);
  count+=n;
  if(end>0xffffffff || end-start<n || count>32768)throw Error('Thời lượng ngoài giới hạn');
  return {start,end,n}
 })
}
async function bake(list,progress){
 const cv=document.createElement('canvas');cv.width=704;cv.height=396;
 const parts=[enc.encode('WDJ1')], timing=validateCues(list);
 let bytes=4,count=0;
 for(const [index,a] of list.entries()){
  const {start,end,n}=timing[index];
  const boundary=i=>start+Math.round((end-start)*i/n);
  for(let i=0;i<n;i++){
   renderTechnique(cv,a,i/n);
   const jpg=await new Promise(resolve=>cv.toBlob(resolve,['bg','trans','decor'].includes(a.g)?'image/jpeg':'image/png',.88));
   if(!jpg || !jpg.size || jpg.size>2097152)throw Error('Không mã hóa được khung');
   parts.push(u32(boundary(i),boundary(i+1),a.room,jpg.size),jpg);
   bytes+=16+jpg.size;if(bytes>268435456)throw Error('Vượt 256 MiB. Hãy rút ngắn cue.');
   if(++count%12===0)progress(count)
  }
 }
 return new Blob(parts)
}
// Store two files together so Windows always loads the chart and its matching frames.
async function archive(files){
 const chunks=[],directory=[];let offset=0,dirLength=0;
 const table=Uint32Array.from({length:256},(_,n)=>{for(let j=0;j<8;j++)n=n&1?(n>>>1)^0xedb88320:n>>>1;return n});
 const u16=(...v)=>new Uint8Array(new Uint16Array(v).buffer);
 for(const [name,file] of Object.entries(files)){
  const path=enc.encode(name);let crc=-1;
  for(const b of new Uint8Array(await file.arrayBuffer()))crc=(crc>>>8)^table[(crc^b)&255];
  const meta=[u16(20,0,0,0,33),u32(~crc,file.size,file.size),u16(path.length,0)];
  chunks.push(u32(0x04034b50),...meta,path,file);
  directory.push(u32(0x02014b50),u16(20),...meta,u16(0,0,0),u32(0,offset),path);
  offset+=30+path.length+file.size;dirLength+=46+path.length
 }
 const n=Object.keys(files).length;
 return new Blob([...chunks,...directory,u32(0x06054b50),u16(0,0,n,n),u32(dirLength,offset),u16(0)],{type:'application/zip'})
}
// Must mirror the Rust effect table. One unsupported cue requires the full WDJ.
const nativeEffects=new Set(["enter/assemble", "hold/shimmer", "exit/splitApart", "treat/glow", "hold/wave", "enter/slice", "hold/pulse", "exit/dissolve", "enter/splitJoin", "hold/breathe", "exit/slice", "hold/still", "fx/chroma", "cam/push", "cam/orbitDrift"]);
function nativeTimeline(list){
 return list.every(a=>nativeEffects.has(a.g+'/'+a.k) &&
   typeof a.text==='string' && a.text.trim() && [...a.text].length<=256);
}
async function exportMap(){
 if(!doc)return;
 audio.pause();const original=JSON.stringify(doc),list=JSON.parse(original).techniques||[];
 $('save').disabled=true;
 try{
  const chart=new Blob([original],{type:'application/json'});
  validateCues(list);
  const legacy=list.length && !nativeTimeline(list);
  const pack=legacy?await archive({'chart.json':chart,'chart.wdj':await bake(list,n=>msg('Đang dựng '+n+' khung…'))}):chart;
  const a=document.createElement('a');a.download=legacy?'WindowDance-Cues.zip':'chart.json';
  a.href=URL.createObjectURL(pack);a.click();setTimeout(()=>URL.revokeObjectURL(a.href),30000);
  if(JSON.stringify(doc)===original)dirty=false;
  msg(legacy?'Giải nén chart.json và chart.wdj cạnh nhạc trong bản sao map.':'Rust 0.4 · Đặt chart.json cạnh nhạc. Xóa chart.wdj cũ trong bản sao nếu có.');
 }catch(e){msg(e.message)}finally{$('save').disabled=false}
}
