const clone = value => JSON.parse(JSON.stringify(value));
const identityKeys=['normalizedWavPath','normalizedSha256','sourceSessionId','audioTrack','clipStartMs','clipEndMs'];
function sameSource(a,b){return a?.timeBase===b?.timeBase&&identityKeys.every(k=>(a?.inputIdentity?.[k]??null)===(b?.inputIdentity?.[k]??null));}

export function resultVariants(output, source) {
  if (!output || !Array.isArray(output.segments)) throw Error('生成结果不可用');
  const variants = { output: clone(output) };
  if (source) {
    if (!sameSource(output, source) || !Array.isArray(source.segments)) throw Error('原文与结果来源不一致');
    variants.source = clone(source);
  }
  return variants;
}
