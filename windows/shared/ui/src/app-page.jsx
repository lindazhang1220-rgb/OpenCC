import React, { useState } from 'react';
import { AppIcon } from './app-icons.jsx';
import { AppSettings } from './app-settings.jsx';
import { WorkspaceHomeButton } from './workspace-entry.jsx';
import { readUiLocalePreference, uiLocalePreferenceKey } from './ui-locale.mjs';

export function useInterfaceLanguage(workspace) {
  const key = workspace === 'live' ? 'opencc.live.ui-language.v1' : uiLocalePreferenceKey;
  const [uiLocale, setUiLocale] = useState(() => readUiLocalePreference(key));
  function updateUiLocale(value) {
    setUiLocale(value);
    try { globalThis.localStorage?.setItem(key, value); }
    catch { /* Keep the choice active for this window. */ }
  }
  return [uiLocale, updateUiLocale];
}

export function OpenCCPage({ title, subtitle, locale, dir, hostUiLocale, settings, Settings = AppSettings, homeDisabled, beforeHome, children }) {
  return <main lang={locale} dir={dir} data-host-ui-locale={hostUiLocale}>
    <header>
      <div className="mark">O</div>
      <div><h1>{title}</h1>{subtitle && <p>{subtitle}</p>}</div>
      <WorkspaceHomeButton locale={locale} disabled={homeDisabled} beforeHome={beforeHome} />
      <Settings {...settings} />
    </header>
    {children}
  </main>;
}

export function SelectField({ label, icon, children, selectRef, ...selectProps }) {
  return <label className={icon ? "app-icon-field" : undefined}>{label}{icon && <AppIcon icon={icon} />}<select ref={selectRef} {...selectProps}>{children}</select></label>;
}

// Offline and Live share the form. Runtime-specific backend IDs stay outside
// the select value so switching devices still follows OpenCC's CPU / GPU preference.
export function ProcessingFields({ t, backends, device, onDevice, disabled, language, onLanguage,
  languageDisabled = disabled, children, deviceHint, languageFirst = false }) {
  const accelerators = backends.filter(value => value === 'cuda' || value === 'metal');
  const gpuName = accelerators.map(value => value === 'metal' ? 'Metal' : 'CUDA').join(', ') || deviceHint;
  const unavailable = t('（不可用）');
  const languageField = <SelectField label={t('源语言')} value={language} onChange={onLanguage} disabled={languageDisabled}>
      {children}
    </SelectField>;
  return <>
    {languageFirst && languageField}
    <SelectField label={t('设备')} value={device} onChange={onDevice} disabled={disabled}>
      {!device && <option value="" disabled>{t('选择推理设备')}</option>}
      <option value="cpu" disabled={!backends.includes('cpu')}>CPU{!backends.includes('cpu') && unavailable}</option>
      <option value="gpu" disabled={!accelerators.length}>GPU{gpuName && ' (' + gpuName + ')'}{!accelerators.length && unavailable}</option>
    </SelectField>
    {!languageFirst && languageField}
  </>;
}
