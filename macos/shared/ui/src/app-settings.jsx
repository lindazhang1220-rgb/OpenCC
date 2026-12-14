import React from 'react';
import { AppSettings as SharedAppSettings } from '../../../../windows/shared/ui/src/app-settings.jsx';
import { ResourceSources } from './resource-sources.jsx';
import { uiLocaleOptions } from './ui-locale.mjs';
import { version } from '../src-tauri/tauri.conf.json';

export function AppSettings(props) {
  return <SharedAppSettings {...props} appVersion={version} locales={uiLocaleOptions} OfflineSources={ResourceSources} />;
}
