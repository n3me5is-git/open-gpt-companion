// A bounded, single-use gesture. No page messages, privileged APIs or command names.
window.__ogcStop?.()
const controller = new AbortController()
const options = {capture:true, signal:controller.signal}
const composer = document.querySelector('#prompt-textarea')
if (!composer) return
if (document.activeElement === document.body) composer.focus({preventScroll:true})
let pending = false, matched = false, timer
const value = () => composer.value ?? composer.textContent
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
  if (e.target !== composer || e.isComposing || e.repeat || e.key !== 'n' ||
      e.altKey || e.shiftKey || e.metaKey || e.ctrlKey) return stop()
  // Never buffer the first keystroke. Preserve ordinary typing, blur and existing drafts.
  if (!pending) {
    if (value() !== '') return stop()
    pending = true
    timer = setTimeout(stop, 290)
    return
  }
  if (value() !== 'n') return stop()
  if (composer instanceof HTMLTextAreaElement) {
    if (composer.selectionStart !== 1 || composer.selectionEnd !== 1) return stop()
    composer.setSelectionRange(0, 1)
  } else {
    const sel = getSelection()
    if (!sel?.isCollapsed || sel.anchorOffset !== 1 || sel.anchorNode?.textContent !== 'n'
        || !composer.contains(sel.anchorNode)) return stop()
    sel.modify('extend', 'backward', 'character')
  }
  if (!document.execCommand('delete') || value() !== '') return stop()
  e.preventDefault()
  e.stopImmediatePropagation()
  matched = true
  stop()
}, options)
for (const name of ['pointerdown','blur','compositionstart','paste','drop'])
  window.addEventListener(name, stop, options)
setTimeout(stop, 3000)
