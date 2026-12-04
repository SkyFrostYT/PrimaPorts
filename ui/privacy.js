// PrimaPorts — exports anonymes : retire d'un instantané ce qui identifie le PC ou son propriétaire.
// Partagé par l'interface (window.Privacy) et les tests (require).
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.Privacy = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  // Détails retirés : numéros de série, adresses matérielles, nom du réseau Wi‑Fi (souvent celui du foyer)
  const SENSITIVE = new Set(['serial', 'mac', 'btAddress', 'ssid']);

  /**
   * Copie anonymisée d'un instantané.
   * - nom du PC remplacé par « PC » ;
   * - identifiants Windows (qui contiennent souvent un numéro de série) remplacés par device-1, port-1… ;
   * - numéros de série, adresses MAC et Bluetooth, nom du réseau Wi‑Fi retirés, noms de volumes effacés ;
   * - appareils Bluetooth : leur nom (souvent « iPhone de Prénom ») et celui de leur audio remplacés par bluetoothName(d) ;
   * - noms des appareils vus derrière un hub (link.parts) retirés ;
   * - surnoms donnés aux appareils retirés ; données de diagnostic réduites à ce qui ne désigne pas un appareil précis.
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
    // Noms des appareils branchés derrière un hub (link.parts) : un téléphone peut y porter le prénom de son propriétaire
    const link = l => { if (!l) return l; const { parts: _names, ...rest } = l; return rest; };
    s.ports = (s.ports || []).map(p => ({ ...p, id: alias('port', p.id), deviceId: alias('device', p.deviceId), display: alias('device', p.display), link: link(p.link) }));
    s.devices = (s.devices || []).map(d => {
      const bt = (d.tags || []).includes('bluetooth') || /^bluetooth/.test(d.connection || '');
      const info = (d.info || [])
        .filter(([k]) => !SENSITIVE.has(k) && !(bt && k === 'audio'))
        .map(([k, v]) => k === 'volume' && v && typeof v === 'object' ? [k, { ...v, label: null }] : [k, v]);
      const { alias: _nickname, eject: _ejectId, ...rest } = d;   // surnom (« Disque de Jean ») et identifiant USB avec n° de série
      return {
        ...rest,
        id: alias('device', d.id),
        portRef: alias('port', d.portRef),
        ...(d.dock ? { dock: alias('device', d.dock) } : {}),
        name: bt && !d.nameKey ? bluetoothName(d) : d.name,
        info,
      };
    });
    if (s.diagnostic) {
      const hubs = new Map();
      const hub = id => { if (!hubs.has(id)) hubs.set(id, `hub-${hubs.size + 1}`); return hubs.get(id); };
      s.diagnostic = {
        lanes: (s.diagnostic.lanes || []).map(l => ({ ...l, hub: hub(l.hub) })),
        displays: (s.diagnostic.displays || []).map(x => ({ ...x, instance: alias('device', x.instance) })),
      };
    }
    // Conseils : mêmes alias que les appareils et les prises
    s.advice = (s.advice || []).map(a => ({ ...a, key: a.kind, deviceId: alias('device', a.deviceId), portRef: alias('port', a.portRef), better: alias('port', a.better) }));
    return s;
  }

  return { anonymize, SENSITIVE };
});
