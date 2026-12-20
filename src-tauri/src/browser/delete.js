// Ask ChatGPT to present its own confirmation. Never confirm on behalf of the user.
const path = location.pathname
if (!/^\/(?:g\/[^/]+\/)?c\/[\w-]+\/?$/.test(path)) return
const link = [...document.querySelectorAll('nav a[href],aside a[href]')]
  .find(a => a.origin === location.origin && a.pathname === path)
const button = link?.parentElement?.querySelector('button[aria-haspopup="menu"]')
const unavailable = () => window.alert(navigator.language.startsWith('it')
  ? 'Apri la barra laterale e usa il menu della conversazione per eliminarla.'
  : 'Open the sidebar and use the conversation menu to delete this chat.')
if (!button || document.querySelector('[role=menu]')) return unavailable()
button.click()
let attempts = 0
const timer = setInterval(() => {
  if (location.pathname !== path || !button.isConnected) return clearInterval(timer)
  const menu = document.getElementById(button.getAttribute('aria-controls') || '')
  const item = menu?.querySelector('[data-testid="delete-chat-menu-item"]')
  if (item && button.getAttribute('aria-expanded') === 'true') {
    clearInterval(timer)
    item.click()
  } else if (++attempts >= 12) {
    clearInterval(timer)
    unavailable()
  }
}, 50)
