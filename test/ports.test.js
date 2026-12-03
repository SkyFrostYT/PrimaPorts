'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { enrich } = require('../app/ports');

const port = (id, type, link = null, deviceId = null) => ({ id, type, usb3: true, n: null, deviceId, link });
const hub = (vid, extra = {}) => ({ vid, pid: '0001', hub: true, billboard: false, name: 'USB Hub', vendor: null, selfPowered: true, milliamps: 0, ...extra });
const display = (id, vendor, connection = 'dp') => ({
  id, category: 'display', name: 'Écran ' + vendor, connection, vendor, portType: connection, portRef: null,
  info: [['model', vendor + '1234'], ['note', 'usbc-dp']],
});
const usbDev = (id, portRef, extra = {}) => ({ id, category: 'usb', name: id, connection: 'usb', portType: 'usb-c', portRef, watts: 0.5, info: [], ...extra });
const snap = (ports, devices) => ({ ports, devices, power: { usbW: 99 } });

test('écran Dell sur USB‑C : relié à la prise où est branché son hub Dell', () => {
  const s = enrich(snap(
    [port('a1', 'usb-a'), port('c1', 'usb-c'), port('c2', 'usb-c', hub('413C'))],
    [display('DISPLAY\\DELA1B2\\1', 'DEL')],
  ));
  const d = s.devices[0];
  assert.equal(d.portRef, 'c2');
  assert.equal(d.portType, 'usb-c');
  assert.equal(s.ports[2].deviceId, d.id);
  assert.equal(s.ports[2].display, d.id);
  assert.ok(d.info.some(([k, v]) => k === 'note' && v === 'usbc-dp-alt'));
  assert.ok(!d.info.some(([, v]) => v === 'usbc-dp'), "l'ancienne remarque « USB‑C ou DisplayPort » disparaît");
  assert.ok(d.info.some(([k]) => k === 'supply'));
});

test('appareil « Billboard » (mode alternatif DisplayPort) : relié même sans hub ni fabricant connu', () => {
  const s = enrich(snap(
    [port('c1', 'usb-c', { vid: '2109', pid: '8888', hub: false, billboard: true, name: 'USB Billboard Device', selfPowered: true, milliamps: 0 })],
    [display('D1', 'XYZ')],
  ));
  assert.equal(s.devices[0].portRef, 'c1');
});

test('un seul écran et un seul hub sur USB‑C : relié comme « très probable »', () => {
  const s = enrich(snap([port('c1', 'usb-c', hub('05E3'))], [display('D1', 'XYZ')]));
  assert.equal(s.devices[0].portRef, 'c1');
  assert.ok(s.devices[0].info.some(([, v]) => v === 'usbc-dp-probable'));
});

test("deux écrans pour un seul hub anonyme : pas de devinette, l'écran reste en DisplayPort", () => {
  const s = enrich(snap([port('c1', 'usb-c', hub('05E3'))], [display('D1', 'XYZ'), display('D2', 'ABC')]));
  assert.equal(s.devices[0].portRef, null);
  assert.equal(s.devices[1].portRef, null);
  assert.equal(s.ports[0].display, undefined);
});

test('prise USB‑C occupée par une clé USB : jamais confondue avec un écran', () => {
  const key = usbDev('USB\\KEY', 'c1');
  const s = enrich(snap([port('c1', 'usb-c', { vid: '0781', pid: '5581', hub: false, billboard: false, name: 'Ultra', selfPowered: false, milliamps: 224 }, key.id)], [display('D1', 'XYZ'), key]));
  assert.equal(s.devices[0].portRef, null);
  assert.equal(s.ports[0].deviceId, key.id);
});

test("appareils derrière le hub de l'écran : rattachés à la prise, sans compter dans la consommation du PC", () => {
  const webcam = usbDev('USB\\CAM', 'c1', { watts: 2.5, poweredByHub: true, info: [['via', 'Dell hub']] });
  const s = enrich(snap([port('c1', 'usb-c', hub('413C'), webcam.id)], [display('D1', 'DEL'), webcam]));
  assert.equal(s.ports[0].deviceId, 'D1', "l'écran devient l'appareil principal de la prise");
  assert.equal(webcam.portRef, 'c1');
  assert.equal(s.ports[0].watts, null);
  assert.equal(s.power.usbW, 0);
});

test('puissance par prise : appareils directs et hub alimenté par le PC', () => {
  const mouse = usbDev('USB\\MOUSE', 'a1', { portType: 'usb-a', watts: 0.1 });
  const disk = usbDev('USB\\DISK', 'c1', { watts: 4.5, info: [['via', 'Hub']] });
  const s = enrich(snap(
    [port('a1', 'usb-a', null, mouse.id), port('c1', 'usb-c', hub('05E3', { selfPowered: false, milliamps: 100 }), disk.id), port('a2', 'usb-a')],
    [mouse, disk],
  ));
  assert.equal(s.ports[0].watts, 0.1);
  assert.equal(s.ports[1].watts, 5);          // 4,5 W du disque + 0,5 W du hub
  assert.equal(s.ports[2].watts, null);
  assert.equal(s.power.usbW, 5.1);
  assert.equal(s.devices.length, 2, 'aucun écran ajouté ni relié');
});

test('USB4 / Thunderbolt : relié à la prise USB‑C occupée', () => {
  const s = enrich(snap([port('a1', 'usb-a'), port('c1', 'usb-c', hub('8087'))], [display('D1', 'XYZ', 'dp-usb4')]));
  assert.equal(s.devices[0].portRef, 'c1');
  assert.ok(s.devices[0].info.some(([, v]) => v === 'usbc-usb4'));
});

test("DisplayLink : l'écran est rattaché à la prise de l'adaptateur USB", () => {
  const adapter = usbDev('USB\\DL', 'a1', { portType: 'usb-a', name: 'Dell D3100', info: [['usbId', 'VID 17E9 · PID 436E']] });
  const s = enrich(snap([port('a1', 'usb-a', null, adapter.id)], [display('D1', 'XYZ', 'usb-display'), adapter]));
  assert.equal(s.devices[0].portRef, 'a1');
  assert.equal(s.ports[0].deviceId, adapter.id);
});

// ---------------------------------------------------------------- conseils
const { computeAdvice } = require('../app/ports');

test('conseil vitesse : appareil USB 3 sur une prise USB 2, une prise USB 3 libre est proposée', () => {
  const ssd = usbDev('USB\\SSD', 'a2', { portType: 'usb-a', speedMbps: 480, capableMbps: 5000 });
  const s = enrich(snap([{ ...port('a2', 'usb-a', null, ssd.id), usb3: false }, port('a3', 'usb-a'), port('c1', 'usb-c')], [ssd]));
  const [a] = s.advice;
  assert.equal(a.kind, 'speed');
  assert.equal(a.cause, 'usb2-port');
  assert.equal(a.better, 'a3', 'même forme de prise de préférence');
  assert.equal(a.key, 'speed:USB\\SSD');
});

test('conseil vitesse : hub ou câble en cause, et rien quand tout va bien', () => {
  const viaHubDev = usbDev('USB\\A', 'a1', { portType: 'usb-a', speedMbps: 480, capableMbps: 5000, info: [['via', 'Hub USB 2']] });
  const direct = usbDev('USB\\B', 'c1', { speedMbps: 480, capableMbps: 10000 });
  const fine = usbDev('USB\\C', 'c2', { speedMbps: 5000, capableMbps: 5000 });
  const s = enrich(snap([port('a1', 'usb-a', null, viaHubDev.id), port('c1', 'usb-c', null, direct.id), port('c2', 'usb-c', null, fine.id)], [viaHubDev, direct, fine]));
  assert.deepEqual(s.advice.map(a => [a.deviceId, a.cause, a.better]), [['USB\\A', 'hub', null], ['USB\\B', 'cable', null]]);
});

test('conseil vitesse : 10 Gbit/s possible, 5 Gbit/s obtenus ; une prise USB‑C libre est proposée', () => {
  const ssd = usbDev('USB\\SSD', 'a1', { portType: 'usb-a', speedMbps: 5000, capableMbps: 10000 });
  const s = enrich(snap([port('a1', 'usb-a', null, ssd.id), port('a2', 'usb-a'), port('c1', 'usb-c')], [ssd]));
  assert.equal(s.advice[0].cause, 'gen1');
  assert.equal(s.advice[0].better, 'c1');
});

test('conseil puissance : hub non alimenté qui dépasse ce que garantit la prise', () => {
  const d1 = usbDev('USB\\D1', 'a1', { portType: 'usb-a', watts: 4.5, info: [['via', 'Hub']] });
  const d2 = usbDev('USB\\D2', 'a1', { portType: 'usb-a', watts: 4.5, info: [['via', 'Hub']] });
  const mouse = usbDev('USB\\M', 'c1', { watts: 0.1 });
  const s = enrich(snap([
    port('a1', 'usb-a', hub('05E3', { selfPowered: false, milliamps: 100 }), d1.id),
    port('c1', 'usb-c', null, mouse.id),
  ], [d1, d2, mouse]));
  assert.deepEqual(s.advice.map(a => [a.kind, a.portRef, a.watts, a.budgetW]), [['power', 'a1', 9.5, 4.5]]);
});

test('aucun conseil sur un instantané sans prise ni appareil', () => {
  const s = { ports: [], devices: [] };
  computeAdvice(s);
  assert.deepEqual(s.advice, []);
});
