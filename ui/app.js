'use strict';

// ------------------------------------------------------------------ icônes
// Catégories d'appareils (24×24)
const ICONS = {
  storage: '<path d="M8 3h8v6H8z"/><path d="M6 9h12v10a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2z"/><path d="M10 5.5h1M13 5.5h1"/>',
  display: '<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/>',
  keyboard: '<rect x="2.5" y="6" width="19" height="12" rx="2.5"/><path d="M6.5 10h.01M10 10h.01M14 10h.01M17.5 10h.01M8 14h8"/>',
  mouse: '<rect x="6" y="3" width="12" height="18" rx="6"/><path d="M12 7v3"/>',
  gamepad: '<path d="M7 7h10a5 5 0 0 1 4.9 6l-.7 3.4a2.5 2.5 0 0 1-4.2 1.2L14.5 15h-5l-2.5 2.6a2.5 2.5 0 0 1-4.2-1.2L2.1 13A5 5 0 0 1 7 7z"/><path d="M7.5 10v3M6 11.5h3"/><circle cx="15.5" cy="10.5" r=".6"/><circle cx="17.5" cy="12.5" r=".6"/>',
  audio: '<path d="M4 15v-3a8 8 0 0 1 16 0v3"/><rect x="3" y="14" width="4" height="6" rx="1.5"/><rect x="17" y="14" width="4" height="6" rx="1.5"/>',
  camera: '<circle cx="12" cy="10" r="6"/><circle cx="12" cy="10" r="2"/><path d="M8 20h8M12 16v4"/>',
  phone: '<rect x="7" y="2.5" width="10" height="19" rx="2.5"/><path d="M11 18.5h2"/>',
  network: '<path d="M2 9a15 15 0 0 1 20 0M5 12.5a10 10 0 0 1 14 0M8.5 16a5 5 0 0 1 7 0"/><circle cx="12" cy="19.5" r=".8"/>',
  printer: '<path d="M7 9V3h10v6"/><rect x="3" y="9" width="18" height="8" rx="2"/><path d="M7 14h10v7H7z"/>',
  power: '<path d="M9 2v5M15 2v5M6 7h12v4a6 6 0 0 1-12 0z"/><path d="M12 17v5"/>',
  dock: '<rect x="2.5" y="9" width="19" height="9" rx="2"/><path d="M6 13.5h3M11 13.5h3M17 13h.01"/><path d="M8 9V5.5h8V9"/>',
  usb: '<path d="M12 2v14"/><path d="m9 5 3-3 3 3"/><path d="M12 13 7 10V7.5M12 11l5-2V6.5"/><circle cx="12" cy="18.5" r="2.5"/>',
  chevron: '<path d="m9 6 6 6-6 6"/>',
  battery: '<rect x="2" y="7" width="17" height="10" rx="2"/><path d="M22 11v2"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>',
  moon: '<path d="M12 3a9 9 0 1 0 9 9 7 7 0 0 1-9-9z"/>',
  warn: '<path d="M12 4 2.8 19.5h18.4z"/><path d="M12 10v4M12 16.8h.01"/>',
  pencil: '<path d="M4 20h4L19 9l-4-4L4 16z"/><path d="m13.5 6.5 4 4"/>',
  bell: '<path d="M6 16v-5a6 6 0 0 1 12 0v5l1.5 2h-15z"/><path d="M10 20.5a2 2 0 0 0 4 0"/>',
  bellOff: '<path d="M6 16v-5a6 6 0 0 1 12 0v5l1.5 2h-15z"/><path d="M10 20.5a2 2 0 0 0 4 0M3 3l18 18"/>',
  eject: '<path d="M12 5 4.5 14h15z"/><path d="M5 18.5h14"/>',
  close: '<path d="M7 7l10 10M17 7 7 17"/>',
};
// Connecteurs physiques (34×22)
const GLYPHS = {
  'usb-a': '<rect x="3" y="5" width="28" height="12" rx="1.5"/><rect x="7" y="8.5" width="20" height="4" rx=".6"/>',
  'usb-c': '<rect x="4" y="6" width="26" height="10" rx="5"/><path d="M11 11h12"/>',
  hdmi: '<path d="M3 6h28v6l-4 4H7l-4-4z"/><path d="M9 10h16"/>',
  dp: '<path d="M3 6h28v10H8l-5-4z"/><path d="M10 11h15"/>',
  dvi: '<path d="M4 6h26l-3 10H7z"/><path d="M11 10h.01M15 10h.01M19 10h.01M23 10h.01"/>',
  video: '<rect x="5" y="4" width="24" height="14" rx="2"/>',
  wireless: '<path d="M9 9a12 12 0 0 1 16 0M12 12.5a7 7 0 0 1 10 0"/><circle cx="17" cy="16" r=".8"/>',
  jack: '<circle cx="17" cy="11" r="6.5"/><circle cx="17" cy="11" r="2.2"/>',
  ethernet: '<rect x="8" y="3" width="18" height="15" rx="2"/><path d="M13 18v2h8v-2M12.5 7v3M15.5 7v3M18.5 7v3M21.5 7v3"/>',
  power: '<path d="M14 2v5M20 2v5M10.5 7h13v4a6.5 6.5 0 0 1-13 0z"/><path d="M17 17.5V21"/>',
  bluetooth: '<path d="m12 6.5 10 9-5 4.5V2l5 4.5-10 9"/>',
  thunderbolt: '<rect x="4" y="6" width="26" height="10" rx="5"/><path d="m18 7.5-3.2 3.7h4.4L16 14.5"/>',
};
GLYPHS.vga = GLYPHS.dvi;
GLYPHS['wireless-display'] = GLYPHS.wireless;
GLYPHS['ethernet-usb'] = GLYPHS.ethernet;
GLYPHS['dp-usb4'] = GLYPHS['usb-c'];
GLYPHS['usb-display'] = GLYPHS['usb-a'];
GLYPHS.wifi = GLYPHS.wireless;
GLYPHS.cellular = '<path d="M8 17v-2.5M13 17v-5M18 17v-7.5M23 17V7"/>';
const icon = (n, cls = '') => `<svg viewBox="0 0 24 24" class="${cls}" aria-hidden="true">${ICONS[n] || ICONS.usb}</svg>`;
const glyph = t => `<svg viewBox="0 0 34 22" aria-hidden="true">${GLYPHS[t] || GLYPHS.video}</svg>`;
// Tuile d'un type d'appareil, selon le pack d'icônes choisi (ou imposé, pour les aperçus)
function catTile(category, pack = style.icons) {
  const c = Style.CATEGORY_COLORS[category] ? category : 'usb';
  const inner = pack === 'emoji' ? `<span class="emo">${Style.EMOJI[c]}</span>` : icon(c);
  return `<span class="tile" style="--cat:${Style.CATEGORY_COLORS[c]}">${inner}</span>`;
}

const ORDER = ['dock', 'storage', 'display', 'keyboard', 'mouse', 'gamepad', 'audio', 'camera', 'phone', 'network', 'printer', 'power', 'usb'];

// ------------------------------------------------------------------ état
const api = window.primaports;
const $ = s => document.querySelector(s);
const state = {
  snap: null, history: [], q: '', open: new Set(), fresh: new Set(), langPref: 'auto', openAtLogin: false, dirty: false,
  prefs: { notify: true, notifyPlug: true, notifyAdvice: true, advice: true, shortcut: null, names: {}, muted: [], dismissed: [] },
  renaming: null,          // appareil en cours de renommage (la liste n'est pas redessinée pendant la saisie)
  ejecting: new Set(),
};
let L = I18N.create(I18N.resolve('auto', navigator.language));   // textes de la langue courante
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const time = iso => new Date(iso).toLocaleTimeString(L.locale, { hour: '2-digit', minute: '2-digit' });
const HISTORY_MAX = 500;   // même limite que le journal enregistré par le moteur
const portOf = (d, ports = state.snap?.ports) => ports?.find(p => p.id === d.portRef) || (d.portType ? { type: d.portType } : null);
const portName = (d, ports) => L.portLabel(portOf(d, ports)) || L.connLabel(d.connection);
// Nom affiché : surnom actuel (même pour un ancien événement du journal), sinon celui de Windows
const nameOf = x => state.prefs.names[x.id] || L.deviceName(x);
const isMuted = id => state.prefs.muted.includes(id);

// ------------------------------------------------------------------ conseils
const activeAdvice = (s = state.snap) => state.prefs.advice && s ? (s.advice || []).filter(a => !state.prefs.dismissed.includes(a.key)) : [];
function adviceForDevice(id, s = state.snap) {
  const d = s?.devices.find(x => x.id === id);
  return d ? activeAdvice(s).find(a => a.deviceId === id || (a.kind === 'power' && d.portRef && a.portRef === d.portRef)) : null;
}
const portWarns = (id, s = state.snap) => activeAdvice(s).some(a => a.portRef === id);
const adviceText = (a, s = state.snap) => L.advice(a, s, id => { const side = sideOf(id); return side ? L.t('map.where.' + side) : ''; });

function matches(d) {
  if (!state.q) return true;
  const hay = [L.deviceName(d), d.vendor, portName(d), L.category(d.category), ...L.infoRows(d, state.snap.ports, state.snap.devices).map(r => r[1])].join(' ').toLowerCase();
  return state.q.split(/\s+/).every(w => hay.includes(w));
}

// ------------------------------------------------------------------ langue
function applyLang() {
  document.documentElement.lang = L.lang;
  for (const el of document.querySelectorAll('[data-i18n]')) el.textContent = L.t(el.dataset.i18n);
  for (const el of document.querySelectorAll('[data-i18n-title]')) el.title = L.t(el.dataset.i18nTitle);
  for (const el of document.querySelectorAll('[data-i18n-aria]')) el.setAttribute('aria-label', L.t(el.dataset.i18nAria));
  for (const el of document.querySelectorAll('[data-i18n-placeholder]')) el.placeholder = L.t(el.dataset.i18nPlaceholder);
  $('#langBtn').textContent = L.lang.toUpperCase();
  applyTheme();
  render(); renderHistory();
  if (panel.open) renderPanel();
}

// ------------------------------------------------------------------ rendu
function render() {
  const s = state.snap;
  if (!s) return;
  // Fenêtre cachée dans la zone de notification : on redessinera au retour
  if (document.hidden) { state.dirty = true; return; }
  state.dirty = false;
  $('#machine').textContent = `${s.computer.name} · ${s.computer.model || ''}`;
  // Heure de la dernière analyse, au survol de « En direct »
  $('#live').title = `${L.t('bar.liveTitle')} · ${L.t('bar.lastScan', { time: new Date(s.generatedAt).toLocaleTimeString(L.locale) })}`;
  renderPorts(s);
  if (state.renaming && document.querySelector('.rename-form')) state.devicesDirty = true;   // saisie en cours : on attend
  else renderDevices(s);
  renderPower(s.power || {});
  syncNetPolling();
}

function renderPorts(s) {
  const map = portsView === 'map';
  $('#sockets').hidden = map;
  $('#pcmap').hidden = !map;
  const edit = $('#mapEditBtn');
  edit.hidden = !map;
  edit.textContent = L.t(mapEdit ? 'map.done' : 'map.edit');
  edit.classList.toggle('accent', mapEdit);
  for (const b of document.querySelectorAll('[data-view]')) b.setAttribute('aria-checked', String(b.dataset.view === portsView));
  if (map) renderMap(s); else renderSockets(s);
  renderAdvice(s);
}

// Conseils : une ligne chacun sous les prises, masquables
function renderAdvice(s) {
  const list = activeAdvice(s), el = $('#advice');
  el.hidden = !list.length;
  el.innerHTML = list.map(a => {
    const { title, text } = adviceText(a, s);
    return `<li>${icon('warn', 'tip-icon')}<p><b>${esc(title)}</b> ${esc(text)}</p>
      <button class="icon-btn sm" type="button" data-dismiss="${esc(a.key)}" title="${esc(L.t('adv.dismiss'))}" aria-label="${esc(L.t('adv.dismiss'))}">${icon('close')}</button></li>`;
  }).join('');
}

// Prises : les connecteurs USB du PC occupés, plus les liaisons actives non USB (vidéo, jack, Ethernet, secteur, Bluetooth).
function renderSockets(s) {
  const byId = new Map(s.devices.map(d => [d.id, d]));
  // Prise USB occupée : par un appareil listé, ou seulement par un hub (écran, station…) sans rien derrière
  const usedPort = p => (p.deviceId && byId.has(p.deviceId)) || p.link;
  const tiles = s.ports.filter(usedPort).map(p => {
    const device = byId.get(p.deviceId) || null;
    const sub = [p.display ? L.t('ports.dpAlt') : L.portStandard(p), p.watts ? `${L.num(p.watts)} W` : ''].filter(Boolean).join(' · ');
    const who = device ? null : p.link.name || L.t(p.link.hub ? 'ports.hub' : 'ports.unknown');
    return { type: p.type, label: L.portLabel(p), sub, device, who, warn: portWarns(p.id, s) };
  });
  for (const d of s.devices) {
    if (!d.portType || d.portRef || d.dock || d.portType === 'bluetooth') continue;
    const sub = {
      power: d.watts ? L.t('ports.toBattery', { w: L.num(d.watts) }) : L.t('ports.ac'),
      jack: L.t('ports.analog'),
      ethernet: d.speedMbps ? L.rate(d.speedMbps) : L.t('ports.wired'),
      wifi: [infoOf(d, 'ssid'), infoOf(d, 'signal') != null && `${infoOf(d, 'signal')} %`].filter(Boolean).join(' · ') || L.t('ports.wireless'),
      cellular: d.speedMbps ? L.rate(d.speedMbps) : L.t('ports.wireless'),
      thunderbolt: L.t('cat.dock'),
    }[d.portType] || L.t('ports.videoOut');
    tiles.push({ type: d.portType, label: L.portLabel({ type: d.portType }), sub, device: d });
  }
  const bt = s.devices.filter(d => d.portType === 'bluetooth');
  if (bt.length) tiles.push({ type: 'bluetooth', label: 'Bluetooth', sub: L.t('ports.wireless'), device: bt.length === 1 ? bt[0] : null, many: bt.length });

  const used = s.ports.filter(usedPort).length;
  $('#portsSummary').textContent = s.ports.length ? L.t(used > 1 ? 'ports.usedMany' : 'ports.used', { n: used, total: s.ports.length }) : '';

  if (!tiles.length) {
    $('#sockets').innerHTML = `<div class="empty"><b>${L.t('ports.none')}</b>${L.t('ports.noneHint')}</div>`;
    return;
  }
  $('#sockets').innerHTML = tiles.map(t => {
    const who = t.device ? L.deviceName(t.device) : t.who || L.t('ports.many', { n: t.many });
    return `<button class="socket on ${t.device && state.fresh.has(t.device.id) ? 'flash' : ''} ${t.warn ? 'warn' : ''}" type="button"
        data-goto="${t.device ? esc(t.device.id) : t.many ? 'bt' : ''}">
      <span class="glyph">${glyph(t.type)}</span>
      <span><b>${esc(t.label)}</b><small>${esc(t.sub)}</small></span>
      <span class="who">${esc(who)}</span>
    </button>`;
  }).join('');
}

function renderDevices(s) {
  const list = groupByHost(s.devices.filter(matches).sort((a, b) => ORDER.indexOf(a.category) - ORDER.indexOf(b.category) || L.deviceName(a).localeCompare(L.deviceName(b), L.locale)));
  $('#devTitle').textContent = L.t('dev.title', { n: s.devices.length });
  if (!list.length) {
    $('#devices').innerHTML = state.q
      ? `<div class="empty"><b>${L.t('dev.noResult')}</b>${esc(L.t('dev.noResultHint', { q: state.q }))}</div>`
      : `<div class="empty"><b>${L.t('dev.empty')}</b>${L.t('dev.emptyHint')}</div>`;
    return;
  }
  $('#devices').innerHTML = list.map(row).join('');
}

// Les appareils branchés sur une station d'accueil (ou sur le hub d'un écran) se rangent juste sous elle
function groupByHost(list) {
  const shown = new Set(list.map(d => d.id)), inside = new Map(), top = [];
  for (const d of list) {
    if (d.dock && d.dock !== d.id && shown.has(d.dock)) {
      if (!inside.has(d.dock)) inside.set(d.dock, []);
      inside.get(d.dock).push(d);
    } else top.push(d);
  }
  return top.flatMap(d => [d, ...(inside.get(d.id) || [])]);
}

function row(d) {
  const name = L.deviceName(d);
  const tip = adviceForDevice(d.id);
  const tipText = tip ? adviceText(tip).text : '';
  const facts = [`<span class="chip port">${glyph(d.portType || (d.connection === 'usb' ? 'usb-a' : 'video'))}${esc(portName(d))}</span>`];
  if (d.category === 'network') facts.push(liveChip(d));
  if (d.speedMbps && d.category !== 'network') {
    facts.push(tip?.kind === 'speed'
      ? `<span class="chip soft warn" title="${esc(tipText)}">${icon('warn')}${esc(L.rate(d.speedMbps))}</span>`
      : `<span class="chip soft">${esc(L.rate(d.speedMbps))}</span>`);
  }
  if (d.watts != null && d.category !== 'power') facts.push(`<span class="chip soft ${tip?.kind === 'power' ? 'warn' : ''}" title="${esc(tip?.kind === 'power' ? tipText : L.t('dev.maxPower'))}">${L.num(d.watts)} W</span>`);
  if (d.category === 'dock') facts.push(`<span class="chip soft">${esc(dockSummary(d))}</span>`);
  if (d.battery != null) facts.push(`<span class="chip soft" title="${esc(L.t('dev.battery'))}">${icon('battery')}${d.battery} %</span>`);
  if (isMuted(d.id)) facts.push(`<span class="chip soft" title="${esc(L.t('dev.muted'))}" aria-label="${esc(L.t('dev.muted'))}">${icon('bellOff')}</span>`);
  // Surnom : le nom d'origine passe en sous-titre
  const sub = [d.alias ? L.originalName(d) : d.vendor, L.category(d.category)].filter(Boolean).join(' · ');
  const rows = L.infoRows(d, state.snap.ports, state.snap.devices);
  if (tip) rows.splice(1, 0, [L.t('info.advice'), tipText, false, 'warn']);
  return `
  <div class="dev ${state.fresh.has(d.id) ? 'is-new' : ''} ${d.dock && state.snap.devices.some(x => x.id === d.dock) ? 'in-dock' : ''}" id="dev-${esc(d.id)}" data-id="${esc(d.id)}" aria-expanded="${state.open.has(d.id)}">
    <button class="dev-main" type="button" aria-label="${esc(L.t('dev.details', { name }))}">
      ${catTile(d.category)}
      <span class="name"><b>${esc(name)}</b><span>${esc(sub)}</span></span>
      <span class="facts">${facts.join('')}</span>
      ${icon('chevron', 'chev')}
    </button>
    <div class="details"><dl>
      ${rows.map(([k, v, mono, cls]) => `<div class="${cls || ''}"><dt>${esc(k)}</dt><dd${mono ? ' class="mono"' : ''}>${esc(v)}</dd></div>`).join('')}
    </dl>${d.category === 'network' ? `<div class="traffic" data-spark="${esc(d.id)}">${trafficHtml(d.id)}</div>` : ''}${actions(d)}</div>
  </div>`;
}

// ------------------------------------------------------------------ débit en direct
// Les compteurs de chaque connexion sont relevés toutes les secondes, seulement quand la fenêtre est affichée ;
// le débit est l'écart entre deux relevés. Une minute d'historique par connexion, pour le graphique de la fiche.
const NET_SPAN = 60;
const net = new Map();   // id → { last: { t, rx, tx }, down: [bit/s], up: [bit/s], signal }
let netTimer = null, netBusy = false;
const infoOf = (d, key) => { const x = (d.info || []).find(([k]) => k === key); return x ? x[1] : null; };
const netWanted = () => !document.hidden && typeof api.netStats === 'function' && !!state.snap && state.snap.devices.some(d => d.category === 'network');
function syncNetPolling() {
  const want = netWanted();
  if (want && !netTimer) { netTimer = setInterval(pollNet, 1000); pollNet(); }
  else if (!want && netTimer) { clearInterval(netTimer); netTimer = null; net.clear(); }   // au retour, on repart de zéro
}
async function pollNet() {
  if (netBusy) return;
  netBusy = true;
  try {
    const samples = await api.netStats();
    const now = performance.now();
    for (const x of samples) {
      let n = net.get(x.id);
      if (!n) net.set(x.id, n = { last: null, down: [], up: [] });
      const dt = n.last ? (now - n.last.t) / 1000 : 0;
      // Compteurs remis à zéro (carte réactivée) : on attend le relevé suivant
      if (n.last && dt > 0.2 && x.rx >= n.last.rx && x.tx >= n.last.tx) {
        n.down.push((x.rx - n.last.rx) * 8 / dt);
        n.up.push((x.tx - n.last.tx) * 8 / dt);
        if (n.down.length > NET_SPAN) { n.down.shift(); n.up.shift(); }
      }
      n.last = { t: now, rx: x.rx, tx: x.tx };
      n.signal = x.signal;
    }
    for (const id of [...net.keys()]) if (!samples.some(x => x.id === id)) net.delete(id);
    paintNet();
  } catch { /* relevé manqué : le suivant comblera */ }
  finally { netBusy = false; }
}
function liveText(id) {
  const n = net.get(id);
  return n && n.down.length ? `↓ ${L.bitrate(n.down.at(-1))}  ↑ ${L.bitrate(n.up.at(-1))}` : '';
}
function liveChip(d) {
  const text = liveText(d.id) || (d.speedMbps ? L.rate(d.speedMbps) : '');
  return `<span class="chip soft live" data-live="${esc(d.id)}" title="${esc(L.t('net.live'))}">${esc(text)}</span>`;
}
// Graphique de la dernière minute : reçu en aplat, envoyé en trait ; légende avec la pointe et le signal Wi‑Fi
function trafficHtml(id) {
  const n = net.get(id);
  if (!n || !n.down.length) return `<p class="traffic-wait">${esc(L.t('net.wait'))}</p>`;
  const peak = Math.max(...n.down, ...n.up);
  const max = Math.max(peak, 64e3) * 1.1, W = 120, H = 40, step = W / (NET_SPAN - 1);
  const pts = list => list.map((v, i) => `${(W - (list.length - 1 - i) * step).toFixed(2)},${(H - v / max * H).toFixed(2)}`);
  const down = pts(n.down), up = pts(n.up);
  const x0 = (W - (n.down.length - 1) * step).toFixed(2);
  const legend = [
    `<span class="key down"></span>${esc(L.t('net.down'))} <b>${esc(L.bitrate(n.down.at(-1)))}</b>`,
    `<span class="key up"></span>${esc(L.t('net.up'))} <b>${esc(L.bitrate(n.up.at(-1)))}</b>`,
    `${esc(L.t('net.peak'))} <b>${esc(L.bitrate(peak))}</b>`,
    n.signal != null ? `${esc(L.t('info.signal'))} <b>${esc(L.signal(n.signal))}</b>` : '',
  ].filter(Boolean);
  return `<svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="${esc(L.t('net.graph'))}">
      <path class="down" d="M${x0},${H} L${down.join(' L')} L${W},${H} Z"/>
      <polyline class="up" points="${up.join(' ')}"/>
    </svg>
    <p class="traffic-legend">${legend.map(x => `<span>${x}</span>`).join('')}</p>`;
}
// Mise à jour sur place : seulement les puces de débit et les graphiques des fiches ouvertes
function paintNet() {
  for (const el of document.querySelectorAll('[data-live]')) {
    const text = liveText(el.dataset.live);
    if (text && el.textContent !== text) el.textContent = text;
  }
  for (const el of document.querySelectorAll('[data-spark]')) {
    if (el.closest('.dev')?.getAttribute('aria-expanded') === 'true') el.innerHTML = trafficHtml(el.dataset.spark);
  }
}

// Station d'accueil : « 2 écrans · 3 appareils »
function dockSummary(d) {
  const inside = state.snap.devices.filter(x => x.dock === d.id);
  const screens = inside.filter(x => x.category === 'display').length, others = inside.length - screens;
  const parts = [];
  if (screens) parts.push(L.t(screens > 1 ? 'dock.displaysMany' : 'dock.displays', { n: screens }));
  if (others) parts.push(L.t(others > 1 ? 'dock.devicesMany' : 'dock.devices', { n: others }));
  return parts.join(' · ') || L.t('dock.empty');
}

// Actions d'un appareil : renommer, couper ses notifications, éjecter (disques USB)
function actions(d) {
  if (state.renaming === d.id) {
    return `<form class="actions rename-form" data-id="${esc(d.id)}">
      <input type="text" maxlength="60" value="${esc(L.deviceName(d))}" placeholder="${esc(L.originalName(d))}" aria-label="${esc(L.t('act.rename.label'))}">
      <button class="link accent" type="submit">${esc(L.t('act.save'))}</button>
      <button class="link" type="button" data-cancel-rename>${esc(L.t('act.cancel'))}</button>
      ${d.alias ? `<button class="link" type="button" data-reset-name>${esc(L.t('act.rename.reset'))}</button>` : ''}
    </form>`;
  }
  if (d.category === 'power') return '';
  const muted = isMuted(d.id), ejecting = state.ejecting.has(d.id);
  return `<div class="actions">
    <button class="act" type="button" data-rename>${icon('pencil')}${esc(L.t('act.rename'))}</button>
    ${d.connection === 'wifi' || d.connection === 'cellular' ? '' /* jamais notifiés */ : `<button class="act" type="button" data-mute aria-pressed="${muted}">${icon(muted ? 'bell' : 'bellOff')}${esc(L.t(muted ? 'act.unmute' : 'act.mute'))}</button>`}
    ${d.category === 'storage' && d.eject ? `<button class="act" type="button" data-eject ${ejecting ? 'disabled' : ''}>${icon('eject')}${esc(L.t(ejecting ? 'act.ejecting' : 'act.eject'))}</button>` : ''}
    ${d.category === 'display' && infoOf(d, 'model') && state.snap.power?.hasBattery && typeof api.powerNow === 'function'
      ? `<button class="act" type="button" data-measure>${icon('battery')}${esc(L.t(infoOf(d, 'measured') ? 'act.remeasure' : 'act.measure'))}</button>` : ''}
  </div>${outputPicker(d)}`;
}

// ------------------------------------------------------------------ prise d'un écran
// Windows ne dit pas par quelle prise passe l'image d'un écran. L'utilisateur l'indique une fois : le moteur retient
// la sortie vidéo du PC (carte graphique + connecteur), qui mène toujours à la même prise.
function outputPicker(d) {
  if (d.category !== 'display' || !d.output || !['dp', 'dp-usb4'].includes(d.connection) || typeof api.setOutput !== 'function') return '';
  const s = state.snap, chosen = (state.prefs.outputs || {})[d.output] || '';
  const place = p => L.portLabel(p) + (sideOf(p.id) ? ` (${L.t('map.where.' + sideOf(p.id))})` : '');
  const opts = [['', L.t('out.auto')]];
  for (const p of s.ports.filter(p => p.type === 'usb-c')) {
    const dock = s.devices.find(x => x.category === 'dock' && x.portRef === p.id);
    if (dock) {
      opts.push(['dock:' + p.id, L.t('out.dock', { name: L.deviceName(dock), port: place(p) })]);
      opts.push(['port:' + p.id, L.t('out.portDock', { port: place(p) })]);
    } else opts.push(['port:' + p.id, L.t('out.port', { port: place(p) })]);
  }
  opts.push(['other', L.t('out.other')]);
  if (chosen && !opts.some(([v]) => v === chosen)) opts.push([chosen, chosen]);   // prise absente aujourd'hui
  return `<div class="out-pick">
    <label>${esc(L.t('out.label'))}
      <select data-output="${esc(d.output)}">${opts.map(([v, l]) => `<option value="${esc(v)}"${v === chosen ? ' selected' : ''}>${esc(l)}</option>`).join('')}</select>
    </label>
    <small>${esc(L.t('out.help'))}</small>
  </div>`;
}
async function setOutput(key, to) {
  try { state.prefs = await api.setOutput(key, to); }   // nouvel instantané envoyé par le moteur juste après
  catch (e) { toast(L.t('dev.error'), L.error(e)); }
}

// ------------------------------------------------------------------ consommation d'un écran
// Windows ne donne pas la puissance qu'un écran tire de sa prise USB‑C. Sur batterie, elle se mesure : consommation
// du PC avec l'écran, puis sans ; l'écart est celle de l'écran. Un relevé par seconde, seulement pendant la mesure.
const MEASURE_S = 30, SETTLE_S = 8;
let measure = null;   // { id, model, name, phase, t0, samples, withW, pcW, result }
const measureDlg = document.getElementById('measureDlg');
function startMeasure(id) {
  const d = state.snap.devices.find(x => x.id === id);
  if (!d || !measureDlg) return;
  measure = { id, model: infoOf(d, 'model'), name: L.deviceName(d), phase: 'battery', t0: Date.now(), samples: [], withW: null, pcW: null, result: null, failed: 0 };
  measure.timer = setInterval(measureTick, 1000);
  paintMeasure();
  if (!measureDlg.open) measureDlg.showModal();
  measureTick();
}
function stopMeasure() {
  if (measure) clearInterval(measure.timer);
  measure = null;
  if (measureDlg?.open) measureDlg.close();
}
const avg = a => a.reduce((x, y) => x + y, 0) / a.length;
async function measureTick() {
  const m = measure;
  if (!m || m.busy || m.phase === 'done' || m.phase === 'fail') return;
  m.busy = true;
  let p = null;
  try { p = await api.powerNow(); } catch {}
  m.busy = false;
  if (measure !== m) return;
  const now = Date.now(), present = state.snap.devices.some(x => x.id === m.id);
  const onBattery = p && !p.onAC && p.hasBattery;
  m.pcW = onBattery ? p.drawW : null;
  if (p && !p.hasBattery) { m.phase = 'fail'; paintMeasure(); return; }
  const go = phase => { m.phase = phase; m.t0 = now; m.samples = []; };
  // Chargeur rebranché : la phase en cours reprend une fois sur batterie
  if (!onBattery && m.phase !== 'battery' && m.phase !== 'unplug') go(m.withW == null ? 'battery' : 'battery2');
  switch (m.phase) {
    case 'battery': if (onBattery) go(present ? 'settle' : 'replug'); break;
    case 'battery2': if (onBattery) go(present ? 'unplug' : 'settle2'); break;
    case 'replug': if (present) go('settle'); break;
    case 'settle': if (!present) go('replug'); else if (now - m.t0 >= SETTLE_S * 1000) go('with'); break;
    case 'with':
      if (!present) { go('replug'); break; }
      if (m.pcW > 0) m.samples.push(m.pcW);
      if (now - m.t0 >= MEASURE_S * 1000) {
        if (m.samples.length < 5) { if (++m.failed > 2) m.phase = 'fail'; else go('with'); break; }
        m.withW = avg(m.samples); go('unplug');
      }
      break;
    case 'unplug': if (!present && onBattery) go('settle2'); break;
    case 'settle2': if (present) go('unplug'); else if (now - m.t0 >= SETTLE_S * 1000) go('without'); break;
    case 'without':
      if (present) { go('unplug'); break; }
      if (m.pcW > 0) m.samples.push(m.pcW);
      if (now - m.t0 >= MEASURE_S * 1000 && m.samples.length >= 5) {
        m.result = Math.max(0, Math.round((m.withW - avg(m.samples)) * 10) / 10);
        m.phase = 'done';
        clearInterval(m.timer);
        api.setMeasured(m.model, m.result).then(p => { state.prefs = p; }).catch(e => toast(L.t('dev.error'), L.error(e)));
      }
      break;
  }
  paintMeasure();
}
function paintMeasure() {
  const m = measure;
  if (!m || !measureDlg) return;
  const t = L.t;
  const step = { battery: 0, replug: 1, settle: 1, with: 1, battery2: 2, unplug: 2, settle2: 2, without: 2, done: 3, fail: -1 }[m.phase];
  const timed = { settle: SETTLE_S, with: MEASURE_S, settle2: SETTLE_S, without: MEASURE_S }[m.phase];
  const pct = timed ? Math.min(100, Math.round((Date.now() - m.t0) / 10 / timed)) : m.phase === 'done' ? 100 : 0;
  const text = m.phase === 'done' ? (m.result >= 0.5 ? t('me.done', { w: L.num(m.result) }) : t('me.none'))
    : m.phase === 'fail' ? t('me.fail') : t('me.' + m.phase.replace(/2$/, ''));
  const steps = ['battery', 'with', 'without'].map((k, i) => `<li class="${step > i ? 'ok' : step === i ? 'now' : ''}">${esc(t('me.step.' + k))}</li>`).join('');
  measureDlg.innerHTML = `
    <div class="sp-head"><h2 id="meTitle">${esc(t('me.title', { name: m.name }))}</h2>
      <button class="icon-btn" type="button" data-close-measure aria-label="${esc(t('me.close'))}" title="${esc(t('me.close'))}"><svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6 6 18"/></svg></button></div>
    <div class="me-body">
      ${m.phase === 'done' || m.phase === 'fail' ? '' : `<p class="muted">${esc(t('me.intro'))}</p>`}
      <ol class="me-steps">${steps}</ol>
      <p class="me-text ${m.phase === 'done' ? 'big' : ''}" role="status">${esc(text)}</p>
      ${m.phase === 'done' && m.result >= 0.5 ? `<p class="muted">${esc(t('me.note'))}</p>` : ''}
      ${m.phase !== 'done' && m.phase !== 'fail' ? `<div class="me-bar"><i style="width:${pct}%"></i></div>${m.pcW ? `<p class="muted">${esc(t('me.pc', { w: L.num(m.pcW) }))}</p>` : ''}` : ''}
    </div>
    <div class="sp-foot"><span></span><button class="link accent" type="button" data-close-measure>${esc(t(m.phase === 'done' || m.phase === 'fail' ? 'me.close' : 'me.cancel'))}</button></div>`;
}
measureDlg?.addEventListener('click', e => { if (e.target === measureDlg || e.target.closest('[data-close-measure]')) stopMeasure(); });
measureDlg?.addEventListener('close', () => { if (measure) stopMeasure(); });

function renderPower(p) {
  const t = L.t, num = L.num;
  $('#powerState').textContent = p.onAC ? (p.charging ? t('power.charging') : t('power.onAC')) : p.hasBattery ? t('power.onBattery') : '';
  if (state.editingCharger) return;   // ne pas écraser la saisie en cours

  const charge = p.charging && p.chargeW ? p.chargeW : 0;
  const pc = p.pcEstimateW || 0;
  const when = p.pcEstimateAt ? new Date(p.pcEstimateAt).toLocaleString(L.locale, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' }) : '';
  let head, bar = '', hint = '';

  if (!p.onAC) {
    // Sur batterie : Windows mesure la consommation réelle du PC
    head = `<div class="watts"><b>${p.drawW ? num(p.drawW) : '—'}</b><span>W</span></div>
      <p class="watts-cap">${p.drawW ? t('power.drawCap') : t('power.measuring')}</p>`;
  } else if (pc) {
    // Sur secteur : PC (estimé d'après les mesures sur batterie) + recharge, rapportés au chargeur
    const total = pc + charge, max = p.chargerW || total;
    const w = v => `${Math.min(100, (v / max) * 100).toFixed(1)}%`;
    head = `<div class="watts"><b>≈ ${num(total, 0)}</b><span>W</span>${p.chargerW ? `<em>${t('power.of', { w: num(p.chargerW, 0) })}</em>` : ''}</div>
      <p class="watts-cap">${t('power.estCap')}</p>`;
    bar = `<div class="split" role="img" aria-label="${esc(t('power.pc', { w: num(pc) }) + ', ' + t('power.recharge', { w: num(charge) }))}">
        <i class="pc" style="width:${w(pc)}"></i><i class="bat" style="width:${w(charge)}"></i></div>
      <div class="legend"><span><i class="pc"></i>${t('power.pc', { w: num(pc) })}</span><span><i class="bat"></i>${t('power.recharge', { w: num(charge) })}</span>
        ${p.chargerW ? `<span><i></i>${t('power.margin', { w: num(Math.max(0, p.chargerW - total), 0) })}</span>` : ''}</div>`;
  } else {
    head = `<div class="watts"><b>${charge ? num(charge) : '—'}</b><span>W</span></div>
      <p class="watts-cap">${charge ? t('power.chargeCap') : t('power.fullCap')}</p>`;
    hint = `<p class="hint">${t('power.hint')}</p>`;
  }

  const chargerRow = p.chargerW
    ? `${t('power.chargerMax', { w: num(p.chargerW, 0) })} <button class="link" type="button" data-edit-charger>${t('power.edit')}</button>`
    : `<button class="link accent" type="button" data-edit-charger>${t('power.set')}</button>`;
  const rows = [
    [t('power.charger'), p.onAC ? chargerRow : `${t('power.unplugged')}${p.chargerW ? ' · ' + t('power.chargerMax', { w: num(p.chargerW, 0) }) : ''}`],
    p.onAC && [t('power.rechargeRow'), charge ? `${num(charge)} W` : t('power.idle')],
    p.onAC && [t('power.pcRow'), pc ? `≈ ${num(pc)} W<small>${esc(t('power.measuredOn', { when }))}</small>` : t('power.notMeasured')],
    [t('power.usbRow'), `${num(p.usbW || 0)} W`],
  ].filter(Boolean);

  const pct = p.batteryPercent ?? 0;
  const runtime = p.remainingMinutes ? `${Math.floor(p.remainingMinutes / 60)} h ${String(p.remainingMinutes % 60).padStart(2, '0')}` : null;
  const batRows = [
    p.capacityWh && [t('power.energy'), `${num(p.remainingWh)} / ${num(p.capacityWh)} Wh`],
    p.voltage && [t('power.voltage'), `${num(p.voltage, 2)} V`],
    runtime && [t('power.runtime'), runtime],
  ].filter(Boolean);

  $('#power').innerHTML = `
    ${head}${bar}${hint}
    <dl class="kv">${rows.map(([k, v]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join('')}</dl>
    ${p.hasBattery ? `<div class="battery">
      <div class="battery-top"><span>${t('power.battery')}</span><b>${pct} %</b></div>
      <div class="meter ${pct < 20 ? 'low' : ''} ${p.charging ? 'charging' : ''}"><i style="width:${pct}%"></i></div>
      <dl class="kv">${batRows.map(([k, v]) => `<div><dt>${k}</dt><dd>${esc(v)}</dd></div>`).join('')}</dl>
    </div>` : ''}`;
}

function editCharger() {
  state.editingCharger = true;
  const cell = document.querySelector('[data-edit-charger]').closest('dd');
  cell.innerHTML = `<form class="inline-form" id="chargerForm">
    <input type="number" min="5" max="300" step="1" value="${state.snap.power.chargerW ?? ''}" placeholder="45" aria-label="${esc(L.t('power.chargerInput'))}" required> W
    <button class="link accent" type="submit">${L.t('power.save')}</button><button class="link" type="button" data-cancel-charger>${L.t('power.cancel')}</button></form>`;
  cell.querySelector('input').focus();
}
async function saveCharger(value) {
  state.snap.power.chargerW = await api.setCharger(value);
  state.editingCharger = false;
  renderPower(state.snap.power);
}

function renderHistory() {
  const el = $('#history');
  if (!state.history.length) { el.innerHTML = `<li class="none">${L.t('log.empty')}</li>`; return; }
  el.innerHTML = state.history.slice(0, 40).map(e => {
    // Les anciens événements (version 1.0) ont une prise déjà sous forme de texte
    const port = typeof e.port === 'string' ? e.port : L.portLabel(e.port) || L.connLabel(e.connection);
    return `<li class="${e.type}"><i class="dot"></i>
      <span><b>${esc(nameOf(e))}</b><span>${esc(L.t('ev.' + e.type))}${port ? ' · ' + esc(port) : ''}</span></span>
      <time datetime="${esc(e.time)}">${esc(time(e.time))}</time></li>`;
  }).join('');
}

// ------------------------------------------------------------------ notifications internes
function toast(title, body, category = 'usb', warn = false) {
  const el = document.createElement('div');
  el.className = 'toast' + (warn ? ' warn' : '');
  el.innerHTML = `${catTile(category)}<div><b>${esc(title)}</b><span>${esc(body)}</span></div>`;
  $('#toasts').append(el);
  setTimeout(() => { el.classList.add('out'); setTimeout(() => el.remove(), 260); }, 4000);
}
// Quand la fenêtre est cachée, c'est l'application qui envoie une notification Windows

// ------------------------------------------------------------------ données (via le processus principal)
async function load() {
  try {
    const s = await api.getState();
    state.snap = s.snapshot; state.history = s.history; state.openAtLogin = s.openAtLogin; state.langPref = s.langPref;
    if (s.prefs) state.prefs = s.prefs;
    L = I18N.create(s.lang);
    $('#live').classList.add('on');
    beat();
    syncLoginItem();
    applyLang();
    // Laisse la fenêtre s'ajuster à la hauteur réelle du contenu (premier lancement)
    requestAnimationFrame(() => api.reportContentHeight(Math.ceil(document.querySelector('.page').getBoundingClientRect().bottom)));
  } catch (e) {
    $('#devices').innerHTML = `<div class="empty"><b>${L.t('dev.error')}</b>${esc(L.error(e))}</div>`;
  }
}

async function refresh() {
  const btn = $('#refreshBtn');
  btn.classList.add('spin');
  try {
    const s = await api.refresh();
    toast(L.t('ev.scanned'), L.t(s.devices.length > 1 ? 'ev.scannedMany' : 'ev.scannedOne', { n: s.devices.length, time: time(s.generatedAt) }), 'usb');
  } catch (e) { toast(L.t('dev.error'), L.error(e)); }
  finally { btn.classList.remove('spin'); }
}

// Voyant « En direct » : quelques pulsations à chaque analyse, immobile le reste du temps
function beat() {
  const el = $('#live');
  el.classList.remove('beat');
  void el.offsetWidth; // relance l'animation
  el.classList.add('beat');
}

api.onSnapshot(({ snapshot, events }) => {
  beat();
  state.snap = snapshot;
  if (events.length) {
    state.history = events.concat(state.history).slice(0, HISTORY_MAX);
    events.forEach(e => { if (e.type === 'added') state.fresh.add(e.id); });
    if (!document.hidden) {
      // Appareils silencieux : ni notification ni bulle ; un conseil s'ajoute au branchement
      const docks = events.filter(x => x.category === 'dock');
      const inDock = e => docks.some(k => k.id === e.dock && k.type === e.type);
      for (const e of events.filter(x => !isMuted(x.id) && !inDock(x)).slice(0, 4)) {
        const port = L.portLabel(e.port) || L.connLabel(e.connection);
        const tip = e.type === 'added' && adviceForDevice(e.id, snapshot);
        toast(nameOf(e), `${L.t('ev.' + e.type)}${port ? ' · ' + port : ''}${tip ? ' · ' + adviceText(tip, snapshot).title : ''}`, e.category, !!tip);
      }
    }
    setTimeout(() => state.fresh.clear(), 3500);
    renderHistory();
  }
  render();
});
document.addEventListener('visibilitychange', () => { if (!document.hidden && state.dirty) render(); syncNetPolling(); });

// ------------------------------------------------------------------ exports
const sorted = s => s.devices.slice().sort((a, b) => ORDER.indexOf(a.category) - ORDER.indexOf(b.category) || L.deviceName(a).localeCompare(L.deviceName(b), L.locale));
// Exports anonymes (réglage mémorisé) : nom du PC, numéros de série, adresses et noms Bluetooth retirés
let anonymous = false; try { anonymous = localStorage.getItem('primaports.anonymize') === '1'; } catch {}
const exportSnapshot = () => anonymous ? Privacy.anonymize(state.snap, d => `${L.category(d.category)} Bluetooth`) : state.snap;
function syncAnonymize() { document.querySelector('[data-anonymize]').setAttribute('aria-checked', String(anonymous)); }
async function download(name, text) {
  const ext = name.split('.').pop();
  const saved = await api.saveFile(name, text, [{ name: L.t('export.filter.' + ext), extensions: [ext] }]);
  if (saved) toast(L.t('ev.exported'), saved.split('\\').pop(), 'storage');
}
function report(s) {
  const p = s.power || {}, t = L.t, num = L.num;
  const lines = [t('export.report', { name: s.computer.name }), `${s.computer.maker} ${s.computer.model}`,
    t('export.generated', { date: new Date(s.generatedAt).toLocaleString(L.locale) }), '', t('export.ports')];
  const byId = new Map(s.devices.map(d => [d.id, d]));
  for (const port of s.ports) {
    const d = byId.get(port.deviceId);
    const occupant = d ? L.deviceName(d) : port.link ? port.link.name || t(port.link.hub ? 'ports.hub' : 'ports.unknown') : t('export.free');
    lines.push(`  • ${L.portLabel(port)} (${port.display ? t('ports.dpAlt') : L.portStandard(port)}) : ${occupant}${port.watts ? ` — ${num(port.watts)} W` : ''}`);
  }
  lines.push('', t('export.devices'));
  for (const d of sorted(s)) {
    const extra = [portName(d, s.ports), d.speedMbps && L.rate(d.speedMbps), d.watts != null && `${num(d.watts)} W`, d.battery != null && `${d.battery} %`].filter(Boolean);
    lines.push(`  • ${L.deviceName(d)} — ${extra.join(' — ')}`);
  }
  lines.push('', t('export.power'), `  • ${p.onAC ? t('power.onAC') : t('power.onBattery')}, ${t('export.batteryAt', { p: p.batteryPercent ?? '?' })}`);
  if (p.chargeW) lines.push(`  • ${t('export.recharge', { w: num(p.chargeW) })}`);
  if (p.drawW) lines.push(`  • ${t('export.draw', { w: num(p.drawW) })}`);
  lines.push(`  • ${t('export.usb', { w: num(p.usbW || 0) })}`);
  return lines.join('\r\n');
}
function exportAs(kind) {
  const s = exportSnapshot(), stamp = new Date(s.generatedAt).toISOString().slice(0, 16).replace(/[T:]/g, '-');
  const base = `primaports-${s.computer.name}-${stamp}`.replace(/[\\/:*?"<>|\s]+/g, '-');
  if (kind === 'json') return download(base + '.json', JSON.stringify(s, null, 2));
  if (kind === 'txt') return download(base + '.txt', report(s));
  if (kind === 'copy') return navigator.clipboard.writeText(report(s)).then(() => toast(L.t('ev.copied'), L.t('ev.clipboard')));
  // Une cellule qui commence par = + - @ serait exécutée comme formule par Excel : on la neutralise
  const q = v => `"${String(v ?? '').replace(/^[=+\-@\t\r]/, "'$&").replace(/"/g, '""')}"`;
  const csv = [L.t('export.cols').map(q).join(';'),
    ...sorted(s).map(d => [L.deviceName(d), L.category(d.category), d.vendor, portName(d, s.ports), d.speedMbps ? L.rate(d.speedMbps) : '',
      d.watts != null ? L.num(d.watts) : '', d.battery ?? '', d.id].map(q).join(';'))].join('\r\n');
  download(base + '.csv', '﻿' + csv);
}

// ------------------------------------------------------------------ interactions
function closeMenu() { $('#moreMenu').hidden = true; $('#moreBtn').setAttribute('aria-expanded', 'false'); }
function openDevice(id) {
  const el = document.getElementById('dev-' + id);
  if (!el) return;
  state.open.add(id); el.setAttribute('aria-expanded', 'true');
  el.scrollIntoView({ behavior: 'smooth', block: 'center' });
}
function syncLoginItem() {
  for (const el of document.querySelectorAll('[data-login-item]')) el.setAttribute('aria-checked', String(!!state.openAtLogin));
}

// Redessine une seule fiche d'appareil (garde les autres ouvertes / fermées telles quelles)
function rerow(id) {
  const el = document.getElementById('dev-' + id), d = state.snap?.devices.find(x => x.id === id);
  if (el && d) el.outerHTML = row(d);
  return document.getElementById('dev-' + id);
}
function startRename(id) {
  state.renaming = id;
  const el = rerow(id);
  const input = el?.querySelector('.rename-form input');
  if (input) { input.focus(); input.select(); }
}
function endRename(id) {
  state.renaming = null;
  if (state.devicesDirty) { state.devicesDirty = false; renderDevices(state.snap); } else rerow(id);
  document.querySelector(`#dev-${CSS.escape(id)} [data-rename]`)?.focus();
}
async function saveName(id, name) {
  try { state.prefs = await api.setName(id, name); }
  catch (e) { toast(L.t('dev.error'), L.error(e)); return; }
  // Le moteur renvoie aussitôt l'instantané avec le nouveau nom (journal compris)
  const d = state.snap.devices.find(x => x.id === id);
  if (d) { if (name.trim()) d.alias = name.trim(); else delete d.alias; }
  endRename(id);
  renderHistory();
}
async function eject(id) {
  const d = state.snap.devices.find(x => x.id === id);
  if (!d || state.ejecting.has(id)) return;
  const name = L.deviceName(d);
  state.ejecting.add(id); rerow(id);
  try {
    const r = await api.eject(id);
    if (r.ok) toast(L.t('ej.ok'), L.t('ej.okBody', { name }), 'storage');
    else {
      // Windows dit qui bloque : un programme (son nom), un service, un fichier ouvert…
      const app = r.veto === 3 && r.vetoName ? r.vetoName.split(/[\\/]/).pop().replace(/\.exe$/i, '') : '';
      const why = r.code === 13 ? L.t('ej.gone') : app ? L.t('ej.busyApp', { app }) : r.veto > 0 ? L.t('ej.busyAny') : L.t('ej.failed');
      toast(L.t('ej.busy'), why, 'storage', true);
    }
  } catch (e) { toast(L.t('ej.busy'), L.error(e), 'storage', true); }
  finally { state.ejecting.delete(id); rerow(id); }
}

document.addEventListener('click', e => {
  const go = e.target.closest('[data-goto]');
  if (go) {
    const id = go.dataset.goto === 'bt' ? state.snap.devices.find(d => d.portType === 'bluetooth')?.id : go.dataset.goto;
    if (id) openDevice(id);
    return;
  }
  const dev = e.target.closest('.dev');
  if (dev && e.target.closest('.actions')) {
    const id = dev.dataset.id;
    if (e.target.closest('[data-rename]')) startRename(id);
    else if (e.target.closest('[data-cancel-rename]')) endRename(id);
    else if (e.target.closest('[data-reset-name]')) saveName(id, '');
    else if (e.target.closest('[data-mute]')) api.setMuted(id, !isMuted(id)).then(p => { state.prefs = p; rerow(id); document.querySelector(`#dev-${CSS.escape(id)} [data-mute]`)?.focus(); });
    else if (e.target.closest('[data-eject]')) eject(id);
    else if (e.target.closest('[data-measure]')) startMeasure(id);
    return;
  }
  const dismiss = e.target.closest('[data-dismiss]');
  if (dismiss) { api.dismissAdvice(dismiss.dataset.dismiss).then(p => { state.prefs = p; render(); }); return; }
  const view = e.target.closest('[data-view]');
  if (view) { setPortsView(view.dataset.view); return; }
  if (e.target.closest('#mapEditBtn') || e.target.closest('[data-start-map]')) { mapEdit = !mapEdit; renderPorts(state.snap); return; }
  if (e.target.closest('[data-settings]')) { openPanel('general'); return; }
  const dm = e.target.closest('.dev-main');
  if (dm) {
    const r = dm.parentElement, id = r.dataset.id;
    state.open.has(id) ? state.open.delete(id) : state.open.add(id);
    r.setAttribute('aria-expanded', state.open.has(id));
    return;
  }
  if (e.target.closest('[data-edit-charger]')) { editCharger(); return; }
  if (e.target.closest('[data-cancel-charger]')) { state.editingCharger = false; renderPower(state.snap.power); return; }
  if (e.target.closest('[data-customize]')) { openPanel(); return; }
  if (e.target.closest('[data-anonymize]')) {
    anonymous = !anonymous;
    try { localStorage.setItem('primaports.anonymize', anonymous ? '1' : '0'); } catch {}
    syncAnonymize();
    return;
  }
  if (e.target.closest('[data-login-item]')) {
    api.setOpenAtLogin(!state.openAtLogin).then(on => { state.openAtLogin = on; syncLoginItem(); });
    return;
  }
  if (e.target.closest('#langBtn')) {
    // Bascule FR ⇄ EN ; le choix est mémorisé (sinon la langue suit celle de Windows)
    api.setLang(L.lang === 'fr' ? 'en' : 'fr').then(r => { state.langPref = r.pref; L = I18N.create(r.lang); applyLang(); });
    return;
  }
  const ex = e.target.closest('[data-export]');
  if (ex) { exportAs(ex.dataset.export); closeMenu(); return; }
  if (e.target.closest('#moreBtn')) {
    const pop = $('#moreMenu'); pop.hidden = !pop.hidden; $('#moreBtn').setAttribute('aria-expanded', !pop.hidden); return;
  }
  if (!e.target.closest('.menu')) closeMenu();
});
document.addEventListener('submit', e => {
  if (e.target.matches('.rename-form')) {
    e.preventDefault();
    saveName(e.target.dataset.id, e.target.querySelector('input').value);
    return;
  }
  if (e.target.id !== 'chargerForm') return;
  e.preventDefault();
  const input = e.target.querySelector('input');
  saveCharger(Number(input.value)).catch(() => { input.setCustomValidity(L.t('power.range')); input.reportValidity(); input.setCustomValidity(''); });
});
$('#q').addEventListener('input', e => { state.q = e.target.value.trim().toLowerCase(); if (state.snap) renderDevices(state.snap); });
$('#refreshBtn').addEventListener('click', refresh);
$('#clearHistory').addEventListener('click', () => api.clearHistory().then(h => { state.history = h; renderHistory(); }));
// ------------------------------------------------------------------ fenêtre (barre de titre dessinée par l'interface)
const NO_DRAG = 'button, input, label, a, select, textarea, .menu-pop';
$('.bar').addEventListener('mousedown', e => {
  if (e.button === 0 && e.detail === 1 && !e.target.closest(NO_DRAG)) api.windowAction?.('drag');
});
$('.bar').addEventListener('dblclick', e => { if (!e.target.closest(NO_DRAG)) api.windowAction?.('maximize'); });
document.addEventListener('click', e => {
  const w = e.target.closest('[data-win]');
  if (w) api.windowAction?.(w.dataset.win);
});
// Pas de menu « Imprimer / Inspecter » du moteur web, sauf dans les champs de texte (copier / coller)
document.addEventListener('contextmenu', e => { if (!e.target.closest('input, textarea')) e.preventDefault(); });
// Raccourcis du navigateur sans objet dans une application (imprimer, recharger, rechercher dans la page…)
const BROWSER_KEYS = new Set(['p', 'r', 'f', 'g', 'j', 'u', 's', 'o', 'n', 't', 'w', 'h']);

document.addEventListener('keydown', e => {
  const ctrl = e.ctrlKey || e.metaKey;
  if (ctrl && (e.key === '+' || e.key === '=')) { e.preventDefault(); api.setZoom?.('in'); return; }
  if (ctrl && e.key === '-') { e.preventDefault(); api.setZoom?.('out'); return; }
  if (ctrl && e.key === '0') { e.preventDefault(); api.setZoom?.('reset'); return; }
  if ((ctrl && BROWSER_KEYS.has(e.key.toLowerCase())) || (ctrl && e.shiftKey && e.key.toLowerCase() === 'i') || ['F3', 'F7', 'F12'].includes(e.key)) { e.preventDefault(); return; }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); $('#q').focus(); $('#q').select(); }
  if (e.key === 'F5') { e.preventDefault(); refresh(); }
  if ((e.ctrlKey || e.metaKey) && e.key === ',') { e.preventDefault(); openPanel('general'); }
  if (e.key === 'Escape') {
    closeMenu();
    if (document.activeElement === $('#q')) { $('#q').value = ''; state.q = ''; renderDevices(state.snap); }
    const form = document.activeElement?.closest?.('.rename-form');
    if (form) endRename(form.dataset.id);
  }
});

// ------------------------------------------------------------------ apparence (thème, couleurs, packs)
// Réglages mémorisés dans ce PC ; l'ancien réglage clair / sombre (v1.1) est repris
const STYLE_KEY = 'primaports.style';
let style = Style.normalize(null);
try {
  const saved = JSON.parse(localStorage.getItem(STYLE_KEY) || 'null');
  const legacy = localStorage.getItem('primaports.theme');
  style = Style.normalize(saved || (legacy ? { mode: legacy } : null));
} catch {}
const darkMQ = matchMedia('(prefers-color-scheme: dark)');
const isDark = (mode = style.mode) => mode === 'auto' ? darkMQ.matches : mode === 'dark';
const DEFAULT_ICON = 'classic|#16a35a';
let lastIcon = DEFAULT_ICON;

function saveStyle() { try { localStorage.setItem(STYLE_KEY, JSON.stringify(style)); } catch {} }

function applyStyle() {
  const root = document.documentElement, dark = isDark();
  const vars = Style.vars(style, dark);
  for (const [k, v] of Object.entries(vars)) root.style.setProperty(k, v);
  root.style.colorScheme = dark ? 'dark' : 'light';
  root.dataset.theme = dark ? 'dark' : 'light';
  root.dataset.icons = style.icons;
  root.dataset.density = style.density;
  $('#brandMark').innerHTML = Style.logo(style.logo, { ink: 'var(--ink)', bg: 'var(--bg)', accent: 'var(--led)' }).replace('<svg ', '<svg class="mark" ');
  const btn = $('#themeBtn');
  btn.innerHTML = icon(dark ? 'sun' : 'moon');
  btn.title = L.t(dark ? 'bar.themeLight' : 'bar.themeDark');
  btn.setAttribute('aria-label', btn.title);
  // Barre de titre Windows accordée au fond choisi
  api.setTheme({ dark, bg: vars['--bg'], ink: vars['--ink'] });
  updateAppIcon();
}
const applyTheme = applyStyle;   // appelé par applyLang()

function setStyle(patch) {
  const before = style.icons;
  style = Style.normalize({ ...style, ...patch });
  saveStyle();
  applyStyle();
  if (style.icons !== before) { render(); renderHistory(); }
  syncPanel();
}

// Icône de la zone de notification et de la barre des tâches : le logo choisi, dessiné en PNG.
// Couleurs fixes (fond sombre, prise claire) pour rester visible quelle que soit la couleur de la barre des tâches.
function updateAppIcon() {
  const accent = style.accent === 'custom' ? Style.readable(style.custom, '#ffffff') : Style.ACCENTS[style.accent][0];
  const key = `${style.logo}|${accent}`;
  if (key === lastIcon) return;
  lastIcon = key;
  const svg = Style.logo(style.logo, { ink: '#16181d', bg: '#f5f5f2', accent }, true);
  const png = size => new Promise((resolve, reject) => {
    const img = new Image();
    img.onload = () => {
      const c = document.createElement('canvas');
      c.width = c.height = size;
      c.getContext('2d').drawImage(img, 0, 0, size, size);
      resolve(c.toDataURL('image/png'));
    };
    img.onerror = reject;
    img.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg);
  });
  // Logo d'origine : on remet les icônes fournies avec l'application (dessinées pour les petites tailles)
  if (key === DEFAULT_ICON) { api.setAppIcon(null).catch(() => {}); return; }
  Promise.all([png(16), png(32), png(256)])
    .then(([s16, s32, s256]) => { if (lastIcon === key) return api.setAppIcon({ s16, s32, s256 }); })
    .catch(() => {});
}

darkMQ.addEventListener('change', () => { if (style.mode === 'auto') { applyStyle(); syncPanel(); } });
$('#themeBtn').addEventListener('click', () => setStyle({ mode: isDark() ? 'light' : 'dark' }));

// ------------------------------------------------------------------ panneau « Personnaliser »
const panel = $('#stylePanel');
const SAMPLE = ['storage', 'display', 'mouse', 'audio'];
const choice = (group, value, inner, cls = 'opt') =>
  `<button type="button" class="${cls}" role="radio" data-set="${group}" data-value="${value}" aria-checked="false">${inner}</button>`;
const label = (group, id) => `<b>${esc(L.t(`style.${group}.${id}`))}</b>`;
const desc = (group, id) => `<small>${esc(L.t(`style.${group}.${id}.d`))}</small>`;
const mini = () => '<span class="mini" aria-hidden="true"><i></i><i></i></span>';
const segment = group => `<div class="seg" role="radiogroup" aria-label="${esc(L.t('style.' + group))}">${
  Style.OPTIONS[group].map(v => choice(group, v, esc(L.t(`style.${group}.${v}`)), '')).join('')}</div>`;

let panelTab = 'appearance';   // onglet du panneau : apparence ou paramètres
const SHORTCUTS = ['CommandOrControl+Alt+P', 'CommandOrControl+Shift+P', 'Alt+Shift+P'];
const keysLabel = accel => accel.replace('CommandOrControl', 'Ctrl').split('+').join(' + ');

function renderPanel() {
  const t = L.t;
  // Garde le focus clavier sur le même réglage après avoir redessiné le panneau
  const a = document.activeElement, keep = a && panel.contains(a)
    ? ['tab', 'pref', 'shortcut', 'shortcutToggle', 'loginItem', 'restoreAdvice'].find(k => k in a.dataset) : null;
  const keepSel = keep ? `[data-${keep.replace(/[A-Z]/g, c => '-' + c.toLowerCase())}${a.dataset[keep] ? `="${CSS.escape(a.dataset[keep])}"` : ''}]` : null;
  const tabs = ['appearance', 'general'].map(id =>
    `<button type="button" role="tab" class="sp-tab" id="tab-${id}" data-tab="${id}" aria-selected="${panelTab === id}">${esc(t('tab.' + id))}</button>`).join('');
  panel.setAttribute('aria-labelledby', 'tab-' + panelTab);
  panel.innerHTML = `
    <div class="sp-head">
      <div class="sp-tabs" role="tablist">${tabs}</div>
      <button class="icon-btn" type="button" data-close-panel aria-label="${esc(t('style.close'))}" title="${esc(t('style.close'))}">
        <svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6 6 18"/></svg></button>
    </div>
    <div class="sp-body" role="tabpanel" aria-labelledby="tab-${panelTab}">${panelTab === 'appearance' ? appearanceBody() : settingsBody()}</div>
    <div class="sp-foot">
      ${panelTab === 'appearance' ? `<button class="link" type="button" data-reset-style>${esc(t('style.reset'))}</button>` : '<span></span>'}
      <button class="link accent" type="button" data-close-panel>${esc(t('style.done'))}</button>
    </div>`;
  if (panelTab === 'appearance') {
    panel.querySelector('input[type="color"]').addEventListener('input', e => setStyle({ accent: 'custom', custom: e.target.value }));
    syncPanel();
  }
  if (keepSel) panel.querySelector(keepSel)?.focus();
}

function appearanceBody() {
  const t = L.t;
  return `
      <p class="muted sp-preset" id="spPreset"></p>
      <section class="sp-section"><h3>${esc(t('style.presets'))}</h3>
        <div class="sp-grid" role="radiogroup" aria-label="${esc(t('style.presets'))}">${Object.keys(Style.PRESETS).map(id =>
          `<button type="button" class="opt" role="radio" data-preset="${id}" aria-checked="false">${mini()}${label('preset', id)}${desc('preset', id)}</button>`).join('')}</div>
      </section>
      <section class="sp-section"><h3>${esc(t('style.mode'))}</h3>${segment('mode')}</section>
      <section class="sp-section"><h3>${esc(t('style.accent'))}</h3>
        <div class="sp-row" role="radiogroup" aria-label="${esc(t('style.accent'))}">${Object.keys(Style.ACCENTS).map(id =>
          choice('accent', id, '', 'swatch').replace('<button ', `<button title="${esc(t('style.accent.' + id))}" aria-label="${esc(t('style.accent.' + id))}" `)).join('')}
          <label class="swatch custom" role="radio" data-set="accent" data-value="custom" aria-checked="false" title="${esc(t('style.accent.custom'))}">
            <input type="color" aria-label="${esc(t('style.accent.custom'))}"></label>
        </div>
      </section>
      <section class="sp-section"><h3>${esc(t('style.ambiance'))}</h3>
        <div class="sp-grid" role="radiogroup" aria-label="${esc(t('style.ambiance'))}">${Style.OPTIONS.ambiance.map(id =>
          choice('ambiance', id, mini() + label('ambiance', id) + desc('ambiance', id))).join('')}</div>
      </section>
      <section class="sp-section"><h3>${esc(t('style.icons'))}</h3>
        <div class="sp-grid" role="radiogroup" aria-label="${esc(t('style.icons'))}">${Style.OPTIONS.icons.map(id =>
          choice('icons', id, `<span class="icons-prev">${SAMPLE.map(c => catTile(c, id)).join('')}</span>${label('icons', id)}${desc('icons', id)}`)
            .replace('class="opt"', `class="opt" data-pack="${id}"`)).join('')}</div>
      </section>
      <section class="sp-section"><h3>${esc(t('style.logo'))}</h3>
        <div class="sp-grid" role="radiogroup" aria-label="${esc(t('style.logo'))}">${Style.OPTIONS.logo.map(id =>
          choice('logo', id, `<span class="logo-prev">${Style.logo(id, { ink: 'var(--ink)', bg: 'var(--card)', accent: 'var(--led)' })}${
            Style.logo(id, { ink: 'var(--ink)', bg: 'var(--card)', accent: 'var(--led)' }).replace('<svg ', '<svg class="sm" ')}</span>${label('logo', id)}`)).join('')}</div>
        <p class="muted">${esc(t('style.logo.hint'))}</p>
      </section>
      <section class="sp-section"><h3>${esc(t('style.shape'))}</h3>
        <div class="sp-cols">
          <div class="sp-field"><span>${esc(t('style.corners'))}</span>${segment('corners')}</div>
          <div class="sp-field"><span>${esc(t('style.density'))}</span>${segment('density')}</div>
          <div class="sp-field"><span>${esc(t('style.font'))}</span>${segment('font')}</div>
        </div>
      </section>`;
}

// Onglet « Paramètres » : notifications, conseils, raccourci, démarrage. Interrupteurs simples.
function settingsBody() {
  const t = L.t, p = state.prefs;
  const sw = (on, title, sub, attrs) => `<button type="button" class="sw-row" role="switch" aria-checked="${!!on}" ${attrs}>
    <span><b>${esc(title)}</b>${sub ? `<small>${esc(sub)}</small>` : ''}</span><i class="sw" aria-hidden="true"></i></button>`;
  const knownName = id => {
    const d = state.snap?.devices.find(x => x.id === id) || state.history.find(e => e.id === id);
    return p.names[id] || (d ? L.deviceName(d) : id);
  };
  const muted = p.muted.map(id => `<li><span>${esc(knownName(id))}</span>
    <button class="link" type="button" data-unmute="${esc(id)}">${esc(t('set.unmute'))}</button></li>`).join('');
  return `
      <section class="sp-section"><h3>${esc(t('set.notif'))}</h3>
        <div class="sw-list">
          ${sw(p.notify, t('set.notify'), t('set.notify.d'), 'data-pref="notify"')}
          ${sw(p.notifyPlug, t('set.notifyPlug'), '', `data-pref="notifyPlug" ${p.notify ? '' : 'disabled'}`)}
          ${sw(p.notifyAdvice, t('set.notifyAdvice'), '', `data-pref="notifyAdvice" ${p.notify && p.advice ? '' : 'disabled'}`)}
        </div>
        <h4>${esc(t('set.muted'))}</h4>
        ${muted ? `<ul class="sp-list">${muted}</ul>` : `<p class="muted">${esc(t('set.muted.none'))}</p>`}
      </section>
      <section class="sp-section"><h3>${esc(t('set.advice'))}</h3>
        <div class="sw-list">${sw(p.advice, t('set.advice.show'), t('set.advice.d'), 'data-pref="advice"')}</div>
        ${p.dismissed.length ? `<button class="link" type="button" data-restore-advice>${esc(t('set.advice.restore', { n: p.dismissed.length }))}</button>` : ''}
      </section>
      <section class="sp-section"><h3>${esc(t('set.shortcut'))}</h3>
        <div class="sw-list">${sw(p.shortcut, t('set.shortcut.on'), t('set.shortcut.d'), 'data-shortcut-toggle')}</div>
        ${p.shortcut ? `<div class="seg" role="radiogroup" aria-label="${esc(t('set.shortcut'))}">${SHORTCUTS.map(k =>
          `<button type="button" role="radio" data-shortcut="${k}" aria-checked="${p.shortcut === k}"><kbd>${esc(keysLabel(k))}</kbd></button>`).join('')}</div>` : ''}
        <p class="sp-error" id="shortcutError" role="alert" hidden></p>
      </section>
      <section class="sp-section"><h3>${esc(t('set.startup'))}</h3>
        <div class="sw-list">${sw(state.openAtLogin, t('menu.login'), '', 'data-login-item')}</div>
      </section>`;
}

// Met à jour les choix cochés et les aperçus sans reconstruire le panneau (le focus clavier reste en place)
function syncPanel() {
  if (!panel.open || panelTab !== 'appearance') return;
  for (const el of panel.querySelectorAll('[data-set]')) el.setAttribute('aria-checked', String(style[el.dataset.set] === el.dataset.value));
  for (const [id, c] of Object.entries(Style.ACCENTS)) panel.querySelector(`[data-set="accent"][data-value="${id}"]`).style.setProperty('--c', c[isDark() ? 1 : 0]);
  const custom = panel.querySelector('.swatch.custom');
  custom.style.setProperty('--c', style.custom);
  custom.querySelector('input').value = style.custom;
  const current = Style.presetOf(style);
  for (const el of panel.querySelectorAll('[data-preset]')) {
    const p = Style.PRESETS[el.dataset.preset];
    el.setAttribute('aria-checked', String(current === el.dataset.preset));
    preview(el.querySelector('.mini'), Style.vars(p, isDark(p.mode)));
  }
  for (const el of panel.querySelectorAll('[data-set="ambiance"]')) preview(el.querySelector('.mini'), Style.vars({ ...style, ambiance: el.dataset.value }, isDark()));
  for (const el of panel.querySelectorAll('[data-set="font"]')) el.style.fontFamily = Style.vars({ ...style, font: el.dataset.value }, false)['--font'];
  $('#spPreset').textContent = current ? `${L.t('style.preset.' + current)} · ${L.t('style.preset.' + current + '.d')}` : L.t('style.customized');
}
function preview(el, v) {
  el.style.setProperty('--p-bg', v['--bg']);
  el.style.setProperty('--p-card', v['--card']);
  el.style.setProperty('--p-line', v['--line-2']);
  el.style.setProperty('--p-accent', v['--led']);
}

function openPanel(tab = 'appearance') {
  closeMenu();
  panelTab = tab;
  renderPanel();
  if (!panel.open) panel.showModal();
  syncPanel();
  panel.querySelector(`[data-tab="${tab}"]`)?.focus();
}
// Réglage modifié : le moteur renvoie toutes les préférences ; la fenêtre suit (conseils affichés…)
function updatePrefs(promise) {
  return promise.then(p => { state.prefs = p; renderPanel(); render(); });
}
function setShortcut(accel) {
  updatePrefs(api.setPref('shortcut', accel)).catch(e => {
    state.prefs.shortcut = null;
    renderPanel();
    const err = $('#shortcutError');
    err.textContent = L.error(e); err.hidden = false;
  });
}

panel.addEventListener('click', e => {
  if (e.target === panel || e.target.closest('[data-close-panel]')) { panel.close(); return; }   // clic hors du panneau
  const tab = e.target.closest('[data-tab]');
  if (tab) { openPanel(tab.dataset.tab); return; }
  const pref = e.target.closest('[data-pref]');
  if (pref) { updatePrefs(api.setPref(pref.dataset.pref, !state.prefs[pref.dataset.pref])); return; }
  const unmute = e.target.closest('[data-unmute]');
  if (unmute) { updatePrefs(api.setMuted(unmute.dataset.unmute, false)); return; }
  if (e.target.closest('[data-restore-advice]')) { updatePrefs(api.restoreAdvice()); return; }
  if (e.target.closest('[data-shortcut-toggle]')) { setShortcut(state.prefs.shortcut ? null : SHORTCUTS[0]); return; }
  const sc = e.target.closest('[data-shortcut]');
  if (sc) { setShortcut(sc.dataset.shortcut); return; }
  if (e.target.closest('[data-reset-style]')) { setStyle({ ...Style.DEFAULT }); return; }
  const preset = e.target.closest('[data-preset]');
  if (preset) { setStyle(Style.PRESETS[preset.dataset.preset]); return; }
  const opt = e.target.closest('[data-set]');
  if (opt && !(opt.dataset.value === 'custom' && e.target.matches('input'))) setStyle({ [opt.dataset.set]: opt.dataset.value });
});

// Flèches gauche / droite entre les deux onglets du panneau
panel.addEventListener('keydown', e => {
  if (!e.target.matches('[data-tab]') || !['ArrowLeft', 'ArrowRight'].includes(e.key)) return;
  e.preventDefault();
  openPanel(panelTab === 'appearance' ? 'general' : 'appearance');
});

// ------------------------------------------------------------------ schéma du PC (prises placées sur leur côté)
// Placement mémorisé dans ce PC : liste ordonnée des prises de chaque côté. Les prises non USB (HDMI, jack,
// Ethernet, secteur) sont repérées par leur type et restent affichées, libres, une fois débranchées.
const SIDES = ['back', 'left', 'right', 'front'];
let portsView = 'list', mapEdit = false, dragKey = null;
let mapLayout = { back: [], left: [], right: [], front: [] };
try {
  portsView = localStorage.getItem('primaports.portsView') === 'map' ? 'map' : 'list';
  const saved = JSON.parse(localStorage.getItem('primaports.map') || 'null');
  if (saved && typeof saved === 'object') {
    for (const side of SIDES) if (Array.isArray(saved[side])) mapLayout[side] = saved[side].filter(k => typeof k === 'string').slice(0, 64);
  }
} catch {}
function sideOf(key) { return SIDES.find(side => mapLayout[side].includes(key)) || null; }

function setPortsView(view) {
  portsView = view === 'map' ? 'map' : 'list';
  if (portsView === 'list') mapEdit = false;
  try { localStorage.setItem('primaports.portsView', portsView); } catch {}
  if (state.snap) renderPorts(state.snap);
}

function shortLabel(type, p = {}) {
  switch (type) {
    case 'usb-c': return p.n ? `C·${p.n}` : 'USB‑C';
    case 'usb-a': return (p.usb3 ? 'A3' : 'A2') + (p.n ? `·${p.n}` : '');
    case 'hdmi': return 'HDMI';
    case 'dp': case 'dp-usb4': return 'DP';
    case 'dvi': return 'DVI';
    case 'vga': return 'VGA';
    case 'jack': return L.t('map.short.jack');
    case 'ethernet': case 'ethernet-usb': return L.t('map.short.ethernet');
    case 'power': return L.t('map.short.power');
    case 'thunderbolt': return 'TB';
    default: return L.t('map.short.video');
  }
}

// Toutes les prises connues : USB (libres ou non), liaisons non USB actives, et celles déjà placées
function mapSlots(s) {
  const byId = new Map(s.devices.map(d => [d.id, d]));
  const slots = new Map();
  for (const p of s.ports) {
    const device = byId.get(p.deviceId) || null;
    const who = device ? L.deviceName(device) : p.link ? p.link.name || L.t(p.link.hub ? 'ports.hub' : 'ports.unknown') : L.t('map.free');
    slots.set(p.id, { key: p.id, type: p.type, short: shortLabel(p.type, p), label: L.portLabel(p), who, device, used: !!(device || p.link), warn: portWarns(p.id, s) });
  }
  for (const d of s.devices) {
    if (!d.portType || d.portRef || d.dock || ['bluetooth', 'usb-display', 'wifi', 'cellular'].includes(d.portType)) continue;
    const key = 'type:' + d.portType;
    if (!slots.has(key)) slots.set(key, { key, type: d.portType, short: shortLabel(d.portType), label: L.portLabel({ type: d.portType }), who: L.deviceName(d), device: d, used: true });
  }
  for (const key of SIDES.flatMap(side => mapLayout[side])) {
    if (!key.startsWith('type:') || slots.has(key)) continue;
    const type = key.slice(5);
    slots.set(key, { key, type, short: shortLabel(type), label: L.portLabel({ type }), who: L.t('map.free'), device: null, used: false });
  }
  return slots;
}

function renderMap(s) {
  if (dragKey) return;   // ne pas reconstruire pendant un glisser-déposer
  const slots = mapSlots(s), placed = new Set();
  const chip = x => {
    const what = `${x.label} · ${x.who}`;
    return `<button type="button" class="pchip ${x.used ? 'on' : ''} ${x.warn ? 'warn' : ''}" data-key="${esc(x.key)}"
      ${mapEdit ? 'draggable="true"' : x.device ? `data-goto="${esc(x.device.id)}"` : ''} title="${esc(what)}" aria-label="${esc(what)}">
      ${glyph(x.type)}<span>${esc(x.short)}</span></button>`;
  };
  const side = name => {
    const keys = mapLayout[name].filter(k => slots.has(k));
    keys.forEach(k => placed.add(k));
    return `<div class="side ${name}" data-side="${name}">${mapEdit ? `<span class="side-label">${esc(L.t('map.' + name))}</span>` : ''}${keys.map(k => chip(slots.get(k))).join('')}</div>`;
  };
  const html = Object.fromEntries(SIDES.map(n => [n, side(n)]));
  const unplaced = [...slots.values()].filter(x => !placed.has(x.key));
  const empty = !placed.size;
  const el = $('#pcmap');
  el.className = 'pcmap' + (mapEdit ? ' editing' : '');
  el.innerHTML = `
    <div class="pc">
      ${html.back}${html.left}
      <div class="pc-body">${empty && !mapEdit
        ? `<p>${esc(L.t('map.empty'))}</p><button class="link accent" type="button" data-start-map>${esc(L.t('map.start'))}</button>`
        : '<i class="kb"></i><i class="pad"></i>'}</div>
      ${html.right}${html.front}
    </div>
    ${mapEdit || (!empty && unplaced.length) ? `<div class="side tray" data-side="tray"><span class="side-label">${esc(L.t('map.unplaced'))}</span>${unplaced.map(chip).join('')}</div>` : ''}
    ${mapEdit ? `<p class="map-hint">${esc(L.t('map.hint'))}</p>` : ''}`;
}

function moveSlot(key, side, before) {
  for (const n of SIDES) mapLayout[n] = mapLayout[n].filter(k => k !== key);
  if (side !== 'tray') {
    const list = mapLayout[side], i = before ? list.indexOf(before) : -1;
    if (i >= 0) list.splice(i, 0, key); else list.push(key);
  }
  try { localStorage.setItem('primaports.map', JSON.stringify(mapLayout)); } catch {}
  renderPorts(state.snap);
  $('#pcmap').querySelector(`[data-key="${CSS.escape(key)}"]`)?.focus();
}

{
  const el = $('#pcmap');
  const clear = () => el.querySelectorAll('.over, .dragging').forEach(x => x.classList.remove('over', 'dragging'));
  el.addEventListener('dragstart', e => {
    const c = e.target.closest('.pchip');
    if (!c || !mapEdit) return;
    dragKey = c.dataset.key;
    e.dataTransfer.setData('text/plain', dragKey);
    e.dataTransfer.effectAllowed = 'move';
    c.classList.add('dragging');
  });
  el.addEventListener('dragend', () => { dragKey = null; clear(); });
  el.addEventListener('dragover', e => {
    const zone = e.target.closest('[data-side]');
    if (!zone || !dragKey) return;
    e.preventDefault();
    el.querySelectorAll('.over').forEach(x => { if (x !== zone) x.classList.remove('over'); });
    zone.classList.add('over');
  });
  el.addEventListener('drop', e => {
    const zone = e.target.closest('[data-side]');
    if (!zone || !dragKey) return;
    e.preventDefault();
    const key = dragKey, before = e.target.closest('.pchip')?.dataset.key;
    dragKey = null;
    moveSlot(key, zone.dataset.side, before !== key ? before : null);
  });
  // Clavier : flèches = côté du PC, Suppr = retirer
  el.addEventListener('keydown', e => {
    const c = e.target.closest('.pchip');
    const side = { ArrowLeft: 'left', ArrowUp: 'back', ArrowRight: 'right', ArrowDown: 'front', Delete: 'tray', Backspace: 'tray' }[e.key];
    if (!c || !mapEdit || !side) return;
    e.preventDefault();
    moveSlot(c.dataset.key, side, null);
  });
}

syncAnonymize();
applyLang();
load();

document.addEventListener('change', e => {
  const sel = e.target.closest('select[data-output]');
  if (sel) setOutput(sel.dataset.output, sel.value || null);
});
