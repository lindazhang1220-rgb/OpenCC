import fs from 'node:fs';
const base = new URL('./', import.meta.url);
const locales = JSON.parse(fs.readFileSync(new URL('setup-locales.json', base), 'utf8'));
const fields = Object.keys(locales[0]).filter(key => key !== 'nsis' && key !== 'name');
const lines = ['; Generated from setup-locales.json by build-language-include.mjs.'];
for (const entry of locales) lines.push('!insertmacro MUI_LANGUAGE "' + entry.nsis + '"');
for (const entry of locales) {
  for (const key of fields) {
    const value = entry[key];
    if (!value || /["$\r\n]/.test(value)) throw new Error('Invalid ' + entry.locale + ' ' + key);
    lines.push('LangString OC_' + key + ' ${LANG_' + entry.nsis.toUpperCase() + '} "' + value + '"');
  }
}
fs.writeFileSync(new URL('windows/InstallerLanguages.nsh', base), '\uFEFF' + lines.join('\n') + '\n');
