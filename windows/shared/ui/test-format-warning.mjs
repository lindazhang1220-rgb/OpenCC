import assert from 'node:assert/strict';
import { formatWarnings, localizeFormatWarnings } from './src/format-warning.mjs';
import { createUiTranslator } from './src/ui-locale.mjs';
const locale = uiLocale => createUiTranslator({ source: 'subtitle-edit', resolution: 'native-culture', uiLocale });
const formatWarning = (...args) => localizeFormatWarnings(formatWarnings(...args), locale('zh')).join('');
const snapshot={outputFormat:{name:'SRT',capabilities:{speakerLabels:'unsupported',styles:'unsupported'}},metadataPresence:{speakerLabels:true,styles:true}};
assert.match(formatWarning('Subtitle Edit',snapshot,null,'translate'),/SRT无法保存说话人标签、样式/);
assert.match(formatWarning('Subtitle Edit',snapshot,{segments:[{speaker_id:'A'}]},'generate'),/SRT无法保存说话人标签/);
assert.match(formatWarning('Subtitle Edit',snapshot,{segments:[{}]},'generate'),/无法确认结果是否包含样式/);
assert.equal(formatWarning('AutoSubs',snapshot,{segments:[{speaker_id:'A'}]},'generate'),'');
assert.match(formatWarning('Subtitle Edit',{metadataPresence:{styles:true}},null,'translate'),/无法确认当前格式能否保存样式/);
assert.equal(formatWarning('Subtitle Edit',{outputFormat:{name:'ASS',capabilities:{speakerLabels:'supported',styles:'supported'}},metadataPresence:{speakerLabels:true,styles:true}},null,'translate'),'');
assert.match(formatWarning('Subtitle Edit',{outputFormat:{name:'SRT',capabilities:{speakerLabels:'unsupported',styles:'unsupported'}},metadataPresence:{speakerLabels:null,styles:false}},null,'translate'),/无法确认结果是否包含说话人标签/);
console.log('Actual metadata, unsupported and unknown format capabilities verified without changing save behavior.');

const messages = formatWarnings('Subtitle Edit', snapshot, { segments: [{ speaker_id: 'A' }] }, 'generate');
const english = localizeFormatWarnings(messages, locale('en'));
assert.deepEqual(english, [
  'SRT cannot save Speaker labels.',
  'Unable to confirm whether the result includes Styles. Check when saving.',
  'When saving in Subtitle Edit, select a format that supports Speaker labels and Styles.'
]);
assert(localizeFormatWarnings(messages, locale('ar')).every(message => !/\p{Script=Han}/u.test(message)));
