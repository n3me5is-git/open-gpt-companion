<script lang="ts">
 import {onMount,tick} from 'svelte'
 import {invoke} from '@tauri-apps/api/core'
 import {listen} from '@tauri-apps/api/event'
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
 const icons={new:SquarePen,temp:MessageCircleDashed,back:ArrowLeft,forward:ArrowRight,reload:RotateCw,profile:UserRound,move:ArrowRightLeft,copy:Copy,context:MessagesSquare,codex:Terminal,reference:Link,delete:Trash2,close:X,main:PanelsTopLeft,first:PanelTop,second:PanelRight,maximize:Maximize2,reset:Minimize2,hide:Minus,accounts:Users,settings:Settings,quit:Power,chatgpt:AppWindow}
 type Spec={token:number,dark:boolean,items:{text:string,icon:keyof typeof icons,group:string}[]}
 let menu=$state<Spec>(),body=$state<HTMLDivElement>(),active=0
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
  menu=next
  await tick()
  if(!body||menu?.token!==next.token)return
  body.scrollTop=0
  await call('show',next.token,body.scrollHeight+2)
  if(menu?.token===next.token){
   active=next.token
   body.querySelector('button')?.focus({preventScroll:true})
  }
 }
 function key(e:KeyboardEvent){
  if(e.key==='Escape'){choose();return}
  if(!body||!['ArrowDown','ArrowUp','Home','End','Tab'].includes(e.key))return
  e.preventDefault()
  const list=Array.from(body.querySelectorAll('button'))
  const n=list.length,i=list.indexOf(document.activeElement as HTMLButtonElement)
  list[e.key==='Home'?0:e.key==='End'?n-1:(i+(e.key==='ArrowUp'||e.shiftKey?-1:1)+n)%n]?.focus()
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
  <div id="popup" role="menu" bind:this={body}>
   {#each menu.items as item,index}
    {#if item.group&&item.group!==menu.items[index-1]?.group}
     <div class="group">{item.group}</div>
    {/if}

    <button role="menuitem" class={{danger:item.icon==='delete'||item.icon==='quit',accent:item.icon==='new'}} onclick={()=>choose(index)} title={item.text}>{@render draw(icons[item.icon]||SquarePen)}<span>{item.text}</span></button>
   {/each}
  </div>
 </div>
{/if}
<style>
 .commands{background:var(--surface);border:1px solid color-mix(in srgb,var(--sub) 24%,transparent);user-select:none;font-size:14px}
 #popup{padding:6px;overflow:auto;scrollbar-width:thin;scrollbar-color:var(--hover) transparent}
 .group{color:var(--sub);padding:6px 11px 3px;font-size:12px;font-weight:600;line-height:16px}
 button+.group{margin-top:5px;border-top:1px solid var(--hover);padding-top:9px}
 button{justify-content:start;gap:12px;width:100%;height:34px;padding:0 11px;font-weight:450;text-align:left;white-space:nowrap}
 span{overflow:hidden;text-overflow:ellipsis}
 button :global(svg){flex:none;width:17px;height:17px;stroke-width:1.75;color:var(--sub)}
 button:hover,button:focus-visible{background:color-mix(in srgb,var(--accent) 10%,var(--surface));color:var(--accent)}
 .accent :global(svg),button:hover :global(svg),button:focus-visible :global(svg){color:var(--accent)}
 .danger,.danger :global(svg){color:var(--danger)}
 .danger:hover,.danger:focus-visible{color:var(--danger);background:color-mix(in srgb,var(--danger) 10%,var(--surface))}
</style>
