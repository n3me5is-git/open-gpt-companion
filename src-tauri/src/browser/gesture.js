// WebKit only. Option can change event.key to a dead key, so prefer the
// physical key recorded in Settings. Plain typing never enters the pair.
let config, first
const reset = () => { first = undefined }
window.__ogcAltPair = value => { config = value; reset() }
addEventListener('blur', reset)
addEventListener('keyup', e => {
  if (e.key === 'Alt' || !e.altKey) reset()
}, true)
addEventListener('keydown', e => {
  if (!config?.enabled || !e.isTrusted || e.isComposing || !e.altKey ||
      e.ctrlKey || e.shiftKey || e.metaKey || e.getModifierState('AltGraph') ||
      /^\/(auth|login|signup|oauth|api)(\/|$)/i.test(location.pathname)) return reset()
  const key = config.key || 'n'
  const code = config.code || (/^[a-z]$/i.test(key) ? 'Key'+key.toUpperCase() :
    ({'.':'Period', ',':'Comma', '/':'Slash', ';':'Semicolon'})[key])
  if (code && e.code ? e.code !== code : e.key.toLowerCase() !== key.toLowerCase()) return reset()
  e.preventDefault()
  e.stopImmediatePropagation()
  if (e.repeat) return
  const now = performance.now()
  if (first === undefined || now - first > 380) { first = now; return }
  reset()
  openTab()
}, true)
