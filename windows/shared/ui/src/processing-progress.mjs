// Use measured work or estimates explicitly reported by the downloader.
const count=n=>Number.isSafeInteger(n)&&n>=0;
const total=(done,all)=>count(done)&&count(all)&&all>0&&done<=all;
const roles={asr:'识别模型',align:'对齐模型',mt:'翻译模型',vad:'语音检测',diar:'说话人模型',lid:'语言识别'};
const phases={preparing:'准备资源',checking:'检查资源',download:'下载资源',downloading:'下载资源',loading:'加载模型',recognizing:'语音识别',copying:'复制资源',copy:'复制资源',extracting:'解压资源',unpacking:'解压资源',verifying:'校验资源',detecting:'检测语音区段',registering:'登记资源'};
const stages={transcribe:'语音识别',align:'时间轴对齐',translate:'字幕翻译'};
const stageCount={transcribe:'已识别',align:'已对齐',translate:'已翻译'};
export function createProcessingProgress(requestId,kind='generate',cueTotal=null){
  return {requestId,kind,cueTotal:count(cueTotal)?cueTotal:null,cancelled:false,hasFeedback:false,activeResource:null,pipelineStage:null,label:kind==='translate'?'准备翻译字幕':'准备处理',detail:'',metric:null,segments:{transcribe:new Set(),align:new Set(),translate:new Set()},cues:new Set(),files:new Map()};
}
function bytes(n){return n>=1048576?`${(n/1048576).toFixed(1)} MB`:n>=1024?`${(n/1024).toFixed(1)} KB`:`${n} B`;}
function metric(done,all,label,estimated=false){return total(done,all)?{done,total:all,percent:100*done/all,label,estimated}:null;}
// Live and offline use the same file counters, byte units, provider names
// and phase vocabulary. A transfer metric belongs to the current file only.
export function preparationProgress(activity, t=value=>value) {
  if (!activity) return {metric:null,detail:'',percent:''};
  const {phase,bytesDone,bytesTotal,fileIndex,fileCount,download}=activity;
  const transfer=phase==='download'||phase==='downloading'||!phase;
  // A worker starts with a cache probe before it has opened any URL.
  // A cache hit can also end with all bytes satisfied, without a download.
  const waiting=transfer && ['opening','switching','retrying'].includes(download?.state);
  const checking=transfer && (download?.state==='comparing' ||
    (activity.status && !download?.state && phase && activity.stage==='model'));
  const measured=!(checking || waiting);
  const progress=acceptProcessingFrame(createProcessingProgress('live'),{kind:'resource',activity:{
    phase:checking?'checking':waiting?'preparing':phase||'download',
    bytesDone:measured?bytesDone:null, bytesTotal,
    fileIndex,fileCount,
    download:transfer && !checking ? {
      provider:download?.provider,
      previousProvider:download?.previousProvider,
      rateBytesPerSecond:measured?download?.rateBytesPerSecond:null
    } : null,
  }});
  const label=checking?'检查资源':waiting?'准备资源':transfer?'下载资源':progress.label;
  const percent=progress.metric ? Math.floor(progress.metric.percent)+'%' : '';
  const part=total(fileIndex,fileCount) && fileIndex>0 && fileCount>1
    ? t(`当前文件 ${fileIndex}/${fileCount}`) : '';
  const size=measured && count(bytesDone) ? bytes(bytesDone)+(total(bytesDone,bytesTotal)?' / '+bytes(bytesTotal):'') : '';
  return {label,metric:progress.metric,detail:processingDetail(progress,t),percent,part,size};
}
function resourceFilename(value) {
  if(typeof value!=='string'||!/^[-\w.]+(?:\/[-\w.]+)*$/.test(value))return null;
  const name=value.split('/').at(-1);
  return name==='.'||name==='..'?null:name;
}
function reportTransfer(a,next,details) {
  const names={huggingface:'Hugging Face',modelscope:'ModelScope'};
  const transport=a.download;
  const current=names[transport?.provider];
  const previous=names[transport?.previousProvider];
  if(current) {
    details.push(previous ? previous+' → '+current : current);
    if(transport.state==='comparing') details.push('检查资源');
    if(transport.state==='retrying') details.push('请检查资源后重试。');
  }
  const speed=transport?.rateBytesPerSecond ?? a.downloadRate;
  if(typeof speed==='number' && Number.isFinite(speed) && speed>=0) details.push(bytes(speed)+'/s');
  if(count(a.bytesDone)){
    details.push(total(a.bytesDone,a.bytesTotal)?bytes(a.bytesDone)+' / '+bytes(a.bytesTotal):'已处理 '+bytes(a.bytesDone));
    const action=phases[a.phase==='verify'?'verifying':a.phase];
    next.metric=metric(a.bytesDone,a.bytesTotal,action || '当前文件');
  }
}

function progressLabel(frame){
  const message=typeof frame.message==='string'?frame.message:'';
  if(message.startsWith('progressSteps.release.'))return '释放处理资源';
  if(message==='progressSteps.translate')return '字幕翻译';
  if(message.endsWith('.loading'))return '加载模型';
  return {prepare:'准备媒体与资源',analyze:'分析语音',transcribe:'语音识别',refine:'时间轴对齐',finish:'整理处理结果'}[frame.phase]??'正在处理';
}
export function acceptProcessingFrame(previous,frame){
  if(!previous||previous.cancelled||!frame||typeof frame!=='object')return previous;
  let next={...previous,hasFeedback:true,detail:'',detailParts:[],segmentCounter:null,labelParts:null,labelSuffix:'',metric:null,activeResource:null};
  if(frame.kind==='accepted'){next.label='任务已启动，正在准备';return next;}
  if(frame.kind==='progress'){
    const scope=typeof frame.message==='string'&&frame.message.startsWith('progressSteps.release.')?'release':frame.message==='progressSteps.translate'?'translate':({prepare:'prepare',analyze:'analyze',transcribe:'transcribe',refine:'align',finish:'finish'}[frame.phase]??null);
    // Generic preparation callbacks also accompany each resource byte update.
    // Retain active precise feedback until completion or a real stage change.
    if(previous.activeResource&&(scope===null||scope==='prepare'||scope===previous.activeResource.scope))return previous;
    next.label=progressLabel(frame);
    // These worker messages report completed regions or cues, or a stage boundary.
    // Preparation of unspecified resources can also emit synthetic percentages.
    const measured = ["progressSteps.transcribe", "progressSteps.refine", "progressSteps.translate"].includes(frame.message);
    const boundary = ["progressSteps.prepare.read", "progressSteps.analyze"].includes(frame.message) || scope === "release";
    if (measured || (boundary && (frame.percent === 0 || frame.percent === 100))) {
      next.metric=metric(frame.percent,100,"当前阶段");
    }
    if(frame.message==='progressSteps.translate')next.pipelineStage='translate';
    else if(frame.phase==='refine')next.pipelineStage='align';
    else if(frame.phase==='transcribe')next.pipelineStage='transcribe';
    return next;
  }
  if(frame.kind==='mediaDownload'){
    const a=frame.activity;
    if(!a||typeof a!=='object')return previous;
    const phases={preparing:'准备资源',opening:'准备资源',resolving:'准备媒体与资源',
      'checking-connection':'连接视频站点',extracting:'读取视频信息',
      'downloading-tools':'下载资源','extracting-tools':'解压资源','verifying-tools':'校验资源',download:'下载视频',downloading:'下载视频',merging:'合并音视频',verifying:'校验资源',
      waiting:'正在处理',complete:'整理处理结果',ready:'整理处理结果'};
    next.labelParts=[phases[a.phase]??'准备媒体与资源',resourceFilename(a.assetId)].filter(Boolean);
    next.label=next.labelParts.join(' · ');
    next.detailParts=[];
    reportTransfer({
      bytesDone:a.downloadedBytes,bytesTotal:a.totalBytes,downloadRate:a.speedBytesPerSecond,
      download:a.source ? {provider:a.source,previousProvider:a.previousSource,state:a.state,rateBytesPerSecond:a.speedBytesPerSecond} : null,
    },next,next.detailParts);
    if (a.phase === "downloading" && count(a.streamDownloadedBytes)) {
      const label = {video:"视频流", audio:"音频流"}[a.streamKind] ?? "媒体流";
      next.metric = metric(a.streamDownloadedBytes,a.streamTotalBytes,label,a.streamTotalEstimated === true)
        ?? metric(a.streamFragmentsDone,a.streamFragmentsTotal,label,true);
    } else if (a.phase === "merging") {
      next.metric = metric(a.mediaTimeUs,a.mediaDurationUs,"当前阶段",true);
    }
    next.activeResource={phase:a.phase,scope:"prepare"};
    next.detail=next.detailParts.join(' · ');
    return next;
  }
  if(frame.kind==='resource'){
    const a=frame.activity;if(!a||typeof a!=='object'||a.nativeTiming||a.phase==='native-run')return previous;
    if(a.phase==='loading'&&a.role==='align')next.pipelineStage='align';
    if(a.phase==='loading'&&a.role==='mt')next.pipelineStage='translate';
    next.labelParts=[phases[a.phase==='verify'?'verifying':a.phase]??'处理资源',roles[a.role]].filter(Boolean);
    const details=[];
    if(a.phase==='download'||a.phase==='downloading'){
      const model=resourceFilename(a.modelId),file=resourceFilename(a.assetId);
      if(model||file)next.labelParts.push(model||file);
      if(model&&file&&file!==model)details.push(file);
    }
    next.label=next.labelParts.join(' · ');
    if(count(a.unitsDone)){
      const unit={region:'段语音',file:'个文件',cue:'条字幕'}[a.unit]??'项';
      details.push(total(a.unitsDone,a.unitsTotal)?`已完成 ${a.unitsDone}/${a.unitsTotal} ${unit}`:`已完成 ${a.unitsDone} ${unit}`);
      next.metric=metric(a.unitsDone,a.unitsTotal,'当前阶段');
    }
    reportTransfer(a,next,details);
    if(a.fileIndex>0 && total(a.fileIndex,a.fileCount))details.push(`当前文件 ${a.fileIndex}/${a.fileCount}`);
    if(a.status==='complete'&&typeof a.assetId==='string'&&a.assetId&&count(a.fileCount)&&a.fileCount>0){
      const key=JSON.stringify([a.modelId,a.role,a.phase,a.attempt]);
      const files=previous.files,finished=files.get(key)??new Set();finished.add(a.assetId);files.set(key,finished);
      // Keep only recent phase groups; neither audio nor subtitle text is held.
      if(files.size>128)files.delete(files.keys().next().value);
      next.files=files;
      next.metric ??= metric(finished.size,a.fileCount,"当前阶段");
      if(finished.size<=a.fileCount)details.push(`已完成 ${finished.size}/${a.fileCount} 个文件`);
    }
    if(a.status==='failed')next.labelSuffix='：未完成，等待错误详情';
    else if(a.status==='cancelled')next.labelSuffix='：已取消，正在结束任务';
    else if(['complete','loaded','resolved'].includes(a.status))details.push('此阶段已完成，继续处理');
    next.label+=next.labelSuffix;
    const completed=['complete','loaded','resolved','failed','cancelled'].includes(a.status);
    if(!completed)next.activeResource={phase:a.phase,scope:a.phase==='loading'?({align:'align',mt:'translate',asr:'transcribe'}[a.role]??'prepare'):a.phase==='recognizing'?'transcribe':'prepare'};
    next.detailParts=details;next.detail=details.join(' · ');return next;
  }
  if(frame.kind==='segment'&&Object.hasOwn(stages,frame.stage)&&count(frame.index)){
    const seen=previous.segments[frame.stage];seen.add(frame.index);
    const order={transcribe:1,align:2,translate:3};
    if((order[previous.pipelineStage]??0)>order[frame.stage])return {...previous,hasFeedback:true};
    next.pipelineStage=frame.stage;next.label=stages[frame.stage];
    if(previous.pipelineStage===frame.stage && !previous.activeResource)next.metric=previous.metric;
    next.segmentCounter={stage:frame.stage,count:seen.size};next.detail=`${stageCount[frame.stage]} ${seen.size} 段`;return next;
  }
  if(frame.kind==='cue'&&typeof frame.cue?.id==='string'){
    const seen=previous.cues;seen.add(frame.cue.id);next.label='字幕翻译';
    next.detail=total(seen.size,previous.cueTotal)?`已翻译 ${seen.size}/${previous.cueTotal} 条字幕`:`已翻译 ${seen.size} 条字幕`;
    next.metric=metric(seen.size,previous.cueTotal,'当前翻译阶段');return next;
  }
  if(frame.kind==='result'||frame.kind==='terminal'){next.label='处理已返回，正在确认任务结束';return next;}
  return previous;
}
export function processingLabel(state,t=value=>value){
  if(!state)return '';
  return state.labelParts?state.labelParts.map(t).join(' · ')+t(state.labelSuffix??''):t(state.label);
}
const localizedSegmentCounter=(stage,n,t)=>`${t(stageCount[stage])} ${n} ${t('段语音')}`;
export function processingDetail(state,t=value=>value){
  if(!state)return '';
  if(state.segmentCounter)return localizedSegmentCounter(state.segmentCounter.stage,state.segmentCounter.count,t);
  return state.detailParts?.length?state.detailParts.map(t).join(' · '):t(state.detail);
}
export function processingCounters(state,t=value=>value){
  if(!state)return '';
  const rows=Object.keys(stages).filter(key=>state.segments[key].size>0).map(key=>localizedSegmentCounter(key,state.segments[key].size,t));
  if(state.cues.size)rows.push(t(`已翻译 ${state.cues.size} 条字幕`));
  return rows.join(' · ');
}
export function elapsedText(milliseconds){
  const seconds=Math.floor(Math.max(0,Number.isFinite(milliseconds)?milliseconds:0)/1000);
  return seconds>=3600?`${Math.floor(seconds/3600)}:${String(Math.floor(seconds/60)%60).padStart(2,'0')}:${String(seconds%60).padStart(2,'0')}`:`${Math.floor(seconds/60)}:${String(seconds%60).padStart(2,'0')}`;
}
