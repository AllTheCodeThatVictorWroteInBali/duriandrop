// Inline the browser module and gzipped game so file:// launches need no server.
import {readFileSync,writeFileSync} from 'node:fs';
import {gzipSync} from 'node:zlib';
const read=file=>readFileSync('../Durian-Web/'+file);
const js=read('durian_drop.js').toString();
if(!js.includes('export { __wbg_init as default') && !js.includes('__wbg_init as default'))throw Error('Check the wasm-bindgen version');
const data=gzipSync(read('durian_drop_bg.wasm'),{level:6}).toString('base64');
const inline=read('index.html').toString()
.replace('"cursor.svg"',`"data:image/svg+xml;base64,${read('cursor.svg').toString('base64')}"`)
.replace(/"(wordmark|durian)\.png"/g, (_,name)=>`"data:image/png;base64,${read(name+'.png').toString('base64')}"`)
.replace("import init from './durian_drop.js';",()=>js.replaceAll('</script','<\\/script'))
.replace('await init();',()=>`const payload=Uint8Array.from(atob('${data}'),c=>c.charCodeAt(0));
 const stream=new Blob([payload]).stream().pipeThrough(new DecompressionStream('gzip'));
 await __wbg_init({module_or_path:await new Response(stream).arrayBuffer()});`);
writeFileSync('../Durian-Drop.html',inline);

// Keep the base64 payload out of the document parsed by link preview bots.
if(process.argv[2]){
 const dir=process.argv[2];
 const html=read('index.html').toString();
 const start='<script type="module">';
 const code=inline.split(start)[1].split('</script>')[0];
 if(!code.includes('__wbg_init'))throw Error('Missing game module');
 writeFileSync(dir+'/game.js',code);
 writeFileSync(dir+'/index.html',html.slice(0,html.indexOf(start))+
   '<script type="module" src="game.js"></script>'+html.slice(html.indexOf('</script>',html.indexOf(start))+9));
 for(const name of ['wordmark.png','durian.png','cursor.svg','durian-drop-share.png']){
   writeFileSync(dir+'/'+name,read(name));
 }
}
