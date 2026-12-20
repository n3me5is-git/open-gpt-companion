// A bounded, single-use gesture. No page messages, privileged APIs or command names.
window.__ogcStop?.()
const controller = new AbortController()
const options = {capture:true, signal:controller.signal}
const composer = document.querySelector('#prompt-textarea')
if (!composer) return
if (document.activeElement === document.body) composer.focus({preventScroll:true})
let pending = false, matched = false, timer
const flush = () => {
  clearTimeout(timer)
  if (pending && composer.isConnected && document.activeElement === composer)
    document.execCommand('insertText', false, 'n')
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
  e.preventDefault()
  e.stopImmediatePropagation()
  if (pending) {
    pending = false
    matched = true
    stop()
  } else {
    pending = true
    timer = setTimeout(stop, 290)
  }
}, options)
for (const name of ['pointerdown','blur','compositionstart','paste','drop'])
  window.addEventListener(name, stop, options)
setTimeout(stop, 3000)
