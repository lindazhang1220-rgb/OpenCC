import assert from 'node:assert/strict';
import {parseMediaSelection} from './src/media-selection.mjs';
assert.deepEqual(parseMediaSelection('0','0',''),{audioTrack:0,clipStartMs:0,clipEndMs:null});
assert.deepEqual(parseMediaSelection('1','0',''),{audioTrack:0,clipStartMs:0,clipEndMs:null});
assert.deepEqual(parseMediaSelection('2','0.250','0.750'),{audioTrack:1,clipStartMs:250,clipEndMs:750});
for(const args of [['-1','0',''],['257','0',''],['1','0.1234',''],['1','1','1'],['1','-1',''],['x','0','']])assert.throws(()=>parseMediaSelection(...args));
console.log('Media track and millisecond selection validation passed.');
