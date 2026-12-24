// Run after npm run build with node src/smoke.mjs on Windows.
import {chromium,expect} from '@playwright/test'
import {readFileSync} from 'node:fs'
import {resolve} from 'node:path'
const browser=await chromium.launch({channel:'msedge',args:['--use-fake-device-for-media-stream','--use-fake-ui-for-media-stream']})
try {
 const upload=await browser.newPage()
 await upload.route('https://chatgpt.com/**',r=>r.fulfill({contentType:'text/html',body:'<form><input type=file><div id="prompt-textarea" contenteditable></div></form>'}))
 await upload.goto('https://chatgpt.com/')
 const attach=readFileSync('src-tauri/src/attach.js','utf8')
 const result=await upload.evaluate(`(()=>{
  const send=(${attach})
  const file={url:location.href,name:"example.txt",prompt:"Review this",size:6,token:'test'}
  let changes=0
  document.addEventListener('change',()=>changes++)
  const editor=document.querySelector('div')
  const first=send({...file,offset:0,bytes:btoa('abc')})
  const midway=changes
  const mismatch=send({...file,offset:4,bytes:btoa('def')})
  const done=send({...file,offset:3,bytes:btoa('def')})
  const bytes=document.querySelector('input').files[0].size
  const wrong=send({...file,url:'https://example.com/',prompt:''})
  const preserve=send({...file,prompt:'',offset:0,bytes:btoa('abcdef')})
  return [first,midway,mismatch,done,bytes,wrong,preserve,changes,editor.innerText]
 })()`)
 expect(result).toEqual([true,0,false,true,6,false,true,2,'Review this'])
 await upload.setContent('<form><input type=file accept="image/*"><input type=file id="octane-mobile-composer-files-input" multiple><input type=file capture><textarea id="mobile-composer-prompt"></textarea></form>')
 const compact=await upload.evaluate(`(()=>{
  const send=(${attach})
  const file={url:location.href,name:"example.pdf",prompt:"Review this",size:3,token:"test",offset:0,bytes:btoa("abc")}
  const editor=document.querySelector('textarea')
  const events=[]
  document.addEventListener('change',e=>events.push(e.target.id))
  const ok=send(file)
  const repeat=send(file)
  const draft=editor.value
  editor.value="Existing draft"
  const keep=send({...file,prompt:''})
  return [ok,repeat,draft,keep,editor.value,events]
 })()`)
 expect(compact).toEqual([true,false,'Review this',true,'Existing draft',['octane-mobile-composer-files-input','octane-mobile-composer-files-input']])
 const mediaCode=readFileSync('src-tauri/src/browser/media.js','utf8')
 const requests=await upload.evaluate(`(async()=>{
   const log=[]
   const devices=Object.assign(new EventTarget(),{
     enumerateDevices:async()=>[{kind:'audioinput',label:'Mic',deviceId:'mic'}, {kind:'audiooutput',label:'Speaker',deviceId:'spk'}],
     getUserMedia:async c=>{log.push(c);return {}}
   })
   Object.defineProperty(navigator,'mediaDevices',{value:devices})
   ${mediaCode}
   configureInputs({audio:'mic',video:'cam'})
   await Promise.resolve()
   const list=window.__ogcInputs.list()
   await devices.getUserMedia({audio:{echoCancellation:true},video:false})
   await devices.getUserMedia({video:{width:720}})
   configureInputs({})
   await devices.getUserMedia({audio:true})
   return [list,log]
 })()`)
 expect(requests).toEqual([[{kind:'audioinput',label:'Mic',id:'mic'}],[
   {audio:{echoCancellation:true,deviceId:{exact:'mic'}},video:false},
   {video:{width:720,deviceId:{exact:'cam'}}},{audio:true}
 ]])
 const modeScript=readFileSync('src-tauri/src/browser/chat_mode.js','utf8')
 await upload.evaluate(()=>document.body.insertAdjacentHTML('beforeend','<header><button data-testid="temporary-chat-button"></button></header>'))
 const toggle=upload.locator('header button')
 expect(await upload.evaluate(modeScript)).toBe(false)
 await toggle.evaluate(b=>b.setAttribute('aria-pressed','true'))
 expect(await upload.evaluate(modeScript)).toBe(true)
 await toggle.evaluate(b=>b.setAttribute('aria-pressed','false'))
 expect(await upload.evaluate(modeScript)).toBe(false)
 await toggle.evaluate(b=>{b.removeAttribute('aria-pressed');b.setAttribute('aria-label','Disattiva chat temporanea')})
 expect(await upload.evaluate(modeScript)).toBe(true)
 await toggle.evaluate(b=>b.remove())
 await upload.evaluate(()=>history.replaceState(null,'','/?temporary-chat=true'))
 expect(await upload.evaluate(modeScript)).toBe(true)
 await upload.evaluate(()=>{history.replaceState(null,'','/c/fixture');document.title='Saved fixture'})
 expect(await upload.evaluate(modeScript)).toBe(false)
 await upload.close()
 for(const width of [340,960]){
  const page=await browser.newPage({viewport:{width,height:600}})
  page.setDefaultTimeout(4000)
  page.on('pageerror',console.error)
  await page.route('http://localhost/**',route=>route.fulfill({path:resolve('dist','.'+(new URL(route.request().url()).pathname.replace(/^\/$/,'/index.html')))}))
  await page.addInitScript(()=>{
   if(location.search==='?files'){
    window.__TAURI_INTERNALS__={transformCallback:()=>1,invoke:async cmd=>cmd==='file_action'?
      {ask:true,valid:true,token:'test',file:'example.txt',theme:location.hash==='#dark',language:'en',rows:[]}:1}
    return
   }
   if(location.search==='?commands'){
    let token=10
    window.__TAURI_INTERNALS__={transformCallback:cb=>{window.reopenMenu=cb;return 1},invoke:async(cmd,p={})=>{
     if(cmd!=='menu_input')return 1
     if(p.action==='choose')window.picked=p.value
     if(p.action==='show')window.menuHeight=p.value
     if(p.action==='read'&&location.hash==='#zoom')return {token:3,dark:window.innerWidth>500,items:[
      {text:'Zoom in',icon:'zoomIn',group:'Zoom'},
      {text:'300% · Reset zoom',icon:'zoomReset',group:'Zoom'},
      {text:'Zoom out',icon:'zoomOut',group:'Zoom'},
      {text:'Close tab',icon:'close',group:'Tab'}]}
     if(p.action==='read'&&location.hash==='#find')return {token:2,dark:false,items:[{icon:'new',text:'New chat'},{icon:'temp',text:'New temporary chat'}],finder:[{title:'Test',account:'Work'},{title:'Draft',account:'Default',current:true}]}
     if(p.action==='read')return {token:++token,dark:window.innerWidth>500,items:[
      {text:'New chat',icon:'new',group:'Chat'},{text:'New temporary chat',icon:'temp',group:'Chat'},
      {text:'Move to Companion Main',icon:'move',group:'Active tab'},
      {text:'Open in ChatGPT',icon:'chatgpt',group:'Conversation'},
      {text:'Delete chat',icon:'delete',group:'Conversation'}]}
    }}
    return
   }
   if(location.search==='?reader'){
    const state={active:'a',tabs:[{id:'a',title:'Example',address:'https://example.org/',loading:false}],hardReload:true,docked:false,collapsed:false,pin:false,dark:false,it:false,demo:false}
    window.readerActions=[]
    window.__TAURI_INTERNALS__={transformCallback:()=>1,invoke:async(cmd,{action,id}={})=>{
     if(cmd!=='reference_action')return 1
     if(action!=='state')window.readerActions.push({action,id})
     if(action==='maximize')state.maximized=!state.maximized
     if(action==='reload')state.tabs[0].loading=true
     if(action==='stop')state.tabs[0].loading=false
     if(action==='pin')state.pin=!state.pin
     if(action==='navigate')state.tabs[0].address=id
     if(action==='dock')state.docked=true
     return structuredClone(state)
    }}
    return
   }
   const state={hotkeyReady:false,win:'first',tabs:[{id:'a',title:'Draft',account:'Default',temporary:true,saved:false}],active:'a',installation:'personal',version:'0.1.6',settings:{references:false,browserWidth:100,browserHome:'about:blank',dockMain:true,collapseOnSide:false,allowPopups:false,referenceCache:false,cacheHours:1,restore:true,duplicateSaved:false,checkUpdates:true,updateHours:6,language:'en',webLanguage:'en-US',dark:false,temporary:false,pins:[true,true],freeWidth:420,freeHeight:612,nnAlt:true,nnKey:'n',fileIntegration:false,secondEnabled:true,hotkey:'Alt+Space',autostart:false,clickMain:false,dock:"off",dockWidth:420,navigation:false,memorySaver:false,keepSelectedReady:true,floating:false,customEnabled:true,css:'body{}',js:'void 0',accounts:['Default'],account:'Default',shortcuts:{new:'Ctrl+T'}}}
   if(location.hash==='#numbered'){
    state.tabs[0].title='Temporary #123'
    state.tabs[0].temporaryNumber=123
    state.settings.accounts.push('Work')
   }
   window.__TAURI_INTERNALS__={transformCallback:()=>1,invoke:async(cmd,{action,data,id}={})=>{
    if(location.hash==='#panel'){
     state.win='main'
     if(cmd==='reference_action'){
      const reader=window.reader??={enabled:true,scale:100,tabs:[],active:'',docked:false,collapsed:false}
      if(action==='panel'||action==='window'){
       reader.active='one'
       reader.tabs=[{id:'one',address:'about:blank',title:'Example'}]
       reader.docked=action==='panel'
      }
      if(action==='width')reader.scale=Number(id)
      if(action==='collapse')reader.collapsed=!reader.collapsed
      if(action==='close-all'){reader.active='';reader.tabs=[];reader.docked=false}
      return structuredClone(reader)
     }
    }
    if(cmd!=='dispatch')return 1
    if(action==='zoom')return 125
    if(action==='media-inputs')window.scans=(window.scans??0)+1
    if(action==='media-inputs')return [{kind:'audioinput',label:'Demo mic',id:'m'},{kind:'videoinput',label:'Demo camera',id:'v'}]
    if(action==='permissions'){
     const values=window.permissions??={}
     if(data.kind)values[data.kind]=data.choice
     return structuredClone(values)
    }
    if(action==='popup')return new Promise(resolve=>{
     const menu=document.createElement('div')
     window.finder=data.finder
     menu.id='popup'
     menu.style='position:fixed;inset:0;z-index:100;background:white'
     const done=value=>{document.removeEventListener('keydown',escape,true);menu.remove();resolve(value)}
     const escape=e=>{if(e.key==='Escape')done(null)}
     document.addEventListener('keydown',escape,true)
     data.items.forEach(({text},index)=>{
      if(!text)return
      const button=document.createElement('button')
      button.textContent=text
      button.onclick=()=>done(index)
      menu.append(button)
     })
     document.body.append(menu)
    })
    if(action==='switch-profile'){
     const tab=state.tabs.find(t=>t.id===data.id)
     tab.account=data.account
     tab.saved=false
    }
    if(['all-cookies','cookies','google-cookies','cache','local-storage','factory-reset'].includes(action)){
     if(data.confirmed!==true)throw Error('Missing confirmation')
     window.cleared=action+':'+(data.account||'')
    }
    if(action==='open-url')window.openRequest=data
    if(action==='check-update')state.available='1.2.3'
    if(action==='install-update')throw Error('Updates must not start on preview')
    if(action==='trace')state.diagnostics=data.enabled
    if(action==='report')return {events:[]}
    if(action==='reorder'){
     const a=state.tabs.findIndex(t=>t.id===data.id),b=state.tabs.findIndex(t=>t.id===data.target)
     state.tabs.splice(b,0,state.tabs.splice(a,1)[0])
    }
    if(action==='save')state.settings=data.settings
    if(action==='context'){
     if(data.source!=='b'||data.target!=='Work'||data.link!=='https://chatgpt.com/share/fixture')throw Error('Incorrect context')
     state.tabs.push({id:'c',title:'Shared',account:'Work',temporary:false,saved:false})
     state.active='c'
    }
    if(action==='temp')window.tempRequested=true
    if(action==='new'){window.requestedType=data.temporary;state.tabs.push({id:'b',title:'Test',account:'Default',temporary:false,saved:true});state.active='b'}
    return structuredClone(state)
   }}
  })
  await page.goto('http://localhost/')
  await expect(page.locator('header').getByTitle('Settings',{exact:true})).toHaveCount(0)
  await expect(page.locator('header')).toHaveCSS('height','44px')
  await page.getByTitle('Global shortcut unavailable').click()
  await expect(page.getByRole('alert')).toContainText('system')
  await page.getByRole('button',{name:'Advanced',exact:true}).click()
  await expect(page.locator('#enable-reader')).toHaveCount(0)
  await page.getByRole('button',{name:'Companion Browser',exact:true}).click()
  await page.locator('#enable-reader').check()
  await expect(page.getByLabel('New tab page')).toBeVisible()
  await expect(page.getByRole('slider',{name:/Default panel width/})).toHaveValue('100')
  await page.locator('#enable-reader').uncheck()
  await page.getByRole('button',{name:'Permissions',exact:true}).click()
  for(const [name,id] of [['Preferred microphone','m'],['Preferred webcam','v']]){
    const picker=page.getByLabel(name)
    await picker.selectOption(id)
    await expect(picker).toHaveValue(id)
    await picker.selectOption('')
  }
  const beforeScans=await page.evaluate(()=>window.scans)
  await page.getByLabel('Preferred webcam').dispatchEvent('pointerdown',{button:0})
  await expect.poll(()=>page.evaluate(()=>window.scans)).toBeGreaterThan(beforeScans)
  for(const name of ['Test microphone','Preview webcam']){
   await page.getByRole('button',{name}).click()
   const stopPreview=page.getByRole('button',{name:'Stop preview'})
   await expect(stopPreview).toBeVisible()
   if(name==='Preview webcam')await expect.poll(()=>page.locator('video').evaluate(v=>v.videoWidth)).toBeGreaterThan(0)
   else await expect.poll(()=>page.getByRole('meter').getAttribute('aria-valuenow')).not.toBe('0')
   await stopPreview.click()
   await expect(stopPreview).toHaveCount(0)
  }
  for(const name of ['Microphone','Camera','Notifications']){
   const selector=page.getByLabel(name,{exact:true})
   for(const choice of ['block','allow','ask']){
    await selector.selectOption(choice)
    await expect.poll(()=>page.evaluate(k=>window.permissions[k],name.toLowerCase())).toBe(choice)
    await expect(selector).toBeEnabled()
   }
  }
  await page.getByRole('button',{name:'Advanced',exact:true}).click()
  const schedule=page.getByLabel('Check GitHub for updates')
  await expect(schedule).toHaveValue('6')
  await expect(schedule.locator('option')).toHaveCount(6)
  for(const hours of ['1','12','24','0','-1','6']){
   await schedule.selectOption(hours)
   await expect(schedule).toHaveValue(hours)
  }
  await page.getByText('Check for updates',{exact:true}).click()
  await page.getByText('Update · 1.2.3').click()
  await expect(page.getByText('Update and restart')).toBeVisible()
  await page.getByRole('button',{name:'Cancel',exact:true}).last().click()
  await page.getByText('Start diagnostics').click()
  await page.getByText('Preview report').click()
  await expect(page.getByLabel('JSON')).toHaveValue(/events/)
  await page.getByText('Stop and clear').click()
  await expect(page.getByLabel('JSON')).toHaveCount(0)
  await schedule.selectOption('-1')
  await page.getByLabel('Enable custom code').uncheck()
  await page.getByRole('button',{name:'Save changes'}).click()
  await page.getByTitle('Global shortcut unavailable').click()
  await page.getByRole('button',{name:'Advanced',exact:true}).click()
  await expect(schedule).toHaveValue('-1')
  await expect(page.getByText('Check for updates',{exact:true})).toBeEnabled()
  await expect(page.getByLabel('Enable custom code')).not.toBeChecked()
  await expect(page.getByLabel('JavaScript')).toHaveValue('void 0')
  await expect(page.getByLabel('CSS',{exact:true})).toHaveValue('body{}')
  await page.keyboard.press('Escape')
  await page.getByTitle('Window menu').click()
  await expect(page.locator('#popup')).toContainText('Reset Companion size')
  await expect(page.locator('#popup')).toContainText('Companion Browser')
  await expect(page.locator('#popup')).toContainText('Main Window')
  await expect(page.getByText('Copy to')).toHaveCount(0)
  await page.keyboard.press('Escape')
  const plus=page.getByTitle(/Right-click for chat type/)
  await plus.click({button:'right'})
  await expect(page.locator('#popup button')).toHaveText(['New chat','New temporary chat'])
  await page.locator('#popup button').last().click()
  await expect.poll(()=>page.evaluate(()=>window.tempRequested)).toBe(true)
  await plus.click({button:'right'})
  await page.locator('#popup button').first().click()
  await expect.poll(()=>page.evaluate(()=>window.requestedType)).toBe(false)
  if(width===960){
   const tabs=page.locator('.title')
   await tabs.first().dragTo(tabs.last())
   await expect(tabs.first()).toHaveAttribute('data-item','b')
   await expect(tabs.first()).toHaveAttribute('aria-pressed','true')
  }
  await page.locator('[data-item="a"]').click({button:'right'})
  await expect(page.locator('#popup button').filter({hasText:/Zoom in|Reset zoom|Zoom out/})).toHaveText(['Zoom in','125% · Reset zoom','Zoom out'])
  await expect(page.locator('#popup')).toContainText('Move to')
  await expect(page.locator('#popup')).not.toContainText('Settings')
  await expect(page.locator('#popup')).not.toContainText('Reload')
  await expect(page.locator('#popup')).not.toContainText('Copy to')
  await expect(page.locator('[data-item="b"]')).toHaveAttribute('aria-pressed','true')
  await page.keyboard.press('Escape')
  await page.getByTitle('Search tabs by title or profile').click()
  if(width<640){
   await page.getByLabel('Find a tab or profile').fill('draft')
   await expect(page.locator('section .row')).toHaveCount(1)
  }else{
   await expect(page.locator('#popup')).toBeVisible()
   expect(await page.evaluate(()=>window.finder.map(t=>t.title))).toEqual(['Test','Draft'])
  }
  await page.keyboard.press('Escape')
  await page.getByTitle('Window menu').click()
  await expect(page.getByText('Copy to')).toBeVisible()
  await expect(page.getByText('Load with Context')).toHaveCount(0)
  await page.getByText('Settings',{exact:true}).click()
  await page.getByRole('button',{name:'Accounts',exact:true}).click()
  await page.getByTitle(/Remove profile · Default/).click()
  await expect(page.getByRole('dialog')).toContainText('cookies')
  await page.getByRole('dialog').getByText('Cancel').click()
  await expect(page.getByRole('dialog')).toHaveCount(0)
  if(width===960){
   await page.getByLabel('Profile name').fill('Default')
   const duplicate=page.getByRole('button',{name:'Add',exact:true})
   await duplicate.click()
   await expect(page.locator('.error')).toBeVisible()
   await page.waitForTimeout(2800)
   await duplicate.click()
   await page.waitForTimeout(2700)
   await expect(page.locator('.error')).toBeVisible()
   await expect(page.locator('.error')).toBeHidden({timeout:4000})
  }
  await page.getByLabel('Profile name').fill('Work')
  await page.getByRole('button',{name:'Add',exact:true}).click()
  const accounts=page.locator('[data-sort="account"]')
  await accounts.last().dragTo(accounts.first())
  await expect(accounts.first()).toHaveAttribute('data-item','Work')
  await page.getByTitle('Move down · Work').click()
  await expect(accounts.first()).toHaveAttribute('data-item','Default')
  await page.getByRole('button',{name:'Save changes'}).click()
  await page.getByTitle('Window menu').click()
  await page.keyboard.press('Escape')
  await page.locator('[data-item="a"]').click({button:'right'})
  await page.getByText('Switch profile · Default…').click()
  await expect(page.getByLabel('New profile')).toHaveValue('Work')
  await page.getByRole('button',{name:'Switch profile',exact:true}).click()
  await expect(page.getByTitle('Work · Draft')).toHaveCount(1)
  await expect(page.getByTitle('Default · Test')).toHaveAttribute('aria-pressed','true')
  await page.getByTitle('Window menu').click()
  await page.locator('#popup').getByText('Settings',{exact:true}).click()
  await page.getByRole('button',{name:'Advanced',exact:true}).click()
  for(const name of ['Clear app cache','Clear local storage · Work','Clear all cookies','Clear Google cookies · Work','Reset all app data']){
   await page.getByText(name,{exact:true}).click()
   const modal=page.getByRole('dialog')
   await expect(modal).toBeVisible()
   await modal.getByText('Cancel').click()
   await expect(modal).toHaveCount(0)
   expect(await page.evaluate(()=>window.cleared)).toBeUndefined()
  }
  await page.getByText('Clear Google cookies · Work').click()
  await page.getByRole('dialog').getByRole('button',{name:'Clear Google cookies'}).click()
  await expect.poll(()=>page.evaluate(()=>window.cleared)).toBe('google-cookies:Work')
  await page.getByText('Clear local storage · Work').click()
  await page.getByRole('dialog').getByRole('button',{name:'Clear local storage'}).click()
  await expect.poll(()=>page.evaluate(()=>window.cleared)).toBe('local-storage:Work')
  await expect(page.getByText('Clear cookies · Work')).toHaveCount(0)
  await page.getByText('Clear all cookies',{exact:true}).click()
  await page.getByRole('dialog').getByRole('button',{name:'Clear all cookies',exact:true}).click()
  await expect.poll(()=>page.evaluate(()=>window.cleared)).toBe('all-cookies:')
  await page.getByRole('button',{name:'Accounts',exact:true}).click()
  await page.getByTitle(/Remove profile · Default/).click()
  await expect(page.getByRole('dialog')).toContainText('cookies')
  await page.getByRole('dialog').getByText('Cancel').click()
  await expect(page.getByRole('dialog')).toHaveCount(0)
  await expect(page.getByText('Clear all cookies')).toHaveCount(0)
  await expect(page.getByText('Clear Google cookies · Work')).toHaveCount(0)
  await page.getByText('Clear cookies · Work').click()
  await page.getByRole('button',{name:'Clear cookies',exact:true}).click()
  await expect.poll(()=>page.evaluate(()=>window.cleared)).toBe('cookies:Work')
  await page.keyboard.press('Escape')
  await page.getByTitle('Window menu').click()
  await page.getByText('Load with Context').click()
  await expect(page.getByLabel('Open as')).toHaveValue('Work')
  await page.getByLabel('Shared link').fill('https://chatgpt.com/share/fixture')
  await page.getByText('Open in new tab').click()
  await expect(page.getByTitle('Work · Shared')).toHaveCount(1)
  await page.getByTitle('Window menu').click()
  await page.getByText('Settings',{exact:true}).click()
  const onClose=page.getByLabel('After closing the active tab')
  await expect(onClose).toHaveValue('switch')
  await onClose.selectOption('new')
  const freeWidth=page.getByLabel('Width (px)',{exact:true})
  const freeHeight=page.getByLabel('Height (px)',{exact:true})
  await expect(freeWidth).toHaveValue('420')
  await expect(freeHeight).toHaveValue('612')
  await freeWidth.fill('405')
  await freeHeight.fill('580')
  await page.getByRole('button',{name:/Restore defaults.*420/}).click()
  await expect(freeWidth).toHaveValue('420')
  await expect(freeHeight).toHaveValue('612')
  const mainPlacement=page.getByLabel('Main companion position')
  const twicePlacement=page.getByLabel('Companion Twice position')
  await mainPlacement.selectOption('right')
  await expect(twicePlacement).toHaveValue('off')
  await twicePlacement.selectOption('left')
  await expect(mainPlacement).toHaveValue('off')
  await expect(twicePlacement).toHaveValue('left')
  await twicePlacement.selectOption('off')
  await expect(mainPlacement).toHaveValue('off')
  await twicePlacement.selectOption('right')
  await mainPlacement.selectOption('right')
  await expect(twicePlacement).toHaveValue('off')
  await expect(page.getByRole('slider')).toHaveValue('420')
  await page.getByLabel('Floating composer in companions').check()
  await page.getByLabel('Back and forward controls').check()
  await page.getByLabel('Enable second Companion').uncheck()
  await page.getByRole('button',{name:'Shortcuts',exact:true}).click()
  const gestureButton=page.getByLabel('Double-tap key')
  await gestureButton.click()
  await page.keyboard.press('.')
  await expect(gestureButton).toHaveText('Alt + . · .')
  await gestureButton.click()
  await page.keyboard.press('Escape')
  await expect(gestureButton).toHaveText('Alt + . · .')
  await page.getByLabel('Hold Alt and double-tap to open a new tab').uncheck()
  await expect(page.getByLabel('Double-tap key')).toHaveCount(0)
  const altPair=page.getByLabel('Hold Alt and double-tap to open a new tab')
  await altPair.check()
  await expect(gestureButton).toHaveText('Alt + . · .')
  await expect(page.getByLabel('Time window (seconds)')).toHaveCount(0)
  await altPair.uncheck()
  await page.getByRole('button',{name:'General',exact:true}).click()
  await page.getByLabel('Save memory on inactive tabs').check()
  const keepReady=page.getByLabel('Keep selected tabs ready')
  await expect(keepReady).toBeChecked()
  await keepReady.uncheck()
  await keepReady.check()
  const uiLanguage=page.locator('select').filter({has:page.locator('option[value="it"]')}).first()
  for(const [code,name] of [['es','Permisos'],['de','Berechtigungen'],['fr','Autorisations'],['pt','Permissões']]){
   await uiLanguage.selectOption(code)
   await expect(page.getByRole('button',{name,exact:true})).toBeVisible()
   expect(await page.locator('section').evaluate(el=>el.scrollWidth<=el.clientWidth)).toBe(true)
  }
  await uiLanguage.selectOption('it')
  for(const name of ['Account','Scorciatoie','Avanzate','Generali']){
   await page.getByRole('button',{name,exact:true}).click()
   expect(await page.locator('section').evaluate(el=>el.scrollWidth<=el.clientWidth)).toBe(true)
  }
  await page.getByText('Salva modifiche').click()
  await expect(page.getByTitle('Menu finestra')).toBeVisible()
  await page.getByTitle('Menu finestra').click()
  await expect(page.locator('#popup')).not.toContainText('Companion Twice')
  await expect(page.locator('#popup')).not.toContainText('Indietro')
  await expect(page.locator('#popup')).not.toContainText('Ricarica')
  await page.keyboard.press('Escape')
  await page.locator('.title[aria-pressed=true]').click({button:'right'})
  for(const name of ['Indietro','Avanti','Ricarica']){
   await expect(page.locator('#popup').getByText(name,{exact:true})).toBeVisible()
  }
  await page.keyboard.press('Escape')
  await page.getByTitle('Menu finestra').click()
  await page.locator('#popup').getByText('Impostazioni',{exact:true}).click()
  await expect(page.getByLabel('Alla chiusura della scheda attiva')).toHaveValue('new')
  await page.getByRole('button',{name:'Avanzate',exact:true}).click()
  await page.getByLabel('URL',{exact:true}).fill('https://example.org/')
  await page.getByText('Apri in nuova scheda',{exact:true}).click()
  await expect.poll(()=>page.evaluate(()=>window.openRequest?.url)).toBe('https://example.org/')
  await expect(page.getByTitle('Riduci a icona')).toBeVisible()
  await page.goto('http://localhost/demo.html')
  for(const on of [true,false]){
   await page.addScriptTag({content:'(()=>{const floating='+on+';'+readFileSync('src-tauri/src/browser/floating.js','utf8')+'\n})()'})
   await expect(page.locator('#ogc-composer-card')).toHaveCount(on?1:0)
   if(on)await expect(page.locator('#prompt-textarea')).toHaveCSS('border-radius','22px')
  }
  const box=page.locator('#prompt-textarea')
  await page.addScriptTag({content:"(()=>{window.count=0;const openTab=()=>window.count++;"+readFileSync('src-tauri/src/browser/gesture.js','utf8')+"\n})()"})
  await box.fill('draft ')
  for(const [key,code,count] of [['n',null,1],['p','KeyP',2],['.','Period',3]]){
    await page.evaluate(({key,code})=>window.__ogcAltPair({enabled:true,key,code}),{key,code})
    await box.pressSequentially(key+key)
    await page.keyboard.down('Alt')
    await page.keyboard.press(code||'KeyN')
    await page.keyboard.press(code||'KeyN')
    await page.keyboard.up('Alt')
    expect(await page.evaluate(()=>window.count)).toBe(count)
  }
  await expect(box).toHaveValue('draft nnpp..')
  await page.evaluate(()=>window.__ogcAltPair({enabled:false}))
  await page.keyboard.down('Alt')
  await page.keyboard.press('KeyN')
  await page.keyboard.press('KeyN')
  await page.keyboard.up('Alt')
  expect(await page.evaluate(()=>window.count)).toBe(3)
  await page.evaluate(()=>{
    document.querySelector('#prompt-textarea').remove()
    document.body.insertAdjacentHTML('afterbegin','<div id="prompt-textarea" contenteditable="true"><p><br></p></div>')
  })
  await page.evaluate(()=>localStorage.setItem('theme','system'))
  for(const dark of [true,false]){
   await page.emulateMedia({colorScheme:dark?'dark':'light'})
   await page.addScriptTag({content:'(()=>{const prefs={dark:'+dark+'};'+readFileSync('src-tauri/src/browser/theme.js','utf8')+'\n})()'})
   await page.evaluate(()=>document.documentElement.className='reset')
   await expect(page.locator('html')).toHaveClass('reset')
   expect(await page.evaluate(()=>localStorage.getItem('theme'))).toBe('system')
   expect(await page.evaluate(()=>matchMedia('(prefers-color-scheme: dark)').matches)).toBe(dark)
  }
  if(width===960){
   expect(await page.evaluate(async()=>{
    const stream=await navigator.mediaDevices.getUserMedia({video:true,audio:true})
    const kinds=stream.getTracks().map(t=>t.kind).sort()
    stream.getTracks().forEach(t=>t.stop())
    return kinds
   })).toEqual(['audio','video'])
   const download=page.waitForEvent('download')
   await page.evaluate(()=>{
    const a=document.createElement('a')
    a.href=URL.createObjectURL(new Blob(['fixture']))
    a.download='test.txt'
    a.click()
   })
   expect(readFileSync(await (await download).path(),'utf8')).toBe('fixture')
   await page.goto('http://localhost/?reader')
   const address=page.getByLabel('Address',{exact:true})
   await expect(address).toHaveValue('https://example.org/')
   const url='https://example.org/articles?q=test'
   await address.fill(url)
   await address.press('Enter')
   await expect.poll(()=>page.evaluate(()=>window.readerActions)).toEqual([{action:'navigate',id:url}])
   await expect(page.getByTitle('Stop',{exact:true})).toHaveCount(0)
   await page.getByTitle('Right-click for cache options').click({button:'right'})
   await expect.poll(()=>page.evaluate(()=>window.readerActions[1]?.action)).toBe('reload-menu')
   const expected=['navigate','reload-menu']
   for(const [title,action] of [['New tab','new'],['Always on top','pin'],['Minimize','minimize'],['Maximize','maximize'],['Restore','maximize'],['Right-click for cache options','reload'],['Stop','stop'],['Back','back'],['Forward','forward'],['Dock','dock']]){
    await page.getByTitle(title,{exact:true}).click()
    expected.push(action)
    await expect.poll(()=>page.evaluate(()=>window.readerActions.map(call=>call.action))).toEqual(expected)
   }
  }
  if(width===960){
   await page.goto('http://localhost/?panel#panel')
   const panel=page.getByTitle('Open panel',{exact:true})
   const separate=page.getByTitle('Open Companion Browser window')
   await expect(separate).toBeVisible()
   await panel.click()
   const grip=page.getByRole('slider',{name:'Panel width'})
   await expect(grip).toBeVisible()
   await expect(page.locator('.browser').getByTitle('Minimize')).toHaveCount(0)
   await grip.press('End')
   await expect(grip).toHaveAttribute('aria-valuenow','150')
   const box=await grip.boundingBox()
   await page.mouse.move(box.x+4,box.y+40)
   await page.mouse.down()
   await page.mouse.move(900,box.y+40,{steps:5})
   await page.mouse.up()
   await expect(grip).toHaveAttribute('aria-valuenow','50')
   await page.getByTitle('Collapse without closing tabs').click()
   await expect(grip).toHaveCount(0)
   await panel.click()
   await page.getByTitle('Close Companion Browser').click()
   await expect(panel).toBeVisible()
   await separate.click()
   await expect(panel).toBeVisible()
   await expect(separate).toBeVisible()
  }
  for(const mode of ['light','dark']){
   await page.goto('about:blank')
   await page.goto('http://localhost/?files#'+mode)
   const attachButton=page.getByRole('button',{name:'Attach file'})
   await expect(attachButton).toBeEnabled()
   await attachButton.hover()
   await expect(attachButton).toHaveCSS('background-color',mode==='light'?'rgb(0, 89, 179)':'rgb(162, 211, 255)')
   const ratio=await attachButton.evaluate(button=>{
    const luminance=rgb=>rgb.match(/\d+/g).map(Number).map(n=>n/255)
      .map(c=>c<=0.04045?c/12.92:((c+0.055)/1.055)**2.4)
      .reduce((sum,c,i)=>sum+c*[0.2126,0.7152,0.0722][i],0)
    const style=getComputedStyle(button)
    const a=luminance(style.color),b=luminance(style.backgroundColor)
    return (Math.max(a,b)+0.05)/(Math.min(a,b)+0.05)
   })
   expect(ratio).toBeGreaterThanOrEqual(4.5)
  }
  await page.goto('http://localhost/?commands')
  await expect(page.getByRole('menuitem')).toHaveCount(5)
  await expect(page.locator('#popup svg')).toHaveCount(5)
  await expect.poll(()=>page.evaluate(()=>window.menuHeight)).toBeLessThan(330)
  const commands=page.getByRole('menuitem')
  const neutral=async()=>{
   await expect(page.getByRole('menu')).toBeFocused()
   await expect(page.locator('[role="menuitem"]:focus')).toHaveCount(0)
   await expect.poll(()=>commands.evaluateAll(items=>items.every(b=>{
    const css=getComputedStyle(b)
    return css.boxShadow==='none'&&css.backgroundColor==='rgba(0, 0, 0, 0)'
   }))).toBe(true)
  }
  await neutral()
  await page.keyboard.press('Enter')
  await neutral()
  await page.keyboard.press('ArrowDown')
  await expect(commands.first()).toBeFocused()
  await commands.nth(1).hover()
  await expect(page.getByRole('menu')).toBeFocused()
  await expect(commands.nth(1)).not.toHaveCSS('background-color','rgba(0, 0, 0, 0)')
  await page.keyboard.press('ArrowUp')
  await expect(commands.last()).toBeFocused()
  await page.keyboard.press('Escape')
  await expect(page.getByRole('menu')).toHaveCount(0)
  await page.evaluate(()=>window.reopenMenu({payload:null}))
  await neutral()
  await expect(commands.nth(1)).toHaveCSS('background-color','rgba(0, 0, 0, 0)')
  await page.keyboard.press('End')
  await page.keyboard.press('ArrowUp')
  await page.keyboard.press('Enter')
  await expect.poll(()=>page.evaluate(()=>window.picked)).toBe(3)
  await page.goto('http://localhost/')
  await page.goto('http://localhost/?commands#zoom')
  const zoomRow=page.getByRole('group',{name:'Zoom'})
  await expect(zoomRow.getByRole('menuitem')).toHaveCount(3)
  await neutral()
  for(const menuWidth of [298,240]){
   await page.locator('.commands').evaluate((el,w)=>{el.style.width=w+'px';el.style.height='96px'},menuWidth)
   const boxes=await zoomRow.getByRole('menuitem').evaluateAll(items=>items.map(item=>{
    const {x,y,width,height}=item.getBoundingClientRect()
    return [x+width/2,y+height/2]
   }))
   const row=await zoomRow.boundingBox()
   expect(boxes[0][1]).toBe(boxes[1][1])
   expect(boxes[2][1]).toBe(boxes[1][1])
   expect(Math.abs(boxes[1][0]-row.x-row.width/2)).toBeLessThan(1)
   expect(Math.abs(boxes[0][0]+boxes[2][0]-2*boxes[1][0])).toBeLessThan(1)
  }
  await zoomRow.getByRole('menuitem',{name:/Reset zoom/}).click()
  await expect.poll(()=>page.evaluate(()=>window.picked)).toBe(1)
  await page.goto('http://localhost/')
  await page.goto('http://localhost/?commands#find')
  const search=page.getByRole('searchbox')
  await expect(search).toBeFocused()
  await search.fill('def')
  await expect(page.locator('.pick')).toHaveCount(1)
  await search.press('Enter')
  await expect.poll(()=>page.evaluate(()=>window.picked)).toBe(6)
  await page.goto('http://localhost/#numbered')
  const number=page.locator('.temporary-number')
  await expect(number).toHaveText('#123')
  expect(await number.evaluate(el=>el.clientWidth>=el.scrollWidth&&el.getBoundingClientRect().right<=el.closest('button').getBoundingClientRect().right)).toBe(true)
  await page.close()
  console.log(width,'OK')
 }
} finally {await browser.close()}
