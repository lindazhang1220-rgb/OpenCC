export const PREVIEW_PAGE_SIZE = 20;

function asMilliseconds(seconds) {
  if (typeof seconds !== 'number' && (typeof seconds !== 'string' || !seconds.trim())) return null;
  const milliseconds = Math.round(Number(seconds) * 1000);
  return Number.isSafeInteger(milliseconds) && milliseconds >= 0 && Number(seconds) >= 0
    ? milliseconds : null;
}

export function parsePreviewPosition(input) {
  const value = input.trim().normalize('NFKC').replace(/[٠-٩۰-۹]/g, digit => String(digit.charCodeAt(0) & 15));
  const parts = value.split(':');
  if (parts.length > 3 || !parts.slice(0, -1).every(part => /^\d+$/.test(part))
      || !/^\d+(?:\.\d{1,3})?$/.test(parts.at(-1))) return null;
  if (parts.length > 1 && Number(parts.at(-1)) >= 60 || parts.length === 3 && Number(parts[1]) >= 60) return null;
  return asMilliseconds(parts.reduce((seconds, part) => seconds * 60 + Number(part), 0));
}

export function formatPreviewTimestamp(seconds) {
  const milliseconds = asMilliseconds(seconds);
  if (milliseconds === null) return '—';
  const totalSeconds = Math.floor(milliseconds / 1000);
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = String(Math.floor(totalSeconds / 60) % 60).padStart(2, '0');
  const remainder = String(totalSeconds % 60).padStart(2, '0');
  const fraction = String(milliseconds % 1000).padStart(3, '0');
  return `${hours ? `${hours}:` : ''}${minutes}:${remainder}.${fraction}`;
}

export function findPreviewCue(rows, positionMs) {
  let active = null;
  let next = null;
  let last = null;
  rows.forEach((cue, index) => {
    const start = asMilliseconds(cue.start);
    const end = asMilliseconds(cue.end);
    if (start === null || end === null || end < start) return;
    const entry = {index, start};
    if (start <= positionMs && (positionMs < end || start === positionMs)
        && (!active || start > active.start)) active = entry;
    if (start > positionMs && (!next || start < next.start)) next = entry;
    if (!last || start > last.start) last = entry;
  });
  return (active || next || last)?.index ?? null;
}
