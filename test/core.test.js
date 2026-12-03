// Tests du moteur avec un faux PowerShell (aucun Windows requis), plus un test réel sous Windows.
'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { EventEmitter } = require('events');
const { PassThrough, Writable } = require('stream');
const { Core, POWERSHELL } = require('../app/core');

const COLLECTOR = path.join(__dirname, '..', 'collector');
const tmp = () => fs.mkdtempSync(path.join(os.tmpdir(), 'primaports-test-'));
const wait = ms => new Promise(r => setTimeout(r, ms));

// Faux processus PowerShell. `answer(proc, line)` décide de la réponse à chaque ligne reçue sur stdin.
function fakePowerShell(answer = () => {}) {
  const procs = [];
  const spawn = (cmd, args, opts) => {
    const p = new EventEmitter();
    Object.assign(p, { cmd, args, opts, exitCode: null, killed: false, lines: [] });
    p.script = path.basename(args[args.length - 1]);
    p.stdout = new PassThrough();
    let pending = '';
    p.stdin = new Writable({
      write(chunk, _enc, cb) {
        pending += chunk;
        let i;
        while ((i = pending.indexOf('\n')) !== -1) {
          const line = pending.slice(0, i); pending = pending.slice(i + 1);
          p.lines.push(line);
          answer(p, line);
        }
        cb();
      },
    });
    p.kill = () => {
      if (p.exitCode != null) return;
      p.killed = true; p.exitCode = 1;
      setImmediate(() => p.emit('exit', 1));
    };
    p.reply = obj => p.stdout.write(JSON.stringify(obj) + '\r\n<<<END>>>\r\n');
    procs.push(p);
    return p;
  };
  return { spawn, procs, workers: () => procs.filter(p => p.script === 'worker.ps1') };
}

const snap = (devices, extra = {}) => ({
  generatedAt: new Date().toISOString(),
  computer: { name: 'TEST', model: 'X' },
  devices, ports: [], power: { onAC: true }, ...extra,
});
const mouse = { id: 'USB\\VID_046D&PID_C52B\\1', name: 'Souris', category: 'mouse', connection: 'usb', tags: [], info: [] };
const disk = { id: 'USBSTOR\\DISK\\SERIAL123', name: 'Clé', category: 'storage', connection: 'usb', tags: [], info: [] };

function makeCore(opts = {}) {
  const dataDir = opts.dataDir || tmp();
  const core = new Core({ collectorDir: COLLECTOR, dataDir, timeoutMs: 300, ...opts });
  core.errors = [];
  core.on('error', e => core.errors.push(e));
  return core;
}

test('lance PowerShell par son chemin complet, sans lire stderr, et lui envoie le code du collecteur', async () => {
  const sequence = [snap([mouse])];
  const ps = fakePowerShell((p, line) => { if (line === 'collect') p.reply(sequence.shift() || snap([mouse])); });
  const core = makeCore({ spawn: ps.spawn });
  core.start();
  await wait(20);
  const [w] = ps.workers();
  assert.ok(path.win32.isAbsolute(w.cmd) && /WindowsPowerShell[\\/]v1\.0[\\/]powershell\.exe$/i.test(w.cmd), w.cmd);
  assert.equal(w.cmd, POWERSHELL);
  assert.deepEqual(w.opts.stdio, ['pipe', 'pipe', 'ignore']);
  // Trois sources en base64, dans l'ordre attendu par worker.ps1, puis la demande de collecte
  const decoded = w.lines.slice(0, 3).map(l => Buffer.from(l, 'base64').toString('utf8'));
  assert.match(decoded[0], /class Devices/);
  assert.match(decoded[1], /class UsbTopology/);
  assert.match(decoded[2], /collecteur des appareils/);
  assert.ok(!decoded[2].startsWith('﻿'), 'BOM retiré');
  assert.equal(w.lines[3], 'collect');
  core.stop();
});

test('détecte les branchements et débranchements, et enregistre le journal de façon atomique', async () => {
  const sequence = [snap([mouse]), snap([mouse, disk]), snap([disk])];
  const ps = fakePowerShell((p, line) => { if (line === 'collect') p.reply(sequence.shift()); });
  const core = makeCore({ spawn: ps.spawn });
  core.start();
  await wait(20);
  const events = [];
  core.on('snapshot', ({ events: e }) => events.push(...e));
  await core.refresh();
  await core.refresh();
  assert.deepEqual(events.map(e => [e.type, e.id]), [['added', disk.id], ['removed', mouse.id]]);
  core.stop();
  await wait(50);   // une écriture asynchrone éventuellement en cours se termine
  const saved = JSON.parse(fs.readFileSync(core.historyFile, 'utf8'));
  assert.equal(saved.length, 2);
  assert.ok(!fs.existsSync(core.historyFile + '.tmp'));
});

test('une collecte bloquée échoue au bout du délai et le collecteur est relancé', async () => {
  const ps = fakePowerShell(); // ne répond jamais
  const core = makeCore({ spawn: ps.spawn, timeoutMs: 100 });
  core.start();
  await assert.rejects(core.refresh(), /collector-timeout/);
  assert.equal(ps.workers()[0].killed, true);
  await wait(1200);
  assert.equal(ps.workers().length, 2, 'nouveau worker lancé');
  // Le moteur n'est pas resté bloqué : le nouveau worker reçoit aussitôt une demande de collecte
  assert.equal(ps.workers()[1].lines.filter(l => l === 'collect').length, 1);
  // Ce worker-là ne répond pas non plus : la demande échoue encore, mais ne bloque jamais
  await assert.rejects(core.refresh(), /collector-(timeout|unavailable)/);
  core.stop();
});

test('un worker qui meurt rejette la demande en cours, sans planter, et une demande pendant la relance échoue proprement', async () => {
  const ps = fakePowerShell((p, line) => { if (line === 'collect') p.kill(); });
  const core = makeCore({ spawn: ps.spawn });
  core.start();
  await assert.rejects(core.refresh(), /collector-stopped/);
  await wait(5);
  await assert.rejects(core.refresh(), /collector-unavailable/);
  core.stop();
});

test('PowerShell introuvable : erreur signalée, pas de plantage', async () => {
  const spawn = (cmd, args) => {
    const p = new EventEmitter();
    Object.assign(p, { exitCode: null, killed: false, kill() {}, stdout: new PassThrough() });
    p.stdin = new Writable({ write(_c, _e, cb) { cb(new Error('EPIPE')); } });
    setImmediate(() => p.emit('error', Object.assign(new Error('spawn ENOENT'), { code: 'ENOENT' })));
    return p;
  };
  const core = makeCore({ spawn });
  core.start();
  await wait(30);
  assert.ok(core.errors.some(e => e.code === 'ENOENT'));
  core.stop();
});

test('un script modifié sur le disque bloque toute exécution', async () => {
  const scriptDir = tmp();
  fs.copyFileSync(path.join(COLLECTOR, 'watcher.ps1'), path.join(scriptDir, 'watcher.ps1'));
  fs.writeFileSync(path.join(scriptDir, 'worker.ps1'), 'Start-Process calc.exe');
  const ps = fakePowerShell();
  const core = makeCore({ spawn: ps.spawn, scriptDir });
  core.start();
  await wait(20);
  assert.equal(ps.workers().length, 0, 'aucun worker lancé');
  await assert.rejects(core.refresh(), /collector-tampered/);
  assert.ok(core.errors.some(e => e.code === 'collector-tampered'));
  core.stop();
});

test('une copie identique sur le disque est acceptée', async () => {
  const scriptDir = tmp();
  for (const f of ['worker.ps1', 'watcher.ps1']) fs.copyFileSync(path.join(COLLECTOR, f), path.join(scriptDir, f));
  const ps = fakePowerShell((p, line) => { if (line === 'collect') p.reply(snap([])); });
  const core = makeCore({ spawn: ps.spawn, scriptDir });
  core.start();
  await core.refresh();
  assert.equal(ps.workers()[0].args.at(-1), path.join(scriptDir, 'worker.ps1'));
  core.stop();
});

test('sur batterie, une mesure de consommation au plus toutes les 2 minutes', async () => {
  const battery = () => snap([], { power: { onAC: false, drawW: 12.5 } });
  const ps = fakePowerShell((p, line) => { if (line === 'collect') p.reply(battery()); });
  const core = makeCore({ spawn: ps.spawn });
  core.start();
  await core.refresh();
  await core.refresh();
  await core.refresh();
  assert.equal(core.settings.draws.length, 1);
  assert.equal(core.snapshot.power.pcEstimateW, 12.5);
  core.stop();
});

test('fichiers de données corrompus : repli sur la copie temporaire, sinon valeurs par défaut', () => {
  const dataDir = tmp();
  fs.writeFileSync(path.join(dataDir, 'history.json'), '[{"id":');   // tronqué
  fs.writeFileSync(path.join(dataDir, 'history.json.tmp'), '[{"id":"a","type":"added"}]');
  fs.writeFileSync(path.join(dataDir, 'settings.json'), 'null');
  const core = makeCore({ dataDir, spawn: fakePowerShell().spawn });
  assert.deepEqual(core.history.map(e => e.id), ['a']);
  assert.deepEqual(core.settings.draws, []);
  assert.equal(core.settings.lang, 'auto');
});

test('réglages validés', () => {
  const core = makeCore({ spawn: fakePowerShell().spawn });
  assert.throws(() => core.setChargerW(1000), /charger-range/);
  assert.throws(() => core.setChargerW(NaN), /charger-range/);
  assert.equal(core.setChargerW(65), 65);
  assert.throws(() => core.setLang('de'));
  core.stop();
  assert.equal(JSON.parse(fs.readFileSync(core.settingsFile, 'utf8')).chargerW, 65);
});

// Test réel : le vrai collecteur, lancé par le vrai PowerShell (CI Windows)
test('Windows : collecte réelle par worker.ps1', { skip: process.platform !== 'win32', timeout: 120000 }, async () => {
  const core = makeCore({ timeoutMs: 90000 });
  core.start();
  try {
    const s = await core.refresh();
    assert.ok(s.computer && s.computer.name, 'nom du PC');
    assert.ok(Array.isArray(s.devices) && Array.isArray(s.ports));
    assert.equal(typeof s.power.onAC, 'boolean');
    // Deuxième collecte sur le même worker (types C# déjà compilés)
    const s2 = await core.refresh();
    assert.ok(s2.generatedAt);
  } finally { core.stop(); }
});
