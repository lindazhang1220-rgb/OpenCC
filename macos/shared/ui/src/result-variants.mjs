import { bilingualTranscript } from '../../../../integrations/bilingual-subtitles.mjs';
const clone = value => JSON.parse(JSON.stringify(value));
const identityKeys=['normalizedWavPath','normalizedSha256','sourceSessionId','audioTrack','clipStartMs','clipEndMs'];
function sameSource(a,b){return a?.timeBase===b?.timeBase&&identityKeys.every(k=>(a?.inputIdentity?.[k]??null)===(b?.inputIdentity?.[k]??null));}

export function resultVariants(output, source, translated = false) {
  if (!output || !Array.isArray(output.segments)) throw Error('生成结果不可用');
  const variants = { output: clone(output) };
  if (source) {
    if (!sameSource(output, source) || !Array.isArray(source.segments)) throw Error('原文与结果来源不一致');
    variants.source = clone(source);
    const bilingual = translated && bilingualTranscript(source, output, output.originalSegments);
    if (bilingual) variants.bilingual = bilingual;
  }
  return variants;
}
