const root = document.documentElement
const mode = prefs.dark ? 'dark' : 'light'
window.__ogcTheme?.disconnect()
const syncTheme = () => {
  const opposite = prefs.dark ? 'light' : 'dark'
  if (root.classList.contains(opposite)) root.classList.remove(opposite)
  if (!root.classList.contains(mode)) root.classList.add(mode)
  if (root.style.colorScheme !== mode) root.style.colorScheme = mode
  if (root.hasAttribute('data-theme') && root.dataset.theme !== mode) root.dataset.theme = mode
}
syncTheme()
window.__ogcTheme = new MutationObserver(syncTheme)
window.__ogcTheme.observe(root,{attributes:true,attributeFilter:['class','style','data-theme']})
try { localStorage.setItem('theme', mode) } catch {}
let style = document.getElementById('ogc-user-style')
if (!style) {
  style = document.createElement('style')
  style.id = 'ogc-user-style'
  document.head.append(style)
}
if (style instanceof HTMLStyleElement) style.textContent = prefs.css || ''
// Keep native ChatGPT shortcuts from firing after the user unbinds or remaps them.
window.__ogcKeys?.abort()
const control = window.__ogcKeys = new AbortController()
window.addEventListener('keydown', e => {
  if (!e.isTrusted || e.isComposing || !e.ctrlKey || !e.shiftKey || e.altKey || e.metaKey) return
  const action = ({KeyO:'chat', Backspace:'delete'})[e.code]
  if (action && Object.hasOwn(prefs.shortcuts || {}, action)) {
    e.stopImmediatePropagation()
    e.preventDefault()
  }
}, {capture:true, signal:control.signal})
