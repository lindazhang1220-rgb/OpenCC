import React from 'react';

// AutoSubs uses Lucide at 16px on a 24-unit grid. Accessible names belong
// to the controls, including icon-only buttons. Import only the used glyphs.
export {
  ArrowRight, House, TextCursorInput, Settings, X, Languages, Folder, FolderOpen, FolderSearch, RotateCcw, ArrowUpDown, Lock, LockOpen, Contrast, Expand, ZoomIn, ZoomOut,
  RefreshCw, Blocks, ScanSearch, AudioLines, Cpu, Layers, Check,
  FileVideo, Link2, Copy, Save, Upload, ChevronDown, SlidersHorizontal, Captions, Settings2, AudioWaveform, Send,
} from 'lucide-react';

export function AppIcon({ icon: Icon }) {
  return <Icon size={16} strokeWidth={2} aria-hidden="true" focusable="false" />;
}

// Adapted from AutoSubs ui/icons/download.tsx (see licenses/AutoSubs-LICENSE).
// Keep the arrow separate for its small hover movement without a motion runtime.
export function Download(props) {
  const { size, ...svg } = props;
  return <svg {...svg} className="app-download" fill="none" width={size} height={size}
    viewBox="0 0 24 24" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
    <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
    <g><polyline points="7 10 12 15 17 10" /><line x1="12" x2="12" y1="15" y2="3" /></g>
  </svg>;
}
