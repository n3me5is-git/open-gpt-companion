<script lang="ts">
 import {onMount} from 'svelte'
 import {invoke} from '@tauri-apps/api/core'
 import {getCurrentWindow} from '@tauri-apps/api/window'
 import Paperclip from '@lucide/svelte/icons/paperclip'
 import X from '@lucide/svelte/icons/x'
 import {translate} from './i18n'
 type Row={index:number,win:string,active:boolean,account:string,title:string}
 type Request={token:string,theme:boolean,ask:boolean,valid:boolean,file:string,language:string,rows:Row[]}
 let data=$state<Request>(), selected=$state(-1), busy=$state(false), failed=$state(false)
 const t=(en:string,it:string)=>translate(data?.language,en,it)
 const close=()=>getCurrentWindow().close()
 onMount(()=>{void invoke<Request>('file_action',{action:'list',token:'',index:0}).then(r=>{data=r;if(r.ask)selected=0}).catch(()=>failed=true)})
 async function attach(){
  if(!data||busy||selected<0)return
  busy=true
  try{
   if(await invoke<boolean>('file_action',{action:'attach',token:data.token,index:selected})){await close();return}
  }catch{}
  busy=false
  failed=true
 }
</script>
<svelte:window onkeydown={e=>{if(e.key==='Escape'&&!busy)void close()}}/>
<div class="shell" class:light={!data?.theme} role="dialog" aria-labelledby="heading">
 <div class="top" data-tauri-drag-region><strong id="heading">{data?.ask?t('Ask Open GPT Companion','Chiedi a Open GPT Companion'):t('Send to Chat','Invia alla chat')}</strong><button disabled={busy} aria-label={t('Cancel','Annulla')} onclick={close}><X size={18}/></button></div>
 {#if failed || data?.valid===false}
  <p role="alert">{t('Check the chat and file. Select one local file up to 20 MiB.','Verifica chat e file. Seleziona un solo file locale fino a 20 MiB.')}</p>
 {:else if data}
  <div class="file"><Paperclip size={17}/><bdi dir="ltr">{data.file}</bdi></div>
  <div class="groups">
   {#each ['main','first','second'] as win}
    {@const rows=data.rows.filter(row=>row.win===win)}
    {#if rows.length}
     <fieldset><legend>{win==='main'?t('Main Window','Finestra principale'):win==='first'?'Companion Main':'Companion Twice'}</legend>
      {#each rows as row}
       <label class:active={row.active} class:chosen={selected===row.index}>
        <input type="radio" name="chat" value={row.index} bind:group={selected} disabled={busy}/>
        <span title={row.title}>{row.title}</span><small>{row.account}</small>
       </label>
      {/each}
     </fieldset>
    {/if}
   {/each}
  </div>
  <p>{t('Attaching may upload the file to ChatGPT immediately. You send the message.','Allegando il file potresti caricarlo subito su ChatGPT. Il messaggio lo invii tu.')}</p>
  <div class="bottom"><button disabled={busy} onclick={close}>{t('Cancel','Annulla')}</button><button class="attach" disabled={busy||selected<0} onclick={attach}>{busy?'…':t('Attach file','Allega file')}</button></div>
 {/if}
</div>
<style>
 .shell{padding:16px 18px;gap:12px;border:1px solid var(--hover);box-sizing:border-box}
 .top,.bottom,.file,label{display:flex;align-items:center;gap:9px}
 .top{justify-content:space-between;font-size:16px}
 .bottom{justify-content:flex-end}
 .file{color:var(--sub);font-size:13px;overflow:auto;max-height:68px;overflow-wrap:anywhere;flex-shrink:0}
 .file :global(svg){flex:none;color:var(--accent)}
 .groups{overflow:auto;flex:1}
 fieldset{margin:0 0 8px;padding:0;border:none;min-width:0}
 legend{font-weight:600;color:var(--sub);font-size:12px;margin:4px 0}
 label{cursor:pointer;padding:9px;border-radius:8px;margin-bottom:3px;background:var(--surface)}
 label:hover{background:var(--hover)}
 label.active{color:var(--accent);font-weight:600}
 label.chosen{box-shadow:inset 0 0 0 1px var(--accent)}
 input{accent-color:var(--accent)}
 small,span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
 span{flex:1}
 small{max-width:42%;color:var(--sub)}
 p{margin:0;color:var(--sub);font-size:13px}
 .attach{background:var(--accent);color:var(--surface);font-weight:600;padding:9px 16px}
</style>
