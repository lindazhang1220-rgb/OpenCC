export function machineProfileVisible(profile) {
  return profile.accepted === true && profile.product_available !== false
    && (profile.delivery_ready !== false || (
      profile.input_metadata_complete === true && Array.isArray(profile.delivery_missing) && profile.delivery_missing.length > 0
      && profile.delivery_missing.every(item => typeof item === "string" && item.startsWith("local_resource_missing:payloads/"))
    ));
}

// The checked Windows catalogue supplies the language contract for an alternate provider.
// Keep the raw inspection and receipt state intact. The projection is specific to this picker query.
export function modelCatalogueForRequest(runtime, language, customPrompt) {
  if (!runtime?.profiles?.some(profile => profile.photon_delivery)) return runtime;
  return {
    ...runtime,
    profiles: runtime.profiles.map(profile => {
      const route = profile.photon_delivery;
      if (!route || profile.delivery_ready !== false || profile.product_available === false) return profile;
      if (profile.task === "asr") {
        if (customPrompt?.trim() || !(language === "auto" ? route.auto_language : route.sources.includes(language))) return profile;
        return { ...profile, delivery_ready: true, prepared: route.prepared };
      }
      if (profile.task === "mt" && language === "zh" && route.sources.includes("zh") && route.targets.includes("en")) {
        return { ...profile, delivery_ready: true, prepared: route.prepared, sources: ["zh"], targets: ["en"] };
      }
      return profile;
    })
  };
}
