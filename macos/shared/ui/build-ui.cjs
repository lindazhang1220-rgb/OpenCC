const fs=require('node:fs'),path=require('node:path');
require('../../../windows/shared/ui/src/check-live-catalogue.cjs').checkBuild();
const esbuild=require('esbuild');
const dist=path.join(__dirname,'dist');fs.mkdirSync(dist,{recursive:true});
esbuild.buildSync({entryPoints:[path.join(__dirname,'src/main.jsx')],outfile:path.join(dist,'app.js'),bundle:true,minify:true,platform:'browser',target:'es2020',nodePaths:process.env.NODE_PATH?[process.env.NODE_PATH]:[],define:{'process.env.NODE_ENV':'"production"'}});
fs.writeFileSync(path.join(dist,'index.html'),'<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><link rel="stylesheet" href="app.css"><title>OpenCC</title></head><body><div id="root"></div><script src="app.js"></script></body></html>');
const styles = ['src/style.css', '../../../integrations/streaming/live.css', '../../../integrations/desktop-controls.css'].map(file => fs.readFileSync(path.join(__dirname, file), 'utf8'));
fs.writeFileSync(path.join(dist,'app.css'),esbuild.transformSync(styles.join('\n'),{loader:'css',minify:true,target:'es2020'}).code);
// Reuse the same Lucide artwork in the native, nonactivating caption panel.
// Build-time only. No second webview or icon network request during playback.
const {createElement}=require('react'),{renderToStaticMarkup}=require('react-dom/server');
const {Lock,LockOpen,ArrowUpDown,Contrast,ZoomIn,ZoomOut,ChevronDown,ChevronUp,Power}=require('lucide-react');
const glyphs={lock:Lock,unlock:LockOpen,flip:ArrowUpDown,contrast:Contrast,larger:ZoomIn,smaller:ZoomOut,expand:ChevronUp,collapse:ChevronDown,close:Power};
const svg=Object.fromEntries(Object.entries(glyphs).map(([key,icon])=>
  [key,renderToStaticMarkup(createElement(icon,{size:18,strokeWidth:2,color:'#ffffff'}))]));
fs.writeFileSync(path.join(dist,'live-caption-icons.json'),JSON.stringify(svg));
console.log('built independent OpenCC UI');
