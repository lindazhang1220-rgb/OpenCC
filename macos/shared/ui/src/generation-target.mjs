// SE generation requires the owner's explicitly declared transactional target.
// Other hosts retain their existing destination order.
export function generationTarget(source,capabilities){
 if(source==='Buzz')return capabilities?.createNewDocument===true?'new-document':null;
 if(source==='Subtitle Edit')return capabilities?.currentNewDocument===true?'current-new-document':null;
 return capabilities?.createNew?'new':capabilities?.createNewDocument?'new-document':capabilities?.createNewWindow?'new-window':null;
}

export function automaticGenerationTarget(source,capabilities){
 if(source==='Buzz'||capabilities?.safeAutoApply!==true)return null;
 if(source==='Subtitle Edit')return generationTarget(source,capabilities);
 return capabilities.createNew?'new':null;
}
