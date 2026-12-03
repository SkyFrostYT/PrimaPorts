// PrimaPorts — application de bureau (processus principal Electron).
'use strict';
const { app, BrowserWindow, ipcMain, Tray, Menu, Notification, dialog, nativeImage, shell, screen, globalShortcut } = require('electron');
const fs = require('fs');
const path = require('path');
const { fileURLToPath } = require('url');
const { Core } = require('./core');
const I18N = require('../ui/i18n.js');

const ROOT = path.join(__dirname, '..');
const START_HIDDEN = process.argv.includes('--hidden');
const BAR_HEIGHT = 60;
const THEMES = {
  light: { bg: '#f5f5f2', ink: '#16181d' },
  dark: { bg: '#0f1114', ink: '#ecebe7' },
};

// Version publiée : refuse les options de débogage à distance (inspection du code et de la page)
if (app.isPackaged && ['remote-debugging-port', 'remote-debugging-pipe', 'inspect', 'inspect-brk'].some(s => app.commandLine.hasSwitch(s))) {
  app.exit(1);
  return;
}
if (!app.requestSingleInstanceLock()) { app.quit(); return; }
app.setAppUserModelId('fr.primatoria.primaports');
Menu.setApplicationMenu(null);

let win, tray, core, quitting = false, toldAboutTray = false, lastBlur = 0;
let colors = THEMES.light;     // fond et texte de la barre de titre (suivent l'apparence choisie)
let appIcon = null;            // logo choisi dans « Personnaliser » (null : icônes d'origine)
let L = I18N.create('fr');   // textes de la langue courante (menu de l'icône, notifications)
const applyLang = () => { L = I18N.create(I18N.resolve(core.settings.lang, app.getLocale())); };

// Sources du collecteur : dans app.asar une fois publiée (intégrité vérifiée par Electron).
// Seuls worker.ps1 et watcher.ps1 sont aussi copiés sur disque pour être lancés par PowerShell.
const collectorDir = path.join(ROOT, 'collector');
const scriptDir = () => app.isPackaged ? path.join(process.resourcesPath, 'collector') : collectorDir;
const UI_FILE = path.join(ROOT, 'ui', 'index.html');
const asset = name => path.join(__dirname, 'assets', name);
// Version portable : l'exécutable lancé est extrait dans un dossier temporaire qui disparaît à la fermeture.
// Le démarrage avec Windows doit viser le vrai fichier .exe.
const EXE = process.env.PORTABLE_EXECUTABLE_FILE || process.execPath;
const LOGIN_ITEM = { path: EXE, args: ['--hidden'] };

// ------------------------------------------------------------------ taille, position et zoom de la fenêtre
// Premier lancement : taille et zoom calculés d'après l'écran, puis hauteur ajustée au contenu.
// Ensuite : on rouvre comme l'utilisateur l'a laissée (taille, position, plein écran, zoom).
const windowFile = () => path.join(app.getPath('userData'), 'window.json');
let layout = null;          // réglages mémorisés, null tant que rien n'a été enregistré
let zoom = 1;
const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));
const barHeight = () => Math.round(BAR_HEIGHT * zoom) - 1;

function loadLayout() {
  try {
    const l = JSON.parse(fs.readFileSync(windowFile(), 'utf8'));
    // Ignore une position tombée hors des écrans actuels (écran externe débranché…)
    const visible = screen.getAllDisplays().some(({ workArea: a }) =>
      l.x < a.x + a.width - 80 && l.x + l.width > a.x + 80 && l.y >= a.y - 10 && l.y < a.y + a.height - 80);
    return visible ? l : { ...l, x: undefined, y: undefined };
  } catch { return null; }
}

function initialBounds() {
  const wa = screen.getPrimaryDisplay().workArea;
  // Petits écrans (portables à 125-150 %) : interface un peu plus dense pour tout voir sans défiler
  zoom = layout?.zoom ?? clamp(Math.round((wa.height / 900) * 20) / 20, 0.8, 1);
  if (layout) return { x: layout.x, y: layout.y, width: layout.width, height: layout.height };
  const width = Math.min(Math.round(1240 * zoom + 40), wa.width - 64);
  const height = Math.min(Math.round(wa.height * 0.92), 900);
  return { x: wa.x + Math.round((wa.width - width) / 2), y: wa.y + Math.round((wa.height - height) / 2), width, height };
}

let saveTimer;
function saveLayout() {
  if (!win || win.isDestroyed()) return;
  const b = win.getNormalBounds();
  layout = { ...b, maximized: win.isMaximized(), zoom, colors };
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => fs.writeFile(windowFile(), JSON.stringify(layout), () => {}), 400);
}

function setZoom(z) {
  zoom = clamp(Math.round(z * 20) / 20, 0.7, 1.5);
  win.webContents.setZoomFactor(zoom);
  win.setTitleBarOverlay({ color: colors.bg, symbolColor: colors.ink, height: barHeight() });
  saveLayout();
}

// Hauteur du contenu mesurée par l'interface (pixels CSS) : au premier lancement, la fenêtre s'y ajuste
function fitToContent(cssHeight) {
  if (layout || win.isMaximized()) return;
  const wa = screen.getDisplayMatching(win.getBounds()).workArea;
  const [w] = win.getContentSize();
  const h = clamp(Math.ceil(cssHeight * zoom), 480, wa.height - 24);
  win.setContentSize(w, h);
  const b = win.getBounds();
  win.setPosition(b.x, clamp(wa.y + Math.round((wa.height - b.height) / 2), wa.y, wa.y + wa.height - b.height));
  saveLayout();
}

// ------------------------------------------------------------------ fenêtre
function createWindow() {
  layout = loadLayout();
  // Couleurs de la dernière session : pas d'éclair blanc au démarrage en thème sombre
  if (isHex(layout?.colors?.bg) && isHex(layout?.colors?.ink)) colors = { bg: layout.colors.bg, ink: layout.colors.ink };
  appIcon = loadAppIcon();
  const bounds = initialBounds();
  win = new BrowserWindow({
    ...bounds, minWidth: 420, minHeight: 480,
    title: 'PrimaPorts',
    icon: appIcon?.large || asset('icon.png'),
    show: false,
    backgroundColor: colors.bg,
    titleBarStyle: 'hidden',
    titleBarOverlay: { color: colors.bg, symbolColor: colors.ink, height: barHeight() },
    webPreferences: { preload: path.join(__dirname, 'preload.js'), contextIsolation: true, sandbox: true, spellcheck: false, zoomFactor: zoom },
  });
  if (layout?.maximized) win.maximize();
  win.loadFile(UI_FILE);
  win.webContents.on('did-finish-load', () => win.webContents.setZoomFactor(zoom));
  win.once('ready-to-show', () => { if (!START_HIDDEN) win.show(); });
  for (const ev of ['resized', 'moved', 'maximize', 'unmaximize']) win.on(ev, saveLayout);

  // Ctrl + / Ctrl - / Ctrl 0 : zoom de l'interface, mémorisé
  win.webContents.on('before-input-event', (e, input) => {
    if (input.type !== 'keyDown' || !input.control) return;
    if (input.key === '+' || input.key === '=') { setZoom(zoom + 0.05); e.preventDefault(); }
    else if (input.key === '-') { setZoom(zoom - 0.05); e.preventDefault(); }
    else if (input.key === '0') { setZoom(1); e.preventDefault(); }
  });

  // Fermer = réduire dans la zone de notification ; « Quitter » est dans le menu de l'icône
  win.on('close', e => {
    saveLayout();
    if (quitting) return;
    e.preventDefault();
    win.hide();
    if (!toldAboutTray) {
      toldAboutTray = true;
      notify(L.t('notif.stillRunning'), L.t('notif.stillRunningBody'));
    }
  });
  win.on('blur', () => { lastBlur = Date.now(); });
}

// Liens externes éventuels : navigateur par défaut, en https uniquement (jamais file:, ms-…: ou autre
// protocole qui pourrait lancer un programme). Aucune page ne s'ouvre dans l'application, et la fenêtre
// ne quitte jamais l'interface (un fichier .html glissé dessus n'est pas chargé).
app.on('web-contents-created', (_e, contents) => {
  contents.setWindowOpenHandler(({ url }) => {
    try { if (new URL(url).protocol === 'https:') shell.openExternal(url); } catch { /* adresse invalide */ }
    return { action: 'deny' };
  });
  contents.on('will-navigate', e => e.preventDefault());
  contents.on('will-redirect', e => e.preventDefault());
  contents.on('will-attach-webview', e => e.preventDefault());
});

function showWindow() {
  if (!win) return;
  if (win.isMinimized()) win.restore();
  win.show();
  win.focus();
}
const toggleWindow = () => win.isVisible() && win.isFocused() ? win.hide() : showWindow();

// ------------------------------------------------------------------ raccourci global (désactivé par défaut)
let shortcut = null;
function applyShortcut(accel) {
  if (shortcut) { globalShortcut.unregister(shortcut); shortcut = null; }
  if (!accel) return true;
  // Déjà pris par un autre programme : register renvoie false (ou lève une erreur)
  let ok = false;
  try { ok = globalShortcut.register(accel, toggleWindow); } catch { ok = false; }
  if (ok) shortcut = accel;
  return ok;
}

// ------------------------------------------------------------------ zone de notification
function createTray() {
  tray = new Tray(appIcon?.tray || nativeImage.createFromPath(asset('tray.png')));
  tray.setToolTip('PrimaPorts');
  // Cliquer sur l'icône retire le focus à la fenêtre juste avant le clic : un « blur » très récent
  // signifie qu'elle était au premier plan, et le clic doit alors la cacher.
  tray.on('click', () => {
    const wasFocused = win.isFocused() || Date.now() - lastBlur < 400;
    win.isVisible() && wasFocused ? win.hide() : showWindow();
  });
  updateTrayMenu();
}

function updateTrayMenu() {
  if (!tray) return;
  const n = core?.snapshot?.devices.length;
  if (n != null) tray.setToolTip(L.t(n > 1 ? 'tray.tooltipMany' : 'tray.tooltip', { n }));
  tray.setContextMenu(Menu.buildFromTemplate([
    { label: L.t('tray.open'), click: showWindow },
    { label: L.t('tray.refresh'), click: () => core.refresh().catch(() => {}) },
    { type: 'separator' },
    { label: L.t('tray.login'), type: 'checkbox', checked: openAtLogin(), click: m => setOpenAtLogin(m.checked) },
    { type: 'separator' },
    { label: L.t('tray.quit'), click: () => { quitting = true; app.quit(); } },
  ]));
}

const openAtLogin = () => app.getLoginItemSettings(LOGIN_ITEM).openAtLogin;
function setOpenAtLogin(on) {
  app.setLoginItemSettings({ ...LOGIN_ITEM, openAtLogin: on });
  updateTrayMenu();
  return openAtLogin();
}

// Branchements à signaler, selon les réglages : appareils silencieux ignorés ; un appareil ralenti ou une prise
// trop sollicitée ajoute son conseil (ou le notifie seul si les branchements ne sont pas notifiés).
function notifyEvents({ snapshot, events }) {
  const p = core.settings;
  if (!p.notify) return;
  const advice = p.advice && p.notifyAdvice ? (snapshot.advice || []).filter(a => !p.dismissed.includes(a.key)) : [];
  for (const e of events.filter(x => !p.muted.includes(x.id)).slice(0, 3)) {
    const d = e.type === 'added' && snapshot.devices.find(x => x.id === e.id);
    const a = d && advice.find(x => x.deviceId === d.id || (x.kind === 'power' && x.portRef === d.portRef));
    const tip = a ? L.advice(a, snapshot) : null;
    if (p.notifyPlug) {
      const port = typeof e.port === 'string' ? e.port : L.portLabel(e.port) || L.connLabel(e.connection);
      notify(L.deviceName(e), `${L.t('ev.' + e.type)}${port ? ' · ' + port : ''}${tip ? '\n' + tip.title : ''}`);
    } else if (tip) notify(`${tip.title} · ${L.deviceName(e)}`, tip.text);
  }
}

function notify(title, body) {
  if (Notification.isSupported()) new Notification({ title, body, icon: appIcon?.large || asset('icon.png'), silent: true }).show();
}

// ------------------------------------------------------------------ moteur
function initCore() {
  core = new Core({ collectorDir, scriptDir: scriptDir(), dataDir: app.getPath('userData') });
  applyLang();
  core.on('snapshot', payload => {
    win?.webContents.send('snapshot', payload);
    updateTrayMenu();
    // Notification Windows quand la fenêtre n'est pas sous les yeux
    if (!win?.isVisible() || !win.isFocused()) notifyEvents(payload);
  });
  core.on('error', () => { /* le collecteur redémarre seul ; l'interface affiche l'erreur à la demande */ });
}

function startCore() {
  core.start();

  // Filet de sécurité : Bluetooth et réseau ne déclenchent pas toujours d'événement Windows
  const tick = () => {
    core.refresh().catch(() => {});
    setTimeout(tick, win?.isVisible() ? 20000 : 60000);
  };
  setTimeout(tick, 20000);
}

// ------------------------------------------------------------------ apparence choisie (logo, couleurs)
const isHex = v => typeof v === 'string' && /^#[0-9a-f]{6}$/i.test(v);
const iconFile = () => path.join(app.getPath('userData'), 'icon.json');
const isPng = v => typeof v === 'string' && v.startsWith('data:image/png;base64,') && v.length < 400000;
function buildAppIcon(p) {
  if (!p || !isPng(p.s16) || !isPng(p.s32) || !isPng(p.s256)) return null;
  const large = nativeImage.createFromDataURL(p.s256);
  if (large.isEmpty()) return null;
  const trayImg = nativeImage.createEmpty();
  trayImg.addRepresentation({ scaleFactor: 1, dataURL: p.s16 });
  trayImg.addRepresentation({ scaleFactor: 2, dataURL: p.s32 });
  return { large, tray: trayImg };
}
function loadAppIcon() {
  try { return buildAppIcon(JSON.parse(fs.readFileSync(iconFile(), 'utf8'))); } catch { return null; }
}

// ------------------------------------------------------------------ IPC
// N'accepte que les messages de l'interface de PrimaPorts, chargée dans la fenêtre principale
function trusted(e) {
  try {
    const frame = e.senderFrame;
    return !!win && !win.isDestroyed() && e.sender === win.webContents && frame && !frame.parent &&
      new URL(frame.url).protocol === 'file:' && path.resolve(fileURLToPath(frame.url)).toLowerCase() === path.resolve(UI_FILE).toLowerCase();
  } catch { return false; }
}
const handle = (channel, fn) => ipcMain.handle(channel, (e, ...args) => {
  if (!trusted(e)) throw new Error('untrusted-sender');
  return fn(...args);
});

handle('state', async () => ({
  snapshot: core.snapshot || await core.refresh(),
  history: core.history,
  prefs: core.prefs,
  openAtLogin: openAtLogin(),
  langPref: core.settings.lang,
  lang: L.lang,
  version: app.getVersion(),
}));
handle('set-lang', pref => {
  core.setLang(pref);
  applyLang();
  updateTrayMenu();
  return { pref, lang: L.lang };
});
handle('refresh', () => core.refresh());
handle('set-charger', w => core.setChargerW(w));
handle('clear-history', () => core.clearHistory());
handle('set-pref', (key, value) => {
  if (key === 'shortcut') {
    const prefs = core.setPref(key, value);   // valide la valeur avant de toucher aux raccourcis
    if (!applyShortcut(value)) { core.setPref('shortcut', null); throw new Error('shortcut-taken'); }
    return prefs;
  }
  return core.setPref(key, value);
});
handle('set-name', (id, name) => core.setName(id, name));
handle('set-muted', (id, on) => core.setMuted(id, on));
handle('dismiss-advice', key => core.dismissAdvice(key));
handle('restore-advice', () => core.restoreAdvice());
handle('eject', id => core.eject(id));
handle('set-open-at-login', on => setOpenAtLogin(!!on));
handle('set-theme', ({ dark, bg, ink } = {}) => {
  colors = isHex(bg) && isHex(ink) ? { bg, ink } : THEMES[dark ? 'dark' : 'light'];
  win.setBackgroundColor(colors.bg);
  win.setTitleBarOverlay({ color: colors.bg, symbolColor: colors.ink, height: barHeight() });
  saveLayout();
});
// Logo choisi : PNG dessinés par l'interface (16 et 32 px pour la zone de notification, 256 px pour la fenêtre)
handle('set-app-icon', pngs => {
  if (pngs === null) {
    appIcon = null;
    fs.rm(iconFile(), { force: true }, () => {});
    tray?.setImage(nativeImage.createFromPath(asset('tray.png')));
    win.setIcon(asset('icon.png'));
    return true;
  }
  const icon = buildAppIcon(pngs);
  if (!icon) throw new Error('invalid-icon');
  appIcon = icon;
  tray?.setImage(icon.tray);
  win.setIcon(icon.large);
  fs.writeFile(iconFile(), JSON.stringify({ s16: pngs.s16, s32: pngs.s32, s256: pngs.s256 }), () => {});
  return true;
});
ipcMain.on('content-height', (e, h) => {
  if (trusted(e) && Number.isFinite(h) && h > 0 && h < 20000) fitToContent(h);
});
handle('save-file', async ({ name, content, filters } = {}) => {
  if (typeof content !== 'string') throw new Error('invalid-content');
  // Nom proposé seulement (l'utilisateur choisit le dossier) : jamais de chemin ni de caractère interdit
  const safeName = path.basename(String(name || 'primaports.txt')).replace(/[\\/:*?"<>|\x00-\x1f]+/g, '-').slice(0, 120);
  const safeFilters = (Array.isArray(filters) ? filters : []).slice(0, 4).map(f => ({
    name: String(f?.name || ''), extensions: (Array.isArray(f?.extensions) ? f.extensions : []).map(x => String(x).replace(/[^a-z0-9]/gi, '')).filter(Boolean),
  }));
  const { canceled, filePath } = await dialog.showSaveDialog(win, { defaultPath: path.join(app.getPath('documents'), safeName), filters: safeFilters });
  if (canceled || !filePath) return null;
  await fs.promises.writeFile(filePath, content, 'utf8');
  return filePath;
});

// ------------------------------------------------------------------ cycle de vie
app.on('second-instance', showWindow);
app.on('before-quit', () => { quitting = true; core?.stop(); });
app.on('will-quit', () => globalShortcut.unregisterAll());
app.on('window-all-closed', e => e.preventDefault());

app.whenReady().then(() => {
  initCore();
  createWindow();
  createTray();
  startCore();
  // Raccourci choisi lors d'une session précédente ; s'il est pris entre-temps, il est désactivé
  if (core.settings.shortcut && !applyShortcut(core.settings.shortcut)) core.setPref('shortcut', null);
});
