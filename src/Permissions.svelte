<script lang="ts">
 import {onMount,tick} from 'svelte'
 import InputPreview from './InputPreview.svelte'
 import {invoke} from '@tauri-apps/api/core'
 import {translate} from './i18n'
 import type {Settings} from './model'
 let {accounts,initial,lang,inputs=$bindable()}:{accounts:string[],initial:string,lang:string,inputs?:Settings['mediaInputs']}=$props()
 const kinds=['audio','video'] as const
 let devices=$state<{kind:string,id:string,label:string}[]>([])
 const current=$derived(inputs?.find(p=>p.account===account))
 const selectors=$derived(kinds.map(kind=>({
  kind,options:devices.filter(d=>d.kind===kind+'input'),value:current?.[kind]??''
 })))
 function choose(kind:typeof kinds[number],id:string){
  const row={...current,account}
  if(id)row[kind]=id
  else delete row[kind]
  const next=(inputs??[]).filter(p=>p.account!==account)
  if(row.audio||row.video)next.push(row)
  inputs=next.length?next:undefined
 }
 const t=(en:string,italian:string)=>translate(lang,en,italian)
 const permissions=[
  ['microphone','Microphone','Microfono'],['camera','Camera','Fotocamera'],
  ['notifications','Notifications','Notifiche'],['location','Location','Posizione'],
  ['clipboard','Read clipboard','Lettura appunti'],['downloads','Multiple automatic downloads','Download automatici multipli']
 ]
 let account=$state(''),waiting=$state(true),failed=$state(false),updated=$state(false)
 let values=$state<Record<string,string>>({})
 let scan=0
 async function refreshInputs(){
  const request=++scan
  const rows=await invoke<typeof devices>('dispatch',{action:'media-inputs',data:{account}}).catch(()=>[])
  if(request===scan)devices=rows
 }
 async function openList(e:PointerEvent & {currentTarget:HTMLSelectElement}){
  if(e.button!==0)return
  const select=e.currentTarget
  if(!select.showPicker){void refreshInputs();return}
  e.preventDefault()
  select.focus()
  await refreshInputs()
  await tick()
  if(select.isConnected && document.activeElement===select){
   try{select.showPicker()}catch{select.focus()}
  }
 }
 async function read(profile:string,kind?:string,choice?:string){
  account=profile
  devices=[]
  waiting=true
  failed=false
  updated=false
  try{
   const next=await invoke<Record<string,string>>('dispatch',{action:'permissions',data:{account:profile,kind,choice}})
   values=next
   await refreshInputs()
   if(kind && (next[kind]??'ask')!==choice)failed=true
   else updated=!!kind
  }catch{failed=true}
  finally{waiting=false}
 }
 onMount(()=>{
  void read(initial)
  const changed=()=>{void refreshInputs()}
  navigator.mediaDevices?.addEventListener('devicechange',changed)
  return ()=>navigator.mediaDevices?.removeEventListener('devicechange',changed)
 })
</script>
<p>{t('Changes apply immediately to chatgpt.com for this profile, even if you cancel other settings. Ask removes the saved decision.','Le modifiche si applicano subito a chatgpt.com per questo profilo, anche se annulli le altre impostazioni. Chiedi rimuove la scelta salvata.')}</p>
<label>{t('ChatGPT profile','Profilo ChatGPT')}
 <select disabled={waiting} value={account} onchange={e=>read(e.currentTarget.value)}>
  {#each accounts as profile}<option value={profile}>{profile}</option>{/each}
 </select>
</label>
{#if failed}
 <p role="alert">{t('Could not verify permissions. Check WebView2 and try again.','Impossibile verificare i permessi. Controlla WebView2 e riprova.')}</p>
{:else}
 {#each permissions as item}
  <label>{t(item[1],item[2])}
   <select aria-label={t(item[1],item[2])} disabled={waiting} value={values[item[0]]??'ask'} onchange={e=>read(account,item[0],e.currentTarget.value)}>
    <option value="ask">{t('Ask','Chiedi')}</option>
    <option value="allow">{t('Allow','Consenti')}</option>
    <option value="block">{t('Block','Blocca')}</option>
   </select>
  </label>
 {/each}
{/if}
<div class="row">
 <button disabled={waiting} onclick={()=>read(account)}>{t('Refresh permissions','Aggiorna permessi')}</button>
 <small role="status">{waiting?t('Checking…','Verifica…'):updated?t('Applied','Applicato'):''}</small>
</div>
<p>{t('End active calls and reload the affected tabs after saving drafts. Windows privacy settings can block devices. Notification delivery also depends on ChatGPT and Windows → System → Notifications.','Termina le chiamate attive e ricarica le schede interessate dopo aver salvato le bozze. Le impostazioni privacy di Windows possono bloccare i dispositivi. Le notifiche dipendono anche da ChatGPT e da Windows → Sistema → Notifiche.')}</p>
<h3>{t('Input devices','Dispositivi di ingresso')}</h3>
<p>{t('Local previews stop after 30 seconds. First use may briefly activate the default device for permission.','Le anteprime locali si fermano dopo 30 secondi. Al primo uso può attivarsi brevemente il dispositivo predefinito per autorizzare l’accesso.')}</p>
<p>{t('Save to use these devices on the next call. If devices are missing, allow access in a ChatGPT tab for this profile, then refresh.','Salva per usare questi dispositivi dalla prossima chiamata. Se mancano dispositivi, consenti l’accesso in una scheda ChatGPT di questo profilo, poi aggiorna.')}</p>
{#each selectors as {kind,options,value} (kind)}
 <label>{kind==='audio'?t('Preferred microphone','Microfono preferito'):t('Preferred webcam','Webcam preferita')}
  <select disabled={waiting} {value} title={options.find(d=>d.id===value)?.label} onpointerdown={openList} onkeydown={e=>{if(['Enter',' ','ArrowDown','ArrowUp'].includes(e.key))void refreshInputs()}} onchange={e=>choose(kind,e.currentTarget.value)}>
   <option value="">{t('System default','Predefinito di sistema')}</option>
   {#if value&&!options.some(d=>d.id===value)}<option {value} disabled>{t('Unavailable','Non disponibile')}</option>{/if}
   {#each options as device}<option value={device.id}>{device.label}</option>{/each}
  </select>
 </label>
 {#key JSON.stringify([account,kind,value,waiting,options.find(d=>d.id===value)?.label])}
  <InputPreview {lang} {kind} id={value} label={options.find(d=>d.id===value)?.label} blocked={waiting||values[kind==='audio'?'microphone':'camera']==='block'}/>
 {/key}
{/each}
<style>
 label+label{border-top:1px solid var(--hover)}
 select{width:min(46%,240px);text-overflow:ellipsis}
 small{color:var(--accent)}
</style>
