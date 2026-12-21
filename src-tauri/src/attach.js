function attach(data) {
  if (window !== window.top || location.origin !== 'https://chatgpt.com' || location.href !== data.url) return false
  const editor = [...document.querySelectorAll('#prompt-textarea,#mobile-composer-prompt,.ProseMirror[contenteditable=true]')]
    .find(el=>el.getClientRects().length && (el.isContentEditable ||
       (el instanceof HTMLTextAreaElement && !el.disabled && !el.readOnly)))
  if (!editor) return false
  const text = () => editor.value ?? editor.innerText
  if (data.prompt && text().trim()) return false
  const findInput = () => {
    const form = editor.closest('form') || editor.parentElement
    const usable = el => el?.type==='file' && !el.disabled && !el.webkitdirectory && !el.hasAttribute('capture') &&
      !/camera|photos|folder|avatar/i.test(el.id)
    const inputs = [...form.querySelectorAll('input[type=file]')].filter(usable)
    const preferred = ['octane-mobile-composer-files-input','upload-files','file-upload']
      .map(id=>document.getElementById(id)).find(usable)
    return preferred || inputs.find(el=>!el.accept || el.accept==='*/*') ||
      inputs.find(el=>!el.accept.startsWith('image/'))
  }
  if (!findInput()) return false
  if (!data.bytes) return true
  const key = 'ogc-'+data.token
  if (data.offset===0) window[key]={parts:[],offset:0}
  const batch=window[key]
  if (!batch || batch.offset!==data.offset) return false
  const raw=atob(data.bytes)
  const bytes=new Uint8Array(raw.length)
  for(let i=0;i<raw.length;i++) bytes[i]=raw.charCodeAt(i)
  batch.parts.push(new Blob([bytes]))
  batch.offset+=bytes.length
  if(batch.offset<data.size) return true
  delete window[key]
  if(batch.offset!==data.size) return false
  const transfer = new DataTransfer()
  const mime = {pdf:'application/pdf',png:'image/png',jpg:'image/jpeg',jpeg:'image/jpeg',txt:'text/plain',csv:'text/csv',webp:'image/webp'}
  const ext = data.name.split('.').pop().toLowerCase()
  transfer.items.add(new File(batch.parts,data.name,{type:Object.hasOwn(mime,ext)?mime[ext]:''}))
  if (data.prompt) {
    editor.focus()
    document.execCommand('insertText',false,data.prompt)
    if (!text() && editor instanceof HTMLTextAreaElement) {
      Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value').set.call(editor,data.prompt)
      editor.dispatchEvent(new InputEvent('input',{bubbles:true,inputType:'insertText',data:data.prompt}))
    }
    if (text().trim()!==data.prompt) return false
  }
  const input=findInput()
  if (!input?.isConnected || location.href !== data.url) return false
  input.files = transfer.files
  input.dispatchEvent(new Event('input',{bubbles:true,composed:true}))
  input.dispatchEvent(new Event('change',{bubbles:true}))
  return true
}
