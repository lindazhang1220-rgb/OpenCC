// An OpenCC grade, not a WER or a statement about a detected language.
// Use the model's own published aggregate where available. Keep language-specific
// scores separate, and never average raw WER and CER across datasets.
const aggregate = {
  sensevoice: [10.56, 'Common Voice, five languages, Table 6', 'https://arxiv.org/html/2407.04051v1#S4.T6'],
  orukeet: [9.85, 'FLEURS, 25 languages pooled', 'https://huggingface.co/oruk/orukeet'],
  parakeet: [11.97, 'FLEURS, 25 languages, average', 'https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3'],
};
const perLanguage = {
  sensevoice: { en: 3.15, zh: 2.96, yue: 7.09, ja: 11.96, ko: 8.28 },
  funasr: { en: 5.96, zh: 2.56 },
};
const sources = {
  sensevoice: 'LibriSpeech clean (en), AISHELL-1 (zh), Common Voice (yue, ja, ko). https://arxiv.org/html/2407.04051v1#S4.T6',
  funasr: 'Fun-ASR-Nano, FLEURS (en, zh). https://huggingface.co/FunAudioLLM/Fun-ASR-Nano-2512',
};
// Interpolate on the existing five-point ASR calibration, including its
// steep slope for low errors. No hardware, speed or cache term.
const curve = [[0,5],[1.46,4.89],[2.09,4.63],[3.92,4.18],[5.01,4],[8.97,3.58],[10.2,3.46],[10.68,3.36],[14.88,2.64],[22.11,1.78],[30.81,1.06],[32,1]];
function grade(error) {
  for (let i=1;i<curve.length;i++) {
    const [hi,b]=curve[i], [lo,a]=curve[i-1];
    if (error<=hi) return a+(b-a)*(error-lo)/(hi-lo);
  }
  return 1;
}
function score(value,basis) {
  return {value:Math.round(value*100)/100, basis:{kind:'estimated-reference',estimated:true,
    reference_scope:'model-reference-estimate',basis}};
}

export function asrQuality(model,language,selected,lookup) {
  const id=model.value;
  const route=model.nativeAsrRoute;
  // Auto is a product rating, never a measured error rate. Eligibility and
  // recommendations still follow the selected runtime's language contract.
  if (language==='auto' && (id==='qwen17' || id==='qwen06'))
    return score(4, 'OpenCC Auto product rating · Qwen3-ASR');
  if (!route) return selected;
  const languages=new Set([...route.sources,...(route.sourceHintSources??[])]);
  languages.delete('auto');
  if (language!=='auto') {
    if (selected.basis?.kind==='language-reference' || !languages.has(language)) return selected;
    const raw=perLanguage[id]?.[language];
    return Number.isFinite(raw) ? score(grade(raw),sources[id]) : selected;
  }
  if (!route.autoLanguage || !languages.size) return selected;
  if (Object.hasOwn(aggregate,id)) {
    const [error,scope,url]=aggregate[id];
    return score(grade(error),scope+' · '+url);
  }
  const rows=[];
  for(const locale of languages){
    const row=lookup(id,locale);
    if (row?.basis?.kind==='language-reference' && Number.isFinite(row.value)) rows.push(row);
    else if (Number.isFinite(perLanguage[id]?.[locale])) rows.push(score(grade(perLanguage[id][locale]),sources[id]));
  }
  if(rows.length) return score(rows.reduce((n,r)=>n+r.value,0)/rows.length,
    'Mean of '+rows.length+' published language grades for '+id+' · '+(sources[id]??'OpenCC language catalogue'));
  return selected;
}
