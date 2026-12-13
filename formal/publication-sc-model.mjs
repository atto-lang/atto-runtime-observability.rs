// Finite SC model; not a Rust weak-memory proof.
function explore(cap,mutant){
 const seen=new Set();let states=0,edges=0,failures=0,terminal=0;
 function visit(s){
  const key=JSON.stringify(s);if(seen.has(key))return;seen.add(key);states++;
  const ok=s.next<=cap&&s.slots.every((x,i)=>!x.ready||(i<s.next&&x.a!==0&&x.a===x.b))&&new Set(s.p.filter(p=>p.slot>=0).map(p=>p.slot)).size===s.p.filter(p=>p.slot>=0).length;
  if(!ok)failures++;
  if(s.p.every(p=>p.phase===5)){terminal++;if(s.slots.slice(0,s.next).some(x=>!x.ready))failures++;return;}
  for(let i=0;i<2;i++){
   if(s.p[i].phase===5)continue;
   const t=JSON.parse(key),p=t.p[i],word=i+1;
   if(p.phase===0){p.read=t.next;p.phase=p.read===cap?5:1;}
   else if(p.phase===1){if(p.read===t.next||mutant==="stale"){p.slot=p.read;t.next=p.read+1;p.phase=2;}else p.phase=5;}
   else if(p.phase===2){t.slots[p.slot].a=word;if(mutant==="early")t.slots[p.slot].ready=true;p.phase=3;}
   else if(p.phase===3){t.slots[p.slot].b=word;p.phase=4;}
   else{t.slots[p.slot].ready=true;p.phase=5;}
   edges++;visit(t);
  }
 }
 visit({next:0,slots:Array.from({length:cap},()=>({a:0,b:0,ready:false})),p:Array.from({length:2},()=>({phase:0,read:-1,slot:-1}))});
 return {states,edges,terminal,failures};
}
const outcomes=[];for(let cap=0;cap<=3;cap++)outcomes.push({cap,correct:explore(cap,"none"),stale:explore(cap,"stale"),early:explore(cap,"early")});
if(outcomes.some(x=>x.correct.failures)||!outcomes.some(x=>x.stale.failures)||!outcomes.some(x=>x.early.failures))throw Error("model invalid");
console.log(JSON.stringify(outcomes));
