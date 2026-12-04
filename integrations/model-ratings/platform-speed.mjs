// The reference RTF is native inference time divided by the measured input duration.
// Each entry names the measured profile used as the platform reference.
import measured from './platform-rtf.json' with { type: 'json' };

// Halfway points between the former half-star bands retain the original scale
// while leaving room to distinguish fast models above the old top threshold.
const anchors = [[0, 5], [0.025, 4.75], [0.05, 4.25], [0.1, 3.75],
  [0.2, 3.25], [0.35, 2.75], [0.5, 2.25], [1, 1.75], [2, 1.25]];

export function speedFromRtf(rtf) {
  if (!Number.isFinite(rtf) || rtf <= 0) return null;
  for (let i = 1; i < anchors.length; i++) {
    const [right, low] = anchors[i];
    if (rtf <= right) {
      const [left, high] = anchors[i - 1];
      return high + (low - high) * (rtf - left) / (right - left);
    }
  }
  return 1 + 0.5 / rtf;
}

export function platformSpeed(profile) {
  if (!profile?.accepted || profile.product_available === false) return null;
  const platform = profile.platform + '/' + profile.backend;
  const entry = measured[platform]?.[profile.model_id];
  if (entry) return {value: speedFromRtf(entry.rtf), rtf: entry.rtf, route: entry.route, platform};
  const measuredHere = profile.runtime_speed_reference?.values?.find(row =>
    row.measurement?.selected_backend_measured === true &&
    row.measurement.reference_backend === profile.backend &&
    row.measurement.selected_backend === profile.backend && speedFromRtf(row.measurement.rtf) !== null);
  if (!measuredHere) return null;
  const {rtf, run_id: route} = measuredHere.measurement;
  return {value: speedFromRtf(rtf), rtf, route, platform};
}

