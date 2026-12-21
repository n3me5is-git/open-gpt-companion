function attach(data) {
  if (window !== window.top || location.origin !== 'https://chatgpt.com' || location.href !== data.url) return false
  const editor = document.querySelector('#prompt-textarea')
  if (!editor || !editor.isContentEditable || !editor.getClientRects().length || (data.prompt && editor.innerText.trim())) return false
  const form = editor.closest('form') || editor.parentElement
  const input = form.querySelector('input[type=file]:not([disabled]):not([webkitdirectory])') ||
    document.querySelector('input#upload-files:not([disabled])')
  if (!input) return false
  if (!data.bytes) return true
  const transfer = new DataTransfer()
  const mime = {pdf:'application/pdf',png:'image/png',jpg:'image/jpeg',jpeg:'image/jpeg',txt:'text/plain',csv:'text/csv',webp:'image/webp'}
  const ext = data.name.split('.').pop().toLowerCase()
  transfer.items.add(new File([Uint8Array.from(atob(data.bytes), c=>c.charCodeAt(0))],data.name,{type:Object.hasOwn(mime,ext)?mime[ext]:''}))
  if (data.prompt) {
    editor.focus()
    if (!document.execCommand('insertText',false,data.prompt)) return false
  }
  if (!input.isConnected || location.href !== data.url) return false
  input.files = transfer.files
  input.dispatchEvent(new Event('change',{bubbles:true}))
  return true
}
