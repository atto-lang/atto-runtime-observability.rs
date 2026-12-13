function model(){
 const MAX=(1n<<64n)-1n, WIDTH=104;
 const good=(kind,f)=>kind>=1&&kind<=7&&f.length===12&&f.every(x=>typeof x==="bigint"&&x>=0n&&x<=MAX)&&f[0]>0n&&f[1]>0n&&f[3]>0n&&f[4]>0n&&f[5]>0n&&((f[6]===0n)===(f[7]===0n))&&(kind<6||f[8]>0n)&&(f[9]!==0n||f[10]!==0n)&&f[11]<f[1];
 function encode(kind,f){if(!good(kind,f))return null;const b=new Uint8Array(WIDTH);b[0]=0;b[1]=kind;for(let i=0;i<12;i++){let n=f[i];for(let j=0;j<8;j++){b[8+i*8+j]=Number(n&255n);n>>=8n;}}return b;}
 function decode(b){if(b.length!==WIDTH||b[0]!==0||b.slice(2,8).some(x=>x!==0))return null;const f=[];for(let i=0;i<12;i++){let n=0n;for(let j=7;j>=0;j--)n=(n<<8n)|BigInt(b[8+i*8+j]);f.push(n);}return good(b[1],f)?{kind:b[1],f}:null;}
 const goldenFields=[1n,2n,0x0102030405060708n,3n,4n,5n,6n,7n,8n,0x0123456789abcdefn,0xfedcba9876543210n,1n];
 const golden=encode(6,goldenFields);let checks=0,roundTrips=0,rejected=0;
 const check=p=>{checks++;if(!p)throw Error("candidate invariant")};
 // Independent byte construction using DataView, compared against shift codec.
 for(let kind=1;kind<=7;kind++)for(const v of [1n,2n,255n,256n,1n<<32n,1n<<63n,MAX])for(const w of [0n,1n,MAX]){
   const f=[v,v,w,v,v,v,0n,0n,kind>=6?v:0n,v,w,v-1n];
   const b=encode(kind,f);check(b!==null);
   const oracle=new Uint8Array(WIDTH);oracle[1]=kind;const view=new DataView(oracle.buffer);f.forEach((n,i)=>view.setBigUint64(8+8*i,n,true));
   check(b.every((x,i)=>x===oracle[i]));const d=decode(b);check(d!==null&&d.kind===kind&&d.f.every((x,i)=>x===f[i]));roundTrips++;
 }
 for(let index=0;index<8;index++)for(let value=0;value<256;value++){
   const b=golden.slice();b[index]=value;const valid=index===1?value>=1&&value<=7:value===0;
   check((decode(b)!==null)===valid);if(!valid)rejected++;
 }
 for(let n=0;n<=WIDTH+1;n++)if(n!==WIDTH){check(decode(new Uint8Array(n))===null);rejected++}
 for(const [idx,value] of [[0,0n],[1,0n],[3,0n],[4,0n],[5,0n],[6,0n],[7,0n],[8,0n],[11,2n],[11,MAX]]){const f=goldenFields.slice();f[idx]=value;check(encode(6,f)===null);rejected++}
 const noProbe=goldenFields.slice();noProbe[9]=0n;noProbe[10]=0n;check(encode(6,noProbe)===null);rejected++;
 return {roundTrips,rejected,checks,golden:Array.from(golden),scope:"independent host reference model; no Rust or Atto compiler execution"};
}
const result=model();
console.log(JSON.stringify(result));
if (result.roundTrips !== 147 || result.rejected !== 2150 || result.checks !== 2605) throw Error('reference case inventory changed');
const {readFileSync} = await import('node:fs');
if (readFileSync(new URL('./lifecycle-v0-golden.hex', import.meta.url), 'utf8').trim() !== Buffer.from(result.golden).toString('hex')) throw Error('golden vector mismatch');
