import assert from 'node:assert/strict';
import {createHash,randomBytes} from 'node:crypto';
import {sha256Fallback} from './sha256-fallback.mjs';
for(const length of [0,1,3,55,56,63,64,65,127,128,1024,65536]){
  const bytes=randomBytes(length),expected=createHash('sha256').update(bytes).digest('hex');
  assert.equal(sha256Fallback(new Uint8Array(bytes)),expected,`length ${length}`);
}
assert.equal(sha256Fallback(new TextEncoder().encode('abc')),'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad');
console.log('SHA-256 fallback matches native SHA-256 at padding boundaries.');
