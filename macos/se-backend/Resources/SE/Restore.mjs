import {restorePlugin} from './PluginTransaction.mjs';
const [journal]=process.argv.slice(2);
if(process.platform!=='darwin'||!journal||process.argv.length!==3)throw Error('Usage: node Restore.mjs <plugin-transaction.json>');
try{console.log(JSON.stringify(restorePlugin(journal)));}
catch(error){console.error(error.message);process.exitCode=1;}
