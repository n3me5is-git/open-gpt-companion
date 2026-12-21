use std::sync::LazyLock;
use std::collections::HashMap;
static TEXT:LazyLock<HashMap<String,[String;4]>>=LazyLock::new(||serde_json::from_str(include_str!("../../src/translations.json")).expect("Invalid catalog"));
pub fn index(lang:&str)->usize{
    ["en","it","es","de","fr","pt"].iter().position(|v|*v==lang).unwrap_or(0)
}
pub fn tr<'a>(lang:usize,en:&'a str,it:&'a str)->&'a str{
    if lang==1{return it}
    if (2..=5).contains(&lang){
        if let Some(row)=TEXT.get(en){return &row[lang-2]}
    }
    en
}
#[test]
fn translations_are_complete(){
    assert!(TEXT.len()>200);
    for row in TEXT.values(){assert!(row.iter().all(|v|!v.trim().is_empty()))}
    assert_eq!(tr(index("es"),"Quit","Esci"),"Salir");
    assert_eq!(tr(index("unknown"),"Quit","Esci"),"Quit");
}
