(()=>{
 if(window.__ogcLinks)return;
 window.__ogcLinks=true;
 window.addEventListener('click',e=>{
  if(!e.isTrusted||e.defaultPrevented||e.button!==0||e.ctrlKey||e.altKey||e.metaKey||e.shiftKey)return;
  const a=e.target.closest?.('a[href]');
  if(!a||a.hasAttribute('download')||(a.target&&a.target!=='_self'))return;
  let u;
  try{u=new URL(a.href)}catch{return}
  if(u.protocol!=='https:'||u.port||u.username||u.password||!u.hostname.includes('.')||
    /(^|\.)(chatgpt\.com|localhost|local|openai\.com|accounts\.google\.com|login\.live\.com|login\.microsoftonline\.com|appleid\.apple\.com|account\.apple\.com|\d+)\.?$/i.test(u.hostname))return;
  e.preventDefault();
  window.open(u.href,'_blank','noopener,noreferrer');
 },true);
})()
