'use strict';
// Les textes du menu de l'icône et des notifications (écrits en Rust) restent identiques à ceux de l'interface.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('fs');
const path = require('path');
const I18N = require('../ui/i18n');

test('textes Rust identiques à ui/i18n.js', () => {
  const src = fs.readFileSync(path.join(__dirname, '..', 'crates', 'core', 'src', 'text.rs'), 'utf8');
  const table = src.slice(src.indexOf('pub const STRINGS'), src.indexOf('];'));
  const rows = [...table.matchAll(/\("([^"]+)",\s*("(?:[^"\\]|\\.)*"),\s*("(?:[^"\\]|\\.)*")\)/g)];
  assert.ok(rows.length >= 25, `${rows.length} textes trouvés`);
  const fr = I18N.create('fr'), en = I18N.create('en');
  for (const [, key, f, e] of rows) {
    assert.equal(JSON.parse(f), fr.t(key), `fr : ${key}`);
    assert.equal(JSON.parse(e), en.t(key), `en : ${key}`);
  }
});
