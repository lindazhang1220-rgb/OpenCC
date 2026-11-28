// Keep unknown metadata explicit; format guidance concerns only unconfirmed saving support.
const capabilities=new Set(['supported','unsupported','unknown']);
export function formatWarnings(source, snapshot, transcript, mode) {
  if (source !== 'Subtitle Edit') return [];
  const rows=transcript?.segments;
  const generatedSpeaker=Array.isArray(rows)?rows.some(row=>typeof row?.speaker_id==='string'&&row.speaker_id.trim().length>0):null;
  const presence=mode==='translate'?snapshot?.metadataPresence:{speakerLabels:generatedSpeaker,styles:null};
  const format=snapshot?.outputFormat;
  const name=typeof format?.name==='string'&&format.name.trim()?format.name.trim():'当前格式';
  const unsupported=[],unknown=[],unknownPresence=[],formatRisks=[];
  for(const [key,label] of [['speakerLabels','说话人标签'],['styles','样式']]){
    const reported=format?.capabilities?.[key];
    const cap=capabilities.has(reported)?reported:'unknown';
    if(presence?.[key]!==true){if(presence?.[key]!==false){unknownPresence.push(label);if(cap!=='supported')formatRisks.push(label);}continue;}
    if(cap==='unsupported'){unsupported.push(label);formatRisks.push(label);}
    if(cap==='unknown'){unknown.push(label);formatRisks.push(label);}
  }
  const messages = [];
  if (unsupported.length) messages.push({ key: '{0}无法保存{1}。', name, labels: unsupported });
  if (unknown.length) messages.push({ key: '无法确认{0}能否保存{1}。', name, labels: unknown });
  if (unknownPresence.length) messages.push({ key: '无法确认结果是否包含{0}，保存时请核对。', labels: unknownPresence });
  if (formatRisks.length) messages.push({ key: '请在 Subtitle Edit 原生保存时选择支持{0}的格式。', labels: formatRisks });
  return messages;
}

export function localizeFormatWarnings(warnings, { t, locale }) {
  if (!warnings.length) return [];
  const list = new Intl.ListFormat(locale);
  return warnings.map(({ key, name, labels }) => {
    const items = locale.startsWith('zh') ? labels.map(t).join('、') : list.format(labels.map(t));
    const args = name === undefined ? [items] : [t(name), items];
    return t(key).replace(/\{([01])\}/g, (_, index) => args[Number(index)]);
  });
}
