function model(){
 let states=0,edges=0,checks=0,terminals=0,rejected=0,mutants={overwrite:0,partialOutput:0};
 for(let cap=0;cap<=3;cap++){
  const seen=new Set();
  function walk(s){
   const key=JSON.stringify(s);if(seen.has(key))return;seen.add(key);states++;
   const success=s.p.filter(x=>x.phase===5&&x.result==="ok");const reservations=s.p.filter(x=>x.slot>=0);
   const check=x=>{checks++;if(!x)throw Error("publication invariant")};
   check(s.next<=cap);check(reservations.length===s.next);check(new Set(reservations.map(x=>x.slot)).size===reservations.length);
   check(s.slots.every((v,i)=>!v.ready||(i<s.next&&v.a>0&&v.a===v.b)));
   if(s.p.every(x=>x.phase===5)){
    terminals++;check(success.length===s.next);check(s.slots.slice(0,s.next).every(x=>x.ready));
    check(success.every(x=>s.slots[x.slot].a===x.id));
    for(let n=0;n<=4;n++){const output=Array(n).fill(-1),prior=output.slice();
     const result=n<s.next?"small":"ok";
     if(result==="ok")for(let i=0;i<s.next;i++)output[i]=s.slots[i].a;
     check(result==="small"?output.every((x,i)=>x===prior[i]):output.slice(0,s.next).every((x,i)=>x===s.slots[i].a)&&output.slice(s.next).every(x=>x===-1));
     if(result==="small"){rejected++;if(n>0&&s.next>0)mutants.partialOutput++;}
    }
    return;
   }
   for(let i=0;i<3;i++){const a=s.p[i];if(a.phase===5)continue;
    const t=JSON.parse(key),p=t.p[i];
    if(p.phase===0){p.read=t.next;if(p.read===cap){p.result="full";p.phase=5;}else p.phase=1;}
    else if(p.phase===1){if(p.read!==t.next){p.result="contended";p.phase=5;mutants.overwrite++;}else{p.slot=p.read;t.next++;p.phase=2;}}
    else if(p.phase===2){t.slots[p.slot].a=p.id;p.phase=3;}
    else if(p.phase===3){t.slots[p.slot].b=p.id;p.phase=4;}
    else {t.slots[p.slot].ready=true;p.result="ok";p.phase=5;}
    edges++;walk(t);
   }
  }
  walk({next:0,slots:Array.from({length:cap},()=>({a:0,b:0,ready:false})),p:Array.from({length:3},(_,i)=>({id:i+1,phase:0,read:-1,slot:-1,result:"pending"}))});
 }
 if(!mutants.overwrite||!mutants.partialOutput)throw Error("missing negative control opportunities");
 return {states,edges,checks,terminals,rejected,mutants};
}
const result=model();
if(result.states!==2144||result.edges!==4548||result.checks!==9016)throw Error("inventory changed");
console.log(JSON.stringify(result));
