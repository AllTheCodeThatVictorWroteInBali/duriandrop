// Regenerate both displays from the same vector artwork with node and sharp.
const sharp = require('sharp');
const fs = require('node:fs');
const scale=4;
const pieces=[];
const defs = '<defs>'+[
 ['pink','#ffd5e4','#ff80bb','#f62a82','#df1771'],
 ['mint','#d1ffab','#6affd6','#26dafa','#0c9eec'],
 ['edge','#b5fcff','#5ee6fa','#29c5f2','#6197ff'],
 ['gold','#fff795','#ffdc43','#ffbd22','#dc7d10'],
 ['leaf','#cefb6e','#8bc52a','#699b18','#387526'],
 ['berry','#cc83c7','#a6528d','#702b63','#45194d'],
 ['apple','#ffa695','#ff5b72','#f82e54','#c2294d'],
 ['orange','#ffe175','#ffb73e','#fc9426','#de651b'],
].map(([id,...colors])=>'<linearGradient id="'+id+'" x2="0%" y2="100%">'+colors.map((c,i)=>'<stop offset="'+[0,48,52,100][i]+'%" stop-color="'+c+'"/>').join('')+'</linearGradient>').join('')+'</defs>';
const path=(d,c,w=0,stroke='none')=>`<path d="${d}" fill="${c}" stroke="${stroke}" stroke-width="${w}"/>`;
const dot=(x,y,r,c,ry=r)=>`<ellipse cx="${x}" cy="${y}" rx="${r}" ry="${ry}" fill="${c}"/>`;
const glyph={
 D:'M-17 22V-22H-7C24 -24 26 21 -6 22Z',
 U:'M-17 -22V5C-17 29 17 29 17 5V-22',
 R:'M-15 22V-22H-1C20 -22 20 4 -1 4H-14 M0 4L17 23',
 I:'M-0.05 -22L0.05 22',
 A:'M-19 22L-3 -20Q0 -26 3 -20L19 22M-11 9H11',
 N:'M-16 22V-22L16 22V-22',
 O:'M0 -23C-27 -23 -27 23 0 23C27 23 27 -23 0 -23Z',
 P:'M-14 22V-22H0C23 -22 23 7 0 7H-14'
};
const ink='#30164d';
const line=(d,w,c,y=0)=>`<g transform="translate(0 ${y})">${path(d,'none',w,c)}</g>`;
for (const [i,[x,y,r]] of [
 [71,80,-12],[126,70,-7],[178,64,-4],[220,61,1],[262,62,1],[319,66,6],
 [126,154,-10],[185,146,-5],[243,141,0],[299,139,5]
].entries()){
 const ch='DURIANDROP'[i], d=glyph[ch], pink=i<6;
 const tint=pink?'#ffb1db':'#a8fff3', base=pink?'#a41567':'#3543a1';
 const [hx,hy]=({I:[-2,-19],A:[-3,-17],O:[-11,-16]})[ch]||[-15,-20];
 const wrap=s=>`<g transform="rotate(${r})">${s}</g>`;
 const border=wrap(line(d,36,ink,2)+line(d,34,'url(#edge)',2)+(ch==='O'?path('M0 -10C-9 -10 -9 10 0 10C9 10 9 -10 0 -10',ink):''));
 const face=wrap((ch==='O'?dot(0,0,10,ink,15):'')+line(d,26,ink,2)+line(d,23,ink)+line(d,18,base,3)+line(d,17.5,tint)+line(d,14.5,pink?'url(#pink)':'url(#mint)')+
 line('M'+hx+' '+hy+'l-0.7 2',4.8,'#fffaff')+dot(hx+3,hy-4,1.15,'#fff'));
 pieces.push([x,y,92,96,border,face,wrap(line(d,16,'white'))]);
}
const fruit=(x,y,w,h,d,fill,extra)=>{
 const border=path(d,ink,18,ink)+path(d,'url(#edge)',16,'url(#edge)');
 const face=path(d,ink,8,ink)+path(d,'url(#'+fill+')',1.6,'#562037')+extra;
 pieces.push([x,y,w,h,border,face,path(d,'white')]);
};
function smile(y,s) {
 let eyes='';
 for(const sign of [-1,1]){
    eyes+=dot(sign*6.5,0,1.95,'#351338',2.55)+dot(sign*6.5-.55,-.9,.77,'white')+dot(sign*9,3,2.2,'#ff8a98',1.35);
 }
 return `<g transform="translate(0 ${y}) scale(${s})">${eyes}${line('M-2 2Q0 5 2 2',1.2,'#351338')}</g>`;
}
const leaf=path('M-9 -10Q-14 -18 -3 -16L-1 -21L3 -20L3 -16Q12 -18 10 -10Q5 -8 2 -10Q0 -5 -5 -9Z','url(#leaf)',1.5,'#48244c');
fruit(37,146,62,68,'M-16 0Q-15 -10 -10 -11Q-13 -18 -4 -17L-2 -21L3 -20L3 -16Q11 -18 11 -11Q17 -7 16 3C14 21 -17 21 -16 0','berry',leaf+smile(1,1)+dot(-11,-5,1.6,'#ffc2ff',2.4));
fruit(68,178,66,72,'M-19 2Q-19 -16 -3 -16L-1 -22L4 -21L4 -16Q19 -13 19 3C19 27 -19 27 -19 2','orange',smile(1,1.15)+dot(-12,-7,2,'#fffab4',3.3)+line('M-1 -16L1 -21',3,'#79ba40'));
fruit(232,21,54,60,'M-7 -7Q-5 -13 0 -13L2 -17L5 -16L4 -12Q8 -10 8 -5C9 0 19 13 3 14H-4Q-17 12 -10 0Z','apple',smile(2,.86)+dot(-4,-7,1.3,'#fff',2.5)+line('M1 -13L3 -16',2.8,'#99d645'));
function spikes(radius,depth,n) {
 let d='';
 for(let i=0;i<n*2;i++){
    const r=radius-(i%2)*depth, a=i*Math.PI/n;
    d+=(i?'L':'M')+(Math.cos(a)*r).toFixed(2)+' '+(Math.sin(a)*r).toFixed(2);
 }
 return d+'Z';
}
const durian=spikes(50,6,26);
let detail=path('M-11 -42L-6 -60Q-2 -63 4 -57L-3 -39','url(#gold)',3,'#582f32')+
 path('M9 -44L10 -59L19 -49L28 -58L30 -45L42 -48L33 -35Z','url(#gold)',2,'#6c3138');
for(const [x,y] of [[10,-59],[28,-58],[42,-48]])detail+=dot(x,y,3,'#ffc944')+dot(x-1,y-1,1.2,'white');
for(let i=0;i<22;i++){
 detail+='<g transform="rotate('+i*360/22+')">'+path('M-6 -32L-2 -43L6 -32L2 -31','url(#leaf)',1.25,'#6e5c1b')+path('M-5 -33L-2 -41L-1 -34','#fff377')+'</g>';
}
detail+=path(spikes(37,6,17),'url(#gold)',1.4,'#9a711c');
for(let sign of [-1,1]){
 detail+='<g transform="scale('+sign+' 1)">'+line('M19 -7L11 -3L19 -2',3.4,'#542029')+dot(20,6,5,'#ff906b',3)+'</g>';
}
detail+=path('M-8 4Q0 8 8 4Q6 17 0 17Q-6 17 -8 4','#6e2232',1.7,'#501931')+path('M-5 12Q0 8 5 12Q0 20 -5 12','#ff7892');
fruit(372,150,128,148,durian,'leaf',detail);
const svg=(w,h,body)=>Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${w*scale}" height="${h*scale}" viewBox="${-w/2} ${-h/2} ${w} ${h}" stroke-linecap="round" stroke-linejoin="round">${defs}${body}</svg>`);
(async()=>{
 const layers=[[],[]];
 fs.writeFileSync("art/logo/positions.rs", "[\n"+pieces.map(([x,y],i)=>'    ('+x+'., '+y+'., include_bytes!("'+i+'.png").as_slice()),').join('\n')+'\n]\n');
 for(const [i,[x,y,w,h,...draw]] of pieces.entries()){
  const parts=[];
  for(const [j,body] of draw.entries()){
    const input=await sharp(svg(w,h,body)).png().toBuffer();
    parts.push({input,left:j*w*scale,top:0});
    if(j<2)layers[j].push({input,left:(x+5-w/2)*scale,top:(y+5-h/2)*scale});
  }
  await sharp({create:{width:3*w*scale,height:h*scale,channels:4,background:'#0000'}}).composite(parts).png().toFile('art/logo/'+i+'.png');
 }
 await sharp({create:{width:446*scale,height:226*scale,channels:4,background:'#0000'}}).composite(layers.flat()).png().toFile('web/wordmark.png');
})();
