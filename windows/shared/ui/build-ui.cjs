const fs=require('node:fs'),path=require('node:path');

require('./src/check-live-catalogue.cjs').checkBuild();

const esbuild=require('esbuild');
const dist=path.join(__dirname,'dist');fs.mkdirSync(dist,{recursive:true});
esbuild.buildSync({entryPoints:[path.join(__dirname,'src/main.jsx')],outfile:path.join(dist,'app.js'),bundle:true,minify:true,platform:'browser',target:'es2020',nodePaths:process.env.NODE_PATH?[process.env.NODE_PATH]:[],define:{
  'process.env.NODE_ENV':'"production"',
}});
fs.writeFileSync(path.join(dist,'index.html'),'<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><link rel="stylesheet" href="app.css"><title>OpenCC</title></head><body><div id="root"></div><script src="app.js"></script></body></html>');
const styles = ['src/style.css', '../../../integrations/streaming/live.css', '../../../integrations/desktop-controls.css'].map(file => fs.readFileSync(path.join(__dirname, file), 'utf8'));
fs.writeFileSync(path.join(dist,'app.css'),esbuild.transformSync(styles.join('\n'),{loader:'css',minify:true,target:'es2020'}).code);
console.log('built independent OpenCC UI');
