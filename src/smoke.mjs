// Run after npm run build with node src/smoke.mjs on Windows.
import {chromium,expect} from '@playwright/test'
import {readFileSync} from 'node:fs'
import {resolve} from 'node:path'
const browser=await chromium.launch({channel:'msedge',args:['--use-fake-device-for-media-stream','--use-fake-ui-for-media-stream']})
try {
 for(const width of [340,960]){
  const page=await browser.newPage({viewport:{width,height:600}})
  page.setDefaultTimeout(4000)
  page.on('pageerror',console.error)
  await page.route('http://localhost/**',route=>route.fulfill({path:resolve('dist','.'+(new URL(route.request().url()).pathname.replace(/^\/$/,'/index.html')))}))
  await page.addInitScript(()=>{
   const state={hotkeyReady:false,win:'first',tabs:[{id:'a',title:'Draft',account:'Default',temporary:true,saved:false}],active:'a',installation:'personal',version:'0.1.3',settings:{restore:true,duplicateSaved:false,checkUpdates:true,language:'en',webLanguage:'en-US',dark:true,temporary:false,pins:[true,true],nn:true,hotkey:'Alt+Space',autostart:false,clickMain:false,dock:"off",dockWidth:420,navigation:false,memorySaver:false,floating:false,customEnabled:true,css:'body{}',js:'void 0',accounts:['Default'],account:'Default',shortcuts:{new:'Ctrl+T'}}}
   window.__TAURI_INTERNALS__={transformCallback:()=>1,invoke:async(cmd,{action,data})=>{
    if(cmd!=='dispatch')return 1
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
    if(action==='new'){state.tabs.push({id:'b',title:'Test',account:'Default',temporary:false,saved:true});state.active='b'}
    return structuredClone(state)
   }}
  })
  await page.goto('http://localhost/')
  await expect(page.locator('header')).toHaveCSS('height','44px')
  await page.getByTitle('Global shortcut unavailable').click()
  await expect(page.getByRole('alert')).toContainText('Windows')
  await page.getByRole('button',{name:'Advanced',exact:true}).click()
  await page.getByText('Check for updates').click()
  await page.getByText('Update · 1.2.3').click()
  await expect(page.getByText('Update and restart')).toBeVisible()
  await page.getByRole('button',{name:'Cancel',exact:true}).last().click()
  await page.getByText('Start diagnostics').click()
  await page.getByText('Preview report').click()
  await expect(page.getByLabel('JSON')).toHaveValue(/events/)
  await page.getByText('Stop and clear').click()
  await expect(page.getByLabel('JSON')).toHaveCount(0)
  await page.getByLabel('Enable custom code').uncheck()
  await page.getByRole('button',{name:'Save changes'}).click()
  await page.getByTitle('Global shortcut unavailable').click()
  await page.getByRole('button',{name:'Advanced',exact:true}).click()
  await expect(page.getByLabel('Enable custom code')).not.toBeChecked()
  await expect(page.getByLabel('JavaScript')).toHaveValue('void 0')
  await expect(page.getByLabel('CSS',{exact:true})).toHaveValue('body{}')
  await page.keyboard.press('Escape')
  await page.getByTitle('Tab actions').click()
  await expect(page.getByText('Copy to')).toHaveCount(0)
  await page.keyboard.press('Escape')
  await page.getByTitle('New chat',{exact:true}).click()
  if(width===960){
   const tabs=page.locator('.title')
   await tabs.first().dragTo(tabs.last())
   await expect(tabs.first()).toHaveAttribute('data-item','b')
   await expect(tabs.first()).toHaveAttribute('aria-pressed','true')
  }
  await page.getByTitle('Tabs',{exact:true}).click()
  await page.getByLabel('Find a tab or profile').fill('draft')
  await expect(page.locator('section .row')).toHaveCount(1)
  await page.keyboard.press('Escape')
  await page.getByTitle('Tab actions').click()
  await expect(page.getByText('Copy to')).toBeVisible()
  await expect(page.getByText('Load with Context')).toHaveCount(0)
  await page.getByText('Settings',{exact:true}).click()
  await page.getByRole('button',{name:'Accounts',exact:true}).click()
  await page.getByLabel('Profile name').fill('Work')
  await page.getByRole('button',{name:'Add',exact:true}).click()
  const accounts=page.locator('[data-sort="account"]')
  await accounts.last().dragTo(accounts.first())
  await expect(accounts.first()).toHaveAttribute('data-item','Work')
  await page.getByTitle('Move down · Work').click()
  await expect(accounts.first()).toHaveAttribute('data-item','Default')
  await page.getByRole('button',{name:'Save changes'}).click()
  await page.getByTitle('Tab actions').click()
  await page.getByText('Load with Context').click()
  await expect(page.getByLabel('Open as')).toHaveValue('Work')
  await page.getByLabel('Shared link').fill('https://chatgpt.com/share/fixture')
  await page.getByText('Open in new tab').click()
  await expect(page.getByTitle('Work · Shared')).toHaveCount(1)
  await page.getByTitle('Tab actions').click()
  await page.getByText('Settings',{exact:true}).click()
  await page.getByLabel('Main companion position').selectOption('right')
  await expect(page.getByRole('slider')).toHaveValue('420')
  await page.getByLabel('Floating composer in companions').check()
  await page.getByLabel('Back and forward controls').check()
  await page.getByLabel('Save memory on inactive tabs').check()
  await page.getByLabel('App language').selectOption('it')
  for(const name of ['Account','Scorciatoie','Avanzate','Generali']){
   await page.getByRole('button',{name,exact:true}).click()
   expect(await page.locator('section').evaluate(el=>el.scrollWidth<=el.clientWidth)).toBe(true)
  }
  await page.getByText('Salva modifiche').click()
  await expect(page.getByTitle('Azioni scheda')).toBeVisible()
  await page.getByTitle('Azioni scheda').click()
  await expect(page.getByRole('button',{name:'Indietro',exact:true})).toBeVisible()
  await page.goto('http://localhost/demo.html')
  for(const on of [true,false]){
   await page.addScriptTag({content:'(()=>{const floating='+on+';'+readFileSync('src-tauri/src/browser/floating.js','utf8')+'\n})()'})
   await expect(page.locator('#ogc-composer-card')).toHaveCount(on?1:0)
   if(on)await expect(page.locator('#prompt-textarea')).toHaveCSS('border-radius','22px')
  }
  const box=page.locator('#prompt-textarea')
  const arm=()=>page.addScriptTag({content:"(()=>{const nonce='test';"+readFileSync('src-tauri/src/browser/gesture.js','utf8')+"\n})()"})
  await arm()
  await box.press('n')
  await box.blur()
  await expect(box).toHaveValue('n')
  await box.fill('')
  await arm()
  await box.pressSequentially('nn')
  await expect(box).toHaveValue('')
  expect(await page.evaluate(()=>window.__ogcGesture('test'))).toBe(true)
  await box.fill('draft ')
  await arm()
  await box.pressSequentially('nn')
  await expect(box).toHaveValue('draft nn')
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
  }
  await page.close()
  console.log(width,'OK')
 }
} finally {await browser.close()}
