// A bounded, single-use gesture. No page messages, privileged APIs or command names.
window.__ogcStop?.()
const trigger = typeof gestureKey === 'string' ? gestureKey : 'n'
const controller = new AbortController()
const options = {capture:true, signal:controller.signal}
const selector = '#prompt-textarea, #mobile-composer-prompt, .ProseMirror[contenteditable], #mobile-composer-prompt :is(textarea,[contenteditable]), #prompt-textarea :is(textarea,[contenteditable])'
const usable = el => el.getClientRects().length && (el.isContentEditable ||
  (el instanceof HTMLTextAreaElement && !el.disabled && !el.readOnly))
let composer
const focusEditor = () => {
  if (!controller.signal.aborted && document.activeElement === document.body) {
    const target = [...document.querySelectorAll(selector)].find(usable)
    if (target) target.focus({preventScroll:true})
    else setTimeout(focusEditor, 90)
  }
}
focusEditor()
let pending = false, matched = false, timer
const value = () => composer.value ?? composer.textContent.replace(/[\u200B\uFEFF]/g, '')
const flush = () => {
  clearTimeout(timer)
  pending = false
}
const stop = window.__ogcStop = () => {
  controller.abort()
  flush()
}
window.__ogcGesture = key => {
  if (key !== nonce || (!matched && controller.signal.aborted)) return null
  const result = matched
  matched = false
  return result
}
window.addEventListener('keydown', e => {
  if (!e.isTrusted) return
  if (!pending && ['Alt','Control','Meta','Shift'].includes(e.key)) return
  if (!pending) composer = e.target.closest?.(selector)
  if (!composer || !usable(composer) || e.target.closest?.(selector) !== composer || e.isComposing || e.repeat || e.key !== trigger ||
      e.altKey || e.shiftKey || e.metaKey || e.ctrlKey) return stop()
  // Never buffer the first keystroke. Preserve ordinary typing, blur and existing drafts.
  if (!pending) {
    if (value() !== '') return stop()
    pending = true
    timer = setTimeout(stop, 380)
    return
  }
  if (value() !== trigger) return stop()
  if (composer instanceof HTMLTextAreaElement) {
    if (composer.selectionStart !== 1 || composer.selectionEnd !== 1) return stop()
    composer.setSelectionRange(0, 1)
  } else {
    const sel = getSelection()
    if (!sel?.isCollapsed || !sel.anchorNode?.textContent.slice(0,sel.anchorOffset).endsWith(trigger)
        || !composer.contains(sel.anchorNode)) return stop()
    sel.modify('extend', 'backward', 'character')
  }
  if (!document.execCommand('delete') || value() !== '') return stop()
  e.preventDefault()
  e.stopImmediatePropagation()
  matched = true
  stop()
}, options)
window.addEventListener('pointerdown', e => {
  if (pending || !e.target.closest?.(selector)) stop()
}, options)
window.addEventListener('blur', () => { if (pending) stop() }, options)
for (const name of ['compositionstart','paste','drop'])
  window.addEventListener(name, stop, options)
setTimeout(stop, typeof duration === 'number' ? duration : 3000)
