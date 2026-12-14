import routing from '../../../../integrations/streaming/language-routing.json';

// Group regional prompts only where the model catalogue declares a base
// language route. Mandarin and Cantonese remain distinct speech choices.
const baseLanguages = new Set(Object.values(routing).flatMap(map => Object.keys(map)));
export function speechLanguage(value) {
  const base = value?.split('-')[0];
  return baseLanguages.has(base) && /^[a-z]{2,3}-[A-Z]{2}$/.test(value) ? base : value;
}

export function restoreLiveSelection(saved, models) {
  const language = speechLanguage(saved?.language) || 'en';
  const choices = {};
  const remember = (key, id) => {
    const tag = speechLanguage(key);
    if (tag && models.some(model => model.id === id)) choices[tag] = id;
  };
  if (saved?.modelsByLanguage && typeof saved.modelsByLanguage === 'object') {
    for (const [key, id] of Object.entries(saved.modelsByLanguage)) remember(key, id);
  } else if (saved?.modelId) {
    // Preserve the existing single explicit preference on first upgrade.
    remember(language, saved.modelId);
  }
  return {language, choices};
}

// Exact supported tags win. Only documented model-specific aliases may resolve
// a base language; regional choices never fall back to a different region.
export function resolveModelLanguage(model, language) {
  if (model?.languages?.includes(language)) return language;
  const native = routing[model?.id]?.[language];
  return native && model?.languages?.includes(native) ? native : null;
}

export function appliedModelProfile(profile, model, language, device) {
  const native = resolveModelLanguage(model, language);
  return Boolean(native && profile?.weights && profile.modelId === model.id &&
    profile.device === device && profile.language === language &&
    (profile.nativeLanguage ?? resolveModelLanguage(model, profile.language)) === native);
}
