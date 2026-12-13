// Bounded single-owner reference model, not an implementation refinement proof.
// BigInt preserves exact u64 sequence arithmetic and independent FIFO oracle.
function checkQueueBoundary(){
 const M=(1n<<64n)-1n, variants=["correct","advance-on-full","wrap-at-max","pop-after-seal-denied","accept-after-seal","wrong-gap","overwrite-full"];
 const operations=[{kind:"pop"},{kind:"push",seq:1n},{kind:"push",seq:2n},{kind:"push",seq:M-1n},{kind:"push",seq:M},{kind:"push",seq:0n,valid:false},{kind:"push",seq:M,identity:false},{kind:"finish",seq:0n},{kind:"finish",seq:M}];
 const results={};
 const clone=s=>({...s,ring:s.ring.slice(),fifo:s.fifo.slice(),history:s.history.slice()});
 const key=x=>JSON.stringify(x,(_,v)=>typeof v==="bigint"?v.toString():v);
 for(const mutant of variants){
 let histories=0,transitions=0,checks=0,counterexample=null;
 for(let cap=0;cap<=3&&!counterexample;cap++){
 const seen=new Set();
 function walk(s,depth,trace){
 if(counterexample)return;
 const k=key([depth,s]);if(seen.has(k))return;seen.add(k);histories++;
 if(depth===7)return;
 for(const op of operations){
 const t=clone(s),before=key(t);let r,o;
 if(op.kind==="push"){
 const seq=op.seq;
 if(t.closed&&mutant!=="accept-after-seal")r="closed";
 else if(op.valid===false)r="wire";
 else if(op.identity===false)r="identity";
 else if(seq<=t.last)r="order";
 else if(t.len===cap&&mutant!=="overwrite-full"){r="full";if(mutant==="advance-on-full")t.last=seq;}
 else{t.ring[t.tail]=seq;t.tail=t.tail+1===cap?0:t.tail+1;t.len++;t.last=mutant==="wrap-at-max"&&seq===M?0n:seq;t.accepted++ ;r="ok";}
 if(s.sealed)o="closed";else if(op.valid===false)o="wire";else if(op.identity===false)o="identity";else if(seq<=(s.history.at(-1)??0n))o="order";else if(s.fifo.length===cap)o="full";else{t.fifo.push(seq);t.history.push(seq);o="ok";}
 }else if(op.kind==="pop"){
 if(t.len===0||(t.closed&&mutant==="pop-after-seal-denied"))r=null;else{r=t.ring[t.head];t.ring[t.head]=null;t.head=t.head+1===cap?0:t.head+1;t.len--;}
 o=t.fifo.length?t.fifo.shift():null;
 }else{
 if(t.closed)r="closed";else if(op.seq<t.last)r="terminal";else{t.closed=true;r=[op.seq,t.accepted,op.seq-(mutant==="wrong-gap"?BigInt(t.len):t.accepted)];}
 if(s.sealed)o="closed";else if(op.seq<(s.history.at(-1)??0n))o="terminal";else{t.sealed=true;o=[op.seq,BigInt(s.history.length),op.seq-BigInt(s.history.length)];}
 }
 transitions++;
 const ordered=Array.from({length:t.len},(_,i)=>t.ring[(t.head+i)%cap]);
 const properties=[["result",key(r)===key(o)],["capacity",t.len>=0&&t.len<=cap],["FIFO",key(ordered)===key(t.fifo)],["last sequence",t.last===(t.history.at(-1)??0n)],["accepted",t.accepted===BigInt(t.history.length)&&t.accepted<=t.last],["closed",t.closed===t.sealed],["occupancy",t.ring.filter(v=>v!==null).length===t.len]];
 if(typeof r==="string"&&r!=="ok")properties.push(["rejection atomicity",key(t)===before]);
 for(const [name,ok] of properties){checks++;if(!ok){counterexample={cap,property:name,trace:[...trace,key(op)]};return;}}
 walk(t,depth+1,[...trace,key(op)]);if(counterexample)return;
 }
 }
 walk({ring:Array(cap).fill(null),head:0,tail:0,len:0,last:0n,accepted:0n,closed:false,fifo:[],history:[],sealed:false},0,[]);
 }
 if((mutant==="correct")===Boolean(counterexample))throw Error("unexpected "+mutant);
 results[mutant]={histories,transitions,checks,counterexample};
 }
 return results;
}
console.log(JSON.stringify(checkQueueBoundary(), null, 2));
