<script lang="ts">
 import {onMount,tick} from 'svelte'
 import {invoke} from '@tauri-apps/api/core'
 import {listen} from '@tauri-apps/api/event'
 import Search from '@lucide/svelte/icons/search'
 import ChevronUp from '@lucide/svelte/icons/chevron-up'
 import ChevronDown from '@lucide/svelte/icons/chevron-down'
 import Globe from '@lucide/svelte/icons/globe'
 import ChevronRight from '@lucide/svelte/icons/chevron-right'
 import SquarePen from '@lucide/svelte/icons/square-pen'
 import MessageCircleDashed from '@lucide/svelte/icons/message-circle-dashed'
 import ArrowLeft from '@lucide/svelte/icons/arrow-left'
 import ArrowRight from '@lucide/svelte/icons/arrow-right'
 import RotateCw from '@lucide/svelte/icons/rotate-cw'
 import UserRound from '@lucide/svelte/icons/user-round'
 import ArrowRightLeft from '@lucide/svelte/icons/arrow-right-left'
 import Copy from '@lucide/svelte/icons/copy'
 import MessagesSquare from '@lucide/svelte/icons/messages-square'
 import Terminal from '@lucide/svelte/icons/terminal'
 import Link from '@lucide/svelte/icons/link'
 import Trash2 from '@lucide/svelte/icons/trash-2'
 import X from '@lucide/svelte/icons/x'
 import PanelsTopLeft from '@lucide/svelte/icons/panels-top-left'
 import PanelTop from '@lucide/svelte/icons/panel-top'
 import PanelRight from '@lucide/svelte/icons/panel-right'
 import Maximize2 from '@lucide/svelte/icons/maximize-2'
 import Minimize2 from '@lucide/svelte/icons/minimize-2'
 import Minus from '@lucide/svelte/icons/minus'
 import Users from '@lucide/svelte/icons/users'
 import Settings from '@lucide/svelte/icons/settings'
 import Power from '@lucide/svelte/icons/power'
 import AppWindow from '@lucide/svelte/icons/app-window'
 import Plus from '@lucide/svelte/icons/plus'
 const icons={zoomOut:Minus,zoomReset:RotateCw,zoomIn:Plus,reader:Globe,new:SquarePen,temp:MessageCircleDashed,back:ArrowLeft,forward:ArrowRight,reload:RotateCw,profile:UserRound,move:ArrowRightLeft,copy:Copy,context:MessagesSquare,codex:Terminal,reference:Link,delete:Trash2,close:X,main:PanelsTopLeft,first:PanelTop,second:PanelRight,maximize:Maximize2,reset:Minimize2,hide:Minus,accounts:Users,settings:Settings,quit:Power,chatgpt:AppWindow}
 type Spec={language?:string,finder?:{title:string,account:string,owner:string,current:boolean}[],token:number,it?:boolean,dark:boolean,items:{text:string,icon:keyof typeof icons,group:string}[]}
 let menu=$state<Spec>(),body=$state<HTMLDivElement>(),active=0
 let query=$state('')
 import {translate} from './i18n'
 const t=(en:string,it:string)=>translate(menu?.language,en,it)
 const hint=$derived(t('Find a tab or profile','Cerca scheda o profilo'))
 const matches=$derived((menu?.finder??[]).map((tab,index)=>({...tab,index,base:2+4*index})).filter(tab=>
  (tab.account+' '+tab.title).toLowerCase().includes(query.trim().toLowerCase())))
 let more=$state(false)
 let pointer=$state(false)
 function movePointer(e:PointerEvent){
  if(!active||pointer||(!e.movementX&&!e.movementY))return
  pointer=true
  body?.focus({preventScroll:true})
 }
 const windowMenu=$derived(menu?.items.some(i=>i.icon==='settings'))
 const rows=$derived((menu?.items??[]).map((item,index)=>({...item,index})).filter(i=>{
  if(!windowMenu)return true
  const tab=['profile','move','copy','context','reference','close','delete'].includes(i.icon)
  return more?tab:!tab
 }))
 const zoomRows=$derived(rows.filter(item=>item.icon.startsWith('zoom')))
 const call=(action:string,token=0,value=-1)=>invoke<Spec|null>('menu_input',{action,token,value})
 function choose(index=-1){
  if(!active)return
  const token=active
  active=0
  void call('choose',token,index).then(()=>{if(menu?.token===token)menu=undefined})
 }
 async function load(){
  const next=await call('read')
  if(!next||next.token===menu?.token)return
  query=''
  menu=next
  await page(false)
 }
 async function page(detail:boolean){
  if(!menu)return
  const next=menu
  active=0
  pointer=false
  more=detail
  await tick()
  if(!body||menu?.token!==next.token)return
  body.scrollTop=0
  await call('show',next.token,next.finder?110+50*Math.min(next.finder.length,8):body.scrollHeight+2)
  if(menu?.token===next.token){
   active=next.token
   if(next.finder)body.querySelector('input')?.focus({preventScroll:true})
   else body.focus({preventScroll:true})
  }
 }
 function key(e:KeyboardEvent){
  if(menu?.finder){
   if(e.isComposing)return
   if(e.key==='Escape'){e.preventDefault();choose();return}
   if(e.key==='Enter'&&e.target instanceof HTMLInputElement){
    if(matches.length)choose(2+4*matches[0].index)
    return
   }
   if(e.key==='ArrowDown'||e.key==='ArrowUp'){
    e.preventDefault()
    const list=Array.from(body?.querySelectorAll<HTMLElement>('input,.pick')??[])
    const i=list.indexOf(document.activeElement as HTMLElement)
    list[(i+(e.key==='ArrowDown'?1:-1)+list.length)%list.length]?.focus()
   }
   return
  }
  if(!active)return
  if(e.key==='Escape'||e.key==='ArrowLeft'){
   if(more)void page(false)
   else choose()
   return
  }
  if(e.key==='ArrowRight'&&document.activeElement?.hasAttribute('data-more')){void page(true);return}
  if(!body||!['ArrowDown','ArrowUp','Home','End','Tab'].includes(e.key))return
  e.preventDefault()
  const list=Array.from(body.querySelectorAll('button'))
  const n=list.length,i=list.indexOf(document.activeElement as HTMLButtonElement)
  if(!n)return
  pointer=false
  const back=e.key==='ArrowUp'||(e.key==='Tab'&&e.shiftKey)
  const next=i<0?(back?n-1:0):(i+(back?-1:1)+n)%n
  list[e.key==='Home'?0:e.key==='End'?n-1:next].focus()
 }
 onMount(()=>{
  const ready=listen('menu-ready',load)
  void ready.then(load)
  return ()=>{void ready.then(off=>off())}
 })
</script>
<svelte:window onblur={()=>choose()} onkeydown={key} oncontextmenu={e=>e.preventDefault()}/>
{#snippet draw(Icon:typeof SquarePen)}<Icon/>{/snippet}
{#if menu}
 <div class={['shell','commands',{light:!menu.dark}]}>
  {#if menu.finder}
   <div class="finder" role="dialog" aria-label={hint} bind:this={body}>
    <label><Search/><input type="search" autocomplete="off" aria-label={hint} placeholder={hint} bind:value={query}/></label>
    <div class="matches">
     {#each matches as tab (tab.index)}
      <div class={['entry',{current:tab.current}]}>
       <button class="pick" aria-pressed={tab.current} title={tab.title} onclick={()=>choose(tab.base)}>
        <span>{tab.title}</span><small>{tab.account}{tab.owner?' · '+tab.owner:''}</small>
       </button>
       {#if !query&&matches.length>1}
        <button title={t('Move up','Sposta su')} disabled={!tab.index} onclick={()=>choose(tab.base+2)}><ChevronUp/></button>
        <button title={t('Move down','Sposta giù')} disabled={tab.index===matches.length-1} onclick={()=>choose(tab.base+3)}><ChevronDown/></button>
       {/if}
       <button title={t('Close tab','Chiudi scheda')} onclick={()=>choose(tab.base+1)}><X/></button>
      </div>
     {:else}<p>{t('No matching tabs','Nessuna scheda trovata')}</p>{/each}
    </div>
    <div class="actions">
     {#each menu.items as item,index}
      <button onclick={()=>choose(index)}>{@render draw(icons[item.icon])}<span>{item.text}</span></button>
     {/each}
    </div>
   </div>
  {:else}
  <div id="popup" role="menu" tabindex="-1" class:pointer onpointermove={movePointer} bind:this={body}>
   {#if more}
    <button role="menuitem" onclick={()=>page(false)}><ArrowLeft/><span>{t('Window menu','Menu finestra')}</span></button>
   {/if}
   {#each rows as item,index}
    {#if item.group&&item.group!==rows[index-1]?.group}
     <div class="group">{item.group}</div>
    {/if}

    {#if item.icon.startsWith('zoom')}
     {#if item===zoomRows[0]}
      <div class="zoom" role="group" aria-label={item.group}>
       {#each zoomRows as control}
        <button role="menuitem" onclick={()=>choose(control.index)} title={control.text} aria-label={control.text}>
         {#if control.icon==='zoomReset'}{control.text.split(' · ')[0]}{:else}{@render draw(icons[control.icon])}{/if}
        </button>
       {/each}
      </div>
     {/if}
    {:else}
    <button role="menuitem" class={{danger:item.icon==='delete'||item.icon==='quit'}} onclick={()=>choose(item.index)} title={item.text}>{@render draw(icons[item.icon]||SquarePen)}<span>{item.text}</span></button>
    {/if}
    {#if windowMenu&&!more&&item.icon==='temp'}
     <button role="menuitem" data-more onclick={()=>page(true)}><PanelsTopLeft/><span>{t('Active tab actions','Azioni scheda attiva')}</span><ChevronRight/></button>
    {/if}
   {/each}
  </div>
  {/if}
 </div>
{/if}
<style>
 .finder{display:flex;flex-direction:column;min-height:0;height:100%}
 .finder label{display:flex;align-items:center;gap:8px;padding:8px 14px;border-bottom:1px solid var(--hover);color:var(--accent)}
 .finder input{flex:1;width:100%;max-width:none;color:var(--fg);background:var(--bg)}
 .matches{flex:1;overflow:auto;padding:6px;scrollbar-width:thin}
 .entry,.actions{display:flex;align-items:center;gap:2px;border-radius:8px}
 .current{background:color-mix(in srgb,var(--accent) 10%,var(--surface));color:var(--accent)}
 .entry button{width:30px;padding:0;justify-content:center}
 .entry .pick{flex:1;align-items:start;flex-direction:column;gap:0;height:50px;padding:0 10px}
 .pick span,small{max-width:100%;overflow:hidden;text-overflow:ellipsis}
 small,p{color:var(--sub)}
 p{text-align:center}
 .actions{padding:6px;border-radius:0;border-top:1px solid var(--hover)}
 .actions button{width:auto;gap:7px;flex:1 1 auto}
 .commands{background:var(--surface);border:1px solid color-mix(in srgb,var(--sub) 24%,transparent);user-select:none;font-size:14px}
 .zoom{display:grid;grid-template-columns:1fr minmax(64px,1fr) 1fr;align-items:center;gap:2px}
 .zoom button{justify-content:center;text-align:center;padding:0;font-variant-numeric:tabular-nums}
 #popup:focus{outline:none}
 #popup:not(.pointer) button:hover:not(:focus-visible){background:none;color:var(--fg)}
 #popup:not(.pointer) button.danger:hover:not(:focus-visible){color:var(--danger)}
 #popup{padding:6px;overflow:auto;scrollbar-width:thin;scrollbar-color:var(--hover) transparent}
 button[data-more] :global(svg:last-child){margin-left:auto}
 .group{color:var(--sub);padding:6px 11px 3px;font-size:12px;font-weight:600;line-height:16px}
 button+.group,.zoom+.group{margin-top:5px;border-top:1px solid var(--hover);padding-top:9px}
 button{justify-content:start;gap:12px;width:100%;height:32px;padding:0 11px;font-weight:450;text-align:left;white-space:nowrap}
 span{overflow:hidden;text-overflow:ellipsis}
 button :global(svg){flex:none;width:17px;height:17px;stroke-width:1.75;color:var(--sub)}
 button:focus-visible{outline:none;box-shadow:inset 3px 0 var(--accent)}
 button:hover,button:focus-visible{background:color-mix(in srgb,var(--accent) 10%,var(--surface));color:var(--accent)}
 button:hover :global(svg),button:focus-visible :global(svg){color:var(--sub)}
 .danger,.danger :global(svg){color:var(--danger)}
 .danger:hover,.danger:focus-visible{color:var(--danger);background:color-mix(in srgb,var(--danger) 10%,var(--surface))}
</style>
