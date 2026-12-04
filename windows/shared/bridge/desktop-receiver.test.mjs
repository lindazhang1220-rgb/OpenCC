import test from 'node:test';
import assert from 'node:assert/strict';
import { autoSubsRegistration, applyDesktopAutoSubs } from './desktop-receiver.mjs';

const session = 'a'.repeat(32);
const originalRevision = 'b'.repeat(64);
const nextRevision = 'c'.repeat(64);
const sourceHash = 'd'.repeat(64);
const media = 'D:/media.mp4';
const snapshot = (file, rows = []) => ({
  sourceSessionId: session,
  documentId: 'document',
  documentRevision: file ? nextRevision : originalRevision,
  capabilities: { createNew: true },
  visible: { filename: null, subtitles: rows, media: { mode: 'file', filePath: file } },
});
const request = () => ({
  id: 'e'.repeat(32), session, media, openMedia: true,
  expires: Date.now() + 10000, revision: '0-' + originalRevision, sourceSha256: sourceHash,
  transcript: {
    timeBase: 'source-media-absolute', inputIdentity: { sourceSessionId: 'origin' },
    segments: [{ start: 0, end: 1, text: 'sample' }],
  },
  preparedAudio: { sourcePath: media, sourceSha256: sourceHash },
});

test('an empty AutoSubs document opens the input then displays and saves the timed result', async () => {
  const empty = snapshot(null);
  assert.equal(autoSubsRegistration(empty, session).opensMedia, true);
  const actions = [];
  const reply = await applyDesktopAutoSubs(request(), session, {
    snapshot: async () => empty,
    handle: async input => {
      actions.push(input.action);
      if (input.action === 'select-input-media') {
        assert.equal(input.payload.path, media);
        assert.equal(input.payload.documentRevision, originalRevision);
        return { status: 'ok', payload: { ready: true, nativeProjectCommitted: true,
          afterRevision: nextRevision, snapshot: snapshot(media) } };
      }
      assert.equal(input.payload.documentRevision, nextRevision);
      assert.equal(input.payload.sourceMediaPath, media);
      assert.equal(input.payload.transcript.inputIdentity.sourceSessionId, session);
      return { status: 'ok', payload: { displayed: true, persisted: true } };
    },
  });
  assert.equal(reply.loaded, true);
  assert.deepEqual(actions, ['select-input-media', 'apply']);
});
test('a stale request cannot open media over an existing AutoSubs document', async () => {
  const occupied = snapshot(null, [{ text: 'unsaved' }]);
  assert.equal(autoSubsRegistration(occupied, session), null);
  await assert.doesNotReject(async () => {
    const reply = await applyDesktopAutoSubs(request(), session, {
      snapshot: async () => occupied,
      handle: async () => assert.fail('An occupied document may not be replaced'),
    });
    assert.equal(reply.loaded, false);
  });
});
