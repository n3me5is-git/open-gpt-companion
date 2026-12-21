import {mount} from 'svelte'
import App from './App.svelte'
import './style.css'
import Reader from './Reader.svelte'
import Commands from './Commands.svelte'
if(location.search==='?commands')mount(Commands,{target:document.getElementById('app')!})
else if(location.search==='?reader')mount(Reader,{target:document.getElementById('app')!,props:{floating:true}})
else mount(App,{target:document.getElementById('app')!})
