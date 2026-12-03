'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const I18N = require('../ui/i18n');

test('les deux langues ont les mêmes clés', () => {
  // Une clé absente en anglais s'afficherait en français
  const fr = I18N.create('fr'), en = I18N.create('en');
  const missing = [];
  for (const key of ['port.atLeast', 'menu.anonymize', 'menu.anonymizeHint', 'err.collector-timeout', 'err.collector-tampered']) {
    if (en.t(key) === fr.t(key)) missing.push(key);
  }
  assert.deepEqual(missing, []);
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
