const $ = s => document.querySelector(s);
const groups = [
  ["Controls","M5 6h14a5 5 0 0 1 0 10H5A5 5 0 0 1 5 6 M16 11a2 2 0 1 0 4 0 2 2 0 1 0-4 0",
  'switch(ui, pos2(413., 143.), enabled, "Require PIN");'],
  ["Buttons","M3 4h18v13h-5M9 17H3V4 M10 10l3 11 2-5 5-2z",
  'button(ui, rect(24., 127., 392., 54.), "Continue", Kind::Main);'],
  ["Icons","M3 3h7v7H3z M14 14h7v7h-7z M3 14h7v7H3z M17.5 2l4.5 4.5-4.5 4.5L13 6.5z",
  'icon(ui.painter(), Icon::Folder, pos2(66., 84.), 24., color);'],
  ["PIN cells","M8 3L6 21M17 3l-2 18M3 9h18M2 15h18",
  'pin_cells(ui.painter(), 127., "427", true);'],
  ["QR code","M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h3v3h4v4M14 20v1",
  'if let Some(qr) = Qr::new("https://github.com/0xDEADCA7/Bitrix-UI") {\n    qr.paint(ui.painter(), rect(48., 110., 344., 344.));\n}'],
  ["Transfer","M12 2v3M4 5l2 2M2 12h3M4 19l2-2M12 22A10 10 0 0 0 17 3M12 12l5-3",
  'progress(ui, 0.64);']
];
let gallery, page = 0, accent = 'f4f4f4';
let face = 'Proportional';
const motion = $('#motion'), radius = $('#radius'), size = $('#size');
const slug = i => groups[i][0].toLowerCase().replaceAll(' ', '-');
const prefersStill = matchMedia('(prefers-reduced-motion: reduce)');
function update(reset = false) {
  document.documentElement.style.setProperty('--accent','#'+accent);
  document.querySelectorAll('nav button').forEach((el,i)=>el.setAttribute('aria-pressed',i===page));
  document.querySelectorAll('.palette button').forEach(el=>el.setAttribute('aria-pressed',accent===el.value));
  for (const el of [radius,size]) el.parentElement.querySelector('span').textContent=el.value+' pt';
  $('#title').textContent=groups[page][0];
  document.querySelectorAll('#font button').forEach(el=>el.setAttribute('aria-pressed',face===el.value));
  $('#buttonStyle').hidden=page===2 || page===3;
  gallery?.configure(page,parseInt(accent,16),+radius.value,+size.value,motion.checked,face==='Monospace',reset);
}
groups.forEach(([name,path],i)=>{
  const el=document.createElement('button');
  el.innerHTML='<svg viewBox="0 0 24 24" aria-hidden="true"><path d="'+path+'"/></svg>'+name;
  el.onclick=()=>{location.hash=slug(i)};
  $('nav').append(el);
});
for(const [name,value] of Object.entries({White:'f4f4f4',Mint:'70e5bb',Sky:'89bdff',Lilac:'c4abff',Rose:'ff9bb9',Gold:'ffca77'})){
  const el=document.createElement('button');
  el.style.background='#'+value;
  el.value=value;
  el.setAttribute('aria-label',name);
  el.title=name;
  el.onclick=()=>{accent=value;update()};
  $('.palette').append(el);
}
for (const el of [motion,radius,size]) el.oninput=()=>update();
document.querySelectorAll('#font button').forEach(el=>el.onclick=()=>{face=el.value;update()});
function route(){
  const i=groups.findIndex((_,i)=>slug(i)===location.hash.slice(1));
  page=Math.max(i,0);update(true);
}
addEventListener('hashchange',route);
$('#reset').onclick=()=>{
  motion.checked=!prefersStill.matches;
  radius.value=20;size.value=16;face='Proportional';accent='f4f4f4';route();
};
$('#reset').click();
$('#source').onclick=()=>{
  const rgb=accent.match(/../g).map(s=>parseInt(s,16)).join(', ');
  const code=[
   'use bitrix_ui::*;', 'use egui::{Color32, FontFamily, Ui'+(page===0||page===2?', pos2':'')+'};','',
   'fn setup(ctx: &egui::Context) {','    fonts(ctx);',
   '    let mut theme = Theme::default();',
   '    theme.text = Color32::from_rgb('+rgb+');',
   '    theme.secondary.ink = Some(TEXT);',
   '    theme.primary.radius = Some('+radius.value+');',
   '    theme.primary.size = Some('+size.value+'.0);',
   '    theme.family = FontFamily::'+face+';',
   '    theme.motion = '+(motion.checked?'Motion::default()':'Motion::OFF')+';',
   '    theme.install(ctx);','}','',
   'fn draw(ui: &Ui'+(page===0?', enabled: &mut bool':'')+') {',
   ...(page===2?['    let color = Theme::current(ui.ctx()).text;']:[]),
   '    '+groups[page][2].replaceAll('\n','\n    '),'}'
  ];
  $('code').textContent=code.join('\n');
  $('#sample').textContent=groups[page][0]+'';
  $('#copy').textContent='Copy code';
  $('dialog').showModal();
};
$('#close').onclick=()=>$('dialog').close();
$('#copy').onclick=async()=>{
  try{await navigator.clipboard.writeText($('code').textContent);$('#copy').textContent='Copied'}
  catch{const range=document.createRange();range.selectNodeContents($('code'));getSelection().removeAllRanges();getSelection().addRange(range);$('#copy').textContent='Press Ctrl/Cmd + C'}
};
try {
  const wasm=await import('./pkg/bitrix.js');
  await wasm.default();
  gallery=await wasm.start($('canvas'));
  update();
  $('#status').hidden=true;
}catch(e){
  console.error(e);
  $('#status').textContent='Preview unavailable. Use a WebGL-enabled browser and serve this directory over HTTP or HTTPS.';
}