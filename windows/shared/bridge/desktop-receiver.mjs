import { documentDigest } from '../document/translate-transaction.mjs';

const idPattern = /^[0-9a-f]{32}$/;

export function autoSubsRegistration(snapshot, session) {
  const media = snapshot?.visible?.media;
  const file = media?.mode === 'file' && media.filePath;
  const empty = !media?.filePath && !snapshot?.visible?.filename &&
    Array.isArray(snapshot?.visible?.subtitles) && snapshot.visible.subtitles.length === 0;
  if (snapshot?.sourceSessionId !== session || (!file && !empty) ||
      !snapshot.capabilities?.createNew && !snapshot.capabilities?.createNewDocument ||
      !/^[0-9a-f]{64}$/.test(snapshot.documentRevision)) return null;
  return {
    session, media: file || null, opensMedia: !file && empty, revision: `0-${snapshot.documentRevision}`,
    title: snapshot.visible.filename || (file && file.split(/[\\/]/).at(-1)) || 'AutoSubs',
  };
}

export async function applyDesktopAutoSubs(request, session, runtime) {
  const reply = (loaded, message) => ({ id: request?.id, session, loaded, message });
  if (!idPattern.test(request?.id) || request.session !== session ||
      !Number.isSafeInteger(request.expires) || request.expires <= Date.now())
    return reply(false, 'The AutoSubs receiving window or request expired.');
  try {
    let before = await runtime.snapshot();
    let registration = autoSubsRegistration(before, session);
    const openMedia = registration?.opensMedia && request.openMedia === true;
    if (!registration || registration.revision !== request.revision || (!openMedia && registration.media !== request.media))
      return reply(false, 'The selected AutoSubs document or media changed.');

    const original = request.transcript;
    const identity = original?.inputIdentity;
    if (!identity || !Array.isArray(original.segments) || !original.segments.length ||
        !/^[0-9a-f]{64}$/.test(request.sourceSha256))
      return reply(false, 'OpenCC did not supply a verified timed result.');

    if (openMedia) {
      const operationId = globalThis.crypto.randomUUID().replaceAll('-', '');
      const prepared = await runtime.handle({
        protocolVersion: 1, kind: 'request', sessionId: session, messageId: operationId,
        operationId, action: 'select-input-media',
        payload: { path: request.media, documentId: before.documentId, documentRevision: before.documentRevision },
      });
      if (prepared.status !== 'ok' || prepared.payload?.ready !== true ||
          prepared.payload?.nativeProjectCommitted !== true || request.expires <= Date.now())
        return reply(false, 'AutoSubs could not open the selected media safely.');
      before = prepared.payload.snapshot;
      registration = autoSubsRegistration(before, session);
      if (!registration?.media || registration.revision !== `0-${prepared.payload.afterRevision}`)
        return reply(false, 'AutoSubs did not confirm the new media.');
    }

    const transcript = { ...original, inputIdentity: { ...identity, sourceSessionId: session } };
    let preparedAudio;
    if (original.timeBase === 'source-media-absolute') {
      if (request.preparedAudio?.sourceSha256 !== request.sourceSha256)
        return reply(false, 'The original audio preparation does not match the result.');
      preparedAudio = { ...request.preparedAudio, sourcePath: registration.media };
    } else if (original.timeBase === 'normalized-input-relative' &&
        identity.clipStartMs === 0 && identity.audioTrack === 0 && identity.normalizedSha256 === request.sourceSha256) {
      transcript.inputIdentity.normalizedWavPath = registration.media;
    } else {
      return reply(false, 'The result does not use the source media time base.');
    }

    const resultDigest = await documentDigest(transcript);
    if (request.expires <= Date.now()) return reply(false, 'The transfer to AutoSubs expired.');
    const result = await runtime.handle({
      protocolVersion: 1, kind: 'request', sessionId: session, messageId: request.id,
      operationId: request.id, action: 'apply',
      payload: {
        target: before.capabilities.createNew ? 'new' : 'new-document',
        documentId: before.documentId, documentRevision: before.documentRevision,
        sourceMediaPath: registration.media, transcript, resultDigest, ...(preparedAudio && { preparedAudio }),
      },
    });
    if (result.status === 'ok' && result.payload?.displayed === true && result.payload?.persisted === true)
      return reply(true, null);
    return reply(false, result.payload?.error || 'AutoSubs could not confirm that it saved and displayed the result.');
  } catch (error) {
    return reply(false, error instanceof Error ? error.message : String(error));
  }
}

export function startDesktopAutoSubs(session, runtime, poll, sendReceipt) {
  let disposed = false;
  let timer;
  async function pump() {
    if (disposed) return;
    try {
      const snapshot = await runtime.snapshot().catch(() => null);
      const record = autoSubsRegistration(snapshot, session);
      const raw = await poll(session + (record ? JSON.stringify(record) : ''));
      if (!disposed && raw) {
        const request = JSON.parse(raw);
        const receipt = await applyDesktopAutoSubs(request, session, runtime);
        if (idPattern.test(receipt.id)) await sendReceipt(receipt.id + JSON.stringify(receipt));
      }
    } catch (error) {
      console.debug('OpenCC desktop reception:', String(error));
    } finally {
      if (!disposed) timer = setTimeout(pump, 500);
    }
  }
  timer = setTimeout(pump, 500);
  return () => {
    disposed = true;
    clearTimeout(timer);
    void Promise.resolve().then(() => poll(session)).catch(() => {});
  };
}
