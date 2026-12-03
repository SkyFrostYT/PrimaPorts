// PrimaPorts — exports anonymes : retire d'un instantané ce qui identifie le PC ou son propriétaire.
// Partagé par l'interface (window.Privacy) et les tests (require).
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.Privacy = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  // Détails retirés : numéros de série, adresses matérielles
  const SENSITIVE = new Set(['serial', 'mac', 'btAddress']);

  /**
   * Copie anonymisée d'un instantané.
   * - nom du PC remplacé par « PC » ;
   * - identifiants Windows (qui contiennent souvent un numéro de série) remplacés par device-1, port-1… ;
   * - numéros de série, adresses MAC et Bluetooth retirés, noms de volumes effacés ;
   * - appareils Bluetooth : leur nom (souvent « iPhone de Prénom ») et celui de leur audio remplacés par bluetoothName(d).
   * @param {object} snap instantané du collecteur
   * @param {(d: object) => string} [bluetoothName] nom de remplacement d'un appareil Bluetooth
   */
  function anonymize(snap, bluetoothName = d => d.category || 'bluetooth') {
    const s = JSON.parse(JSON.stringify(snap));
    const aliases = { port: new Map(), device: new Map() };
    const alias = (kind, id) => {
      if (id == null) return id;
      const m = aliases[kind];
      if (!m.has(id)) m.set(id, `${kind}-${m.size + 1}`);
      return m.get(id);
    };

    if (s.computer) s.computer = { ...s.computer, name: 'PC' };
    s.ports = (s.ports || []).map(p => ({ ...p, id: alias('port', p.id), deviceId: alias('device', p.deviceId), display: alias('device', p.display) }));
    s.devices = (s.devices || []).map(d => {
      const bt = (d.tags || []).includes('bluetooth') || /^bluetooth/.test(d.connection || '');
      const info = (d.info || [])
        .filter(([k]) => !SENSITIVE.has(k) && !(bt && k === 'audio'))
        .map(([k, v]) => k === 'volume' && v && typeof v === 'object' ? [k, { ...v, label: null }] : [k, v]);
      return {
        ...d,
        id: alias('device', d.id),
        portRef: alias('port', d.portRef),
        name: bt && !d.nameKey ? bluetoothName(d) : d.name,
        info,
      };
    });
    return s;
  }

  return { anonymize, SENSITIVE };
});
