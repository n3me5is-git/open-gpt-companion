(() => {
  if (window !== window.top) return
  const change = (event, op) => {
    if (!event.isTrusted || (!event.ctrlKey && !event.metaKey) || event.altKey || !op) return
    event.preventDefault()
    event.stopImmediatePropagation()
    location.href = 'ogc-zoom://' + op + '/'
  }
  window.addEventListener('keydown', e => change(e, ({'=':'in','+':'in','-':'out','0':'reset'})[e.key]), true)
  let last = -Infinity
  window.addEventListener('wheel', e => {
    if (!e.deltaY || (!e.ctrlKey && !e.metaKey)) return
    if (e.timeStamp - last < 80) return e.preventDefault()
    last = e.timeStamp
    change(e, e.deltaY < 0 ? 'in' : 'out')
  }, {capture:true, passive:false})
})()
