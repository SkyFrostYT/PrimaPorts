'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { anonymize } = require('../ui/privacy');

const snap = {
  generatedAt: '2026-12-03T10:00:00.000Z',
  computer: { name: 'PC-DE-JEAN', maker: 'Lenovo', model: 'T14', os: 'Windows 11' },
  ports: [{ id: 'USB\\ROOT_HUB30\\4&1A2B&0|1+5', type: 'usb-a', usb3: true, n: 1, deviceId: 'USBSTOR\\DISK&VEN_SANDISK\\4C530001' }],
  devices: [
    {
      id: 'USBSTOR\\DISK&VEN_SANDISK\\4C530001', portRef: 'USB\\ROOT_HUB30\\4&1A2B&0|1+5', name: 'SanDisk Ultra', category: 'storage',
      connection: 'usb', tags: [], info: [['serial', '4C530001'], ['capacity', 64e9], ['volume', { letter: 'E:', label: 'Photos Jean', fs: 'exFAT', size: 64e9, free: 1e9 }]],
    },
    {
      id: 'BTHENUM\\DEV_A1B2C3D4E5F6', name: 'AirPods de Jean', category: 'audio', connection: 'bluetooth', tags: ['bluetooth'],
      info: [['btAddress', 'a1:b2:c3:d4:e5:f6'], ['audio', 'Casque (AirPods de Jean)']],
    },
    { id: 'NET:1', name: 'Realtek USB GbE', category: 'network', connection: 'ethernet-usb', tags: [], info: [['iface', 'Ethernet 2'], ['mac', '00:11:22:33:44:55']] },
    { id: 'POWER:AC', name: '', nameKey: 'charger', category: 'power', connection: 'ac', tags: [], info: [] },
  ],
  power: { onAC: true },
};

test("retire tout ce qui identifie le PC ou son propriétaire", () => {
  const a = anonymize(snap, d => `${d.category} Bluetooth`);
  const text = JSON.stringify(a);
  for (const secret of ['PC-DE-JEAN', '4C530001', 'Photos Jean', 'Jean', 'a1:b2', '00:11:22', '1A2B']) {
    assert.ok(!text.includes(secret), `« ${secret} » ne doit plus apparaître`);
  }
  assert.equal(a.computer.name, 'PC');
  assert.equal(a.computer.model, 'T14', 'le modèle reste utile au diagnostic');
  assert.equal(a.devices[1].name, 'audio Bluetooth');
  assert.equal(a.devices[3].nameKey, 'charger');
  assert.deepEqual(a.devices[2].info, [['iface', 'Ethernet 2']]);
});

test('garde les liens entre prises et appareils', () => {
  const a = anonymize(snap);
  assert.equal(a.ports[0].deviceId, a.devices[0].id);
  assert.equal(a.devices[0].portRef, a.ports[0].id);
  assert.equal(a.devices[0].id, 'device-1');
  assert.equal(a.ports[0].id, 'port-1');
});

test("ne modifie pas l'instantané d'origine", () => {
  const before = JSON.stringify(snap);
  anonymize(snap);
  assert.equal(JSON.stringify(snap), before);
});

test('surnoms, identifiants à éjecter, diagnostic et conseils anonymisés', () => {
  const s = JSON.parse(JSON.stringify(snap));
  s.devices[0].alias = 'Disque de Jean';
  s.devices[0].eject = 'USB\\VID_0781&PID_5581\\4C530001';
  s.diagnostic = { lanes: [{ hub: 'USB\\ROOT_HUB30\\4&1A2B&0', port: 1 }], displays: [{ instance: 'DISPLAY\\DELA1B2\\5&1A2B&0_UID1', tech: 10 }] };
  s.advice = [{ key: 'speed:' + s.devices[0].id, kind: 'speed', deviceId: s.devices[0].id, portRef: s.ports[0].id, better: null }];
  const a = anonymize(s);
  const text = JSON.stringify(a);
  for (const secret of ['Jean', '4C530001', '1A2B']) assert.ok(!text.includes(secret), `« ${secret} » ne doit plus apparaître`);
  assert.equal(a.devices[0].alias, undefined);
  assert.equal(a.advice[0].deviceId, a.devices[0].id, 'le conseil vise toujours le même appareil');
  assert.equal(a.diagnostic.lanes[0].hub, 'hub-1');
});

test("station d'accueil : le lien appareil → station garde le même alias", () => {
  const s = {
    ...snap,
    devices: [
      { id: 'DOCK:PCI\\VEN_1B21&DEV_2142\\5&3B1F&0&00E4', name: '', nameKey: 'dockTb', category: 'dock', connection: 'thunderbolt', tags: [], info: [] },
      { id: 'USB\\VID_046D&PID_C52B\\7&ABCD', name: 'Souris', category: 'mouse', connection: 'usb', dock: 'DOCK:PCI\\VEN_1B21&DEV_2142\\5&3B1F&0&00E4', tags: [], info: [] },
    ],
  };
  const a = anonymize(s);
  assert.ok(!JSON.stringify(a).includes('3B1F'));
  assert.equal(a.devices[1].dock, a.devices[0].id);
  assert.equal('dock' in anonymize(snap).devices[0], false, 'pas de champ dock ajouté aux autres appareils');
});

test('noms vus derrière un hub retirés, fabricants gardés', () => {
  const snap = { ports: [{ id: 'P', type: 'usb-c', link: { vid: '05E3', hub: true, vids: ['05E3', '05AC'], parts: ['iPhone de Jean'] } }], devices: [] };
  const a = anonymize(snap);
  assert.equal(a.ports[0].link.parts, undefined);
  assert.deepEqual(a.ports[0].link.vids, ['05E3', '05AC']);
  assert.equal(anonymize({ ports: [{ id: 'P', type: 'usb-a' }], devices: [] }).ports[0].link, undefined);
});

test('nom du réseau Wi‑Fi retiré des exports anonymes', () => {
  const snap = { ports: [], devices: [{ id: 'NET:{W}', category: 'network', connection: 'wifi', info: [['ssid', 'Livebox-Dupont'], ['signal', 80], ['mac', 'AA:BB']] }] };
  assert.deepEqual(anonymize(snap).devices[0].info, [['signal', 80]]);
});
