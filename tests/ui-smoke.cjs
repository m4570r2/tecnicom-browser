// Test toolbar JavaScript and its message contract without a native WebView.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
class Element {
  constructor() { this.children = []; this.style = {}; this.textContent = ''; this.value = ''; this.classList = {toggle(){}}; }
  append(...nodes) { this.children.push(...nodes); }
  replaceChildren() { this.children = []; }
  setAttribute() {}
  focus() {}
  select() {}
}
const nodes = Object.fromEntries(['tabs','address','star','favorites','protect','settingsPanel','filterStats','bookmarkList','bookmarkTitle','bookmarkUrl','settingHome','settingDomains','settingAllow','settingEnabled','settingAds','settingTrackers','settingAnnoyances','settingCosmetic','settingPopups','settingNotifications','settingNewTab'].map(k=>[k,new Element()]));
const document = {getElementById:id=>nodes[id],createElement:()=>new Element(),activeElement:null};
const events={};
const sent=[];
const window={ipc:{postMessage(message){sent.push(JSON.parse(message));}},addEventListener(name,fn){events[name]=fn;},alert(){}};
const sandbox={document,window,setInterval:()=>1,clearInterval(){},console};
vm.createContext(sandbox);
const html=fs.readFileSync(path.join(__dirname,'../src/toolbar.html'),'utf8');
const script=html.match(/<script>([\s\S]*?)<\/script>/)[1];
vm.runInContext(script,sandbox);
events.DOMContentLoaded();
assert.equal(sent[0].action,'ready');
vm.runInContext(`render({tabs:[{title:'Inicio',url:'https://example.com/'},{title:'Otra',url:'https://example.org/'}],active:0,favorites:[{title:'Ejemplo',url:'https://example.com/'}],favorites_open:true,protection:true,blocked:17,status:''})`,sandbox);
assert.equal(nodes.address.value,'https://example.com/');
assert.equal(nodes.star.textContent,'★');
assert.equal(nodes.protect.textContent,'Protección 17');
assert.equal(nodes.favorites.style.display,'block');
nodes.tabs.children[1].onclick();
nodes.favorites.children[0].children[0].onclick();
nodes.favorites.children[0].children[1].onclick();
assert.deepEqual(sent.slice(1).map(a=>a.action),['switch','go','removeBookmark']);
vm.runInContext(`send('protection'); send('new')`,sandbox);
assert.deepEqual(sent.slice(-2).map(a=>a.action),['protection','new']);
vm.runInContext(`render({tabs:[{title:'Inicio',url:'https://example.com/'}],active:0,favorites:[{title:'Ejemplo',url:'https://example.com/'}],favorites_open:false,protection:true,blocked:17,status:'',settings_open:true,config:{home:'https://example.com/',custom_domains:'ads.ejemplo.cl',allowlist:'permitido.cl',enabled:true,ads:true,trackers:true,annoyances:true,cosmetic:true,popups:true,notifications:true,new_tab_home:true},inspected:40,filter_errors:0,filter_views:1,lists:[10000,20000,30000]})`,sandbox);
assert.equal(nodes.settingsPanel.style.display,'block');
assert.equal(nodes.settingHome.value,'https://example.com/');
assert.equal(nodes.settingTrackers.checked,true);
assert.match(nodes.filterStats.textContent,/40/);
nodes.settingHome.value='https://inicio.cl/';
nodes.settingTrackers.checked=false;
vm.runInContext(`render({...state,inspected:41})`,sandbox);
assert.equal(nodes.settingHome.value,'https://inicio.cl/');
vm.runInContext('saveSettings()',sandbox);
assert.equal(sent.at(-1).action,'saveSettings');
assert.equal(JSON.parse(sent.at(-1).value).home,'https://inicio.cl/');
assert.equal(JSON.parse(sent.at(-1).value).trackers,false);
vm.runInContext('editBookmark(0)',sandbox);
assert.equal(nodes.bookmarkTitle.value,'Ejemplo');
nodes.bookmarkTitle.value='Nombre nuevo';
vm.runInContext('saveBookmark()',sandbox);
assert.equal(sent.at(-1).action,'bookmarkEdit');
assert.deepEqual(JSON.parse(sent.at(-1).value),{index:0,title:'Nombre nuevo',url:'https://example.com/'});
vm.runInContext(`render({...state,settings_open:false})`,sandbox);
assert.equal(nodes.settingsPanel.style.display,'none');
console.log('Toolbar, configuración, marcadores y diagnóstico: OK (DOM e IPC simulados)');
