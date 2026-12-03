'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const S = require('../ui/style');
const I18N = require('../ui/i18n');

test('réglages invalides ou anciens : complétés par les valeurs par défaut', () => {
  assert.deepEqual(S.normalize(null), S.DEFAULT);
  assert.deepEqual(S.normalize('n’importe quoi'), S.DEFAULT);
  const p = S.normalize({ mode: 'dark', accent: 'jaune-fluo', icons: '<img onerror>', custom: 'red', corners: 'pill' });
  assert.equal(p.mode, 'dark');
  assert.equal(p.accent, 'green');
  assert.equal(p.icons, 'outline');
  assert.equal(p.custom, S.DEFAULT.custom);
  assert.equal(p.corners, 'pill');
  assert.equal(S.normalize({ custom: '#ABCDEF' }).custom, '#abcdef');
});

test('chaque style prêt à l’emploi est complet, valide et reconnu', () => {
  for (const [id, preset] of Object.entries(S.PRESETS)) {
    for (const [k, allowed] of Object.entries(S.OPTIONS)) assert.ok(allowed.includes(preset[k]), `${id}.${k}`);
    assert.equal(S.presetOf(preset), id);
  }
  assert.equal(S.presetOf(S.DEFAULT), 'prima');
  assert.equal(S.presetOf({ ...S.DEFAULT, accent: 'red' }), null);
});

test('toutes les combinaisons produisent des couleurs valides et lisibles', () => {
  for (const ambiance of S.OPTIONS.ambiance) for (const accent of S.OPTIONS.accent) for (const dark of [false, true]) {
    const v = S.vars({ ambiance, accent, custom: '#fff200' }, dark);
    for (const k of ['--bg', '--card', '--ink', '--muted', '--led']) assert.ok(S.isHex(v[k]), `${ambiance}/${accent}/${dark} ${k}=${v[k]}`);
    assert.ok(S.contrast(v['--led'], v['--card']) >= 3, `accent ${ambiance}/${accent}/${dark}`);
    assert.ok(S.contrast(v['--muted'], v['--card']) >= 4.5, `texte secondaire ${ambiance}/${dark}`);
    assert.ok(S.contrast(v['--ink'], v['--bg']) >= 7, `texte ${ambiance}/${dark}`);
  }
});

test('pack « Couleurs » : icône blanche lisible sur chaque pastille', () => {
  for (const [cat, c] of Object.entries(S.CATEGORY_COLORS)) assert.ok(S.contrast('#ffffff', c) >= 3, cat);
  assert.deepEqual(Object.keys(S.EMOJI).sort(), Object.keys(S.CATEGORY_COLORS).sort());
});

test('logos : SVG autonomes, version icône toujours avec un fond plein', () => {
  const c = { ink: '#16181d', bg: '#f5f5f2', accent: '#16a35a' };
  for (const id of S.OPTIONS.logo) {
    const svg = S.logo(id, c, true);
    assert.match(svg, /^<svg xmlns="http:\/\/www\.w3\.org\/2000\/svg" viewBox="0 0 32 32">.*<\/svg>$/);
    assert.doesNotMatch(svg, /fill="none" stroke="#16181d" stroke-width="2\.2"/, `${id} : contour sans fond`);
  }
});

test('textes de la personnalisation présents dans les deux langues', () => {
  const keys = ['style.title', 'style.presets', 'style.customized', 'style.reset', 'style.done', 'style.logo.hint', 'menu.customize'];
  for (const group of Object.keys(S.OPTIONS)) for (const id of S.OPTIONS[group]) keys.push(`style.${group}.${id}`);
  for (const id of Object.keys(S.PRESETS)) keys.push(`style.preset.${id}`, `style.preset.${id}.d`);
  for (const id of [...S.OPTIONS.ambiance, ...S.OPTIONS.icons]) keys.push(`style.${S.OPTIONS.ambiance.includes(id) ? 'ambiance' : 'icons'}.${id}.d`);
  for (const lang of ['fr', 'en']) {
    const L = I18N.create(lang);
    assert.deepEqual(keys.filter(k => L.t(k) === k), [], lang);
  }
});
