import {sha256Fallback} from './sha256-fallback.mjs';
// Pure planning component. It does not access files, a host, or an editor.
// Applying this plan still requires a guarded host transaction and verified save.
const canonical = value => {
  if (value === null || typeof value === 'boolean' || typeof value === 'string') return JSON.stringify(value);
  if (typeof value === 'number' && Number.isFinite(value)) return JSON.stringify(value);
  if (Array.isArray(value)) return `[${value.map(canonical).join(',')}]`;
  if (typeof value === 'object' && Object.getPrototypeOf(value) === Object.prototype)
    return `{${Object.keys(value).sort().map(k => `${JSON.stringify(k)}:${canonical(value[k])}`).join(',')}}`;
  throw new Error('document must contain JSON values only');
};
const copy = value => JSON.parse(JSON.stringify(value));
const fail = message => { throw new Error(message); };
function interpolatedWords(text, start, end) {
  const words = [...text.matchAll(/(\s*\S+)/g)];
  const duration = (end - start) / words.length;
  return words.map((m, i) => ({
    word: m[0], start: Number((start + i * duration).toFixed(3)),
    end: Number((start + (i + 1) * duration).toFixed(3)),
    line_number: (text.slice(0, m.index + m[0].length).match(/\n/g) || []).length,
  }));
}
function validateCue(cue) {
  const validTime = v => (typeof v === 'number' || (typeof v === 'string' && v.trim() !== '')) && Number.isFinite(Number(v));
  if (!cue || typeof cue !== 'object' || typeof cue.text !== 'string' ||
      !validTime(cue.start) || !validTime(cue.end) ||
      Number(cue.start) < 0 || Number(cue.end) < Number(cue.start)) fail('invalid cue');
}
export function planTranslation(snapshot, current, changes) {
  if (canonical(snapshot) !== canonical(current)) fail('document changed since snapshot');
  if (!Array.isArray(snapshot?.segments) || !Array.isArray(snapshot?.originalSegments)) fail('missing document segments');
  if (!Array.isArray(changes) || !changes.length) fail('empty translation');
  const updated = copy(current), seenDisplay = new Set(), seenOriginal = new Set();
  for (const change of changes) {
    const { index, originalIndex, text } = change ?? {};
    if (!Number.isInteger(index) || index < 0 || index >= snapshot.segments.length ||
        !Number.isInteger(originalIndex) || originalIndex < 0 || originalIndex >= snapshot.originalSegments.length ||
        typeof text !== 'string' || !text.trim()) fail('invalid change');
    if (seenDisplay.has(index) || seenOriginal.has(originalIndex)) fail('duplicate mapping');
    seenDisplay.add(index); seenOriginal.add(originalIndex);
    const display = snapshot.segments[index], original = snapshot.originalSegments[originalIndex];
    validateCue(display); validateCue(original);
    // This initial planner accepts only demonstrably one-to-one identical cues.
    // Split, merged, and differently formatted source cues must remain pending.
    if (Number(display.start) !== Number(original.start) || Number(display.end) !== Number(original.end) ||
        display.text !== original.text) fail('source mapping requires reconciliation');
    const matches = candidate => candidate && candidate.text === display.text &&
      Number(candidate.start) === Number(display.start) && Number(candidate.end) === Number(display.end);
    if (snapshot.segments.filter(matches).length !== 1 || snapshot.originalSegments.filter(matches).length !== 1)
      fail('ambiguous source mapping');
    const words = interpolatedWords(text, Number(display.start), Number(display.end));
    updated.segments[index] = { ...updated.segments[index], text, words: copy(words) };
    updated.originalSegments[originalIndex] = { ...updated.originalSegments[originalIndex], text, words: copy(words) };
  }
  return { before: copy(snapshot), after: updated, wordTiming: 'interpolated', applied: changes.length };
}
export function planUndo(before, expectedAfter, current) {
  if (canonical(expectedAfter) !== canonical(current)) fail('document changed after application');
  return copy(before);
}

// Prepare a completed ASR/MT result for the host's new-document entry.
// The worker's display and raw formatting segments are independent arrays.
// This function does not create a document or confirm any host-side save.
export function prepareNewTranscript(result) {
  canonical(result);
  const originals = result?.originalSegments ?? result?.original_segments;
  if (result?.originalSegments && result?.original_segments &&
      canonical(result.originalSegments) !== canonical(result.original_segments)) fail('conflicting original segments');
  if (!result || !Array.isArray(result.segments) || !result.segments.length ||
      !Array.isArray(originals) || !originals.length) fail('missing result segments');
  for (const cue of [...result.segments, ...originals]) {
    validateCue(cue);
    if (!cue.text.trim()) fail('empty result cue');
  }
  const prepared=copy(result);
  prepared.originalSegments=copy(originals);
  return prepared;
}

// SHA-256 of canonical JSON. Actual worker transport and receipt authenticity
// must be established separately; matching values alone do not authenticate it.
export async function documentDigest(value) {
  const bytes = new TextEncoder().encode(canonical(value));
  if(!globalThis.crypto?.subtle)return sha256Fallback(bytes);
  const hash = await globalThis.crypto.subtle.digest('SHA-256', bytes);
  return [...new Uint8Array(hash)].map(byte => byte.toString(16).padStart(2,'0')).join('');
}

// A translated result can become the active formatting base without pretending
// that differently segmented display and original arrays have a one-to-one map.
// Caller still owns host transaction, source history and concurrency checks.
export function prepareTranslatedDocument(snapshot,changes,targetLanguage,selectedIndices=null){
  if(!snapshot||!Array.isArray(snapshot.segments)||!snapshot.segments.length||!Array.isArray(snapshot.speakers)||!Array.isArray(changes)||!changes.length||typeof targetLanguage!=='string'||!targetLanguage.trim())fail('translation document input is incomplete');
  const expected=selectedIndices===null?snapshot.segments.map((_,i)=>i):selectedIndices;
  if(!Array.isArray(expected)||!expected.length||expected.some(i=>!Number.isInteger(i)||i<0||i>=snapshot.segments.length)||new Set(expected).size!==expected.length||changes.length!==expected.length||changes.some(c=>!expected.includes(c?.index)))fail('translation scope differs');
  const updated=copy(snapshot.segments),seen=new Set();
  for(const change of changes){
    const i=change?.index,cue=updated[i];
    if(!Number.isInteger(i)||i<0||i>=updated.length||seen.has(i)||!cue||change.sourceText!==cue.text||typeof change.translatedText!=='string'||!change.translatedText.trim()||change.translatedText.includes('\0')||change.startMs!==Math.round(Number(cue.start)*1000)||change.endMs!==Math.round(Number(cue.end)*1000))fail('translation source cue differs');
    validateCue(cue);seen.add(i);const text=change.translatedText.trim();
    updated[i]={...cue,text,words:interpolatedWords(text,Number(cue.start),Number(cue.end))};
  }
  return {segments:updated,originalSegments:copy(updated),speakers:copy(snapshot.speakers),language:targetLanguage,wordTiming:'interpolated'};
}

// Replace the complete subtitle content of an existing document. Translation
// formatting may split or merge cues in either output array. Only complete
// replacement is represented here; selected-row application is a separate path.
// The caller must obtain the receipt from the actual worker and verify its
// authenticity; this planner checks values, not the transport or host save.
export async function planWholeReplacement(snapshot, current, result, request, receipt) {
  if (canonical(snapshot) !== canonical(current)) fail('document changed since snapshot');
  if (!snapshot || !Array.isArray(snapshot.segments) || !Array.isArray(snapshot.originalSegments)) fail('missing document segments');
  const keys=['sessionId','documentId','documentRevision','requestId','targetLanguage'];
  if (!request || !receipt || keys.some(k=>typeof request[k]!=='string'||!request[k]||request[k]!==receipt[k]) ||
      typeof receipt.resultDigest!=='string') fail('worker identity mismatch');
  if (request.documentRevision !== await documentDigest(snapshot)) fail('document revision mismatch');
  if (receipt.resultDigest !== await documentDigest(result)) fail('worker result digest mismatch');
  const prepared=prepareNewTranscript(result);
  if (prepared.language !== request.targetLanguage) fail('target language mismatch');
  const after = copy(current);
  after.segments=prepared.segments;
  after.originalSegments=prepared.originalSegments;
  after.language=prepared.language;
  return { before: copy(snapshot), after, wordTiming: 'worker-result',
    applied: {segments:after.segments.length, originalSegments:after.originalSegments.length} };
}
