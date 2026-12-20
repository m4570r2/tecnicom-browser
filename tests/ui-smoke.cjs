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
const nodes = Object.fromEntries(['tabs','address','star','favorites','protect'].map(k=>[k,new Element()]));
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
console.log('Toolbar smoke test OK (DOM e IPC simulados)');
