import {it,expect} from 'vitest'
import {normalized,chord,duplicate} from './model'
it('recognizes equivalent accelerators',()=>{
 expect(normalized('Control+Shift+KeyT')).toBe(normalized('shift+Ctrl+T'))
 expect(chord({altKey:true,key:' '} as KeyboardEvent)).toBe('Alt+Space')
 expect(chord({key:'Process',isComposing:true} as KeyboardEvent)).toBe('')
})
it('skips disabled bindings and detects global collisions',()=>{
 const s={hotkey:'Alt+Space',shortcuts:{new:'',temp:''}}
 expect(duplicate(s)).toBe('')
 s.shortcuts.new='Space+Alt'
 expect(duplicate(s)).toBe('Space+Alt')
})

