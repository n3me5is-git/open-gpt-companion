// Windows VM only. Run in an isolated user session without another app instance.
// node docs/tests/profile-isolation.cjs <path to portable exe>
const {chromium}=require('@playwright/test')
const {spawn}=require('node:child_process')
const fs=require('node:fs'),path=require('node:path')
const wait=ms=>new Promise(r=>setTimeout(r,ms))
;(async()=>{
 const source=path.resolve(process.argv[2])
 const base='Open-GPT-Companion-Portable.exe'
 if(process.platform!=='win32'||path.basename(source)!==base)throw Error('Use the Windows portable package')
 const dir=fs.mkdtempSync(path.join(require('node:os').tmpdir(),'ogc-qa-'))
 const exe=path.join(dir,base)
 fs.copyFileSync(source,exe)
 fs.mkdirSync(path.join(dir,'Data'))
 fs.writeFileSync(path.join(dir,'Data','settings.json'),JSON.stringify({
  accounts:['Personal','Work'],account:'Personal',defaultZoom:125,references:true,checkUpdates:false,restore:false
 }))
 const child=spawn(exe,['--ogc-main'],{windowsHide:true,env:{...process.env,
  WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:'--remote-debugging-port=0 --remote-debugging-address=127.0.0.1'}})
 const ports=new Set(),browsers=[]
 const connect=async()=>{
  for(const x of fs.readdirSync(dir,{recursive:true}).filter(x=>x.endsWith('DevToolsActivePort'))){
   const port=Number(fs.readFileSync(path.join(dir,x),'utf8').split('\n')[0])
   if(!ports.has(port)&&Number.isInteger(port)&&port>1024&&port<65536){
    browsers.push(await chromium.connectOverCDP('http://127.0.0.1:'+port))
    ports.add(port)
   }
  }
 }
 try{
 await wait(22000)
 if(child.exitCode!==null)throw Error('Close other instances and retry')
 await connect()
 const pages=()=>browsers.flatMap(b=>b.contexts().flatMap(c=>c.pages()))
 const local=pages().filter(p=>p.url().startsWith('http://tauri.localhost')&&!p.url().includes('?'))
 let shell
 for(const candidate of local){
  if(await candidate.evaluate(()=>window.__TAURI_INTERNALS__.metadata.currentWebview.label)==='main')shell=candidate
 }
 const call=(action,data={})=>shell.evaluate(({action,data})=>window.__TAURI_INTERNALS__.invoke('dispatch',{action,data}),{action,data})
 const state=await call('state')
 const check=require('node:assert/strict').deepEqual
 check(state.installation,'portable')
 check(state.settings.accounts,['Personal','Work'])
 check(state.win,'main')
 const zoom=(id,op)=>call('zoom',{id,op})
 check(await zoom(state.active,'read'),125)
 await zoom(state.active,'in')
 check(await zoom(state.active,'read'),150)
 console.log('PASS page zoom')
 const first=pages().find(p=>p.url().startsWith('https://chatgpt.com/'))
 const mark=(p,value)=>p.evaluate(value=>{if(value){document.cookie='ogcTest='+value+'; path=/; Secure';localStorage.setItem('ogcTest',value)}return [document.cookie.split('; ').find(x=>x.startsWith('ogcTest='))?.slice(8)||null,localStorage.getItem('ogcTest')]},value)
 console.log(await mark(first,'one'))
 const other=await call('new')
 await wait(4500)
 const second=pages().find(p=>p!==first&&p.url().startsWith('https://chatgpt.com/'))
 check(await mark(second),['one','one'])
 check(await zoom(other.active,'read'),125)
 check(await zoom(state.active,'read'),150)
 await zoom(state.active,'reset')
 check(await zoom(state.active,'read'),125)
 console.log('PASS independent zoom and reset')
 await call('switch-profile',{id:other.active,account:'Work'})
 await wait(7000)
 await connect()
 const third=pages().find(p=>p!==first&&p!==second&&p.url().startsWith('https://chatgpt.com/'))
 check(await mark(third),[null,null])
 check(await mark(third,'two'),['two','two'])
 check(await mark(first),['one','one'])
 console.log('PASS isolated cookie and local storage')
 await call('local-storage',{account:'Work',confirmed:true})
 await wait(3000)
 check(await mark(first),['one','one'])
 check(await mark(third),['two',null])
 await call('cookies',{account:'Work',confirmed:true})
 await wait(2000)
 check(await mark(third),[null,null])
 check(await mark(first),['one','one'])
 console.log('PASS Personal unaffected')
 const reader=(action,id='')=>shell.evaluate(({action,id})=>window.__TAURI_INTERNALS__.invoke('reference_action',{action,id}),{action,id})
 const panel=await reader('panel')
 const scale=op=>reader('zoom',JSON.stringify({id:panel.active,op}))
 check(await scale('read'),125)
 await scale('out')
 check(await scale('read'),110)
 await reader('dock')
 await wait(1500)
 console.log('PASS docked browser zoom and undock')

 }finally{
  await Promise.allSettled(browsers.map(b=>b.close()))
  if(child.exitCode===null)child.kill()
  console.log('Disposable test folder:',dir)
 }
})().catch(err=>{console.error(err.message);process.exitCode=1})
