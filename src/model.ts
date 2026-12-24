export type Win = 'main'|'first'|'second'
export type Settings = {
 mediaInputs?:{account:string; audio?:string; video?:string}[]
 language:import('./i18n').Language; webLanguage:string; defaultZoom?:number; dark:boolean; temporary:boolean; newOnClose?:boolean; pins:boolean[]
 references?:boolean;referenceCache?:boolean;cacheHours?:number;browserWidth?:number;browserHome?:string;allowPopups?:boolean;dockMain?:boolean;collapseOnSide?:boolean
 dockOwner?:'first'|'second'; dock?:'off'|'left'|'right'; dockWidth?:number; floating?:boolean; navigation?:boolean; memorySaver?:boolean; keepSelectedReady?:boolean
 checkUpdates?:boolean; updateHours?:number; restore?:boolean; customEnabled?:boolean; duplicateSaved?:boolean; fileIntegration?:boolean; secondEnabled?:boolean; nnKey?:string; freeWidth:number; freeHeight:number; nnCode?:string; nnAlt:boolean; hotkey:string; autostart:boolean; clickMain:boolean; css:string; js:string
 accounts:string[]; account:string; shortcuts:Record<string,string>
}
export type Snapshot = {updatable?:boolean;platform?:string;installation?:string;available?:string;diagnostics?:boolean;demo?:boolean;safe?:boolean;hotkeyReady?:boolean;version?:string;win:Win; tabs:{selectedIn?:Win;id:string;title:string;temporaryNumber?:number|null;account:string;temporary:boolean;saved:boolean}[];active:string;settings:Settings}
export const windows:Win[]=['main','first','second']
export function chord(e: KeyboardEvent) {
 const key=e.key
 if(['Meta','Alt','Shift','Control','Dead','Process','Unidentified'].includes(key)||e.isComposing)return ''
 return [e.ctrlKey&&'Ctrl',e.altKey&&'Alt',e.shiftKey&&'Shift',e.metaKey&&'Super',key===' '?'Space':key.length===1?key.toUpperCase():key].filter(Boolean).join('+')
}
export function normalized(key:string){
 return key.toLowerCase().replace(/control|cmdorctrl|commandorcontrol/g,'ctrl').replace(/meta|win(dows)?/g,'super').replace(/key([a-z])\b/g,'$1').split('+').map(k=>k.trim()).sort().join('+')
}
export function duplicate(s:Pick<Settings,'hotkey'|'shortcuts'>){
 const seen=new Set<string>()
 for(const key of [s.hotkey,...Object.values(s.shortcuts)]){
  if(!key)continue
  if(seen.has(normalized(key)))return key
  seen.add(normalized(key))
 }
 return ''
}
export const names:Record<string,[string,string]>={
 chat:['ChatGPT new chat','Nuova chat ChatGPT'],
 main:['Main Window','Finestra principale'],first:['Companion Main','Companion Main'],second:['Companion Twice','Companion Twice'],
 new:['New chat','Nuova chat'],temp:['New temporary chat','Nuova chat temporanea'],close:['Close tab','Chiudi scheda'],
 previous:['Previous tab','Scheda precedente'],next:['Next tab','Scheda successiva'],delete:['Delete chat','Elimina chat'],
 reload:['Reload','Ricarica'],settings:['Settings','Impostazioni'],pin:['Always on top','Sempre in primo piano'],
 minimize:['Minimize','Riduci a icona'],'google-cookies':['Clear Google cookies','Cancella cookie Google'],
 hide:['Hide window','Nascondi finestra'],maximize:['Maximize or restore','Ingrandisci o ripristina'],
 codex:['Draft in Codex','Prepara bozza in Codex'],reference:['Copy chat reference','Copia riferimento chat'],
 'local-storage':['Clear local storage','Cancella memoria locale'],'factory-reset':['Reset all app data','Elimina tutti i dati dell’app'],
 quit:['Quit','Esci'],cache:['Clear app cache','Svuota cache app'],'all-cookies':['Clear all cookies','Cancella tutti i cookie'],cookies:['Clear cookies','Cancella cookie'],
 'remove-profile':['Remove profile','Rimuovi profilo'],permissions:['Permissions','Permessi'],general:['General','Generali'],browser:['Companion Browser','Companion Browser'],accounts:['Accounts','Account'],shortcuts:['Shortcuts','Scorciatoie'],advanced:['Advanced','Avanzate'],
 actions:['Window menu','Menu finestra'],windows:['Windows','Finestre'],tabs:['Tabs','Schede'],save:['Save changes','Salva modifiche'],
 cancel:['Cancel','Annulla'],move:['Move to','Sposta in'],copy:['Copy to','Copia in']
}


