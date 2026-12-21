function attach(data) {
  if (window !== window.top || location.origin !== 'https://chatgpt.com' || location.href !== data.url) return false
  const editor = document.querySelector('#prompt-textarea')
  if (!editor || !editor.isContentEditable || !editor.getClientRects().length || (data.prompt && editor.innerText.trim())) return false
  const form = editor.closest('form') || editor.parentElement
  const input = form.querySelector('input[type=file]:not([disabled]):not([webkitdirectory])') ||
    document.querySelector('input#upload-files:not([disabled])')
  if (!input) return false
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
    if (!document.execCommand('insertText',false,data.prompt)) return false
  }
  if (!input.isConnected || location.href !== data.url) return false
  input.files = transfer.files
  input.dispatchEvent(new Event('change',{bubbles:true}))
  return true
}
