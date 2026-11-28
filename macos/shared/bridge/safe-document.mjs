import {prepareNewTranscript} from '../document/translate-transaction.mjs';
const clone=value=>JSON.parse(JSON.stringify(value));
function wordsFor(cue){
  const text=cue.text.trim(),lines=text.split('\n');
  const words=Array.isArray(cue.words)&&cue.words.length?clone(cue.words):[...text.matchAll(/(\s*\S+)/g)].map((m,i,all)=>({word:m[0],start:Number((Number(cue.start)+i*(Number(cue.end)-Number(cue.start))/all.length).toFixed(3)),end:Number((Number(cue.start)+(i+1)*(Number(cue.end)-Number(cue.start))/all.length).toFixed(3)),line_number:0}));
  let wordIndex=0;
  for(let line=0;line<lines.length;line++)for(let i=0;i<lines[line].trim().split(/\s+/).filter(Boolean).length&&wordIndex<words.length;i++){words[wordIndex]={...words[wordIndex],line_number:line};wordIndex++;}
  while(wordIndex<words.length){words[wordIndex]={...words[wordIndex],line_number:Math.max(0,lines.length-1)};wordIndex++;}
  return words;
}
function hostRows(rows,preserve){return rows.map((cue,id)=>preserve.has(id)?clone(cue):({id,start:Number(cue.start),end:Number(cue.end),text:cue.text.trim(),...(cue.speaker_id?{speaker_id:cue.speaker_id}:{}),words:wordsFor(cue)}));}
export function prepareHostDocument(result,media,operationId,sessionId,now=new Date(),markIn=0,preserveIndices=[]){
  if(!/^[a-zA-Z0-9_-]{1,128}$/.test(operationId)||!/^[a-zA-Z0-9_-]{1,64}$/.test(sessionId))throw Error('invalid document identity');
  if(media?.mode!=='file'||typeof media.filePath!=='string'||!media.filePath)throw Error('invalid media');
  const transcript=prepareNewTranscript(result),filename=`opencc-${sessionId}-${operationId}.json`;
  if(!Array.isArray(preserveIndices)||new Set(preserveIndices).size!==preserveIndices.length||preserveIndices.some(i=>!Number.isInteger(i)||i<0||i>=transcript.segments.length||i>=transcript.originalSegments.length))throw Error('invalid preserved rows');
  const preserve=new Set(preserveIndices);
  const sourceFileName=media.filePath.split(/[\\/]/).pop()||'media',createdAt=now.toISOString(),transcriptId=`opencc-${sessionId}-${operationId}`;
  const metadata={transcriptId,sourceType:'standalone',displayName:sourceFileName.replace(/\.[^/.\\]+$/,''),createdAt,sourceFilePath:media.filePath,sourceFileName,...(markIn===null?{}:{markIn})};
  return {filename,transcriptId,createdAt,language:transcript.language,metadata,sourceType:'standalone',sourceFilePath:media.filePath,sourceFileName,...(markIn===null?{}:{mark_in:markIn}),speakers:clone(transcript.speakers??[]),originalSegments:hostRows(transcript.originalSegments,preserve),segments:hostRows(transcript.segments,preserve)};
}
