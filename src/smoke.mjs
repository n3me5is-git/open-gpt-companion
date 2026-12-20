// Run after npm run build with node src/smoke.mjs on Windows.
import {chromium,expect} from '@playwright/test'
import {resolve} from 'node:path'
const browser=await chromium.launch({channel:'msedge'})
try {
 for(const width of [340,960]){
  const page=await browser.newPage({viewport:{width,height:600}})
  page.setDefaultTimeout(4000)
  page.on('pageerror',console.error)
  await page.route('http://localhost/**',route=>route.fulfill({path:resolve('dist','.'+(new URL(route.request().url()).pathname.replace(/^\/$/,'/index.html')))}))
  await page.addInitScript(()=>{
   const state={win:'first',tabs:[{id:'a',title:'Draft',account:'Default',temporary:true,saved:false}],active:'a',settings:{language:'en',webLanguage:'en-US',dark:true,temporary:false,pins:[true,true],nn:true,hotkey:'Alt+Space',autostart:false,clickMain:false,css:'',js:'',accounts:['Default'],account:'Default',shortcuts:{new:'Ctrl+T'}}}
   window.__TAURI_INTERNALS__={transformCallback:()=>1,invoke:async(cmd,{action,data})=>{
    if(cmd!=='dispatch')return 1
    if(action==='save')state.settings=data.settings
    if(action==='new'){state.tabs.push({id:'b',title:'Test',account:'Default',temporary:false,saved:true});state.active='b'}
    return structuredClone(state)
   }}
  })
  await page.goto('http://localhost/')
  await expect(page.locator('header')).toHaveCSS('height','44px')
  await page.getByTitle('Tab actions').click()
  await expect(page.getByText('Copy to')).toHaveCount(0)
  await page.keyboard.press('Escape')
  await page.getByTitle('New chat',{exact:true}).click()
  await page.getByTitle('Tab actions').click()
  await expect(page.getByText('Copy to')).toBeVisible()
  await page.getByText('Settings',{exact:true}).click()
  await page.getByLabel('App language').selectOption('it')
  for(const name of ['Account','Scorciatoie','Avanzate','Generali']){
   await page.getByRole('button',{name,exact:true}).click()
   expect(await page.locator('section').evaluate(el=>el.scrollWidth<=el.clientWidth)).toBe(true)
  }
  await page.getByText('Salva modifiche').click()
  await expect(page.getByTitle('Azioni scheda')).toBeVisible()
  await page.close()
  console.log(width,'OK')
 }
} finally {await browser.close()}
