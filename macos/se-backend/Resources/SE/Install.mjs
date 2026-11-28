import {installPlugin} from './PluginTransaction.mjs';
const [selected,sharedManifest,engineAssets,records,option]=process.argv.slice(2);
if(process.platform!=='darwin'||![selected,sharedManifest,engineAssets,records].every(Boolean)||(option!==undefined&&option!=='--plan-only'))throw Error('Usage: node Install.mjs <selected-supported.app> <shared-input.json> <engine-assets-root> <records-directory> [--plan-only]');
try{console.log(JSON.stringify(installPlugin(selected,sharedManifest,engineAssets,records,option==='--plan-only')));}
catch(error){console.error(error.message);process.exitCode=1;}