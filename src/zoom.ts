export function zoomItems(t:(en:string,it:string)=>string,percent:number){
 const group=t('Zoom','Zoom')
 return [
  {group,icon:'zoomOut',text:t('Zoom out','Riduci zoom'),op:'out'},
  {group,icon:'zoomReset',text:percent+'% · '+t('Reset zoom','Ripristina zoom'),op:'reset'},
  {group,icon:'zoomIn',text:t('Zoom in','Aumenta zoom'),op:'in'}
 ]
}
