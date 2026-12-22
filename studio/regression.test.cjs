// Run with node --test studio/regression.test.cjs. Rendering and WASM are stubbed.
const {test} = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const read = name => fs.readFileSync(path.join(__dirname,name),'utf8');
const chart = JSON.parse(read('../maps/solace/chart.json'));
function studio() {
  const elements = new Map(), pending = new Map();
  let id = 0;
  function element() {
    return {
      children: [], dataset:{}, style:{}, classList:{toggle(){},remove(){}},
      append(x){ this.children.push(x) }, add(x){ this.append(x) },
      replaceChildren(...xs){ this.children=xs }, get options(){ return this.children },
      getContext(){return {clearRect(){},fillRect(){}}},
      toBlob(cb){cb(new Blob(['stub']))},
    };
  }
  const env = vm.createContext({
    TextEncoder,TextDecoder,Blob,performance,navigator:{},
    document:{createElement:element,getElementById(name){
      if(!elements.has(name)) elements.set(name,element());
      return elements.get(name);
    }},
    Audio:class {currentTime=0;pause(){this.paused=true}},
    Option:class {constructor(text,value){this.text=text;this.value=value}},
    requestAnimationFrame(cb){pending.set(++id,cb);return id},
    cancelAnimationFrame(key){pending.delete(key)},
    pending,chart,
  });
  env.window=env;
  const run = code => vm.runInContext(code,env);
  run('(()=>{'+read('techniques.js')+'})();');
  run("J.Renderer=class {}");
  const script = read('index.html').split('<script>')[2].split('</script>')[0]
    .replace('__JMODE__',()=>read('cues.js'))
    .replace(/const wasm = [\s\S]*?\.exports;/,'const wasm = {};');
  run(script);
  return run;
}
test('Solace and adjacent cues export monotonic non-empty WDJ frames', async ()=>{
  const run=studio();
  run('renderTechnique=()=>{}');
  const blob=await run('bake(chart.techniques,()=>{})');
  const bytes=Buffer.from(await blob.arrayBuffer());
  assert.equal(bytes.toString('ascii',0,4),'WDJ1');
  let p=4,last=0,count=0;
  while(p<bytes.length){
    const start=bytes.readUInt32LE(p),end=bytes.readUInt32LE(p+4);
    assert.ok(start>=last && end>start);
    last=end;
    p+=16+bytes.readUInt32LE(p+12);
    count++;
  }
  assert.equal(p,bytes.length);
  assert.equal(count,1440);
  run('const cue=chart.techniques[0]');
  assert.ok(run('validateCues([{...cue,t:0,d:1.0005001},{...cue,t:1.0004999,d:1}])[1].start===1001'));
  for(const bad of ['null','{...cue,room:4}','{...cue,d:0.00001}','{...cue,k:"invalid"}','cue,cue'])
    assert.throws(()=>run('validateCues(['+bad+'])'));
});
test('play and pause never leave duplicate render loops',()=>{
  const run=studio();
  run('draw=()=>{}; audio.paused=false;audio.onplay();audio.onplay()');
  assert.equal(run('pending.size'),1);
  run('audio.pause();audio.onpause()');
  assert.equal(run('pending.size'),0);
});
test('reject incompatible songs before replacing the current map',async ()=>{
  const run=studio();
  run('checkSong("song.OGG",enc.encode("OggS\\x01vorbis").buffer)');
  await run('doc=chart;active=0;tracks=[{name:"Solace"}];openTrack(0,[{file:{name:"song.ogg",arrayBuffer:async()=>enc.encode("OggSOpusHead").buffer}}])');
  assert.ok(run('doc===chart && tracks[0].name==="Solace" && $("toast").textContent.includes("Vorbis")'));
});
test('deleting a cue and undoing refreshes the selection without touching other cues',()=>{
  const run=studio();
  run(`doc=JSON.parse(JSON.stringify(chart)); load=()=>{}; keys=()=>{}; draw=()=>paintCue(0);
       draw(); $("cueList").selectedIndex=1; $("cueList").value="1"; $("removeCue").onclick()`);
  assert.ok(run('$("cueList").options.length===22 && doc.techniques[1].k===chart.techniques[2].k'));
  run('$("undo").onclick()');
  assert.ok(run('$("cueList").options.length===23 && JSON.stringify(doc)===JSON.stringify(chart)'));
});
test('native export covers Still Shining and keeps the mixed Solace timeline baked',()=>{
  const run=studio();
  const still=JSON.parse(read('../maps/still-shining/chart.json'));
  run('const still='+JSON.stringify(still.techniques));
  run('validateCues(still)');
  assert.equal(run('nativeTimeline(still)'),true);
  assert.equal(run('nativeTimeline(chart.techniques)'),false);
  const rust=[...read('../engine/src/native.rs').matchAll(/\("([a-z]+)", "([A-Za-z]+)"\) => \d+/g)]
    .map(([,g,k])=>g+'/'+k).sort();
  assert.deepEqual(Array.from(run('[...nativeEffects]')).sort(),rust);
});
