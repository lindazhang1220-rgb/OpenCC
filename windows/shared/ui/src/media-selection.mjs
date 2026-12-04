export function parseMediaSelection(track,start,end){
  const number=track === "" ? 0 : Number(track);
  if(track !== "" && (!/^\d+$/.test(String(track))||!Number.isInteger(number)||number<0||number>256))throw Error('请输入 0 到 256 的音轨编号');
  const ms=(value,optional)=>{
    if(optional&&value==='')return null;
    if(!/^\d+(?:\.\d{1,3})?$/.test(String(value)))throw Error('时间请输入秒，最多三位小数');
    const result=Math.round(Number(value)*1000);if(!Number.isSafeInteger(result))throw Error('时间超出范围');return result;
  };
  const begin=ms(start,false),finish=ms(end,true);if(finish!==null&&finish<=begin)throw Error('结束时间必须晚于开始时间');
  return {audioTrack:Math.max(0,number-1),clipStartMs:begin,clipEndMs:finish};
}
