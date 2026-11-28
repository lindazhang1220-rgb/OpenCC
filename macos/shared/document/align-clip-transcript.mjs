// Convert worker-relative timestamps once, after matching the preparation receipt
// to the worker's original normalized-audio identity. Input is never mutated.
export function validatePreparedBinding(transcript,prepared,expectedSession,expectedSource,expectedTimeBase='normalized-input-relative'){
  const id=transcript?.inputIdentity;
  if(transcript?.timeBase!==expectedTimeBase||!id||!prepared||
     id.sourceSessionId!==expectedSession||prepared.sourcePath!==expectedSource||
     id.normalizedWavPath!==prepared.normalizedWavPath||id.normalizedSha256!==prepared.normalizedSha256||
     id.audioTrack!==prepared.audioTrack||id.clipStartMs!==prepared.clipStartMs||id.clipEndMs!==prepared.clipEndMs||
     !Number.isSafeInteger(id.clipStartMs)||id.clipStartMs<0||!Number.isSafeInteger(id.audioTrack)||id.audioTrack<0||
     !(id.clipEndMs===null||(Number.isSafeInteger(id.clipEndMs)&&id.clipEndMs>id.clipStartMs))||
     !/^[0-9a-f]{64}$/.test(id.normalizedSha256)||!/^[0-9a-f]{64}$/.test(prepared.sourceSha256)||!Array.isArray(transcript.segments)||!Array.isArray(transcript.originalSegments))throw Error('Prepared audio identity differs');
  return id;
}
export function alignClipTranscript(transcript,prepared,expectedSession,expectedSource){
  const id=validatePreparedBinding(transcript,prepared,expectedSession,expectedSource);
  const offset=id.clipStartMs/1000;
  function seconds(value){
    if(typeof value==='string'&&/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(value.trim()))value=Number(value);
    if(typeof value!=='number'||!Number.isFinite(value))throw Error('Invalid relative timing');
    return value;
  }
  function shift(segment){
    if(!segment)throw Error('Invalid relative subtitle timing');const start=seconds(segment.start),end=seconds(segment.end);
    if(start<0||end<start)throw Error('Invalid relative subtitle timing');
    const row={...segment,start:start+offset,end:end+offset};
    if(segment.words!==undefined){if(!Array.isArray(segment.words))throw Error('Invalid subtitle words');row.words=segment.words.map(word=>{
      if(!word)throw Error('Invalid relative word timing');const wordStart=seconds(word.start),wordEnd=seconds(word.end);
      if(wordStart<0||wordEnd<wordStart)throw Error('Invalid relative word timing');
      return {...word,start:wordStart+offset,end:wordEnd+offset};
    });}
    return row;
  }
  return {...transcript,segments:transcript.segments.map(shift),originalSegments:transcript.originalSegments.map(shift),timeBase:'source-media-absolute'};
}
