const measures = {
  'rumble-2-flash': {
    result: 6.96, scale: 100, lowerIsBetter: true,
    benchmark: 'Open ASR Leaderboard multilingual track average error rate, reported by Reson8',
    url: 'https://huggingface.co/blog/rumble-2-flash#accuracy-for-its-size',
  },
  'fluid-speech-pro': {
    result: 6.06, scale: 100, lowerIsBetter: true,
    benchmark: 'Open ASR Leaderboard English average WER, reported by FluidVoice',
    url: 'https://huggingface.co/FluidVoice-Labs/fluid-speech-pro#benchmarks',
  },
  'hojo-asr-v1.5': {
    result: (7.26 + 5.90 + 7.33 + 1.15 + 2.62 + 1.70 + 9.89 + 3.47 + 2.03) / 9,
    scale: 100, lowerIsBetter: true,
    benchmark: 'Unweighted mean WER across the nine English test sets in the Hojo model card',
    url: 'https://huggingface.co/HojoAI/Hojo-ASR-V1.5#evaluation',
  },
  'hymt3-1.8b': {
    result: 81.16, scale: 100,
    benchmark: 'FLORES-200 All-33 TransRubric, official Q4_K_M, Hy-MT3 report Table 8',
    url: 'https://arxiv.org/pdf/2611.27673#page=12',
  },
  'hymt3-7b': {
    result: 90.45, scale: 100,
    benchmark: 'FLORES-200 All-33 TransRubric, official Q4_K_M, Hy-MT3 report Table 8',
    url: 'https://arxiv.org/pdf/2611.27673#page=12',
  },
  'plamo-3-translate-0.8b': {
    result: 0.8716, scale: 1,
    benchmark: 'WMT24++ English to Japanese COMET-22, official Q4_K_M',
    url: 'https://huggingface.co/pfnet/plamo-3-translate-0.8b#08b',
  },
  'plamo-3-translate-2b': {
    result: 0.8774, scale: 1,
    benchmark: 'WMT24++ English to Japanese COMET-22, official Q4_K_M',
    url: 'https://huggingface.co/pfnet/plamo-3-translate-2b#2b',
  },
  'index-nativelong-9b': {
    result: 87.76, scale: 100,
    benchmark: 'FLORES-200 COMET-22, publisher v1.1 BF16 result',
    url: 'https://huggingface.co/IndexTeam/Index-Nailong-9B#multilingual-translation-and-instruction-following',
  },
  'index-echo-s2tt-2b': {
    result: 0.825, scale: 1,
    benchmark: 'MT-Judge on the Index Team in-house speech-to-text translation set',
    url: 'https://huggingface.co/IndexTeam/Index-Echo-S2TT-2B',
  },
  'index-echo-s2tt-9b': {
    result: 0.857, scale: 1,
    benchmark: 'MT-Judge on the Index Team in-house speech-to-text translation set',
    url: 'https://huggingface.co/IndexTeam/Index-Echo-S2TT-9B',
  },
};

export function publisherQualityReference(profile) {
  if (!profile?.accepted || profile.product_available === false || profile.delivery_ready === false
      || !Object.hasOwn(measures, profile.model_id)) return undefined;
  const entry = measures[profile.model_id];
  const score = entry.result / entry.scale;
  const result = Number(entry.result.toFixed(4));
  return {
    sources: profile.sources,
    targets: profile.targets ?? [],
    autoLanguage: profile.auto_language === true,
    reference: {
      value: 5 * (entry.lowerIsBetter ? 1 - score : score),
      basis: `${entry.benchmark} (${result} on a ${entry.scale}-point scale). ${entry.url}`,
      kind: 'estimated-reference',
      estimated: true,
      reference_scope: 'model-reference-estimate',
    },
  };
}
