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
const str = s => JSON.stringify(s);
const box = (w, h, dy = 0) => `rect(${[220 - w / 2, 252 - h / 2 + dy, +w, +h].map(f).join(', ')})`;
const ink = p => p.color === 'Text' ? 'theme.text' : p.color === 'Muted' ? 'theme.muted' : 'theme.error';
const names = p => p.options.split(',').map(s => str(s.trim())).join(', ');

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
    ['switch', 'Switch', [flag('on', 'On', true)],
      () => 'if switch(ui, pos2(242.0, 252.0), &mut enabled, "Notifications") {\n    // changed\n}'],
    ['choice', 'Choice', [
      word('left', 'Left option', 'Private'), word('right', 'Right option', 'Public'),
      flag('on', 'Right selected', false), range('option', 'Option width', 88, 50, 190)],
      p => `if choice(ui, pos2(${f(223 + +p.option)}, 252.0), &mut enabled, "Access", [${str(p.left)}, ${str(p.right)}], [${f(p.option)}, ${f(p.option)}]) {\n    // changed\n}`],
    ['dropdown', 'Dropdown', [
      word('options', 'Options, comma separated', 'English, Deutsch, Polski'),
      range('selected', 'Selected index', 0, 0, 2, 1, ''),
      range('width', 'Width', 200, 120, 392), range('height', 'Height', 44, 34, 64)],
      p => `if dropdown(ui, "language", ${box(p.width, p.height, -132)}, "Language", &[${names(p)}], &mut selected) {\n    // changed\n}`],
  ],
  Display: [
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
      () => 'scroll_style(ui);\nScrollArea::vertical().show(ui, |ui| {\n    // content\n});'],
    ['mark', 'Mark', [range('size', 'Size', 120, 16, 320)],
      p => `mark(ui.painter(), ${box(p.size, p.size)});`],
  ],
  Sharing: [
    ['pin-cells', 'PIN cells', [word('digits', 'Digits', '427'), flag('active', 'Active', true)],
      p => `pin_cells(ui.painter(), 223.0, ${str(p.digits)}, ${p.active});`],
    ['qr-code', 'QR code', [word('link', 'Link', REPO)],
      p => `if let Some(qr) = Qr::new(${str(p.link)}) {\n    qr.paint(ui.painter(), square());\n}`],
  ],
  Status: [
    ['progress', 'Progress', [range('value', 'Progress', 64, 0, 100, 1, '%'), flag('play', 'Play', false)],
      p => `progress(ui, ${f(p.value / 100)});`],
    ['waiting', 'Waiting', [word('label', 'Label', 'Waiting for a peer')], p => `waiting(ui, ${str(p.label)});`],
    ['done', 'Done', [word('label', 'Label', 'Transfer complete')], p => `done(ui, ${str(p.label)});`],
    ['failed', 'Failed', [word('label', 'Title', 'Transfer failed'), word('message', 'Message', 'The connection was interrupted. Try again.')],
      p => `failed(ui, ${str(p.label)}, ${str(p.message)});`],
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

const SHORT = ['button', 'icon-button', 'switch', 'choice', 'pin-cells'];
let gallery, page, values, editors, clicks;
let accent = 'f4f4f4', face = 'Proportional';
const motion = $('#motion'), still = matchMedia('(prefers-reduced-motion: reduce)');

// `use` lines for the names a snippet mentions.
const UI = ['ButtonStyle', 'Icon', 'Kind', 'Motion', 'Qr', 'TEXT', 'Theme', 'button', 'choice', 'done', 'dropdown', 'failed', 'icon', 'icon_button', 'mark', 'pin_cells', 'progress', 'rect', 'row', 'scroll_style', 'square', 'styled_button', 'switch', 'text', 'waiting'];
const EGUI = ['Align2', 'Color32', 'FontFamily', 'ScrollArea', 'pos2'];
function snippet() {
  const setup = [];
  if (accent !== 'f4f4f4') setup.push(`theme.text = Color32::from_rgb(${accent.match(/../g).map(s => parseInt(s, 16)).join(', ')});`, 'theme.secondary.ink = Some(TEXT);');
  if (face !== 'Proportional') setup.push(`theme.family = FontFamily::${face};`);
  if (!motion.checked) setup.push('theme.motion = Motion::OFF;');
  if (setup.length) setup.unshift('let mut theme = Theme::default();'), setup.push('theme.install(ui.ctx());', '');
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
  for (const el of document.querySelectorAll('#font button')) el.setAttribute('aria-pressed', el.value === face);
  for (const sync of Object.values(editors)) sync();
  if (page.code) $('code').textContent = snippet();
  $('#copy').textContent = 'Copy';
}
function theme() {
  gallery?.theme(parseInt(accent, 16), motion.checked, face === 'Monospace');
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
  input.oninput = () => {
    let value = kind === 'flag' ? input.checked : input.value;
    if (name === 'digits') value = input.value = value.replace(/\D/g, '').slice(0, 6);
    if (name === 'options') {
      // Unique, non-empty names: the menu tells its items apart by label.
      const all = [...new Set(value.split(',').map(s => s.trim()).filter(Boolean))].slice(0, 8);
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
for (const el of document.querySelectorAll('#font button')) el.onclick = () => { face = el.value; theme(); };
motion.checked = !still.matches;
motion.oninput = theme;
$('form').onsubmit = e => e.preventDefault();
$('#reset').onclick = () => { accent = 'f4f4f4'; face = 'Proportional'; motion.checked = !still.matches; open(); };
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
