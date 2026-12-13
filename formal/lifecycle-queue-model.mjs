function verifyQueue(){
 const depth=5,base=7;let histories=0,transitions=0,checks=0;const differences={overwrite:0,advanceOnFull:0,reopen:0};
 for(let cap=0;cap<=3;cap++)for(let n=0;n<base**depth;n++){
  let digits=n, ring=Array(cap).fill(null),head=0,tail=0,len=0,last=0,accepted=0,closed=false;
  let oracle=[],all=[],sealed=false,term=null;
  for(let i=0;i<depth;i++){
   let op=digits%base;digits=Math.floor(digits/base);let r,o;
   if(op===0){ // pop
     r=len===0?null:ring[head];if(len){ring[head]=null;head=head+1===cap?0:head+1;len--;}
     o=oracle.length?oracle.shift():null;
   }else if(op===5||op===6){
     const end=op===5?4:0;
     if(closed)r="closed";else if(end<last)r="terminal";else{closed=true;r=`${end}:${accepted}:${end-accepted}`;}
     if(sealed)o="closed";else if(end<(all.at(-1)??0))o="terminal";else{sealed=true;term=end;o=`${term}:${all.length}:${term-all.length}`;}
   }else{
     const seq=[0,1,2,4,3][op];
     if(closed){r="closed";if(op!==4&&seq>last&&len<cap)differences.reopen++;}
     else if(op===4)r="identity";
     else if(seq<=last)r="order";
     else if(len===cap){r="full";differences.advanceOnFull++;if(cap)differences.overwrite++;}
     else{ring[tail]=seq;tail=tail+1===cap?0:tail+1;len++;last=seq;accepted++;r="ok";}
     if(sealed)o="closed";else if(op===4)o="identity";else if(seq<=(all.at(-1)??0))o="order";else if(oracle.length===cap)o="full";else{oracle.push(seq);all.push(seq);o="ok";}
   }
   const ordered=Array.from({length:len},(_,k)=>ring[(head+k)%cap]);
   const assertions=[r===o,len<=cap,ordered.join(",")===oracle.join(","),last===(all.at(-1)??0),accepted===all.length,closed===sealed,accepted<=last,ring.filter(v=>v!==null).length===len];
   for(const a of assertions){checks++;if(!a)throw Error("queue invariant")}
   transitions++;
  }
  histories++;
 }
 if(Object.values(differences).some(x=>x===0))throw Error("negative control not distinguished");
 return {histories,transitions,checks,differences};
}
const result=verifyQueue();
console.log(JSON.stringify(result));
