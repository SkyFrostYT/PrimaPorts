// PrimaPorts — moteur : collecte PowerShell, surveillance temps réel, journal et réglages.
'use strict';
const fs = require('fs');
const path = require('path');
const childProcess = require('child_process');
const { EventEmitter } = require('events');
const Ports = require('./ports');

// Chemin complet : jamais un « powershell.exe » trouvé dans le dossier courant ou le PATH
const POWERSHELL = path.win32.join(process.env.SystemRoot || process.env.windir || 'C:\\Windows',
  'System32', 'WindowsPowerShell', 'v1.0', 'powershell.exe');
const PS = ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File'];
const WEEK = 7 * 24 * 3600e3;
const DRAW_EVERY = 2 * 60e3;          // une mesure de consommation retenue toutes les 2 min au plus
const HISTORY_MAX = 500;
// Code du collecteur envoyé au worker (lu dans l'archive de l'application, protégée par Electron)
const SOURCES = ['Devices.cs', 'UsbTopology.cs', 'collect.ps1'];
// Seuls ces deux scripts sont lancés depuis le disque : leur copie est comparée à celle de l'archive
const LAUNCHERS = ['worker.ps1', 'watcher.ps1'];
const END = '<<<END>>>';

// Port actif = appareil réellement connecté et externe au PC. Le collecteur ne remonte déjà que ceux-là ;
// ce filtre reste comme garde-fou.
const isActive = d => d.status !== 'paired' && !(d.tags || []).some(t => t === 'internal' || t === 'virtual');
const stripBom = s => s.replace(/^\uFEFF/, '');
const fail = code => Object.assign(new Error(code), { code });

// Préférences modifiables depuis l'interface (valeur par défaut, validation)
const SHORTCUTS = ['CommandOrControl+Alt+P', 'CommandOrControl+Shift+P', 'Alt+Shift+P'];
const PREFS = {
  notify: [true, v => typeof v === 'boolean'],          // notifications Windows
  notifyPlug: [true, v => typeof v === 'boolean'],      // … pour les branchements / débranchements
  notifyAdvice: [true, v => typeof v === 'boolean'],    // … pour les conseils (appareil ralenti, prise trop sollicitée)
  advice: [true, v => typeof v === 'boolean'],          // conseils affichés dans la fenêtre
  shortcut: [null, v => v === null || SHORTCUTS.includes(v)],   // raccourci global : désactivé par défaut
};
const MAX_NAME = 60, MAX_ENTRIES = 500;
const validId = id => typeof id === 'string' && id.length > 0 && id.length <= 512;
// Débris de l'ancienne version ou fichier modifié à la main : on ne garde que ce qui est valide
function cleanSettings(s) {
  for (const [k, [def, ok]] of Object.entries(PREFS)) if (!(k in s) || !ok(s[k])) s[k] = def;
  const names = s.names && typeof s.names === 'object' && !Array.isArray(s.names) ? s.names : {};
  s.names = Object.fromEntries(Object.entries(names).filter(([id, n]) => validId(id) && typeof n === 'string' && n.trim() && n.length <= MAX_NAME).slice(0, MAX_ENTRIES));
  for (const k of ['muted', 'dismissed']) s[k] = (Array.isArray(s[k]) ? s[k] : []).filter(validId).slice(0, MAX_ENTRIES);
  return s;
}

class Core extends EventEmitter {
  /**
   * @param {object} o
   * @param {string} o.collectorDir  sources du collecteur (dans app.asar une fois l'application publiée)
   * @param {string} [o.scriptDir]   copie sur disque de worker.ps1 / watcher.ps1 (resources/collector)
   * @param {string} o.dataDir       journal et réglages
   * @param {Function} [o.spawn]     remplaçable pour les tests
   * @param {number} [o.timeoutMs]   durée maximale d'une collecte
   */
  constructor({ collectorDir, scriptDir = collectorDir, dataDir, spawn = childProcess.spawn, timeoutMs = 30000 }) {
    super();
    this.collectorDir = collectorDir;
    this.scriptDir = scriptDir;
    this.dataDir = dataDir;
    this.spawnProcess = spawn;
    this.timeoutMs = timeoutMs;
    this.historyFile = path.join(dataDir, 'history.json');
    this.settingsFile = path.join(dataDir, 'settings.json');
    fs.mkdirSync(dataDir, { recursive: true });

    this.snapshot = null;
    // Journal des versions 1.0 (textes en français) : le chargeur passe au format traduisible
    const history = this.#read(this.historyFile, []);
    this.history = (Array.isArray(history) ? history : []).map(e => e.id === 'POWER:AC' && !e.nameKey
      ? { ...e, nameKey: 'charger', connection: 'ac', port: { type: 'power' } } : e);
    const settings = this.#read(this.settingsFile, {});
    this.settings = cleanSettings({ chargerW: null, draws: [], lang: 'auto', ...(settings && typeof settings === 'object' ? settings : {}) });
    if (!Array.isArray(this.settings.draws)) this.settings.draws = [];
    this.inflight = null;
    this.again = false;
    this.stopped = false;
    this.fatal = null;          // collecteur modifié : on n'exécute plus rien
    this.worker = null;
    this.workerStarts = 0;
    this.watcher = null;
    this.timers = new Set();
    this.writes = new Map();    // fichier → dernière version pas encore écrite
    this.writing = new Set();
    this.closed = false;
  }

  // ---------------------------------------------------------------- fichiers (écriture atomique)
  #read(file, fallback) {
    for (const f of [file, file + '.tmp']) {
      try { return JSON.parse(fs.readFileSync(f, 'utf8')); } catch { /* suivant */ }
    }
    return fallback;
  }

  // Écrit dans un fichier temporaire puis le renomme : un arrêt brutal ne laisse jamais un JSON tronqué.
  // Les écritures d'un même fichier sont mises en file ; seule la dernière version compte.
  #write(file, data) {
    if (this.closed) return;
    this.writes.set(file, JSON.stringify(data, null, 1));
    if (this.writing.has(file)) return;
    this.writing.add(file);
    (async () => {
      let json;
      while (!this.closed && (json = this.writes.get(file)) !== undefined) {
        try {
          await fs.promises.writeFile(file + '.tmp', json, 'utf8');
          // L'arrêt a déjà tout écrit : ne pas remettre une version plus ancienne
          if (this.closed) { await fs.promises.unlink(file + '.tmp').catch(() => {}); break; }
          await fs.promises.rename(file + '.tmp', file);
        } catch {
          // Renommage refusé (antivirus qui tient le fichier…) : écriture directe
          try { if (!this.closed) await fs.promises.writeFile(file, json, 'utf8'); } catch { /* disque indisponible */ }
        }
        if (this.writes.get(file) === json) this.writes.delete(file);
      }
      this.writing.delete(file);
    })();
  }

  // À l'arrêt : la dernière version de chaque fichier est écrite tout de suite (même si une écriture était en cours)
  #flush() {
    this.closed = true;
    for (const [file, json] of this.writes) {
      const tmp = file + '.exit.tmp';
      try { fs.writeFileSync(tmp, json, 'utf8'); fs.renameSync(tmp, file); }
      catch { try { fs.writeFileSync(file, json, 'utf8'); } catch { /* disque indisponible */ } }
    }
    this.writes.clear();
  }

  #saveHistory() { this.#write(this.historyFile, this.history); }
  #saveSettings() { this.#write(this.settingsFile, this.settings); }

  // ---------------------------------------------------------------- cycle de vie
  start() {
    this.#startWorker();
    this.#startWatcher();
    this.refresh().catch(e => this.emit('error', e));
  }

  stop() {
    this.stopped = true;
    for (const t of this.timers) clearTimeout(t);
    this.timers.clear();
    for (const p of [this.worker, this.watcher]) {
      try { p?.stdin?.end(); } catch { /* déjà fermé */ }
      try { p?.kill(); } catch { /* déjà arrêté */ }
    }
    this.#flush();
  }

  #later(fn, ms) {
    if (this.stopped) return null;   // plus aucune relance une fois arrêté
    const t = setTimeout(() => { this.timers.delete(t); fn(); }, ms);
    this.timers.add(t);
    return t;
  }

  // ---------------------------------------------------------------- processus PowerShell
  // Vérifie que le script lancé depuis le disque est identique à celui de l'archive de l'application
  #launcher(name) {
    const onDisk = path.join(this.scriptDir, name);
    if (path.resolve(this.scriptDir) !== path.resolve(this.collectorDir)) {
      const a = fs.readFileSync(path.join(this.collectorDir, name));
      const b = fs.readFileSync(onDisk);
      if (!a.equals(b)) throw fail('collector-tampered');
    }
    return onDisk;
  }

  // Lance un processus et rappelle onEnd une seule fois, qu'il se termine ou n'ait jamais démarré
  #spawn(script, onEnd) {
    const p = this.spawnProcess(POWERSHELL, [...PS, this.#launcher(script)], {
      windowsHide: true,
      stdio: ['pipe', 'pipe', 'ignore'],   // stderr jamais lu : ne pas le laisser se remplir
    });
    let ended = false;
    const end = err => { if (!ended) { ended = true; onEnd(err); } };
    p.on('error', end);
    p.on('exit', () => end());
    p.stdin.on('error', () => { /* processus disparu : géré par « exit » */ });
    return p;
  }

  #tamper(e) {
    if (e.code !== 'collector-tampered') return false;
    this.fatal = e;
    this.emit('error', e);
    return true;
  }

  #startWorker(failures = 0) {
    if (this.stopped || this.fatal) return;
    let sources;
    try {
      // Le code est lu ici (archive protégée) puis transmis au worker : PowerShell ne le relit jamais sur disque
      sources = SOURCES.map(f => Buffer.from(stripBom(fs.readFileSync(path.join(this.collectorDir, f), 'utf8')), 'utf8').toString('base64'));
    } catch (e) { this.emit('error', e); return; }

    let w;
    const state = { buf: '', pending: [], ok: false };
    try {
      w = this.#spawn('worker.ps1', err => {
        state.pending.splice(0).forEach(p => { clearTimeout(p.timer); p.reject(fail('collector-stopped')); });
        if (this.worker === w) this.worker = null;
        if (err) this.emit('error', err);
        // Relance de plus en plus espacée si le collecteur s'arrête sans cesse (1 s, 2 s, 4 s… 30 s max)
        const n = state.ok ? 0 : failures + 1;
        this.#later(() => this.#startWorker(n), Math.min(30000, 1000 * 2 ** Math.max(0, n - 1)));
      });
    } catch (e) {
      if (!this.#tamper(e)) { this.emit('error', e); this.#later(() => this.#startWorker(failures + 1), 5000); }
      return;
    }
    w.state = state;
    this.worker = w;
    w.stdin.write(sources.join('\n') + '\n');
    // Après une relance, on n'attend pas le prochain cycle pour rafraîchir l'affichage
    if (this.workerStarts++ > 0) this.refresh().catch(() => {});
    w.stdout.setEncoding('utf8');
    w.stdout.on('data', chunk => {
      state.buf += chunk;
      let i;
      while ((i = state.buf.indexOf(END)) !== -1) {
        const raw = stripBom(state.buf.slice(0, i).trim());
        state.buf = state.buf.slice(i + END.length).replace(/^\r?\n/, '');
        const p = state.pending.shift();
        if (!p) continue;
        clearTimeout(p.timer);
        try { p.resolve(JSON.parse(raw)); state.ok = true; } catch { p.reject(fail('collector-unreadable')); }
      }
    });
  }

  #startWatcher(failures = 0) {
    if (this.stopped || this.fatal) return;
    let w;
    const born = Date.now();
    try {
      w = this.watcher = this.#spawn('watcher.ps1', () => {
        if (this.watcher === w) this.watcher = null;
        const n = Date.now() - born > 60000 ? 0 : failures + 1;
        this.#later(() => this.#startWatcher(n), Math.min(60000, 2000 * 2 ** Math.max(0, n - 1)));
      });
    } catch (e) {
      if (!this.#tamper(e)) this.#later(() => this.#startWatcher(failures + 1), 10000);
      return;
    }
    w.stdout.setEncoding('utf8');
    w.stdout.on('data', d => {
      if (!d.includes('change')) return;
      clearTimeout(this.debounce);
      this.debounce = setTimeout(() => this.refresh().catch(() => {}), 1200);
      // Après un changement d'alimentation, Windows met quelques secondes à mesurer la puissance
      if (d.includes('power')) this.#later(() => this.refresh().catch(() => {}), 8000);
    });
  }

  #collect() { return this.#ask('collect'); }

  // Envoie une commande au worker ; il répond par un JSON suivi de la ligne de fin, dans l'ordre des demandes
  #ask(line) {
    return new Promise((resolve, reject) => {
      if (this.fatal) return reject(this.fatal);
      const w = this.worker;
      if (!w || w.exitCode != null || w.killed || !w.stdin.writable) return reject(fail('collector-unavailable'));
      const p = { resolve, reject };
      // PowerShell ou WMI bloqué : on abandonne et on relance le collecteur plutôt que d'attendre indéfiniment
      p.timer = setTimeout(() => {
        const i = w.state.pending.indexOf(p);
        if (i !== -1) w.state.pending.splice(i, 1);
        reject(fail('collector-timeout'));
        try { w.kill(); } catch { /* déjà arrêté */ }
      }, this.timeoutMs);
      w.state.pending.push(p);
      w.stdin.write(line + '\n');
    });
  }

  // ---------------------------------------------------------------- instantanés
  refresh() {
    if (this.inflight) { this.again = true; return this.inflight; }
    this.inflight = this.#collect().then(next => {
      if (!next || typeof next !== 'object') throw fail('collector-unreadable');
      if (next.error) throw new Error(String(next.error));
      next.devices = (Array.isArray(next.devices) ? next.devices : []).filter(isActive);
      next.ports = Array.isArray(next.ports) ? next.ports : [];
      Ports.enrich(next);   // écrans USB‑C reliés à leur prise, puissance par prise, conseils
      this.#applyNames(next);
      next.power = this.#enrichPower(next.power || {});
      const events = this.snapshot ? Core.diff(this.snapshot, next) : [];
      this.snapshot = next;
      if (events.length) {
        this.history = events.concat(this.history).slice(0, HISTORY_MAX);
        this.#saveHistory();
      }
      this.emit('snapshot', { snapshot: next, events });
      return next;
    }).finally(() => {
      this.inflight = null;
      if (this.again) { this.again = false; this.refresh().catch(() => {}); }
    });
    return this.inflight;
  }

  static diff(prev, next) {
    const before = new Map(prev.devices.map(d => [d.id, d]));
    const after = new Map(next.devices.map(d => [d.id, d]));
    // L'événement garde de quoi afficher la prise dans n'importe quelle langue, même après débranchement
    const ports = new Map([...prev.ports, ...next.ports].map(p => [p.id, p]));
    const ev = (type, d) => {
      const p = ports.get(d.portRef);
      return {
        time: next.generatedAt, type, id: d.id, name: d.name, nameKey: d.nameKey, alias: d.alias, category: d.category, connection: d.connection,
        port: p ? { type: p.type, usb3: p.usb3, n: p.n } : d.portType ? { type: d.portType } : null,
      };
    };
    return [
      ...[...after].filter(([id]) => !before.has(id)).map(([, d]) => ev('added', d)),
      ...[...before].filter(([id]) => !after.has(id)).map(([, d]) => ev('removed', d)),
    ];
  }

  // ---------------------------------------------------------------- alimentation
  // Windows ne donne ni la puissance du chargeur (saisie par l'utilisateur) ni la consommation du PC sur
  // secteur : on retient les consommations mesurées sur batterie pour l'estimer.
  #enrichPower(p, record = true) {
    const draws = this.settings.draws;
    const last = draws[draws.length - 1];
    if (record && !p.onAC && p.drawW > 0 && (!last || Date.now() - last.at >= DRAW_EVERY)) {
      this.settings.draws = [...draws, { w: p.drawW, at: Date.now() }].slice(-20);
      this.#saveSettings();
    }
    const recent = this.settings.draws.filter(d => Date.now() - d.at < WEEK).map(d => d.w).sort((a, b) => a - b);
    p.chargerW = this.settings.chargerW;
    if (recent.length) {
      p.pcEstimateW = Math.round(recent[Math.floor(recent.length / 2)] * 10) / 10;   // médiane
      p.pcEstimateAt = new Date(this.settings.draws[this.settings.draws.length - 1].at).toISOString();
    }
    return p;
  }

  setChargerW(w) {
    if (w !== null && !(Number.isFinite(w) && w >= 5 && w <= 300)) throw new Error('charger-range');
    this.settings.chargerW = w;
    this.#saveSettings();
    if (this.snapshot) {
      this.snapshot.power = this.#enrichPower(this.snapshot.power, false);
      this.emit('snapshot', { snapshot: this.snapshot, events: [] });
    }
    return w;
  }

  setLang(lang) {
    if (!['auto', 'fr', 'en'].includes(lang)) throw new Error('Unsupported language: ' + lang);
    this.settings.lang = lang;
    this.#saveSettings();
    return lang;
  }

  // ---------------------------------------------------------------- préférences, noms, éjection
  get prefs() {
    const { names, muted, dismissed } = this.settings;
    return { ...Object.fromEntries(Object.keys(PREFS).map(k => [k, this.settings[k]])), names, muted, dismissed };
  }

  setPref(key, value) {
    if (!Object.hasOwn(PREFS, key) || !PREFS[key][1](value)) throw fail('invalid-pref');
    this.settings[key] = value;
    this.#saveSettings();
    return this.prefs;
  }

  // Surnom d'un appareil (texte vide : nom d'origine)
  setName(id, name) {
    if (!validId(id) || typeof name !== 'string') throw fail('invalid-name');
    const n = name.replace(/[\x00-\x1f\x7f]+/g, ' ').trim();
    if (n.length > MAX_NAME) throw fail('invalid-name');
    const names = { ...this.settings.names };
    if (n) names[id] = n; else delete names[id];
    if (Object.keys(names).length > MAX_ENTRIES) throw fail('invalid-name');
    this.settings.names = names;
    this.#saveSettings();
    this.#republish();
    return this.prefs;
  }

  #toggle(list, id, on) {
    if (!validId(id)) throw fail('invalid-id');
    const set = new Set(this.settings[list]);
    on ? set.add(id) : set.delete(id);
    if (set.size > MAX_ENTRIES) throw fail('invalid-id');
    this.settings[list] = [...set];
    this.#saveSettings();
    return this.prefs;
  }
  setMuted(id, on) { return this.#toggle('muted', id, !!on); }        // plus de notification pour cet appareil
  dismissAdvice(key) { return this.#toggle('dismissed', key, true); } // conseil masqué
  restoreAdvice() { this.settings.dismissed = []; this.#saveSettings(); return this.prefs; }

  #applyNames(snap) {
    for (const d of snap.devices) {
      if (this.settings.names[d.id]) d.alias = this.settings.names[d.id]; else delete d.alias;
    }
  }
  #republish() {
    if (!this.snapshot) return;
    this.#applyNames(this.snapshot);
    this.emit('snapshot', { snapshot: this.snapshot, events: [] });
  }

  /**
   * Éjecte un disque USB de l'instantané courant. L'interface ne donne que l'identifiant de l'appareil :
   * l'appareil USB réellement éjecté vient du collecteur, jamais d'ailleurs.
   * @returns {{ ok: boolean, code: number, veto: number, vetoName: string }}
   */
  async eject(id) {
    const d = this.snapshot?.devices.find(x => x.id === id);
    if (!d || d.category !== 'storage' || typeof d.eject !== 'string' || !/^USB\\[^\r\n]{1,500}$/i.test(d.eject)) throw fail('eject-unknown');
    const r = await this.#ask('eject ' + Buffer.from(d.eject, 'utf8').toString('base64'));
    if (!r || typeof r !== 'object' || r.error) throw fail('collector-unreadable');
    // Le disque disparaît : on n'attend pas l'événement Windows pour mettre l'affichage à jour
    if (r.code === 0) this.#later(() => this.refresh().catch(() => {}), 600);
    return { ok: r.code === 0, code: Number(r.code), veto: Number(r.veto) || 0, vetoName: String(r.vetoName || '') };
  }

  clearHistory() {
    this.history = [];
    this.#saveHistory();
    return [];
  }
}

module.exports = { Core, POWERSHELL, SHORTCUTS };
