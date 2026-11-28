// Version-scoped entry. Keep the original host controls and do not cover them.
export function createEntry(document,open,{report=()=>{}}={}){
  if(!document||typeof open!=='function')throw new TypeError('invalid entry arguments');
  let button=null,style=null,current=null,observer=null,scheduled=false,disposed=false,reported=0;
  const mark=bit=>{if(!(reported&bit)){reported|=bit;try{report(bit);}catch{}}};
  const remove=()=>{if(button?.parentNode)button.parentNode.removeChild(button);button=null;};
  function schedule(){
    if(scheduled||disposed)return;scheduled=true;
    const view=document.defaultView;const enqueue=view?.requestAnimationFrame?.bind(view)??(fn=>setTimeout(fn,0));
    enqueue(()=>{scheduled=false;if(!disposed&&current)mount();});
  }
  function watch(){
    if(observer||!document.documentElement)return;
    const Watcher=document.defaultView?.MutationObserver;
    if(Watcher){observer=new Watcher(schedule);observer.observe(document.documentElement,{childList:true,subtree:true});}
  }
  function mount(){
    try{
      watch();
      const headers=document.querySelectorAll('div.flex.h-12.shrink-0.items-center.justify-between');
      mark(headers.length===0?1<<22:headers.length===1?1<<24:1<<23);
      let parent=null,anchor=null;
      if(headers.length===1){
        const groups=headers[0].querySelectorAll(':scope > div.flex.shrink-0.items-center');
        mark(groups.length===0?1<<25:groups.length===1?1<<27:1<<26);
        if(groups.length===1)parent=groups[0];
      }
      // Fallback uses the pinned release's visible Settings icon rather than
      // assuming a particular header class or the time the header appears.
      if(!parent){
        const settings=[...document.querySelectorAll('button[aria-label]')].filter(item=>{
          if(!item.querySelector('svg.lucide-settings'))return false;
          const rect=item.getBoundingClientRect(),style=document.defaultView?.getComputedStyle?.(item);
          return rect.width>0&&rect.height>0&&rect.top>=0&&rect.top<96&&style?.visibility!=='hidden'&&style?.display!=='none';
        });
        if(settings.length===1){anchor=settings[0];parent=anchor.parentElement;mark(1<<28);}
      }
      if(!parent){remove();return false;}
      if(!button){
        if(!style){
          style=document.createElement('style');
          style.textContent=`button[data-opencc-entry="true"]{display:inline-flex;align-items:center;justify-content:center;height:2rem;padding:0 .75rem;border:1px solid currentColor;border-color:color-mix(in srgb,currentColor 35%,transparent);border-radius:.375rem;background:transparent;background:color-mix(in srgb,currentColor 6%,transparent);color:inherit;font:inherit;font-size:.875rem;font-weight:500;line-height:1;cursor:pointer;transition:background-color 120ms,border-color 120ms}button[data-opencc-entry="true"]:hover{background:color-mix(in srgb,currentColor 13%,transparent);border-color:color-mix(in srgb,currentColor 52%,transparent)}button[data-opencc-entry="true"]:active{background:color-mix(in srgb,currentColor 20%,transparent)}button[data-opencc-entry="true"]:focus-visible{outline:2px solid currentColor;outline-offset:2px}`;
          document.head.appendChild(style);
        }
        button=document.createElement('button');button.type='button';button.textContent='OpenCC';button.setAttribute('aria-label','Open OpenCC');
        button.setAttribute('data-opencc-entry','true');
        button.className='inline-flex h-8 items-center justify-center rounded-md px-2 text-sm hover:bg-accent hover:text-accent-foreground';
        // The host clears its selected cue on document mousedown outside its list.
        // Opening our own entry must preserve that exact current selection.
        button.addEventListener('mousedown',event=>{event.preventDefault();event.stopPropagation();});
        button.addEventListener('click',()=>{if(current)open(current);});
      }
      if(button.parentNode!==parent){if(anchor)parent.insertBefore(button,anchor);else parent.appendChild(button);}
      mark(1<<20);
      return true;
    }catch{mark(1<<29);remove();return false;}
  }
  return {update(context){current=context;if(!context){remove();return false;}return mount();},dispose(){disposed=true;current=null;observer?.disconnect();remove();style?.parentNode?.removeChild(style);style=null;}};
}
