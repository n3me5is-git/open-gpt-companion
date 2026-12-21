import translations from './translations.json'

export const locales = ['en','it','es','de','fr','pt'] as const
export type Language = typeof locales[number]
const catalog:Record<string,string[]> = translations
export function translate(lang:string|undefined,en:string,it:string){
 if(lang==='it')return it
 const index=locales.indexOf(lang as Language)-2
 return index<0?en:catalog[en]?.[index]??en
}
