// Read only the page mode, never the composer, messages or sidebar.
(() => {
  if (self !== top || location.origin !== 'https://chatgpt.com' ||
      document.readyState === 'loading') return null
  const flag = new URLSearchParams(location.search).get('temporary-chat')
  if (flag === 'true') return true
  const toggle = document.querySelector(
    '[data-testid="temporary-chat-button"],[data-testid="temporary-chat-toggle"],' +
    'header button[data-testid*="temporary-chat"],#page-header [role="switch"][data-testid*="temporary"]')
  if (toggle) {
    const pressed = toggle.getAttribute('aria-pressed') ?? toggle.getAttribute('aria-checked')
    if (pressed === 'true' || pressed === 'false') return pressed === 'true'
    const state = toggle.getAttribute('data-state')
    if (['on','checked','off','unchecked'].includes(state)) return state === 'on' || state === 'checked'
  }
  const off = /^(turn off temporary chat|disable temporary chat|disattiva (?:la )?chat temporanea|desactivar (?:el )?chat temporal|temporären chat deaktivieren|désactiver (?:le )?chat temporaire|desativar (?:o )?chat temporário)$/i
  const controls = toggle ? [toggle] : document.querySelectorAll('header button[aria-label],#page-header button[aria-label]')
  for (const control of controls) {
    if (off.test((control.getAttribute('aria-label') || control.title || '').trim())) return true
  }
  return false
})()
