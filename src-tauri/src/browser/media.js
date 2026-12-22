// Only injected into the top-level ChatGPT page. Enumeration never opens a stream.
function configureInputs(preferences) {
  const media = navigator.mediaDevices
  if (!media?.getUserMedia || !media.enumerateDevices) return
  if (window.__ogcInputs) {
    window.__ogcInputs.update(preferences)
    return
  }
  const capture = media.getUserMedia.bind(media)
  let choices = [], selected = {}, pending = false
  const refresh = async () => {
    if (pending || document.hidden) return
    pending = true
    try {
      choices = (await media.enumerateDevices())
        .filter(d => ['audioinput','videoinput'].includes(d.kind) && d.label && d.deviceId)
        .slice(0,64).map(d => ({kind:d.kind,id:d.deviceId,label:d.label.slice(0,120)}))
    } catch { choices = [] }
    finally { pending = false }
  }
  window.__ogcInputs = {
    update(prefs) { selected = prefs || {}; void refresh() },
    list() { return choices }, refresh, pending() { return pending }
  }
  media.addEventListener('devicechange', refresh)
  document.addEventListener('visibilitychange', refresh)
  media.getUserMedia = async constraints => {
    let request = constraints
    for (const kind of ['audio','video']) {
      const id = selected[kind]
      if (!constraints?.[kind] || !id) continue
      const options = {...constraints[kind], deviceId:{exact:id}}
      if (kind === 'video') delete options.facingMode
      request = {...request, [kind]:options}
    }
    const stream = await capture(request)
    void refresh()
    return stream
  }
  window.__ogcInputs.update(preferences)
}
