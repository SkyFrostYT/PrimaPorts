'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const I18N = require('../ui/i18n');

test('les deux langues ont exactement les mêmes clés', () => {
  // Une clé absente en anglais s'afficherait en français (et inversement)
  const fr = new Set(I18N.keys('fr')), en = new Set(I18N.keys('en'));
  assert.deepEqual([...fr].filter(k => !en.has(k)), [], 'manquantes en anglais');
  assert.deepEqual([...en].filter(k => !fr.has(k)), [], 'manquantes en français');
});

test('textes des conseils : appareil, vitesses, prises et emplacement', () => {
  const L = I18N.create('fr');
  const snap = {
    ports: [{ id: 'a2', type: 'usb-a', usb3: false, n: 2 }, { id: 'a3', type: 'usb-a', usb3: true, n: null }],
    devices: [{ id: 'X', name: 'SSD Samsung', alias: 'Disque photos' }],
  };
  const a = { kind: 'speed', deviceId: 'X', portRef: 'a2', mbps: 480, capableMbps: 5000, cause: 'usb2-port', better: 'a3' };
  const { title, text } = L.advice(a, snap, id => id === 'a3' ? 'à droite' : '');
  assert.equal(title, 'Peut aller plus vite');
  assert.equal(text, 'Disque photos fonctionne à 480 Mbit/s alors qu’il est compatible 5 Gbit/s : la prise USB‑A 2.0 n°2 est en USB 2. À brancher plutôt sur la prise USB‑A 3 (à droite).');
  const p = I18N.create('en').advice({ kind: 'power', portRef: 'a3', watts: 9.5, budgetW: 4.5 }, snap);
  assert.match(p.text, /USB‑A 3.*9\.5 W.*4\.5 W/);
});

test('surnom affiché à la place du nom, nom d’origine dans les détails', () => {
  const L = I18N.create('fr');
  const d = { id: 'X', name: 'Ultra USB 3.0', alias: 'Clé rouge', info: [] };
  assert.equal(L.deviceName(d), 'Clé rouge');
  assert.deepEqual(L.infoRows(d, [])[0], ['Nom d’origine', 'Ultra USB 3.0']);
  assert.match(L.error(new Error("Error invoking remote method 'set-pref': Error: shortcut-taken")), /déjà utilisé/);
});

test("débit d'une prise USB 3 annoncé comme un minimum", () => {
  const L = I18N.create('fr');
  assert.equal(L.portStandard({ usb3: true }), 'USB 3 · 5 Gbit/s ou plus');
  assert.equal(L.portStandard({ usb3: true, ssPlus: true }), 'USB 3 · 10 Gbit/s ou plus');
  assert.match(L.portStandard({ usb3: false }), /480 Mbit\/s/);
});

test('erreurs du moteur traduites, autres messages inchangés', () => {
  const L = I18N.create('en');
  assert.match(L.error(new Error("Error invoking remote method 'refresh': Error: collector-tampered")), /reinstall/);
  assert.equal(L.error(new Error('autre chose')), 'autre chose');
});
