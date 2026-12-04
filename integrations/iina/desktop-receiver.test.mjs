import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';

test('an idle IINA window opens the sent video and acknowledges its selected subtitle', async () => {
  const script = await readFile(new URL('./main.js', import.meta.url), 'utf8');
  const id = 'b'.repeat(32), session = 'a'.repeat(32), video = '/fixture.mp4';
  const dir = '@data/desktop-' + session;
  const disk = '/fixture/desktop-' + session;
  const files = new Map([[video, 'video']]);
  const io = new Map();
  let current = null;
  let subtitle = null;
  let tick;
  const commands = [];
  const sandbox = {
    iina: {
      core: {},
      event: { on() {} },
      menu: { addItem() {}, item() {} },
      preferences: { get: key => io.get(key), set: (k,v) => io.set(k,v), sync() {} },
      file: {
        exists: key => files.has(key),
        read: key => files.get(key),
        write: (key, value) => files.set(key,value),
        delete: key => files.delete(key),
        list: key => [...files.keys()].filter(name => name.startsWith(key + '/')).map(name => ({ filename: name.split('/').at(-1) })),
      },
      mpv: {
        getString: () => current,
        getNative: () => subtitle ? [{type:'sub',selected:true,'external-filename':subtitle}] : [],
        command(name, args) {
          commands.push(name);
          if (name === 'loadfile') current = args[0];
          else if (name === 'sub-add') subtitle = args[0];
        },
      },
      utils: {
        resolvePath: () => disk,
        exec: async program => ({status:0,stdout:program.endsWith('uuidgen')?session:''}),
      },
    },
    setInterval: callback => { tick = callback; },
  };
  vm.runInNewContext(script, sandbox);
  await new Promise(resolve => setImmediate(resolve));
  tick();
  assert.equal(JSON.parse(files.get(dir+'/receiver.json')).opensMedia,true);
  files.set(dir+'/request-'+id+'.json',JSON.stringify({
    id,session,media:video,openMedia:true,srt:'fixture captions',expires:Date.now()+3000,
  }));
  tick();tick();tick();
  assert.deepEqual(commands,['loadfile','sub-add']);
  assert.equal(JSON.parse(files.get(dir+'/receipt-'+id+'.json')).loaded,true);
});
