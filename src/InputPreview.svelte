<script lang="ts">
 import {onDestroy} from 'svelte'
 import {translate} from './i18n'
 let {kind,id,label,lang,blocked}:{kind:'audio'|'video',id:string,label?:string,lang:string,blocked:boolean}=$props()
 const t=(en:string,it:string)=>translate(lang,en,it)
 let player=$state<HTMLVideoElement>()
 let active=$state(false),busy=$state(false),error=$state(false),level=$state(0)
 let generation=0,frame=0,limit:ReturnType<typeof setTimeout>|undefined
 let stream:MediaStream|undefined,ctx:AudioContext|undefined
 function release(s?:MediaStream){s?.getTracks().forEach(track=>track.stop())}
 function stop(){
  ++generation
  clearTimeout(limit)
  cancelAnimationFrame(frame)
  release(stream)
  stream=undefined
  if(player)player.srcObject=null
  if(ctx)void ctx.close().catch(()=>{})
  ctx=undefined
  active=false
  busy=false
  level=0
 }
 onDestroy(stop)
 async function start(){
  stop()
  error=false
  busy=true
  const token=generation
  const capture=(key?:string)=>navigator.mediaDevices.getUserMedia({[kind]:key?{deviceId:{exact:key}}:true})
  try{
   // Device IDs differ between the settings and ChatGPT origins. Never
   // silently preview a different device when the selection cannot be mapped.
   let localId=''
   if(id){
    if(!label)throw Error()
    const list=async()=> (await navigator.mediaDevices.enumerateDevices()).filter(d=>d.kind===kind+'input'&&d.label)
    let rows=await list()
    if(token!==generation)return
    if(!rows.length){
     const permission=await capture()
     if(token!==generation){release(permission);return}
     stream=permission
     try{rows=await list()}finally{release(permission);if(stream===permission)stream=undefined}
    }
    const matches=rows.filter(d=>d.label.slice(0,120)===label)
    if(matches.length!==1||!matches[0].deviceId)throw Error()
    localId=matches[0].deviceId
   }
   if(token!==generation)return
   const next=await capture(localId)
   if(token!==generation||document.hidden){release(next);return}
   stream=next
   for(const track of next.getTracks())track.onended=()=>{if(token===generation)stop()}
   limit=setTimeout(stop,30000)
   active=true
   busy=false
   if(kind==='video'){
    if(!player)throw Error()
    player.srcObject=next
    await player.play()
   }else{
    const audio=ctx=new AudioContext()
    const analyser=audio.createAnalyser()
    analyser.fftSize=1024
    audio.createMediaStreamSource(next).connect(analyser)
    await audio.resume()
    const samples=new Float32Array(analyser.fftSize)
    function measure(){
     if(token!==generation)return
     analyser.getFloatTimeDomainData(samples)
     const rms=Math.sqrt(samples.reduce((sum,n)=>sum+n*n,0)/samples.length)
     level=Math.min(100,Math.max(level*.85,100+40*Math.log10(Math.max(.0001,rms))))
     frame=requestAnimationFrame(measure)
    }
    measure()
   }
  }catch{if(token===generation){stop();error=true}}
  finally{if(token===generation)busy=false}
 }
</script>
<svelte:document onvisibilitychange={()=>{if(document.hidden)stop()}}/>
<svelte:window onblur={()=>{if(active)stop()}}/>
<div class="preview">
 <button class="primary" disabled={blocked||!!id&&!label} onclick={()=>active||busy?stop():start()}>
  {active||busy?t('Stop preview','Ferma anteprima'):kind==='video'?t('Preview webcam','Anteprima webcam'):t('Test microphone','Prova microfono')}
 </button>
 {#if kind==='audio'}
  <div class="meter" role="meter" aria-label={t('Microphone level','Livello microfono')} aria-valuenow={Math.round(level)} aria-valuemin="0" aria-valuemax="100"><div style:width={level+'%'}></div></div>
 {/if}
</div>
{#if kind==='video'}<video hidden={!active} bind:this={player} muted playsinline></video>{/if}
{#if error}<p role="alert">{t('Preview unavailable. Check access and the selected device.','Anteprima non disponibile. Controlla i permessi e il dispositivo selezionato.')}</p>{/if}
<style>
 .preview{display:flex;align-items:center;gap:12px;margin:6px 0 12px}
 .meter{height:9px;background:var(--hover);flex:1;min-width:52px;border-radius:6px;overflow:hidden}
 .meter div{height:100%;background:var(--accent);transition:width 60ms linear}
 video{width:100%;max-height:230px;object-fit:contain;background:#111;border-radius:10px}
</style>
