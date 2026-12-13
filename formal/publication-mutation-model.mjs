// Bounded sequentially consistent reference model; not an implementation or weak-memory proof.
// Each faulty variant is executed and must produce a counterexample.
function verifyPublication(){
 const variants=["correct","stale-reservation","early-ready","partial-rejection","tail-overwrite"];
 const results={};
 for(const variant of variants){
 let states=0,edges=0,terminals=0,snapshots=0,violation=null;
 for(let cap=0;cap<=3&&!violation;cap++){
 const seen=new Set();
 function visit(s,trace){
 if(violation)return;
 const key=JSON.stringify(s);if(seen.has(key))return;seen.add(key);states++;
 function require(ok,property){if(!ok&&!violation)violation={property,cap,trace};}
 const reservations=s.p.filter(p=>p.slot>=0);
 require(s.next<=cap,"bounded reservations");
 require(reservations.length===s.next&&new Set(reservations.map(p=>p.slot)).size===reservations.length,"unique reservation");
 require(s.slots.every((slot,i)=>!slot.ready||(i<s.next&&slot.a!==0&&slot.a===slot.b)),"ready implies complete record");
 if(violation)return;
 if(s.p.every(p=>p.phase===5)){
 terminals++;
 const success=s.p.filter(p=>p.result==="ok");
 require(success.length===s.next&&success.every(p=>s.slots[p.slot].ready&&s.slots[p.slot].a===p.id&&s.slots[p.slot].b===p.id),"success corresponds to retained record");
 for(let n=0;n<=4&&!violation;n++){
 snapshots++;
 const out=Array(n).fill(-1);
 if(n<s.next){if(variant==="partial-rejection"&&n>0)out[0]=s.slots[0].a;require(out.every(v=>v===-1),"small output unchanged");}
 else {for(let i=0;i<s.next;i++)out[i]=s.slots[i].a;if(variant==="tail-overwrite"&&n>s.next)out[s.next]=0;require(out.slice(0,s.next).every((v,i)=>v===s.slots[i].a)&&out.slice(s.next).every(v=>v===-1),"snapshot exact prefix and untouched tail");}
 }
 return;
 }
 for(let i=0;i<3&&!violation;i++){
 const p=s.p[i];if(p.phase===5)continue;
 const t=JSON.parse(key),q=t.p[i];let action="";
 if(q.phase===0){q.read=t.next;action="load";if(q.read===cap){q.result="full";q.phase=5;}else q.phase=1;}
 else if(q.phase===1){action="CAS";if(q.read!==t.next&&variant!=="stale-reservation"){q.result="contended";q.phase=5;}else{q.slot=q.read;t.next++;q.phase=2;}}
 else if(q.phase===2){action="write first lane";t.slots[q.slot].a=q.id;if(variant==="early-ready")t.slots[q.slot].ready=true;q.phase=3;}
 else if(q.phase===3){action="write second lane";t.slots[q.slot].b=q.id;q.phase=4;}
 else {action="publish";t.slots[q.slot].ready=true;q.result="ok";q.phase=5;}
 edges++;visit(t,[...trace,`${i+1}: ${action}`]);
 }
 }
 visit({next:0,slots:Array.from({length:cap},()=>({a:0,b:0,ready:false})),p:Array.from({length:3},(_,i)=>({id:i+1,phase:0,read:-1,slot:-1,result:"pending"}))},[]);
 }
 if((variant==="correct")===Boolean(violation))throw Error(`unexpected result ${variant}`);
 results[variant]={states,edges,terminals,snapshots,violation};
 }
 return results;
}
console.log(JSON.stringify(verifyPublication(), null, 2));
