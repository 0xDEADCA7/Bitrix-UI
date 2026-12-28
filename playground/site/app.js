const $ = s => document.querySelector(s);
const ICONS = ['Folder', 'P2p', 'Lan', 'Torrent', 'Tor', 'Ngrok', 'Plus', 'Close', 'Minimize', 'Settings', 'Copy', 'Check', 'Back', 'Image', 'Paste', 'People', 'Lock'];
const REPO = 'https://github.com/0xDEADCA7/Bitrix-UI';

// Property editors: [name, caption, kind, default, ...details]
const word = (name, caption, value) => ({name, caption, kind: 'text', value});
const range = (name, caption, value, min, max, step = 1, unit = 'pt') => ({name, caption, kind: 'range', value, min, max, step, unit});
const pick = (name, caption, options, value = options[0]) => ({name, caption, kind: 'pick', options, value});
const list = (name, caption, options) => ({name, caption, kind: 'select', options, value: options[0]});
const flag = (name, caption, value) => ({name, caption, kind: 'flag', value});

// Rust literals. Every component sits in the middle of a 440 x 504 canvas.
const f = n => Number.isInteger(+n) ? (+n).toFixed(1) : String(+n);
const str = s => '"' + Array.from(s, c => {
  const point = c.codePointAt(0);
  if (point < 32) return `\\u{${point.toString(16)}}`;
  if (point >= 0xd800 && point <= 0xdfff) return '�';
  return c === '"' || c === '\\' ? '\\' + c : c;
}).join('') + '"';
const box = (w, h, dy = 0) => `rect(${[220 - w / 2, 252 - h / 2 + dy, +w, +h].map(f).join(', ')})`;
const ink = p => p.color === 'Text' ? 'theme.text' : p.color === 'Muted' ? 'theme.muted' : 'theme.error';
const names = p => p.options.split(',').map(s => str(s.trim())).join(', ');

const controls = (w,h,withText=true,interactive=true) => [
  range('width','Width',w,80,392), range('height','Height',h,24,80),
  range('radius','Radius',10,0,30),
  ...(withText ? [range('size','Text size',15,11,24)] : []),
  ...(interactive ? [flag('disabled','Disabled',false)] : [])
];
const control = (key,p) => `Control::new("${key}", ${box(p.width,p.height)})\n    .style(ControlStyle { radius: ${p.radius}, size: ${f(p.size ?? 15)}, ..Default::default() })${p.disabled ? '\n    .enabled(false)' : ''}\n    `;
const side = range('side','Side',392,140,392);
const panel = p => box(p.side,p.side);
const groups = {
  Controls: [
    ['button', 'Button', [
      word('label', 'Label', 'Continue'),
      pick('kind', 'Kind', ['Main', 'Alt', 'Off']),
      range('width', 'Width', 240, 80, 392), range('height', 'Height', 56, 32, 96),
      range('radius', 'Radius', 20, 0, 48), range('size', 'Text size', 16, 11, 32),
      range('weight', 'Text weight', 600, 100, 900, 50, '')],
      p => {
        const large = p.height > 50, style = [];
        if (+p.radius !== (large ? 20 : 17)) style.push(`radius: Some(${p.radius}),`);
        if (+p.size !== (large ? 16 : 15)) style.push(`size: Some(${f(p.size)}),`);
        if (+p.weight !== 600) style.push(`weight: Some(${f(p.weight)}),`);
        const args = `ui, ${box(p.width, p.height)}, ${str(p.label)}, Kind::${p.kind}`;
        return style.length
          ? `let style = ButtonStyle {\n    ${[...style, '..Default::default()'].join('\n    ')}\n};\nif styled_button(${args}, &style) {\n    // clicked\n}`
          : `if button(${args}) {\n    // clicked\n}`;
      }],
    ['icon-button', 'Icon button', [
      list('icon', 'Icon', ICONS), word('label', 'Tooltip', 'Open folder'),
      pick('fill', 'Fill', ['Surface', 'Background']), range('size', 'Size', 52, 32, 120)],
      p => `let theme = Theme::current(ui.ctx());\nif icon_button(ui, ${box(p.size, p.size)}, Icon::${p.icon}, ${str(p.label)}, theme.${p.fill.toLowerCase()}, theme.text) {\n    // clicked\n}`],
    ['switch', 'Switch', [flag('on', 'On', true), range('width','Width',44,40,120),range('height','Height',28,20,40), range('radius','Radius',10,0,20),range('knob','Thumb radius',7,0,20),range('pad','Padding',4,1,9)],
      p => `let style = SwitchStyle { radius: ${p.radius}, knob_radius: ${p.knob}, padding: ${f(p.pad)}, ..Default::default() };\nswitch_in(ui, "notify", ${box(p.width,p.height)}, &mut enabled, "Notifications", style);`],
    ['checkbox', 'Checkbox', [word('label','Label','Remember this device'),flag('on','Checked',true),...controls(230,40)],
      p => `${control('checkbox',p)}.checkbox(ui, ${str(p.label)}, &mut enabled);`],
    ['radio', 'Radio group', [range('selected','Selected index',0,0,2,1,''),range('width','Width',168,96,392),flag('disabled','Disabled',false)],
      p => `for (i, label) in ["Private", "Team", "Anyone"].iter().enumerate() {\n    let area = ${box(p.width,36)}.translate(vec2(0.0, (i as f32 - 1.0) * 44.0));\n    Control::new(("visibility", i), area).enabled(${!p.disabled}).radio(ui, label, &mut selected, i);\n}`],
    ['tabs','Tabs',[range('selected','Selected index',0,0,2,1,''),...controls(320,48)],
      p => `${control('tabs',p)}.tabs(ui, &["Files", "People", "Activity"], &mut selected);`],
    ['text-field','Text field',[word('label','Placeholder','Enter a name'),word('value','Sample text',''),flag('mask','Mask preview',false),...controls(288,48)],
      p => `${control('text-field',p)}.text_field(ui, ${str(p.label)}, &mut value, ${p.mask});`],
    ['slider','Slider',[word('label','Accessible name','Volume'),range('value','Value',60,0,100,1,'%'),...controls(280,36,false)],
      p => `${control('slider',p)}.slider(ui, ${str(p.label)}, &mut value, 0.0..=100.0, 1.0);`],
    ['choice', 'Choice', [
      word('left', 'Left option', 'Private'), word('right', 'Right option', 'Public'),
      flag('on', 'Right selected', false), range('option', 'Option width', 88, 50, 190)],
      p => `if choice(ui, pos2(${f(223 + +p.option)}, 252.0), &mut enabled, "Access", [${str(p.left)}, ${str(p.right)}], [${f(p.option)}, ${f(p.option)}]) {\n    // changed\n}`],
    ['dropdown', 'Dropdown', [
      word('options', 'Options, comma separated', 'English, Deutsch, Polski'),
      range('selected', 'Selected index', 0, 0, 2, 1, ''),
      range('width', 'Width', 200, 120, 392), range('height', 'Height', 44, 34, 64),range('limit','Visible rows',5,1,6,1,''),range('rowHeight','Row height',37,28,48)],
      p => `let style = DropdownStyle { max_rows: ${p.limit}, row_height: ${f(p.rowHeight)}, ..Default::default() };\nif style.show(ui, "language", ${box(p.width, p.height, -132)}, "Language", &[${names(p)}], &mut selected) {\n    // changed\n}`],
  ],
  Display: [
    ['badge','Badge',[word('label','Label','Connected'),...controls(120,32,true,false)],
      p => `${control('badge',p)}.badge(ui, ${str(p.label)});`],
    ['text', 'Text', [
      word('label', 'Text', 'Share files directly'), range('size', 'Size', 28, 10, 120),
      range('weight', 'Weight', 600, 100, 900, 50, ''), pick('color', 'Color', ['Text', 'Muted', 'Error']),
      range('width', 'Max width', 392, 60, 392), range('rows', 'Max rows', 1, 1, 6, 1, '')],
      p => `let theme = Theme::current(ui.ctx());\ntext(${str(p.label)})\n    .size(${f(p.size)})\n    .weight(${f(p.weight)})\n    .color(${ink(p)})\n    .width(${f(p.width)})\n    .rows(${p.rows})\n    .at(ui.painter(), pos2(220.0, 252.0), Align2::CENTER_CENTER);`],
    ['icon', 'Icon', [
      list('icon', 'Icon', ICONS), range('size', 'Size', 96, 12, 240), pick('color', 'Color', ['Text', 'Muted', 'Error'])],
      p => `let theme = Theme::current(ui.ctx());\nicon(ui.painter(), Icon::${p.icon}, pos2(220.0, 252.0), ${f(p.size)}, ${ink(p)});`],
    ['surface', 'Surface', [range('width', 'Width', 392, 40, 392), range('height', 'Height', 72, 40, 392)],
      p => `row(ui, ${box(p.width, p.height)});`],
    ['scrollbar', 'Scrollbar', [
      range('rows', 'Items', 14, 2, 40, 1, ''), range('width', 'Width', 240, 120, 392), range('height', 'Height', 300, 120, 440)],
      p => `let area = ${box(p.width,p.height)};\nlet mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));\nscroll_style(&mut child);\nScrollArea::vertical().show(&mut child, |ui| {\n    for i in 1..=${p.rows} {\n        let size = vec2(ui.available_width(), 52.0);\n        let (r, _) = ui.allocate_exact_size(size, egui::Sense::hover());\n        text(&format!("Item {i}")).at(ui.painter(), r.left_center(), Align2::LEFT_CENTER);\n    }\n});`],
    ['mark', 'Mark', [range('size', 'Size', 120, 16, 320)],
      p => `mark(ui.painter(), ${box(p.size, p.size)});`],
  ],
  Sharing: [
    ['pin-cells','PIN cells',[word('digits','Digits','427'),flag('active','Active',true),flag('mask','Mask preview',false),range('count','Cells',6,4,10,1,''),range('gap','Gap',8,0,14),range('width','Width',392,160,392),range('height','Height',58,32,72)],
      p => `PinStyle { count: ${p.count}, gap: ${f(p.gap)}, mask: ${p.mask ? "Some('•')" : "None"}, ..Default::default() }\n    .paint(ui.painter(), ${box(p.width,p.height)}, ${str(p.digits)}, ${p.active});`],
    ['qr-code', 'QR code', [word('link', 'Link', REPO),side],
      p => `if let Some(qr) = Qr::new(${str(p.link)}) {\n    qr.paint(ui.painter(), ${panel(p)});\n}`],
  ],
  Status: [
    ['bar','Progress bar',[range('value','Progress',64,0,100,1,'%'),range('width','Width',300,60,392),range('height','Height',10,2,48),range('radius','Radius',8,0,24)],
      p => `${control('bar',p)}.progress_bar(ui, ${f(p.value / 100)});`],
    ['spinner','Spinner',[range('side','Size',44,14,140)],p => `Control::new("spinner", ${panel(p)}).spinner(ui);`],
    ['progress', 'Progress', [range('value', 'Progress', 64, 0, 100, 1, '%'), flag('play', 'Play', false),side],
      p => `progress_in(ui, "demo", ${panel(p)}, ${f(p.value / 100)});`],
    ['waiting', 'Waiting', [word('label', 'Label', 'Waiting for a peer'),side], p => `waiting_in(ui, ${panel(p)}, ${str(p.label)});`],
    ['done', 'Done', [word('label', 'Label', 'Transfer complete'),side], p => `done_in(ui, ${panel(p)}, ${str(p.label)});`],
    ['failed', 'Failed', [word('label', 'Title', 'Transfer failed'), word('message', 'Message', 'The connection was interrupted. Try again.'),side],
      p => `failed_in(ui, ${panel(p)}, ${str(p.label)}, ${str(p.message)});`],
  ],
  Examples: [['settings', 'Settings', []], ['pairing', 'Pairing', []], ['transfer', 'Transfer', []]],
};

const pages = new Map();
for (const [group, items] of Object.entries(groups)) {
  $('nav').append(Object.assign(document.createElement('h2'), {textContent: group}));
  for (const [id, title, props, code] of items) {
    const link = Object.assign(document.createElement('a'), {href: '#' + id, textContent: title});
    $('nav').append(link);
    pages.set(id, {title, props, code, link});
  }
}

const SHORT = ['checkbox','radio','text-field','tabs','slider','badge','bar','spinner','button', 'icon-button', 'switch', 'choice', 'pin-cells'];
let gallery, page, values, editors, clicks;
let accent = 'f4f4f4';
const face=$('#font'), pack=$('#pack'), ease=$('#ease'), speed=$('#speed');
const motion = $('#motion'), still = matchMedia('(prefers-reduced-motion: reduce)');

// `use` lines for the names a snippet mentions.
const UI = ['DropdownStyle','Control','ControlStyle','SwitchStyle','PinStyle','switch_in','waiting_in','done_in','failed_in','progress_in','Easing','Effects','Typeface','IconSet','ButtonStyle', 'Icon', 'Kind', 'Motion', 'Qr', 'TEXT', 'Theme', 'button', 'choice', 'done', 'dropdown', 'failed', 'icon', 'icon_button', 'mark', 'rect', 'row', 'scroll_style', 'square', 'styled_button', 'switch', 'text', 'waiting'];
const EGUI = ['vec2','Align2', 'Color32', 'FontFamily', 'ScrollArea', 'pos2'];
function snippet() {
  const setup = [];
  if (accent !== 'f4f4f4') setup.push(`theme.text = Color32::from_rgb(${accent.match(/../g).map(s => parseInt(s, 16)).join(', ')});`, 'theme.secondary.ink = Some(TEXT);');
  if (face.value !== 'Geist') setup.push(`theme.family = Typeface::${face.value}.family();`);
  if (!motion.checked) setup.push('theme.motion = Motion::OFF;');
  else if (+speed.value !== 1) setup.push(`theme.motion = theme.motion.speed(${f(speed.value)});`);
  if (setup.length) setup.unshift('let mut theme = Theme::default();'), setup.push('theme.install(ui.ctx());', '');
  if (pack.value !== 'Bitrix') setup.push(`IconSet::${pack.value}.install(ui.ctx());`);
  if (motion.checked && ease.value !== 'Linear') setup.push(`let curve = Easing::${ease.value};\nEffects { hover: curve, toggle: curve, progress: curve, ..Default::default() }.install(ui.ctx());`);
  if (setup.length) setup.unshift('// Run once after bitrix_ui::fonts(ctx), or when settings change.');
  const body = [...setup, page.code(values)].join('\n');
  const bare = body.replace(/"(\\.|[^"\\])*"/g, '""');
  const use = (from, all) => {
    const used = all.filter(n => new RegExp(`(?<![\\w.])${n}\\b`).test(bare));
    return used.length ? `use ${from}::${used.length > 1 ? `{${used.join(', ')}}` : used[0]};\n` : '';
  };
  return use('bitrix_ui', UI) + use('egui', EGUI) + '\n' + body;
}

function refresh() {
  document.documentElement.style.setProperty('--accent', '#' + accent);
  for (const el of document.querySelectorAll('.palette button')) el.setAttribute('aria-pressed', el.value === accent);
  $('#rate').textContent = speed.value + '×';
  speed.disabled = ease.disabled = !motion.checked;
  for (const sync of Object.values(editors)) sync();
  if (page.code) $('code').textContent = snippet();
  $('#copy').textContent = 'Copy';
}
function theme() {
  gallery?.theme(parseInt(accent, 16), motion.checked ? +speed.value : 0, face.value, pack.value, ease.value);
  refresh();
}
function change(name, value) {
  values[name] = value;
  gallery?.set(name, String(value));
  refresh();
}
// The component changed one of its own values.
function report(name, value) {
  if (name === 'event') { $('#event').textContent = `${value} ×${++clicks}`; return; }
  values[name] = typeof values[name] === 'boolean' ? value === 'true' : value;
  refresh();
}

function editor(prop) {
  const {name, caption, kind} = prop;
  const row = document.createElement(kind === 'pick' ? 'fieldset' : 'label');
  if (kind === 'pick') {
    row.innerHTML = '<legend></legend><div class="pick"></div>';
    row.firstChild.textContent = caption;
    for (const value of prop.options) {
      const el = Object.assign(document.createElement('button'), {type: 'button', value, textContent: value});
      el.onclick = () => change(name, value);
      row.lastChild.append(el);
    }
    editors[name] = () => { for (const el of row.lastChild.children) el.setAttribute('aria-pressed', el.value === values[name]); };
    return row;
  }
  row.append(caption);
  const input = document.createElement(kind === 'select' ? 'select' : 'input');
  if (kind === 'select') input.append(...prop.options.map(o => new Option(o)));
  else input.type = kind === 'flag' ? 'checkbox' : kind;
  if (kind === 'flag') row.className = 'toggle';
  if (kind === 'text') Object.assign(input, {autocomplete: 'off', spellcheck: false, maxLength: 600});
  if (kind === 'range') {
    Object.assign(input, {min: prop.min, max: prop.max, step: prop.step});
    row.append(document.createElement('span'));
  }
  input.name = name;
  if (name === 'value' && kind === 'text') input.placeholder = 'Use sample data only';
  input.oninput = () => {
    let value = kind === 'flag' ? input.checked : input.value;
    if (name === 'digits') value = input.value = value.replace(/\D/g, '').slice(0, +values.count);
    if (name === 'count') change('digits', values.digits.slice(0,+value));
    if (name === 'options') {
      // Unique, non-empty names: the menu tells its items apart by label.
      const all = [...new Set(value.split(',').map(s => s.trim()).filter(Boolean))].slice(0, 40);
      if (!all.length) return;
      value = all.join(', ');
      const index = $('[name=selected]');
      index.max = all.length - 1;
      if (values.selected > all.length - 1) change('selected', all.length - 1);
    }
    change(name, value);
  };
  row.append(input);
  editors[name] = () => {
    if (kind === 'flag') input.checked = values[name];
    // Leave the caret alone while the field is being edited.
    else if (document.activeElement !== input || kind !== 'text') input.value = values[name];
    if (kind === 'range') row.querySelector('span').textContent = `${values[name]}${prop.unit === '%' ? '%' : prop.unit && ' ' + prop.unit}`;
  };
  return row;
}

function open() {
  scrollTo(0, 0);
  const id = pages.has(location.hash.slice(1)) ? location.hash.slice(1) : 'button';
  page = pages.get(id);
  for (const {link} of pages.values()) link.removeAttribute('aria-current');
  page.link.setAttribute('aria-current', 'page');
  page.link.scrollIntoView({block: 'nearest', inline: 'center'});
  values = Object.fromEntries(page.props.map(p => [p.name, p.value]));
  editors = {};
  clicks = 0;
  $('#title').textContent = page.title;
  $('#event').textContent = '';
  $('form').replaceChildren(...page.props.map(editor));
  $('#props').hidden = !page.props.length;
  $('main').classList.toggle('example', !page.code);
  $('main').classList.toggle('short', SHORT.includes(id));
  $('.code').hidden = !page.code;
  $('#source').hidden = !!page.code;
  gallery?.show(id);
  for (const [name, value] of Object.entries(values)) gallery?.set(name, String(value));
  theme();
}

for (const [title, value] of Object.entries({White: 'f4f4f4', Mint: '70e5bb', Sky: '89bdff', Lilac: 'c4abff', Rose: 'ff9bb9', Gold: 'ffca77'})) {
  const el = Object.assign(document.createElement('button'), {value, title});
  el.style.background = '#' + value;
  el.setAttribute('aria-label', title);
  el.onclick = () => { accent = value; theme(); };
  $('.palette').append(el);
}
for (const el of [face,pack,ease,speed]) el.oninput = theme;
motion.checked = !still.matches;
motion.oninput = theme;
$('form').onsubmit = e => e.preventDefault();
$('#reset').onclick = () => { accent = 'f4f4f4'; face.value='Geist'; pack.value='Bitrix'; ease.value='Linear'; speed.value=1; motion.checked = !still.matches; open(); };
$('#copy').onclick = async () => {
  try {
    await navigator.clipboard.writeText($('code').textContent);
    $('#copy').textContent = 'Copied';
  } catch {
    getSelection().selectAllChildren($('code'));
  }
};
addEventListener('hashchange', open);
open();

try {
  const wasm = await import('./pkg/bitrix.js');
  await wasm.default();
  gallery = await wasm.start($('canvas'), report);
  open();
  $('#status').hidden = true;
} catch (e) {
  console.error(e);
  $('#status').textContent = 'Preview unavailable. It needs a browser with WebGL.';
}
