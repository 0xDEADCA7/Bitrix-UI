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

const controls = (w,h,withText=true,interactive=true,fontSize=15) => [
  range('width','Width',w,80,392), range('height','Height',h,24,80),
  range('radius','Radius',14,0,30),
  ...(withText ? [range('size','Text size',fontSize,11,24)] : []),
  ...(interactive ? [flag('disabled','Disabled',false)] : [])
];
const control = (key,p) => `Control::new("${key}", ${box(p.width,p.height)})\n    .style(ControlStyle { radius: ${p.radius}, size: ${f(p.size ?? 15)}, ..Default::default() })${p.disabled ? '\n    .enabled(false)' : ''}\n    `;
const side = range('side','Side',392,140,392);
const panel = p => box(p.side,p.side);
const pinOptions = () => [range('count','Digits',6,4,10,1,''),flag('mask','Mask digits',false)];
const keyOptions = () => [
  range('radius','Key radius',24,0,42),range('size','Digit size',28,16,40),
  range('gap','Key spacing',12,0,12),flag('busy','Checking',false)
];
const pinStyle = p => `PinStyle { count: ${p.count}, mask: ${p.mask ? "Some('•')" : "None"}, ..Default::default() }`;
const keypadStyle = p => `KeypadStyle { radius: ${p.radius}, digit_size: ${f(p.size)}, gap: ${f(p.gap)}, ..Default::default() }`;
const pinResult = `if result.cancelled {
    pin.clear();
} else if result.completed {
    // Ask your application to verify the code.
}`;
// Widgets of a column: the width comes from a style.
const width = (value=320,min=80,max=392) => range('width','Width',value,min,max);
const share = (caption,value) => range('value',caption,value,0,100,1,'%');
const flow = name => [word('label','Accessible name',name),width()];
const sized = p => `\n    .style(WidgetStyle { width: Some(${f(p.width)}), ..Default::default() })`;
const groups = {
  Workspace: [
    ['directory','Team directory',[
      pick('portrait','Avatars',['Initials','Mixed','Faces']),
      flag('compact','Compact rows',false),flag('loading','Loading state',false)]],
  ],
  People: [
    ['avatar','Avatar',[word('label','Name','Maya Chen'), flag('face','Illustration',false),
      range('seed','Character',2,0,20,1,''), list('presence','Presence',['Online','Away','Busy','Offline','Hidden']),
      range('side','Size',104,24,160), range('radius','Corner radius',38,0,80)],
      p => `${hasPhoto?'// Pass a loaded egui::TextureHandle as photo.\n':''}ui.add(Avatar::new(${str(p.label)})${hasPhoto?'\n    .image(&photo)':''}\n    .size(${f(p.side)}).radius(${p.radius})${p.face?'\n    .illustration('+p.seed+')':''}${p.presence==='Hidden'?'':'\n    .presence(Presence::'+p.presence+')'});`],
    ['avatar-group','Avatar group',[range('side','Size',60,18,72),range('limit','Max visible',5,1,8,1,''),range('overlap','Overlap',12,0,65,1,'%')],
      p => `let names = ["Ana", "Leo", "Eli", "Paul", "Ada", "Maya", "Luz", "Max"];\nlet items: Vec<_> = names.iter().enumerate()\n    .map(|(i, name)| Avatar::new(name).illustration(i as u64)).collect();\nui.add(AvatarGroup::new(&items).limit(${p.limit})\n    .size(${f(p.side)}).overlap(${f(+p.overlap/100)}));`],
    ['identity','Identity',[word('label','Name','Maya Chen'),word('detail','Subtitle','maya@orbit.example'),range('width','Width',220,90,392),range('height','Height',64,38,86)],
      p=>`let avatar = Avatar::new(${str(p.label)}).presence(Presence::Online);\nui.place(${box(p.width,p.height)}, Identity::new(avatar, ${str(p.detail)}).height(${f(p.height)}));`],
    ['favorite','Favorite',[word('label','Accessible label','Star member'),flag('on','Starred',true),range('side','Hit area',38,24,40)],
      p=>`ui.place(${box(p.side,p.side)}, Favorite::new("person", ${str(p.label)}, &mut enabled));`],
  ],
  Collections: [
    ['search','Search',[word('label','Placeholder','Search members'),word('value','Query',''),range('width','Width',320,100,392)],
      p=>`ui.add(Search::new("search", &mut value, ${str(p.label)}).width(${f(p.width)}));`],
    ['chip','Filter chip',[word('label','Filter','Online only'),flag('on','Selected',true)],
      p=>`ui.add(Chip::new("chip", ${str(p.label)}, &mut enabled));`],
    ['sort','Sortable table',[range('width','Width',336,220,392),range('height','Height',346,140,400)],
      p => `let key = ui.make_persistent_id("files-order");\nlet mut order = ui.data(|d| d.get_temp::<Sort<usize>>(key)).unwrap_or_default();\nlet rows = [("Maya", 32), ("Theo", 15), ("Ada", 32), ("Leo", 24), ("Niko", 61), ("Elise", 42)];\nlet columns = [Column::new(0, "Member").weight(2.0), Column::new(1, "Files")];\nlet table = Table::new("sample", &columns).row_height(44.0);\nlet mut child = ui.new_child(egui::UiBuilder::new().max_rect(${box(p.width,p.height)}));\nif table.header(&mut child, &mut order) {\n    ui.data_mut(|d| d.insert_temp(key, order.clone()));\n}\nlet visible = order.rows(&rows, |_| true, |key, a, b| match key {\n    0 => a.0.cmp(b.0),\n    _ => a.1.cmp(&b.1),\n});\ntable.body(&mut child, &visible, |record| record.0, |ui, column, &&(name, n)| {\n    if *column == 0 {\n        ui.add(Identity::new(Avatar::new(name), "").height(44.0));\n    } else {\n        text(&n.to_string()).at(ui.painter(), ui.max_rect().left_center(), Align2::LEFT_CENTER);\n    }\n});`],
    ['pagination','Pagination',[range('total','Records',68,0,250,1,''),range('perPage','Page size',10,1,40,1,''),range('width','Width',288,180,392)],
      p=>`let key = ui.make_persistent_id("files-page");\nlet mut page = ui.data(|d| d.get_temp::<Page>(key)).unwrap_or_else(|| Page::new(${p.perPage}));\npage.resize(${p.perPage}, ${p.total});\nui.place(${box(p.width,38)}, Pagination::new("pages", &mut page, ${p.total}));\nui.data_mut(|d| d.insert_temp(key, page));`],
    ['large-list','Virtual list',[range('rows','Records',10000,100,10000,100,''),range('width','Width',240,140,392),range('height','Height',320,120,420)],
      p=>`// Prepare once in your app state.\nlet records: Vec<usize> = (0..${p.rows}).collect();\nlet mut child = ui.new_child(egui::UiBuilder::new().max_rect(${box(p.width,p.height)}));\nVirtualList::new("log", ${f(p.height)}, 42.0).show(\n    &mut child, &records, |id| *id, |ui, id| {\n        let name = format!("Record {:05}", id + 1);\n        let avatar = Avatar::new(&name).illustration(*id as u64);\n        ui.add(Identity::new(avatar, "").height(42.0));\n    }\n);`],
    ['empty-state','Empty state',[word('label','Heading','No members found'),word('detail','Description','Try a different name or role.'),list('icon','Icon',ICONS),range('width','Width',320,140,392),range('height','Height',160,130,220)],
      p=>`ui.place(${box(p.width,p.height)}, EmptyState::new(${str(p.label)}, ${str(p.detail)})\n    .height(${f(p.height)}).icon(Icon::${p.icon}));`],
    ['skeleton','Skeleton',[range('width','Width',244,60,392),range('height','Height',22,4,96),range('radius','Radius',8,0,48)],
      p=>`ui.add(Skeleton::new(${f(p.height)}).width(${f(p.width)}).radius(${p.radius}));`],
  ],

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
      p => `let style = SwitchStyle { hit_padding: 8.0, radius: ${p.radius}, knob_radius: ${p.knob}, padding: ${f(p.pad)}, ..Default::default() };\nswitch_in(ui, "notify", ${box(p.width,p.height)}, &mut enabled, "Notifications", style);`],
    ['checkbox', 'Checkbox', [word('label','Label','Remember this device'),flag('on','Checked',true),...controls(230,40)],
      p => `${control('checkbox',p)}.checkbox(ui, ${str(p.label)}, &mut enabled);`],
    ['radio', 'Radio group', [range('selected','Selected index',0,0,2,1,''),range('width','Width',168,96,392),flag('disabled','Disabled',false)],
      p => `for (i, label) in ["Private", "Team", "Anyone"].iter().enumerate() {\n    let area = ${box(p.width,36)}.translate(vec2(0.0, (i as f32 - 1.0) * 44.0));\n    Control::new(("visibility", i), area).enabled(${!p.disabled}).radio(ui, label, &mut selected, i);\n}`],
    ['tabs','Tabs',[range('selected','Selected index',0,0,2,1,''),flag('segmented','Segmented',true),flag('manual','Manual activation',false),...controls(320,38,true,true,14)],
      p => `let items = [Tab::new(0, "Files"), Tab::new(1, "People"), Tab::new(2, "Activity")];\nlet tokens = Tokens { height: ${f(p.height)}, radius: ${p.radius}, font_size: ${f(p.size)}, ..Tokens::current(ui) };\ntokens.scope(ui, |ui| {\n    ${p.disabled?'ui.disable();\n    ':''}ui.add(Tabs::new("demo-tabs", &items, &mut selected)\n        .width(${f(p.width)}).manual(${p.manual})\n        .variant(TabVariant::${p.segmented?'Segmented':'Underline'}));\n});`],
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
      range('width', 'Width', 200, 120, 392), range('height', 'Height', 44, 34, 64),range('limit','Visible rows',8,1,8,1,''),range('rowHeight','Row height',37,28,48),flag('animate','Animate chevron',false)],
      p => `let style = DropdownStyle { max_rows: ${p.limit}, row_height: ${f(p.rowHeight)}, ..Default::default() };\nif style.show_with_chevron(ui, "language", ${box(p.width, p.height, -132)}, "Language", &[${names(p)}], &mut selected, ${p.animate}) {\n    // changed\n}`],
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
    ['pin-pad','PIN pad',[
      ...pinOptions(),...keyOptions(),range('spacing','Field to keypad',80,8,80),
      flag('error','Show error',false),word('title','Title','Введите PIN-код'),
      word('hint','Hint','Его знает отправитель'),word('cancel','Cancel label','Отмена')],
      p => `// Keep pin: String in your application state.
let result = PinPad::new("code", &mut pin)
    .labels(PinLabels { title: ${str(p.title)}, hint: ${str(p.hint)}, cancel: ${str(p.cancel)}, ..Default::default() })
    .input_style(${pinStyle(p)})
    .keypad_style(${keypadStyle(p)})
    .spacing(${f(p.spacing)}).busy(${p.busy})
    .error(${p.error?'Some("Неверный PIN-код")':'None'})
    .show(ui);
${pinResult}`],
    ['pin-input','PIN input',pinOptions(),
      p => `// Keep pin: String in your application state.
let result = PinInput::new("code", &mut pin)
    .style(${pinStyle(p)}).autofocus(true).show(ui);
${pinResult}`],
    ['numeric-keypad','Numeric keypad',keyOptions(),
      p => `let keys = NumericKeypad::new("numbers")
    .style(${keypadStyle(p)}).busy(${p.busy}).show(ui);
if let Some(action) = keys.action {
    match action {
        KeypadAction::Digit(_digit) => { /* append */ }
        KeypadAction::Backspace => { /* delete */ }
        KeypadAction::Cancel => { /* cancel */ }
    }
}`],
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
  'Sound and data': [
    ['waveform','Waveform',[...flow('Position'),share('Position',62)],
      p => `// Keep the position in your application state.\nif ui.add(Waveform::new("track", &samples, &mut position).label(${str(p.label)})${sized(p)}).changed() {\n    // seek\n}`],
    ['spectrum','Spectrum',[...flow('Loudness by frequency'),share('Loudness',74)],
      p => `ui.add(Spectrum::new("bands", &levels).label(${str(p.label)})${sized(p)});`],
    ['level-meter','Level meter',[width(),share('Level',74)],p => `ui.add(LevelMeter::new("microphone", ${f(p.value / 100)})${sized(p)});`],
    ['activity-grid','Activity grid',[word('label','Accessible name','Activity in half a year'),width(392,200)],
      p => `ui.add(ActivityGrid::new("year", &days, 7, 26).label(${str(p.label)}));`],
    ['sparkline','Sparkline',flow('Speed'),p => `ui.add(Sparkline::new("speed", &speed).label(${str(p.label)})${sized(p)});`],
    ['rate-chart','Rate chart',flow('Network and disk'),
      p => `ui.add(RateChart::new("rate", &network).line(&disk).label(${str(p.label)})${sized(p)});`],
    ['ring-progress','Ring progress',[width(88,40,140),share('Progress',62)],p => `ui.add(RingProgress::new("copy", ${f(p.value / 100)})${sized(p)});`],
    ['tile-progress','Tile progress',[...flow('Copying'),share('Progress',62)],
      p => `// Pass None while the share is unknown.\nui.add(TileProgress::new("copy", Some(${f(p.value / 100)})).label(${str(p.label)})${sized(p)});`],
    ['counter','Animated counter',[width(),range('value','Number',42,0,100,1,'')],p => `ui.add(AnimatedCounter::new("files", ${p.value})${sized(p)});`],
  ],
  Input: [
    ['knob','Knob',[word('label','Accessible name','Volume'),width(88,60,140),share('Value',74)],
      p => `ui.add(Knob::new("volume", &mut volume, 0.0..=1.0).label(${str(p.label)})${sized(p)});`],
    ['range-slider','Range slider',[width()],p => `ui.add(RangeSlider::new("cut", &mut range, 0.0..=1.0).labels("Start", "End")${sized(p)});`],
    ['hold-button','Hold button',[word('label','Label','Hold to delete'),width()],
      p => `let hold = std::time::Duration::from_secs(1);\nif ui.add(HoldButton::new("delete", ${str(p.label)}, hold)${sized(p)}).changed() {\n    // confirmed\n}`],
    ['reorder-list','Reorder list',[width()],p => `if ui.add(ReorderList::new("queue", &mut names)${sized(p)}).changed() {\n    // save the new order\n}`],
  ],
  Catalog: [
    ['poster','Poster',[word('label','Title','Pacific'),width(156,100,240),share('Progress',62)],
      p => `if ui.add(Poster::new("album", ${str(p.label)}, cover).badge("New").part(Some(${f(p.value / 100)}))${sized(p)}).clicked() {\n    // open\n}`],
    ['banner','Banner',[word('label','Title','Pacific'),width()],p => `ui.add(Banner::new("album", ${str(p.label)}, picture).caption("Album, 2026")${sized(p)});`],
    ['filmstrip','Filmstrip',flow('Pictures'),p => `ui.add(Filmstrip::new("pictures", &pictures, &mut selected).label(${str(p.label)})${sized(p)});`],
    ['list-item','List item',[width(280)],p => `if ui.add(ListItem::new("album", "Pacific").picture(cover).selected(true)${sized(p)}).clicked() {\n    // open\n}`],
    ['menu','Menu',[word('label','Button','Actions'),width(200)],
      p => `let owner = ui.add(Field::new("actions").width(${f(p.width)}).button(${str(p.label)}, Kind::Alt));\nif let Some(index) = Menu::new(&["Open", "Show in folder", "Remove"]).on_click().show(ui, &owner) {\n    // run the action\n}`],
  ],
  Blocks: [
    ['card','Card and settings',[word('label','Setting','Subtitles'),width(392,320)],
      p => `Card::new().rows().show(ui, |ui| {\n    let place = Setting::new("Language").control(148.0).show(ui);\n    dropdown(ui, "language", place, "Language", &["English", "Deutsch"], &mut language);\n    let line = Setting::new(${str(p.label)}).note("The file appears next to the video");\n    let edge = line.control(44.0).show(ui).right_center();\n    switch(ui, edge, &mut enabled, ${str(p.label)});\n});`],
    ['drop-zone','Drop zone',[word('label','Title','Drop a video or a sound here'),width(392,240)],
      p => `if ui.add(DropZone::new("files", ${str(p.label)}).note("or click to choose")${sized(p)}).clicked() {\n    // open the file dialog\n}`],
    ['stepper','Stepper',[width(392,240),share('Done',50)],p => `ui.add(Stepper::new("steps", &["Files", "Code", "Transfer"], ${Math.trunc(p.value * 3 / 100)})${sized(p)});`],
    ['toasts','Toasts',[word('label','Message','Link copied'),width()],
      p => `// Keep the ToastStack in your application state.\ntoasts.push(${str(p.label)}, std::time::Duration::from_secs(4));\ntoasts.show(ui);`],
    ['loading-card','Loading card',[width()],p => `ui.add(LoadingCard::new()${sized(p)});`],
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

const SHORT = [...['Sound and data','Input','Catalog','Blocks'].flatMap(group => groups[group].map(([id]) => id)).filter(id => !['poster','banner','menu','card'].includes(id)), 'pin-input','avatar','avatar-group','favorite','identity','search','chip','pagination','skeleton','empty-state','checkbox','radio','text-field','tabs','slider','badge','bar','spinner','button', 'icon-button', 'switch', 'choice', 'pin-cells'];
let gallery, page, values, editors, clicks;
let photoGeneration=0, hasPhoto=false;
function resetPhoto(id) {
  photoGeneration++;
  hasPhoto=false;
  $('#photo-controls').hidden=id!=='avatar';
  $('#photo').value='';
  $('#remove-photo').hidden=true;
  $('#photo-status').textContent='Local preview only';
}
$('#remove-photo').onclick=()=>{
  gallery?.photo(0,0,new Uint8Array());
  resetPhoto('avatar');
  refresh();
};
$('#photo').onchange=async e=>{
  const file=e.target.files[0];
  if (!file || !gallery) return;
  const generation=++photoGeneration;
  let image;
  try {
    image=await createImageBitmap(file);
    if (generation!==photoGeneration) return;
    const scale=Math.min(1,1024/Math.max(image.width,image.height));
    const canvas=document.createElement('canvas');
    const w=canvas.width=Math.max(1,Math.round(image.width*scale));
    const h=canvas.height=Math.max(1,Math.round(image.height*scale));
    const ctx=canvas.getContext('2d');
    ctx.drawImage(image,0,0,w,h);
    gallery.photo(w,h,new Uint8Array(ctx.getImageData(0,0,w,h).data.buffer));
    hasPhoto=true;
    $('#remove-photo').hidden=false;
    $('#photo-status').textContent='Using your image locally';
    refresh();
  } catch {
    if(generation===photoGeneration) $('#photo-status').textContent='Choose a readable PNG, JPEG or WebP image.';
  } finally {image?.close();}
};
const defaultAccent = 'f4f4f4';
let accent = defaultAccent;
const colorful=$('#colorful'), face=$('#font'), pack=$('#pack'), ease=$('#ease'), speed=$('#speed');
const motion = $('#motion'), still = matchMedia('(prefers-reduced-motion: reduce)');

// `use` lines for the names a snippet mentions.
const UI = ['WidgetStyle','Waveform','Spectrum','LevelMeter','ActivityGrid','Sparkline','RateChart','RingProgress','TileProgress','AnimatedCounter','Knob','RangeSlider','HoldButton','ReorderList','Poster','Banner','Filmstrip','ListItem','Menu','Field','Card','Setting','DropZone','Stepper','LoadingCard','PinInput','PinPad','PinLabels','NumericKeypad','KeypadStyle','KeypadAction','DetailPalette','Table','Column','Avatar','AvatarGroup','Presence','Identity','Favorite','Search','Chip','Sort','SortHeader','Page','Pagination','VirtualList','EmptyState','Skeleton','Tab','Tabs','TabVariant','Tokens','DropdownStyle','Control','ControlStyle','SwitchStyle','PinStyle','switch_in','waiting_in','done_in','failed_in','progress_in','Easing','Effects','Typeface','IconSet','ButtonStyle', 'Icon', 'Kind', 'Motion', 'Qr', 'TEXT', 'Theme', 'button', 'choice', 'done', 'dropdown', 'failed', 'icon', 'icon_button', 'mark', 'rect', 'row', 'scroll_style', 'square', 'styled_button', 'switch', 'text', 'waiting'];
const EGUI = ['vec2','Align2', 'Color32', 'FontFamily', 'ScrollArea', 'pos2'];
function snippet() {
  const setup = [];
  if (accent !== defaultAccent) setup.push(`theme.text = Color32::from_rgb(${accent.match(/../g).map(s => parseInt(s, 16)).join(', ')});`, 'theme.secondary.ink = Some(TEXT);');
  if (face.value !== 'Geist') setup.push(`theme.family = Typeface::${face.value}.family();`);
  if (!motion.checked) setup.push('theme.motion = Motion::OFF;');
  else if (+speed.value !== 1) setup.push(`theme.motion = theme.motion.speed(${f(speed.value)});`);
  if (setup.length) setup.unshift('let mut theme = Theme::default();'), setup.push('theme.install(ui.ctx());', '');
  if (colorful.checked) setup.push('DetailPalette::Colorful.install(ui.ctx());');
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
  gallery?.theme(parseInt(accent, 16), motion.checked ? +speed.value : 0, face.value, pack.value, ease.value, colorful.checked);
  refresh();
}
function change(name, value) {
  values[name] = value;
  gallery?.set(name, String(value));
  refresh();
}
// The component changed one of its own values.
function report(name, value) {
  if (name === 'event' && !value) { $('#event').textContent = ''; clicks = 0; return; }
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
    if (name === 'count' && 'digits' in values) change('digits', values.digits.slice(0,+value));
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
  const id = pages.has(location.hash.slice(1)) ? location.hash.slice(1) : 'directory';
  page = pages.get(id);
  resetPhoto(id);
  $('main').classList.toggle('directory',id==='directory');
  $('main').classList.toggle('pin-screen',id==='pin-pad'||id==='pairing');
  $('#usage').hidden = !['pin-input','pin-pad','numeric-keypad','pairing','directory','sort','large-list','tabs','search'].includes(id);
  $('#usage').textContent = ({
    'pin-pad':'Use sample digits only. Type, paste or tap the keypad. The demo clears the field on Cancel.',
    'pin-input':'Click the field to type or paste sample digits. Backspace removes the last digit.',
    'numeric-keypad':'Press a key to emit a digit, backspace or cancel action.',
    pairing:'Bitrix Shift · This example uses the PIN pad component. Use sample digits only.',
    directory:'Click a column to sort. Shift-click another to break ties. Star a member to keep them in Starred.',
    sort:'Click a heading to sort, reverse or reset. Shift-click the other heading to add a secondary sort.',
    'large-list':'Scroll through the records. The row builder runs only for the visible range and a small buffer.',
    tabs:'Use ← and → to move between tabs. In manual mode, press Enter or Space to activate.',
    search:'Press Escape or use the clear button to reset your search.'
  })[id] || '';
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
  if (gallery && ['pairing','pin-pad','pin-input'].includes(id)) {
    $('canvas').focus({preventScroll:true});
  }
  for (const [name, value] of Object.entries(values)) gallery?.set(name, String(value));
  theme();
}

for (const [title, value] of Object.entries({White: defaultAccent, Mint: '70e5bb', Sky: '89bdff', Lilac: 'c4abff', Rose: 'ff9bb9', Gold: 'ffca77'})) {
  const el = Object.assign(document.createElement('button'), {value, title});
  el.style.background = '#' + value;
  el.setAttribute('aria-label', title);
  el.onclick = () => { accent = value; theme(); };
  $('.palette').append(el);
}
const filter = $('#filter');
function filterPages() {
  const q = filter.value.trim().toLowerCase();
  for (const [id,{link,title}] of pages) link.hidden = ![id,title].some(v=>v.toLowerCase().includes(q));
  for (const h of document.querySelectorAll('nav h2')) {
    let a=h.nextElementSibling;
    while(a?.tagName==='A' && a.hidden) a=a.nextElementSibling;
    h.hidden=a?.tagName!=='A';
  }
  $('#no-results').hidden=[...pages.values()].some(p=>!p.link.hidden);
}
filter.oninput=filterPages;
filter.onkeydown=e=>{
  if(e.key==='Escape'){filter.value='';filterPages();}
  if(e.key==='Enter')document.querySelector('nav a:not([hidden])')?.click();
};
for (const el of [face,pack,ease,speed,colorful]) el.oninput = theme;
motion.checked = !still.matches;
motion.oninput = theme;
$('form').onsubmit = e => e.preventDefault();
$('#reset').onclick = () => { accent = defaultAccent; colorful.checked=false; face.value='Geist'; pack.value='Bitrix'; ease.value='Linear'; speed.value=1; motion.checked = !still.matches; open(); };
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
