const page = document.querySelector('#page')
page.textContent = crypto.getRandomValues(new Uint32Array(1))[0].toString(16).padStart(8,'0')
function resize(){document.querySelector('#size').textContent = innerWidth+' × '+innerHeight}
resize()
addEventListener('resize',resize)
document.querySelector('textarea').focus()
