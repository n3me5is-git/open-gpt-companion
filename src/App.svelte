<script lang='ts'>
 import {zoomItems} from './zoom'
 import {translate} from './i18n'
 import Permissions from './Permissions.svelte'
 import ShieldCheck from '@lucide/svelte/icons/shield-check'
 import Reader from './Reader.svelte'
 import Globe from '@lucide/svelte/icons/globe'
 import Keyboard from '@lucide/svelte/icons/keyboard'
 import {onMount,tick} from 'svelte'
 import {invoke} from '@tauri-apps/api/core'
 import {listen} from '@tauri-apps/api/event'
 import ChevronDown from '@lucide/svelte/icons/chevron-down'
 import Plus from '@lucide/svelte/icons/plus'
 import Pin from '@lucide/svelte/icons/pin'
 import PinOff from '@lucide/svelte/icons/pin-off'
 import X from '@lucide/svelte/icons/x'
 import Minus from '@lucide/svelte/icons/minus'
 import Square from '@lucide/svelte/icons/square'
 import Ellipsis from '@lucide/svelte/icons/ellipsis'
 import MessageCircleDashed from '@lucide/svelte/icons/message-circle-dashed'
 import ArrowLeft from '@lucide/svelte/icons/arrow-left'
 import Check from '@lucide/svelte/icons/check'
 import Sun from '@lucide/svelte/icons/sun'
 import Moon from '@lucide/svelte/icons/moon'
 import Users from '@lucide/svelte/icons/users'
 import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal'
 import CodeXml from '@lucide/svelte/icons/code-xml'
 import {windows,names,chord,normalized,duplicate,type Snapshot,type Settings} from './model'
 let snapshot:Snapshot|undefined=$state(), draft:Settings|undefined=$state()
 const active=$derived(snapshot?.tabs.find(t=>t.id===snapshot?.active))
 let query=$state('')
 const results=$derived(snapshot?.tabs.filter(tab=>(tab.account+' '+tab.title).toLowerCase().includes(query.trim().toLowerCase()))??[])
 function reorder(kind:string,id:string,target:string){
  if(!id||!target||id===target)return
  if(kind==='tab'){void send('reorder',{id,target});return}
  if(!draft)return
  const a=draft.accounts.indexOf(id),b=draft.accounts.indexOf(target)
  if(a<0||b<0)return
  draft.accounts.splice(a,1)
  draft.accounts.splice(b,0,id)
 }
 function sortable(node:HTMLButtonElement){
  let x=0,y=0,drag=false,mark:HTMLElement|null=null
  function reset(){
   node.classList.remove('dragging')
   mark?.classList.remove('drop')
   mark=null
  }
  node.onpointerdown=e=>{
   if(e.button!==0||!e.isPrimary)return
   reset();drag=false;x=e.clientX;y=e.clientY
   node.setPointerCapture(e.pointerId)
  }
  node.onpointermove=e=>{
   if(!node.hasPointerCapture(e.pointerId)||(!drag&&Math.hypot(x-e.clientX,y-e.clientY)<6))return
   drag=true
   node.classList.add('dragging')
   const strip=node.closest('.strip')
   if(strip){
    const r=strip.getBoundingClientRect()
    strip.scrollLeft+=e.clientX>r.right-12?14:e.clientX<r.left+12?-14:0
   }
   mark?.classList.remove('drop')
   mark=document.elementFromPoint(e.clientX,e.clientY)?.closest<HTMLElement>('[data-sort]')??null
   if(mark===node||mark?.dataset.sort!==node.dataset.sort)mark=null
   mark?.classList.add('drop')
  }
  node.onpointerup=()=>{
   if(mark&&drag)reorder(node.dataset.sort!,node.dataset.item!,mark.dataset.item!)
   reset()
  }
  node.onlostpointercapture=reset
  const stop=(e:MouseEvent)=>{if(drag&&e.detail){e.preventDefault();e.stopImmediatePropagation();drag=false}}
  node.addEventListener('click',stop,true)
  return ()=>{reset();node.removeEventListener('click',stop,true);node.onpointerdown=node.onpointermove=node.onpointerup=node.onlostpointercapture=null}
 }
 let shared=$state(''),recipient=$state(''),sourceTab=$state('')
 const recipients=$derived(snapshot?.settings.accounts.filter(a=>a!==active?.account)??[])
 const canShare=$derived(active?.saved&&!active.temporary&&snapshot?.settings.accounts.includes(active.account)&&recipients.length>0)
 async function transferContext(){
  if(!canShare||sourceTab!==active?.id||!recipients.includes(recipient)||busy)return
  busy=true
  const ok=await send('context',{source:sourceTab,target:recipient,link:shared.trim()})
  busy=false
  if(ok){shared='';panel='';showError('')}
 }
 let checking=$state(false),checked=$state(false),versionToInstall=$state('')
 async function checkUpdates(){
  if(checking)return
  checked=false;checking=true;showError('')
  try{
   await invoke('dispatch',{action:'check-update',data:{}})
   await send('state')
   checked=true
  }catch{showError(t('Could not verify the latest release. Try again later.','Impossibile verificare la versione più recente. Riprova più tardi.'))}
  finally{checking=false}
 }
 function proposeUpdate(){
  if(!snapshot?.available||dirty||busy)return
  versionToInstall=snapshot.available
  pending='install-update'
 }
 async function installUpdate(){
  if(busy||!versionToInstall)return
  busy=true;showError('')
  const ok=await send('install-update',{version:versionToInstall})
  if(!ok){showError(t('Update could not be completed. Check your connection, permissions and the latest version.','Aggiornamento non completato. Verifica la connessione, i permessi e la versione disponibile.'));pending=''}
  busy=false
 }
 let report=$state('')
 async function inspect(action:'report'|'export'){
  try{report=JSON.stringify(await invoke('dispatch',{action,data:{}}),null,2)}
  catch(e){showError(translate(lang,String(e),String(e)))}
 }
 let errorTimer:number|undefined
 function showError(message:string){
  window.clearTimeout(errorTimer)
  error=message
  if(message)errorTimer=window.setTimeout(()=>{error=''},5000)
 }
 let panel=$state(''), error=$state(''), account=$state(''), recording=$state(''), pending=$state('')
 let busy=$state(false),original='', returnFocus:HTMLElement|null=null
 const groups=['general','browser','accounts','permissions','shortcuts','advanced']
 const icons=[SlidersHorizontal,Globe,Users,ShieldCheck,Keyboard,CodeXml]
 const local=['new','chat','temp','close','previous','next','delete','reload','settings','hide','maximize','pin','codex','reference']

 const lang=$derived((draft??snapshot?.settings)?.language??'en')
 const t=(en:string,italian:string)=>translate(lang,en,italian)
 const label=(k:string)=>names[k]?t(...names[k]):k
 const isWindows=$derived(!snapshot?.platform||snapshot.platform==='windows')
 const companion=$derived(snapshot?.win!=='main')
 const pinned=$derived(snapshot?.settings.pins[snapshot.win==='first'?0:1])
 const destinations=$derived(windows.filter(w=>w!=='second'||snapshot?.settings.secondEnabled!==false))
 const targets=$derived(companion?destinations.slice(0,1):destinations.slice(1))
 function position(owner:string,value:string){
  if(!draft)return
  draft.dockOwner=owner==='second'&&value!=='off'?'second':'first'
  draft.dock=value==='left'||value==='right'?value:'off'
 }
 const dirty=$derived(draft&&JSON.stringify(draft)!==original)
 $effect(()=>{document.documentElement.lang=lang})
 $effect(()=>{if(snapshot?.active)tick().then(()=>document.querySelector('.selected')?.scrollIntoView({block:'nearest',inline:'nearest'}))})
 let queue=Promise.resolve()
 function send(action:string,data:object={}){
  const task=queue.then(async()=>{
   snapshot=await invoke<Snapshot>('dispatch',{action,data})
   if(!snapshot.diagnostics)report=""
   return true
  }).catch(e=>{showError(translate(lang,String(e),String(e)));return false})
  queue=task.then(()=>{})
  return task
 }
 onMount(()=>{
  let stopped=false
  const stop=listen('refresh',()=>{if(!stopped)void send('state')}).catch(e=>{showError(translate(lang,String(e),String(e)))})
  void send('state')
  const open=listen<string>('open-settings',async e=>{
   await show(e.payload==='logout'?'accounts':e.payload==='accounts'?'accounts':'general')
   if(e.payload==='logout'&&panel==='accounts'&&snapshot){cookieTarget=active?.account??snapshot.settings.account;pending='cookies'}
  })
  const notice=listen<string>('shell-error',e=>showError(translate(lang,e.payload,e.payload)))
  return ()=>{stopped=true;window.clearTimeout(errorTimer);for(const listener of [stop,open,notice])void listener.then(fn=>fn?.())}
 })
  let changeTab=$state('')
 const target=$derived(snapshot?.tabs.find(v=>v.id===changeTab))
 let urlField=$state('')
 let urlProfile=$state('')
 const clearActions=['remove-profile','all-cookies','cache','google-cookies','cookies','local-storage','factory-reset']
 function cancelConfirmation(){
  if(panel==='confirm')void show('')
  else pending=''
 }
 let changeProfile=$state('')
 let cookieTarget=$state('')
 async function findTabs(e:MouseEvent){
  if(window.innerWidth<640)return show('tabs')
  const rect=(e.currentTarget as HTMLElement).getBoundingClientRect()
  if(busy||panel||!await send('state')||!snapshot)return
  const tabs=snapshot.tabs
  const finder=tabs.map(tab=>({
   title:tab.title||label(tab.temporary?'temp':'new'),account:tab.account,
   owner:tab.selectedIn?label(tab.selectedIn):'',current:tab.id===snapshot?.active
  }))
  try{
   const pick=await invoke<number|null>('dispatch',{action:'popup',data:{
    x:rect.left,y:rect.bottom,finder,items:[{icon:'new',text:label('new')},{icon:'temp',text:label('temp')}]
   }})
   if(pick===null)return
   if(pick<2)return act(pick?'temp':'new')
   const i=Math.floor((pick-2)/4),op=(pick-2)%4
   const tab=tabs[i]
   if(!tab)return
   if(op<2)return act(op?'close':'select',{id:tab.id})
   const target=tabs[i+(op===2?-1:1)]
   if(target)reorder('tab',tab.id,target.id)
  }catch(err){showError(translate(lang,String(err),String(err)))}
 }
 async function newTabMenu(e:MouseEvent){
  e.preventDefault()
  if(busy||panel)return
  const rect=(e.currentTarget as HTMLElement).getBoundingClientRect()
  try{
   const index=await invoke<number|null>('dispatch',{action:'popup',data:{
    items:[{text:label('new'),icon:'new'},{text:label('temp'),icon:'temp'}],x:rect.left,y:rect.bottom,right:false
   }})
   if(index===0)await act('new',{temporary:false})
   if(index===1)await act('temp')
  }catch(err){showError(translate(lang,String(err),String(err)))}
 }
 async function popup(e:MouseEvent,id?:string){
  e.preventDefault()
  const rect=(e.currentTarget as HTMLElement).getBoundingClientRect()
  if(busy||panel||!await send('state')||!snapshot)return
  const tab=snapshot.tabs.find(v=>v.id===(id??snapshot?.active))
  if(!tab)return
  const items:{text:string;group:string;icon:string;run:()=>unknown}[]=[]
  let group=''
  const add=(icon:string,text:string,run:()=>unknown)=>items.push({icon,text,group,run})
  const command=(a:string)=>add(a,label(a),()=>act(a))
  const selected=tab.id===snapshot.active
  if(!id){
   group=t('Chat','Chat')
   add('new',label('new'),()=>act('new',{temporary:false}));command('temp')
  }else if(selected){
   group=t('Navigation','Navigazione')
   if(snapshot.settings.navigation){
    add('back',t('Back','Indietro'),()=>act('back',{id:tab.id}))
    add('forward',t('Forward','Avanti'),()=>act('forward',{id:tab.id}))
   }
   add('reload',label('reload'),()=>act('reload',{id:tab.id}))
  }
  if(id){
   const zoom=(op:string)=>invoke<number>('dispatch',{action:'zoom',data:{id,op}})
   const level=await zoom('read').catch(()=>null)
   if(level!==null)for(const item of zoomItems(t,level)){
    items.push({...item,run:()=>zoom(item.op).catch(err=>showError(String(err)))})
   }
  }
  group=id?t('Tab','Scheda'):t('Active tab','Scheda attiva')
  if(snapshot.settings.accounts.length>1){
   add('profile',t('Switch profile','Cambia profilo')+' · '+tab.account+'…',()=>{
    changeTab=tab.id
    changeProfile=snapshot?.settings.accounts.find(a=>a!==tab.account)??''
    void show('profile')
   })
  }
  for(const a of ['move','copy']){
   if(a==='copy'&&(!tab.saved||tab.temporary))continue
   for(const w of targets)add(a,label(a)+' '+label(w),()=>act(a,{id:tab.id,target:w}))
  }
  add('close',label('close'),()=>act('close',{id:tab.id}))
  if(tab.saved&&!tab.temporary){
   group=t('Conversation','Conversazione')
   if(isWindows)add('chatgpt',t('Open in ChatGPT','Apri in ChatGPT'),()=>act('chatgpt',{id:tab.id}))
   for(const a of ['codex','reference'])add(a,label(a),()=>act(a,{id:tab.id}))
   if(selected&&canShare)add('context',t('Load with Context','Carica con contesto'),()=>{
    recipient=recipients[0];sourceTab=tab.id;void show('context')
   })
   if(selected)add('delete',label('delete'),()=>{if(snapshot?.active===tab.id)void act('delete')})
  }
  if(!id){
   group=t('Windows','Finestre')
   for(const w of destinations)if(w!==snapshot.win)command(w)
   add('reader','Companion Browser',async()=>{
    if(snapshot?.settings.references){await act('reader');return}
    await show('browser')
    await tick()
    const control=document.getElementById('enable-reader')
    control?.scrollIntoView({block:'center'})
    control?.focus()
   })
   if(companion)add('reset',t('Reset Companion size','Ripristina dimensioni Companion'),()=>act('reset-size'))
   command('maximize');command('hide')
   group=t('Application','Applicazione')
   add('accounts',label('accounts'),()=>show('accounts'));command('settings');command('quit')
  }
  try{
   const index=await invoke<number|null>('dispatch',{action:'popup',data:{
    items:items.map(({text,group,icon})=>({text,group,icon})),x:id?e.clientX:rect.right,y:rect.bottom,right:!id
   }})
   if(index!=null)items[index]?.run()
  }catch(err){showError(translate(lang,String(err),String(err)))}
 }
 async function show(next:string){
  if(busy||!snapshot)return
  showError('');recording='';pending=''
  if(!panel&&next){
   returnFocus=document.activeElement as HTMLElement
   busy=true
   const ok=await send('settings',{open:true})
   busy=false
   if(!ok)return
  }
  if(panel&&!next){
   busy=true
   const ok=await send('settings',{open:false})
   busy=false
   if(!ok)return
  }
  if(groups.includes(next)&&!draft){
   original=JSON.stringify({defaultZoom:100,...snapshot.settings})
   draft=JSON.parse(original)
   urlProfile=active?.account??snapshot.settings.account
   urlField=''
   account=''
  }
  if(next!=='context')shared=''
  query=''
  panel=next
  if(!next){urlField='';report='';draft=undefined;returnFocus?.focus()}
  else {await tick();document.querySelector<HTMLElement>(next==='tabs'?'#find-tab':'section h1')?.focus()}
 }
 async function act(action:string,data:object={}){
  if(busy)return
  if(action==='settings'){await show('general');return}
  if(['delete',...clearActions,'quit'].includes(action)&&pending!==action){if(!panel)await show('confirm');pending=action;return}
  if(clearActions.includes(action)){
   if(pending!==action)return
   data={account:cookieTarget,confirmed:true,accounts:snapshot?.settings.accounts}
  }
  pending='';showError('')
  if(action==='save'&&draft){
   if(!Number.isInteger(draft.freeWidth)||draft.freeWidth<360||draft.freeWidth>8192||
      !Number.isInteger(draft.freeHeight)||draft.freeHeight<320||draft.freeHeight>8192){
    showError(t('Width 360–8192 px, height 320–8192 px. Use whole numbers.','Larghezza 360–8192 px, altezza 320–8192 px. Usa numeri interi.'));return
   }
   const conflict=duplicate(draft)
   if(conflict){showError(t('Shortcut in use','Scorciatoia in uso')+' · '+conflict);return}
   try{Intl.getCanonicalLocales(draft.webLanguage);if(!draft.webLanguage)throw Error()}catch{showError(t('Enter a language tag such as en-US.','Inserisci un codice lingua come it-IT.'));return}
   if(JSON.stringify({defaultZoom:100,...snapshot?.settings})!==original){showError(t('Settings changed elsewhere. Cancel and reopen.','Impostazioni cambiate altrove. Annulla e riapri.'));return}
   data={settings:$state.snapshot(draft)}
  }
  if(panel&&!['save',...clearActions].includes(action)){await show('');if(panel)return}
  busy=true
  const ok=await send(action,data)
  busy=false
  if(ok&&action==='remove-profile'&&snapshot){
   original=JSON.stringify({defaultZoom:100,...snapshot.settings})
   draft=JSON.parse(original)
   urlProfile=snapshot.settings.account
   cookieTarget=''
  }
  if(ok&&action==='save')await show('')
 }
 function key(e:KeyboardEvent){
  if(recording&&draft){
   e.preventDefault()
   if(e.key==='Escape'){recording='';showError('');return}
   if(recording==='double-tap'){
    if(e.repeat||e.isComposing)return
    if(e.altKey||e.ctrlKey||e.metaKey||e.shiftKey||e.key.length!==1||!/[\p{L}\p{N}\p{P}\p{S}]/u.test(e.key)){
     showError(t('Press one character without modifiers. Escape cancels.','Premi un carattere senza modificatori. Esc annulla.'))
     return
    }
    draft.nnCode=e.code
    draft.nnKey=e.key.replace(/[A-Z]/,c=>c.toLowerCase())
    recording='';showError('');return
   }
   const value=chord(e)
   if(!value||e.repeat)return
   if(recording==='global'){
    if(!e.altKey&&!e.ctrlKey&&!e.metaKey){showError(t('Include Alt, Ctrl or Super.','Includi Alt, Ctrl o Super.'));return}
    draft.hotkey=value
   }else draft.shortcuts[recording]=value
   recording='';showError('');return
  }
  if(panel){
   if(e.key==='Escape'&&!busy){e.preventDefault();if(pending)cancelConfirmation();else void show('')}
   return
  }
  if(!snapshot||e.defaultPrevented||e.isComposing)return
  const match=Object.entries(snapshot.settings.shortcuts).find(([,v])=>v&&normalized(v)===normalized(chord(e)))
  if(match){e.preventDefault();if(!e.repeat)void act(match[0])}
 }
 function add(){
  if(!draft||!account.trim())return
  const value=account.trim()
  if(draft.accounts.some(a=>a.toLowerCase()===value.toLowerCase())){showError(t('Account already exists.','Account già presente.'));return}
  draft.accounts.push(value);account='';showError('')
 }
</script>
<svelte:window onkeydown={key} oncontextmenu={event=>event.preventDefault()}/>
<div class={['shell',{light:(draft??snapshot?.settings)?.dark!==true}]}>
{#if snapshot}
<header data-tauri-drag-region>
 {#if panel}
  <button title={label('cancel')} onclick={()=>show('')}><ArrowLeft/></button>
  <strong data-tauri-drag-region>{draft?label('settings'):label(snapshot.win)}</strong>
 {:else}
  <button aria-label={label('tabs')} title={t('Search tabs by title or profile','Cerca schede per titolo o profilo')} onclick={findTabs}><ChevronDown/></button>
  <div class="strip" data-tauri-drag-region onwheel={e=>{e.currentTarget.scrollLeft+=e.deltaY}}>
  {#each snapshot.tabs as tab(tab.id)}
   {@const suffix=tab.temporary&&tab.temporaryNumber&&tab.title.endsWith(' #'+tab.temporaryNumber)?' #'+tab.temporaryNumber:''}
   <div class={['tab',{selected:tab.id===snapshot.active}]}>
    <button {@attach sortable} data-sort="tab" data-item={tab.id} class="title" aria-pressed={tab.id===snapshot.active} title={tab.account+' · '+tab.title} onclick={()=>act('select',{id:tab.id})} onauxclick={e=>{if(e.button===1)act('close',{id:tab.id})}} oncontextmenu={e=>popup(e,tab.id)}>
     {#if tab.temporary}<MessageCircleDashed aria-label={label('temp')}/>{/if}
     <span>{snapshot.settings.accounts.length>1?tab.account+' · ':''}{suffix?tab.title.slice(0,-suffix.length):tab.title||label(tab.temporary?'temp':'new')}</span>
     {#if suffix}<span class="temporary-number">{suffix.trim()}</span>{/if}
    </button>
    <button class="close" oncontextmenu={e=>popup(e,tab.id)} title={label('close')} onclick={()=>act('close',{id:tab.id})}><X/></button>
   </div>
  {/each}
  </div>
  <button aria-label={label('new')} title={label('new')+' · '+t('Right-click for chat type','Clic destro per scegliere il tipo')} onclick={()=>act('new')} oncontextmenu={newTabMenu}><Plus/></button>
  <div class="drag" data-tauri-drag-region></div>
  {#if companion}<button title={t('Keep this window above others','Mantieni questa finestra sopra le altre')} aria-pressed={pinned} onclick={()=>act('pin')}>{#if pinned}<Pin/>{:else}<PinOff/>{/if}</button>{/if}
  {#if snapshot.hotkeyReady===false&&snapshot.settings.hotkey}
   <button style="color:#db8618;font-weight:bold" title={t('Global shortcut unavailable','Scorciatoia globale non disponibile')} onclick={()=>show('shortcuts')}>⚠</button>
  {/if}
  {#if snapshot.available}
   <button style="color:var(--accent);font-size:19px" title={t('Update','Aggiorna')+' · '+snapshot.available} onclick={()=>show('advanced')}>↑</button>
  {/if}
  {#if snapshot.win==='main'}<Reader/>{/if}
  <button title={label('actions')} onclick={e=>popup(e)}><Ellipsis/></button>
  <button title={label('minimize')} onclick={()=>act('minimize')}><Minus/></button>
  <button class="wide" title={label('maximize')} onclick={()=>act('maximize')}><Square/></button>
  <button class="exit" title={label('hide')} onclick={()=>act('hide')}><X/></button>
 {/if}
</header>

{#if panel}
<section>
 {#if pending==='install-update'}
  <h1 tabindex="-1">{t('Update to','Aggiorna alla versione')} {versionToInstall}?</h1>
  <p>{t('Download from GitHub, verify the package and restart. Temporary chats and unsent drafts may be lost.','Scarica da GitHub, verifica il pacchetto e riavvia. Le chat temporanee e le bozze potrebbero andare perse.')}</p>
  {#if snapshot.installation==='all-users'}<p>{t('Windows will request administrator permission.','Windows richiederà i privilegi di amministratore.')}</p>{/if}
  <div class="row"><button disabled={busy} onclick={()=>panel==='confirm'?show(''):pending=''}>{label('cancel')}</button>
   <button class="primary" disabled={busy} onclick={installUpdate}>{busy?t('Updating…','Aggiornamento…'):t('Update and restart','Aggiorna e riavvia')}</button></div>
 {:else if panel==='profile'}
  <h1 tabindex="-1">{t('Switch profile for this tab','Cambia profilo per questa scheda')}</h1>
  {#if target}
   <p>{target.account} · {target.title}</p>
   <label>{t('New profile','Nuovo profilo')}<select bind:value={changeProfile}>
    {#each snapshot.settings.accounts as profile}{#if target.account!==profile}<option>{profile}</option>{/if}{/each}
   </select></label>
   <p>{t('This replaces just this tab with a new chat. Drafts and temporary chats will be lost. Other tabs and the default profile stay unchanged.','Questa scheda verrà sostituita da una nuova chat. Bozze e chat temporanee andranno perse. Le altre schede e il profilo predefinito restano invariati.')}</p>
   <div class="row"><button onclick={()=>show('')}>{label('cancel')}</button>
    <button class="primary" disabled={!changeProfile||busy} onclick={()=>act('switch-profile',{id:changeTab,account:changeProfile})}>{t('Switch profile','Cambia profilo')}</button></div>
  {:else}<p>{t('Tab closed','Scheda chiusa')}</p>{/if}
 {:else if pending}
  <dialog {@attach el=>{el.showModal()}} aria-labelledby="confirm-title" oncancel={e=>{e.preventDefault();cancelConfirmation()}}>
   <h1 id="confirm-title">{label(pending)}?</h1>
   {#if pending==='factory-reset'}
    <p>{t('Restart and erase all local profiles, sign-ins, tabs, drafts, settings, custom code and diagnostics. Temporary chats will be lost. Chats saved on ChatGPT are unaffected. This cannot be undone.','Riavvia ed elimina tutti i profili locali, accessi, schede, bozze, impostazioni, codice personalizzato e diagnostica. Perderai le chat temporanee. Le chat salvate su ChatGPT restano disponibili. Operazione irreversibile.')}</p>
   {:else if pending==='local-storage'}
    <p>{cookieTarget} · {t('Remove localStorage for all sites in this profile. Local preferences and drafts may be lost. Cookies are kept.','Elimina il localStorage di tutti i siti del profilo. Potresti perdere preferenze e bozze locali. I cookie restano invariati.')}</p>
   {:else if pending==='google-cookies'}
    <p>{cookieTarget} · {t('Remove cookies from all supported Google domains worldwide, including subdomains. Google services may sign out. ChatGPT cookies are kept.','Elimina i cookie di tutti i domini Google supportati nel mondo, inclusi i sottodomini. I servizi Google potrebbero disconnettersi. I cookie di ChatGPT restano invariati.')}</p>
   {:else if pending==='all-cookies'}
    <p>{t('Remove cookies from every ChatGPT profile, including Google sign-ins. This can sign you out of all accounts.','Elimina i cookie di tutti i profili ChatGPT, inclusi gli accessi Google. Puoi essere disconnesso da tutti gli account.')}</p>
   {:else if pending==='remove-profile'}
    <p>{cookieTarget} · {t('Close this profile’s tabs, discard drafts and clear local browsing data including cookies. The last profile is replaced with a fresh Default profile. Your online account stays active.','Chiudi le schede del profilo, elimina le bozze e cancella i dati locali inclusi i cookie. Se è l’ultimo profilo verrà creato un profilo Default vuoto. L’account online resta attivo.')}</p>
   {:else if pending==='cookies'}
    <p>{t('This signs out every tab using','Disconnette tutte le schede di')} {cookieTarget}.</p>
   {:else if pending==='cache'}
    <p>{t('Clear the disk cache for all profiles. Cookies and localStorage are kept.','Svuota la cache su disco di tutti i profili. Cookie e localStorage restano invariati.')}</p>
   {:else}
    <p>{pending==='delete'?active?.title:t('Temporary chats and unsent drafts may be lost.','Le chat temporanee e le bozze potrebbero andare perse.')}</p>
   {/if}
   <div class="row"><button onclick={cancelConfirmation}>{label('cancel')}</button><button class="danger" onclick={()=>act(pending)}>{label(pending)}</button></div>
  </dialog>
 {:else if draft}
  <nav>
   {#each groups as group,i}
    
    {#if group!=='permissions'||isWindows}
    <button aria-pressed={group===panel} onclick={()=>show(group)}>{#each [icons[i]] as Icon}<Icon/>{/each}{label(group)}</button>
    {/if}
   {/each}
  </nav>
  <article>
  <h1 tabindex="-1">{label(panel)}</h1>
  {#if panel==='general'}
    <label>{t('App language','Lingua app')}<select bind:value={draft.language}><option value="en">English</option><option value="it">Italiano</option><option value="es">Español</option><option value="de">Deutsch</option><option value="fr">Français</option><option value="pt">Português</option></select></label>
    <label>{t('Web language','Lingua web')}<input list="languages" bind:value={draft.webLanguage}/></label>
    <datalist id="languages">{#each ['en-US','it-IT','fr-FR','de-DE','es-ES','pt-BR','ja-JP'] as lang}<option value={lang}></option>{/each}</datalist>
    <p>{t('ChatGPT may use your account language instead.','ChatGPT può dare priorità alla lingua del tuo account.')}</p>
    <label>{t('Default zoom for new tabs','Zoom predefinito per le nuove schede')}
     <select bind:value={draft.defaultZoom}>{#each [50,67,75,80,90,100,110,125,150,175,200,250,300] as n}<option value={n}>{n}%</option>{/each}</select>
    </label>
    {#if isWindows}<p>{t('Choose System in ChatGPT appearance to follow this theme. Explicit ChatGPT colors take priority.','Scegli Sistema nell’aspetto di ChatGPT per seguire questo tema. Un tema scelto in ChatGPT ha la precedenza.')}</p>{/if}
    <div class="row">{t('Theme','Tema')}<div><button aria-pressed={!draft.dark} onclick={()=>draft!.dark=false}><Sun/>{t('Light','Chiaro')}</button><button aria-pressed={draft.dark} onclick={()=>draft!.dark=true}><Moon/>{t('Dark','Scuro')}</button></div></div>
    {#if draft.secondEnabled!==false}<label>{t('Allow independent views of saved chats in both companions','Consenti viste indipendenti delle chat salvate nelle due Companion')}<input type="checkbox" bind:checked={draft.duplicateSaved}/></label>{/if}
    <label>{t('New chats are temporary by default','Nuove chat temporanee per impostazione predefinita')}<input type="checkbox" bind:checked={draft.temporary}/></label>
    <label>{t('After closing the active tab','Alla chiusura della scheda attiva')}
     <select value={draft.newOnClose===true?'new':'switch'} onchange={e=>draft!.newOnClose=e.currentTarget.value==='new'}>
      <option value="switch">{t('Switch to another tab','Passa a un’altra scheda')}</option>
      <option value="new">{t('Open a new chat','Apri una nuova chat')}</option>
     </select>
    </label>
    <p>{t('With two tabs and both Companions open, closing a tab hides its Companion. New chats follow the temporary chat preference.','Con due schede ed entrambe le Companion aperte, chiudere una scheda nasconde la sua Companion. Le nuove chat seguono la preferenza per le chat temporanee.')}</p>
    <label>{t('Restore saved tabs on startup','Ripristina schede salvate all’avvio')}<input type="checkbox" bind:checked={draft.restore}/></label>
    <p>{t('Stores private chat URLs and profiles locally. Turn off and save to clear this list. Temporary chats and drafts are excluded.','Salva sul dispositivo gli URL privati e i profili. Disattiva e salva per eliminare l’elenco. Chat temporanee e bozze sono escluse.')}</p>
    <label title={t('Ask in a new chat or attach to an open tab','Chiedi in una nuova chat o allega a una scheda aperta')}>{t('File manager context menu','Menu contestuale dei file')}<input type="checkbox" disabled={snapshot.demo} bind:checked={draft.fileIntegration}/></label>
    <label>{isWindows?t('Start with Windows in the tray','Avvia con Windows nell’area di notifica'):t('Start at login','Avvia all’accesso')}<input type="checkbox" disabled={snapshot.demo||snapshot.installation==='portable'} bind:checked={draft.autostart}/></label>
    <label>{t('Tray icon click','Clic sull’icona nella tray')}<select bind:value={draft.clickMain}><option value={false}>Companion</option><option value={true}>{label('main')}</option></select></label>
    <h2>{t('Companion layout','Layout Companion')}</h2>
    {#each (draft.secondEnabled===false?['first']:['first','second']) as owner}
     <label>{owner==='first'?t('Main companion position','Posizione Companion principale'):t('Companion Twice position','Posizione Companion Twice')}
      <select value={(draft.dockOwner??'first')===owner?draft.dock:'off'} onchange={e=>position(owner,e.currentTarget.value)}>
       <option value="off">{t('Free','Libera')}</option>
       <option value="left">{t('Dock left','Affianca a sinistra')}</option>
       <option value="right">{t('Dock right','Affianca a destra')}</option>
      </select>
     </label>
    {/each}
    {#if draft.secondEnabled!==false}<p>{t('Docking one Companion sets the other to Free.','Affiancando una Companion, l’altra torna libera.')}</p>{/if}
    {#if draft.dock==='left'||draft.dock==='right'}
     {#if isWindows}
     <label>{t('Resize the main window too','Ridimensiona anche la finestra principale')}<input type="checkbox" bind:checked={draft.dockMain}/></label>
     {#if draft.dockMain}
      <label>{t('Collapse Companion Browser while paired','Comprimi Companion Browser durante l’affiancamento')}<input type="checkbox" bind:checked={draft.collapseOnSide}/></label>
     {/if}
     {/if}
     <label>{t('Preferred width','Larghezza preferita')} · {draft.dockWidth} px<input type="range" min="360" max="720" step="20" bind:value={draft.dockWidth}/></label>
     <p>{t('On next open, resize the foreground window to fit. A new maximized window on that monitor takes its place. Hide the companion to restore the previous size.','Alla prossima apertura ridimensiona la finestra attiva. Una nuova finestra massimizzata sullo stesso monitor ne prende il posto. Nascondi la Companion per ripristinare le dimensioni.')}</p>
    {/if}
    <h2>{t('Default free window size','Dimensioni predefinite in modalità libera')}</h2>
    <p>{t('Used by both Companions on first open, reset or return from side mode.','Per entrambe le Companion alla prima apertura, al ripristino o al ritorno dalla modalità laterale.')}</p>
    <label>{t('Width (px)','Larghezza (px)')}<input type="number" min="360" max="8192" step="1" bind:value={draft.freeWidth}/></label>
    <label>{t('Height (px)','Altezza (px)')}<input type="number" min="320" max="8192" step="1" bind:value={draft.freeHeight}/></label>
    <button onclick={()=>{if(draft){draft.freeWidth=420;draft.freeHeight=612}}}>{t('Restore defaults','Ripristina valori predefiniti')} · 420 × 612</button>
    <label>{t('Floating composer in companions','Editor flottante nelle Companion')}<input type="checkbox" bind:checked={draft.floating}/></label>
    <h2>{t('Browsing','Navigazione')}</h2>
    <label>{t('Back and forward controls','Comandi Indietro e Avanti')}<input type="checkbox" bind:checked={draft.navigation}/></label>
    {#if isWindows}
    <label>{t('Save memory on inactive tabs','Risparmia memoria sulle schede inattive')}<input type="checkbox" bind:checked={draft.memorySaver}/></label>
    {#if draft.memorySaver}
     <label>{t('Keep selected tabs ready','Mantieni pronte le schede selezionate')}<input type="checkbox" bind:checked={draft.keepSelectedReady}/></label>
     <p>{t('Excludes the selected tab in Main Window and each Companion from memory saving while minimized or hidden. Windows can still reclaim memory.','Esclude dal risparmio memoria la scheda selezionata nella finestra principale e in ciascuna Companion anche se ridotte a icona o nascoste. Windows può comunque liberare memoria.')}</p>
    {/if}
    {/if}
    <h2>Companion Twice</h2>
    <label>{t('Enable second Companion','Abilita seconda Companion')}<input type="checkbox" bind:checked={draft.secondEnabled} onchange={e=>{if(!e.currentTarget.checked&&draft?.dockOwner==='second')position('first','off')}}/></label>
    <p>{t('Turning this off keeps all shared tabs in Companion Main.','Se disattivi questa opzione tutte le schede condivise restano in Companion Main.')}</p>
    <h2>{label('pin')}</h2>
    {#each (draft.secondEnabled===false?['first']:['first','second']) as w,i}<label>{label(w)}<input type="checkbox" bind:checked={draft.pins[i]}/></label>{/each}
  {:else if panel==='browser'}
    <h2>Companion Browser</h2>
    <label>{t('Open external links in private tabs','Apri i link esterni in schede private')}<input id="enable-reader" type="checkbox" bind:checked={draft.references}/></label>
    {#if draft.references}
     <label>{t('Default panel width','Larghezza predefinita pannello')}
      <input type="range" min="50" max="150" step="1" bind:value={draft.browserWidth}/>
      <output>{draft.browserWidth??100}%</output>
     </label>
     <label>{t('New tab page','Pagina nuova scheda')}
      <select value={draft.browserHome==='about:blank'?'blank':draft.browserHome==='https://www.google.com/'?'google':'custom'} onchange={e=>draft!.browserHome=e.currentTarget.value==='blank'?'about:blank':e.currentTarget.value==='google'?'https://www.google.com/':''}>
       <option value="blank">about:blank</option><option value="google">Google</option><option value="custom">{t('Custom','Personalizzata')}</option>
      </select>
     </label>
     {#if draft.browserHome!=='about:blank'&&draft.browserHome!=='https://www.google.com/'}
      <label>{t('Home address','Indirizzo iniziale')}<input placeholder="https://example.org" bind:value={draft.browserHome}/></label>
      <p>{t('Invalid or non-external addresses open a blank page.','Gli indirizzi non validi o interni aprono una pagina vuota.')}</p>
     {/if}
     {#if isWindows}
      <label>{t('Keep cached resources after closing tabs','Mantieni le risorse in cache dopo la chiusura')}<input type="checkbox" bind:checked={draft.referenceCache}/></label>
      {#if draft.referenceCache}
       <label>{t('Hours after closing the last tab','Ore dalla chiusura dell’ultima scheda')}<select bind:value={draft.cacheHours}>{#each Array.from({length:24},(_,i)=>i+1) as n}<option value={n}>{n}</option>{/each}</select></label>
       <p>{t('Cache expires when you quit the app at the latest.','La cache scade al più tardi all’uscita dall’app.')}</p>
      {/if}
     {/if}
    {/if}
  {:else if panel==='permissions'&&isWindows}
    <Permissions accounts={snapshot.settings.accounts} initial={active?.account??snapshot.settings.account} {lang} bind:inputs={draft.mediaInputs}/>
  {:else if panel==='accounts'}
    <p>{t('Choose the default for new tabs. Right-click a tab to switch only its profile.','Scegli il profilo predefinito per le nuove schede. Clic destro su una scheda per cambiarne solo il profilo.')}</p>
    {#each draft.accounts as a,i (a)}
     <div class="row">
      <button {@attach sortable} data-sort="account" data-item={a} class="line" aria-pressed={a===draft.account} onclick={()=>draft!.account=a}><Users/>{a}{#if a===draft.account}<Check/>{/if}</button>
      {#if draft.accounts.length>1}
       <button title={t('Move up','Sposta su')+' · '+a} disabled={!i} onclick={()=>reorder('account',a,draft!.accounts[i-1])}>↑</button>
       <button title={t('Move down','Sposta giù')+' · '+a} disabled={i===draft.accounts.length-1} onclick={()=>reorder('account',a,draft!.accounts[i+1])}>↓</button>
      {/if}
      {#if snapshot.settings.accounts.includes(a)}
       <button class="danger" disabled={dirty||snapshot.demo} title={label('remove-profile')+' · '+a+' · '+t('Close tabs and clear local data','Chiude le schede e cancella i dati locali')} onclick={()=>{cookieTarget=a;void act('remove-profile')}}><X/></button>
      {/if}
     </div>
    {/each}
    <form onsubmit={e=>{e.preventDefault();add()}}><input aria-label={t('Profile name','Nome profilo')} placeholder={t('Profile name','Nome profilo')} maxlength="40" bind:value={account}/><button disabled={!account.trim()}><Plus/>{t('Add','Aggiungi')}</button></form>
    <h2>{t('Profile cookies','Cookie dei profili')}</h2>
    {#each snapshot.settings.accounts as profile}
     <button class="line danger" disabled={snapshot.demo} onclick={()=>{cookieTarget=profile;void act('cookies')}}>{label('cookies')} · {profile}</button>
    {/each}
  {:else if panel==='shortcuts'}
    {#if snapshot.hotkeyReady===false&&snapshot.settings.hotkey}
     <p role="alert">{t('The system could not register the global shortcut. Another app may be using it. Choose a different combination or quit the other app and restart Companion.','Il sistema non ha registrato la scorciatoia globale. Potrebbe usarla un’altra app. Cambia combinazione oppure chiudi l’altra app e riavvia Companion.')}</p>
    {/if}
    <label>{t('Hold Alt and double-tap to open a new tab','Tieni premuto Alt e premi due volte il tasto per aprire una nuova scheda')}<input type="checkbox" bind:checked={draft.nnAlt} onchange={()=>{if(recording==='double-tap')recording=''}}/></label>
    {#if draft.nnAlt}
     <div class="row">{t('Double-tap key','Tasto da premere due volte')}
      <button class="key" aria-label={t('Double-tap key','Tasto da premere due volte')} aria-pressed={recording==='double-tap'}
       title={t('Press one character without modifiers. Escape cancels.','Premi un carattere senza modificatori. Esc annulla.')}
       onclick={()=>recording=recording==='double-tap'?'':'double-tap'}>
       {recording==='double-tap'?t('Press keys…','Premi i tasti…'):(snapshot?.platform==='macos'?'Option':'Alt')+' + '+Array(2).fill((draft.nnKey||'n').toUpperCase()).join(' · ')}
      </button>
     </div>
    {/if}
    {#if draft.secondEnabled!==false}<p>{t('Select a key binding and press the new combination. Escape cancels. Tap the final key twice for Companion Twice.','Seleziona un comando e premi la nuova combinazione. Esc annulla. Premi due volte il tasto finale per Companion Twice.')}</p>{/if}
    {#each ['global',...new Set([...local,...Object.keys(draft.shortcuts)])] as k}
     
     <div class="row">{k==='global'?t('Global shortcut','Scorciatoia globale'):label(k)}
      <div><button class="key" onclick={()=>recording=k}>{recording===k?t('Press keys…','Premi i tasti…'):(k==='global'?draft.hotkey:draft.shortcuts[k])||t('Off','No')}</button>
      {#if k!=='global'}<button title={t('Disable','Disattiva')+' '+label(k)} onclick={()=>{draft!.shortcuts[k]='';recording=''}}><X/></button>{/if}</div>
     </div>
    {/each}
  {:else}
    {#if isWindows||snapshot.updatable}
    <h2>{t('Updates','Aggiornamenti')} · {snapshot.version}</h2>
    <p>{!isWindows?snapshot.platform:snapshot.installation==='portable'?t('Portable · data stored beside the app','Portable · dati accanto all’app'):snapshot.installation==='all-users'?t('Installed for all users','Installata per tutti gli utenti'):t('Personal installation','Installazione personale')}</p>
    <label>{t('Check GitHub for updates','Controlla aggiornamenti su GitHub')}
     <select disabled={snapshot.demo} value={draft.checkUpdates ? (draft.updateHours??6) : -1}
      onchange={e=>{
       if(!draft)return
       const hours=Number(e.currentTarget.value)
       draft.checkUpdates=hours>=0
       if(hours>=0)draft.updateHours=hours
      }}>
      <option value={1}>{t('Every hour','Ogni ora')}</option>
      <option value={6}>{t('Every 6 hours','Ogni 6 ore')}</option>
      <option value={12}>{t('Every 12 hours','Ogni 12 ore')}</option>
      <option value={24}>{t('Every 24 hours','Ogni 24 ore')}</option>
      <option value={0}>{t('Only at startup','Solo all’avvio')}</option>
      <option value={-1}>{t('Manual only','Solo manualmente')}</option>
     </select>
    </label>
    {#if draft.checkUpdates && draft.updateHours!==0}
     <p>{t('Also checks at startup. Installation always requires confirmation.','Verifica anche all’avvio. L’installazione richiede sempre conferma.')}</p>
    {/if}
    <button class="line" disabled={checking||snapshot.demo||busy} onclick={checkUpdates}>{checking?t('Checking…','Verifica…'):t('Check for updates','Controlla aggiornamenti')}</button>
    {#if snapshot.available}
     <button class="primary" disabled={dirty||busy||checking} onclick={proposeUpdate}>{t('Update','Aggiorna')} · {snapshot.available}</button>
     {#if dirty}<p>{t('Save settings before updating.','Salva le impostazioni prima di aggiornare.')}</p>{/if}
    {:else if checked}<p role="status">{t('No newer stable release.','Nessuna versione stabile più recente.')}</p>{/if}
    {:else}
     <h2>{snapshot.platform} · {snapshot.version}</h2>
     <p>{t('Preview build. Download updates from GitHub.','Versione di prova. Scarica gli aggiornamenti da GitHub.')}</p>
    {/if}
    <h2>{t('Sign-in troubleshooting','Problemi di accesso')}</h2>
    <label>{t('Allow web pop-ups until restart','Consenti popup web fino al riavvio')}<input type="checkbox" bind:checked={draft.allowPopups}/></label>
    <p>{t('Use only for trusted sign-in pages. Pop-ups use your profile and bypass Companion Browser.','Usa solo per accessi fidati. I popup usano il profilo e ignorano Companion Browser.')}</p>
    <h2>{t('Open a website','Apri un sito')}</h2>
    <p>{t('Only open trusted HTTPS addresses. The site uses the selected profile.','Apri solo indirizzi HTTPS affidabili. Il sito usa il profilo selezionato.')}</p>
    <label>{t('Profile','Profilo')}<select bind:value={urlProfile}>{#each snapshot.settings.accounts as profile}<option>{profile}</option>{/each}</select></label>
    <form onsubmit={e=>{
      e.preventDefault()
      if(!dirty&&!snapshot?.demo&&urlField.trim())void act('open-url',{url:urlField.trim(),account:urlProfile})
    }}>
     <input type="url" aria-label="URL" placeholder="https://…" autocomplete="off" spellcheck="false" maxlength="4096" pattern="https://.+" required bind:value={urlField}/>
     <button disabled={busy||dirty||snapshot.demo||!urlField.trim()}>{t('Open in new tab','Apri in nuova scheda')}</button>
    </form>
    {#if dirty}<p>{t('Save settings before opening a website.','Salva le impostazioni prima di aprire un sito.')}</p>{/if}
    <h2>{t('Browsing data','Dati di navigazione')}</h2>
    {#if isWindows}<button class="line" disabled={snapshot.demo} onclick={()=>act('cache')}>{label('cache')}</button>{/if}
    {#each snapshot.settings.accounts as profile}
    {#if isWindows}<button class="line" disabled={snapshot.demo} onclick={()=>{cookieTarget=profile;void act('local-storage')}}>{label('local-storage')} · {profile}</button>{/if}
     <button class="line" disabled={snapshot.demo} onclick={()=>{cookieTarget=profile;void act('google-cookies')}}>{label('google-cookies')} · {profile}</button>
    {/each}
    <button class="line danger" disabled={snapshot.demo} onclick={()=>{cookieTarget='';void act('all-cookies')}}>{label('all-cookies')}</button>
    {#if isWindows}<button class="line danger" disabled={snapshot.demo} onclick={()=>act('factory-reset')}>{label('factory-reset')}</button>{/if}
    <h2>{t('Diagnostics','Diagnostica')} · {snapshot.version}</h2>
    <p>{t('Records the last 96 window and action events in memory. Turning this off clears them. Export replaces latest.json locally.','Conserva in memoria gli ultimi 96 eventi di finestre e comandi. Disattiva per cancellarli. Esporta sostituisce latest.json in locale.')}</p>
    <button class="line" aria-pressed={!!snapshot.diagnostics} onclick={()=>send('trace',{enabled:!snapshot?.diagnostics})}>{snapshot.diagnostics?t('Stop and clear','Ferma e cancella'):t('Start diagnostics','Avvia diagnostica')}</button>
    {#if snapshot.diagnostics}
     <button class="line" onclick={()=>inspect('report')}>{t('Preview report','Anteprima rapporto')}</button>
     <button class="line" onclick={()=>inspect('export')}>{t('Export and open folder','Esporta e apri cartella')}</button>
     {#if report}<textarea readonly aria-label="JSON" value={report}></textarea>{/if}
    {/if}
    <h2>CSS &amp; JavaScript</h2>
    {#if snapshot.safe||snapshot.demo}<p>{t('Custom code is blocked for this session.','Codice personalizzato bloccato per questa sessione.')}</p>{/if}
    <label>{t('Enable custom code','Abilita codice personalizzato')}<input type="checkbox" bind:checked={draft.customEnabled}/></label>
    <p>{t('Custom scripts can read conversations and act as you. Only use code you trust. Reload tabs to remove previous script effects.','Gli script possono leggere le conversazioni e agire per tuo conto. Usa solo codice affidabile. Ricarica le schede per rimuovere gli effetti degli script precedenti.')}</p>
    <label class="code">CSS<textarea spellcheck="false" bind:value={draft.css}></textarea></label>
    <label class="code">JavaScript<textarea spellcheck="false" bind:value={draft.js}></textarea></label>
  {/if}
  </article>
 {:else if panel==='context'}
  <h1 tabindex="-1">{t('Load with Context','Carica con contesto')}</h1>
  {#if canShare&&sourceTab===active?.id}
   <p>{t('Use Share in ChatGPT and copy the link for this chat. Anyone with a personal share link can read it. Workspace access may be restricted.','Usa Condividi in ChatGPT e copia il link della chat. Chi ha un link personale può leggerla. Gli spazi di lavoro possono limitare l’accesso.')}</p>
   <p>{t('Source','Origine')} · {active?.account}</p>
   <label>{t('Open as','Apri come')}<select bind:value={recipient}>{#each recipients as a}<option>{a}</option>{/each}</select></label>
   <label class="code">{t('Shared link','Link condiviso')}<input type="url" autocomplete="off" spellcheck="false" style="max-width:100%;width:100%" placeholder="https://chatgpt.com/share/…" bind:value={shared}/></label>
   <p>{t('Check the link before opening. It may point to a different chat. The original stays open.','Verifica il link prima di aprirlo. Potrebbe riferirsi a un’altra chat. L’originale resta aperta.')}</p>
   <button class="primary" disabled={busy||!recipients.includes(recipient)||!shared.trim()} onclick={transferContext}>{t('Open in new tab','Apri in nuova scheda')}</button>
  {:else}<p>{t('Tab or accounts changed. Reopen the menu.','Scheda o profili cambiati. Riapri il menu.')}</p>{/if}
 {:else if panel==='tabs'}
  <h1 tabindex="-1">{label('tabs')}</h1>
  <input id="find-tab" type="search" autocomplete="off" placeholder={t('Find a tab or profile','Cerca scheda o profilo')} aria-label={t('Find a tab or profile','Cerca scheda o profilo')} bind:value={query} onkeydown={e=>{if(e.key==='Enter'&&!e.isComposing&&results.length)void act('select',{id:results[0].id})}}/>
  {#each results as tab,i (tab.id)}
   <div class="row">
    <button class="line" aria-pressed={snapshot.active===tab.id} onclick={()=>act('select',{id:tab.id})}>{tab.account} · {tab.title||label(tab.temporary?'temp':'new')}{tab.selectedIn?' · '+label(tab.selectedIn):''}</button>
    {#if !query&&results.length>1}
     <button title={t('Move up','Sposta su')+' · '+tab.title} disabled={!i} onclick={()=>reorder('tab',tab.id,results[i-1].id)}>↑</button>
     <button title={t('Move down','Sposta giù')+' · '+tab.title} disabled={i===results.length-1} onclick={()=>reorder('tab',tab.id,results[i+1].id)}>↓</button>
    {/if}
    <button title={label('close')} onclick={()=>act('close',{id:tab.id})}><X/></button>
   </div>
  {:else}<p>{t('No matching tabs','Nessuna scheda trovata')}</p>{/each}
  <button class="line" onclick={()=>act('new')}><Plus/>{label('new')}</button>
  <button class="line" onclick={()=>act('temp')}><MessageCircleDashed/>{label('temp')}</button>
 {/if}
</section>
{#if draft&&!pending}<footer><button onclick={()=>show('')}>{label('cancel')}</button><button class="primary" disabled={!dirty||busy||!!recording} onclick={()=>act('save')}>{label('save')}</button></footer>{/if}
{/if}
{/if}
{#if error}<div class="error" role="alert" title={error}><span>{error}</span><button title="OK" onclick={()=>{showError('');if(!snapshot)send('state')}}><X/></button></div>{/if}
</div>


