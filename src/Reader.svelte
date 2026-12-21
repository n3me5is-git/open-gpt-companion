<script lang="ts">
 import {onMount,tick} from 'svelte'
 import {invoke} from '@tauri-apps/api/core'
 import {listen} from '@tauri-apps/api/event'
 import ArrowLeft from '@lucide/svelte/icons/arrow-left'
 import ArrowRight from '@lucide/svelte/icons/arrow-right'
 import RotateCw from '@lucide/svelte/icons/rotate-cw'
 import Minus from '@lucide/svelte/icons/minus'
 import Maximize2 from '@lucide/svelte/icons/maximize-2'
 import Minimize2 from '@lucide/svelte/icons/minimize-2'
 import Pin from '@lucide/svelte/icons/pin'
 import Plus from '@lucide/svelte/icons/plus'
 import X from '@lucide/svelte/icons/x'
 import ExternalLink from '@lucide/svelte/icons/external-link'
 import PanelRightOpen from '@lucide/svelte/icons/panel-right-open'
 import PanelRightClose from '@lucide/svelte/icons/panel-right-close'
 import PanelRight from '@lucide/svelte/icons/panel-right'
 import AppWindow from '@lucide/svelte/icons/app-window'
 let {floating=false}:{floating?:boolean}=$props()
 type State={active:string,tabs:{id:string,title:string,address:string,loading:boolean}[],it:boolean,docked:boolean,collapsed:boolean,dark:boolean,pin:boolean,demo:boolean,maximized:boolean,hardReload:boolean}
 let s=$state<State>()
 let field=$state<HTMLInputElement>(),bar=$state<HTMLDivElement>()
 let failed=$state(false)
 let seq=0,previous='',last=''
 const t=(en:string,it:string)=>s?.it?it:en
 const active=$derived(s?.tabs.find(v=>v.id===s?.active))
 async function reloadMenu(e:MouseEvent){
  e.preventDefault()
  if(!s?.hardReload||!active||active.loading)return
  const r=(e.currentTarget as HTMLElement).getBoundingClientRect()
  await run('reload-menu',JSON.stringify({tab:active.id,x:r.left,y:r.bottom}))
 }
 async function run(action:string,id=''){
  if(action!=='state')failed=false
  const n=++seq
  try{
   const next=await invoke<State>('reference_action',{action,id})
   if(n!==seq)return
   s=next
   await tick()
   if(n!==seq)return
   if(field&&active){
    if(previous!==next.active || document.activeElement!==field){
     field.value=active.address==='about:blank'?'':active.address
     field.setCustomValidity('')
     last=field.value
    }
    if(previous!==next.active){
     bar?.querySelector('[aria-selected=true]')?.scrollIntoView({block:'nearest',inline:'nearest'})
     if(!field.value&&!s.demo)field.focus()
    }
    previous=next.active
   }
  }catch{
   if(action==='reload-menu')failed=true
   if(action==='navigate'&&field){
    field.setCustomValidity(t('Enter an external HTTPS address or about:blank.','Inserisci un indirizzo HTTPS esterno oppure about:blank.'))
    field.reportValidity()
   }
  }
 }
 onMount(()=>{
  const ready=listen('references-changed',()=>run('state'))
  void run('state')
  return ()=>{void ready.then(off=>off())}
 })
</script>
{#if s && active && s.docked!==floating}
 {#if !floating}
  <button title={s.collapsed?t('Open panel','Apri pannello'):t('Collapse panel','Comprimi pannello')} onclick={()=>run('collapse')}>{#if s.collapsed}<PanelRightOpen/>{:else}<PanelRightClose/>{/if}</button>
  <button title={t('Undock','Sgancia')} onclick={()=>run('dock')}><AppWindow/></button>
 {/if}
 {#if floating||!s.collapsed}
 <section class={["shell browser",{light:!s.dark,floating}]} aria-label="Companion Browser">
  <div class="top" data-tauri-drag-region>
   <div class="strip" bind:this={bar} role="tablist">
    {#each s.tabs as tab (tab.id)}
     <div class={["item",{selected:tab.id===s.active}]}>
      <button role="tab" aria-selected={tab.id===s.active} class="name" title={tab.title||tab.address} onclick={()=>run('select',tab.id)}><span>{tab.title|| (tab.address==='about:blank'?t('New tab','Nuova scheda'):tab.address)}</span></button>
      <button title={t('Close tab','Chiudi scheda')} onclick={()=>run('close',tab.id)}><X/></button>
     </div>
    {/each}
   </div>
   <button title={t('New tab','Nuova scheda')} onclick={()=>run('new')}><Plus/></button>
   <div class="space" data-tauri-drag-region></div>
   {#if floating}
    <button title={t('Always on top','Sempre in primo piano')} aria-pressed={s.pin} onclick={()=>run('pin')}><Pin/></button>
    <button title={t('Dock','Aggancia')} onclick={()=>run('dock')}><PanelRight/></button>
    <button title={t('Minimize','Riduci a icona')} onclick={()=>run('minimize')}><Minus/></button>
    <button title={s.maximized?t('Restore','Ripristina'):t('Maximize','Ingrandisci')} onclick={()=>run('maximize')}>{#if s.maximized}<Minimize2/>{:else}<Maximize2/>{/if}</button>
   {/if}
   <button title={t('Close Companion Browser','Chiudi Companion Browser')} onclick={()=>run('close-all')}><X/></button>
  </div>
  <div class="controls">
   <button title={t('Back','Indietro')} onclick={()=>run('back')}><ArrowLeft/></button>
   <button title={t('Forward','Avanti')} onclick={()=>run('forward')}><ArrowRight/></button>
   {#if active.loading}
    <button title={t('Stop','Interrompi')} onclick={()=>run('stop')}><X/></button>
   {:else}
    <button title={t('Reload','Ricarica')} onclick={()=>run('reload')} oncontextmenu={reloadMenu}><RotateCw/></button>
   {/if}
   {#if failed}<button aria-live="polite" title={t('Reload failed','Ricarica non riuscita')} onclick={()=>failed=false}>!</button>{/if}
   <input bind:this={field} disabled={s.demo} aria-label={t('Address','Indirizzo')} autocomplete="off" spellcheck="false" placeholder={t('Address','Indirizzo')} onfocus={e=>e.currentTarget.select()} oninput={e=>e.currentTarget.setCustomValidity('')} onkeydown={e=>{
    if(e.key==='Enter'){e.currentTarget.blur();void run('navigate',e.currentTarget.value)}
    if(e.key==='Escape'){e.currentTarget.value=last;e.currentTarget.blur()}
   }}/>
   <button disabled={s.demo||active.address==='about:blank'} title={t('Open in default browser','Apri nel browser predefinito')} onclick={()=>run('external')}><ExternalLink/></button>
  </div>
 </section>
 {/if}
{/if}
<style>
 .browser{position:fixed;right:0;top:44px;width:min(60vw,clamp(320px,40vw,680px));height:76px;border-left:1px solid var(--hover);padding:0 4px;font-size:12px;container-type:inline-size}
 .floating{top:0;width:100vw;height:100dvh;border:0}
 .top,.controls,.item{display:flex;align-items:center;gap:1px}
 .top{height:39px}.controls{height:37px;padding-bottom:5px}
 .space{flex:1;min-width:10px;height:100%}
 .browser button{padding:0;width:27px;height:27px;flex:none}
 .browser :global(svg){width:15px;height:15px}
 .item{border-radius:7px;min-width:78px;max-width:164px}
 .selected,input{background:var(--surface)}
 .browser .name{width:auto;flex:1;padding-left:7px}
 span{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
 input{flex:1;width:0;height:28px;padding:0 7px;margin:0 2px}
 @container(max-width:290px){.browser button{width:22px}.browser .name{width:auto}}
</style>
