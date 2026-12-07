// Translation results have already been checked against their source cue IDs by
// the worker client. Use the aligned pairs before target-language line wrapping.
export function bilingualTranscript(source, translation, translatedCues) {
  const originals = source?.segments;
  if (!originals?.length || !Array.isArray(translatedCues) || originals.length !== translatedCues.length) return null;
  const segments = [];
  for (const [index, original] of originals.entries()) {
    const target = translatedCues[index];
    if (!target || !Number.isFinite(original.start) || !Number.isFinite(original.end) ||
        original.start !== target.start || original.end !== target.end || original.end < original.start ||
        !original.text?.trim() || !target.text?.trim()) return null;
    const line = text => text.trim().replace(/\s*[\r\n]+\s*/g, ' ');
    const { words, ...timedCue } = original;
    segments.push({ ...timedCue, text: line(original.text) + '\n' + line(target.text) });
  }
  return { ...translation, segments, originalSegments: segments };
}
