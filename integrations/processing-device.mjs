export function availableProcessingBackends(runtime, task) {
  return [...new Set((runtime?.profiles ?? []).filter(profile =>
    profile.task === task && profile.accepted === true &&
    profile.delivery_ready !== false && profile.product_available !== false
  ).map(profile => profile.backend).filter(backend => ['cpu', 'cuda', 'metal'].includes(backend)))];
}

export function processingDevicePreference(value) {
  return value === 'cpu' || value === 'gpu' ? value : 'auto';
}

export function resolveProcessingDevice(settings, runtime, task) {
  const backends = availableProcessingBackends(runtime, task);
  const backend = preferredBackend(backends, settings.devicePreference);
  return { ...settings, enableGpu: Boolean(backend && backend !== 'cpu') };
}

export function preferredBackend(backends, preference) {
  if (preference === 'cpu' && backends.includes('cpu')) return 'cpu';
  return backends.find(backend => backend !== 'cpu') ?? backends[0];
}

export function selectStemModel(models, previous) {
  if (models.some(model => model.id === previous)) return previous;
  return (models.find(model => ['CUDA', 'Metal'].includes(model.backend)) ?? models[0])?.id ?? '';
}
