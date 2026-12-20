// Keep ChatGPT's original editor, file input and voice controls in the DOM.
let card = document.getElementById('ogc-composer-card')
if (!floating) {
  card?.remove()
} else {
  if (!card) {
    card = document.createElement('style')
    card.id = 'ogc-composer-card'
    document.head.append(card)
  }
  card.textContent = `
    :is(main, #thread-bottom-container) form:has(#prompt-textarea), body > main > #prompt-textarea {
      box-sizing: border-box;
      width: calc(100% - 24px);
      max-width: 760px;
      margin: 12px auto;
      padding: 6px;
      background: var(--bg-primary, Canvas);
      border-radius: 22px;
      border: 1px solid color-mix(in srgb, CanvasText 14%, transparent);
      box-shadow: 0 5px 18px rgb(0 0 0 / 14%);
    }
    #thread-bottom-container:has(form #prompt-textarea) {
      position: sticky;
      bottom: 0;
      background: transparent;
      padding-bottom: 4px;
    }
    main:has(#prompt-textarea) [data-message-author-role] {scroll-margin-bottom: 24px}
  `
}
