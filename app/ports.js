// PrimaPorts — rapprochement des écrans et des prises, puissance par prise.
// Le collecteur remonte des faits bruts (ce qui est branché directement sur chaque prise, écrans et leur type
// de liaison) ; ce module en déduit quelle prise USB‑C porte un écran DisplayPort et ce que chaque prise
// fournit comme courant. Fonctions pures, testées sans Windows.
'use strict';

// Fabricant d'un écran (code EDID à 3 lettres) → identifiant USB du même fabricant (hub intégré à l'écran)
const EDID_TO_USB = {
  DEL: '413C', LEN: '17EF', HWP: '03F0', HPN: '03F0', SAM: '04E8', SEC: '04E8', GSM: '043E', AUS: '0B05',
  APP: '05AC', PHL: '0471', ACR: '0502', BNQ: '04A5', MSI: '1462', HUW: '12D1', HKC: '2C7C', VSC: '0543',
};
const DISPLAYLINK_VID = '17E9';

const viaHub = d => (d.info || []).some(([k]) => k === 'via');
const vidOf = d => {
  const id = (d.info || []).find(([k]) => k === 'usbId');
  const m = id && /^VID ([0-9A-F]{4})/i.exec(String(id[1]));
  return m ? m[1].toUpperCase() : null;
};
const round = v => Math.round(v * 100) / 100;
const hubWatts = link => link && link.hub && !link.selfPowered && link.milliamps > 0 ? round(link.milliamps * 5 / 1000) : 0;

/**
 * Prises USB‑C qui peuvent porter un écran : quelque chose y est branché directement, et ce n'est pas un appareil
 * ordinaire (clé, souris…). C'est un hub (celui de l'écran ou d'une station), un appareil « Billboard » (annonce du
 * mode alternatif DisplayPort), ou un appareil que l'application ne liste pas.
 */
function usbCCandidates(snapshot) {
  const byId = new Map(snapshot.devices.map(d => [d.id, d]));
  return snapshot.ports.filter(p => {
    if (p.type !== 'usb-c' || !p.link || p.display) return false;
    const occupant = p.deviceId && byId.get(p.deviceId);
    if (occupant && !viaHub(occupant)) return false;      // appareil ordinaire branché directement
    return p.link.hub || p.link.billboard || !occupant;
  });
}

function attachDisplay(snapshot, display, port, note) {
  display.portRef = port.id;
  display.portType = port.type;
  display.info = (display.info || []).filter(([k, v]) => !(k === 'note' && v === 'usbc-dp'));
  display.info.push(['note', note], ['supply', 'usbc-pd']);
  port.display = display.id;
  port.deviceId = display.id;   // l'écran devient l'appareil principal de la prise ; ceux de son hub y restent rattachés
}

/** Relie les écrans DisplayPort / USB4 à la prise USB‑C qui les porte, et les écrans DisplayLink à leur prise USB. */
function linkDisplays(snapshot) {
  const displays = snapshot.devices.filter(d => d.category === 'display' && !d.portRef);

  // USB4 / Thunderbolt : le type de liaison dit déjà que l'écran passe par une prise USB‑C
  for (const d of displays.filter(x => x.connection === 'dp-usb4')) {
    const [p] = usbCCandidates(snapshot);
    if (p) attachDisplay(snapshot, d, p, 'usbc-usb4');
  }

  // DisplayPort : relié quand un indice le confirme (Billboard, ou hub du même fabricant que l'écran)
  const dp = displays.filter(x => x.connection === 'dp' && !x.portRef);
  for (const d of dp) {
    const vid = EDID_TO_USB[String(d.vendor || '').toUpperCase()];
    const p = usbCCandidates(snapshot).find(c => c.link.billboard || (vid && c.link.vid === vid));
    if (p) attachDisplay(snapshot, d, p, 'usbc-dp-alt');
  }
  // Sinon, un seul écran DisplayPort et une seule prise USB‑C occupée par un hub : très probablement lui
  const left = dp.filter(d => !d.portRef);
  const hubs = usbCCandidates(snapshot).filter(c => c.link.hub);
  if (left.length === 1 && hubs.length === 1) attachDisplay(snapshot, left[0], hubs[0], 'usbc-dp-probable');

  // DisplayLink : l'écran est piloté par un adaptateur USB, branché sur une prise connue
  const adapters = snapshot.devices.filter(d => vidOf(d) === DISPLAYLINK_VID && d.portRef);
  for (const d of displays.filter(x => x.connection === 'usb-display' && !x.portRef)) {
    const a = adapters.shift();
    if (!a) break;
    d.portRef = a.portRef;
    d.portType = a.portType;
    d.info = [...(d.info || []), ['via', a.name]];
  }
}

/**
 * Puissance que chaque prise fournit (maximum déclaré par les appareils USB) et total USB du PC.
 * Un appareil branché derrière un hub qui a sa propre alimentation (écran, station) ne compte pas : c'est le hub
 * qui le fournit. Un hub alimenté par le PC compte pour sa propre consommation.
 */
function computePower(snapshot) {
  let total = 0;
  for (const p of snapshot.ports) {
    let w = hubWatts(p.link);
    for (const d of snapshot.devices) {
      if (d.portRef === p.id && d.watts != null && !d.poweredByHub && d.category !== 'display') w += d.watts;
    }
    p.watts = w > 0 ? round(w) : null;
    total += w;
  }
  // Appareils USB sans prise connue (derrière un contrôleur non accessible…) : comptés comme avant
  for (const d of snapshot.devices) {
    if (!d.portRef && d.watts != null && !d.poweredByHub && d.connection === 'usb') total += d.watts;
  }
  if (snapshot.power) snapshot.power.usbW = Math.round(total * 10) / 10;
}

// Puissance qu'une prise garantit sans négociation : 500 mA en USB 2, 900 mA en USB 3, 1,5 A en USB‑C
// (la plupart des prises USB‑C donnent au moins 1,5 A ; Windows ne dit pas si elles vont jusqu'à 3 A).
const budgetW = p => p.type === 'usb-c' ? 7.5 : p.usb3 ? 4.5 : 2.5;
const isFree = p => !p.deviceId && !p.link;

/** Meilleure prise libre pour un appareil qui pourrait aller plus vite (USB‑C de préférence pour 10 Gbit/s). */
function betterPort(snapshot, d) {
  const free = snapshot.ports.filter(p => isFree(p) && p.usb3 && p.id !== d.portRef);
  if (d.capableMbps >= 10000) return free.find(p => p.type === 'usb-c') || null;
  return free.find(p => p.type === d.portType) || free[0] || null;
}

/**
 * Conseils : ce qui limite un appareil ou une prise, avec une solution quand il y en a une.
 * - speed : appareil plus lent que ce dont il est capable. Cause : prise USB 2, hub, ou câble / adaptateur.
 * - power : appareils d'une prise (via un hub non alimenté) qui déclarent plus que ce qu'elle garantit.
 * Chaque conseil a une clé stable : l'utilisateur peut le masquer.
 */
function computeAdvice(snapshot) {
  const advice = [];
  const ports = new Map(snapshot.ports.map(p => [p.id, p]));
  for (const d of snapshot.devices) {
    if (!(d.capableMbps > 0 && d.speedMbps > 0 && d.capableMbps > d.speedMbps)) continue;
    const port = ports.get(d.portRef);
    const cause = d.speedMbps >= 5000 ? 'gen1'
      : port && !port.usb3 ? 'usb2-port'
      : viaHub(d) ? 'hub'
      : port ? 'cable' : 'unknown';
    const better = cause === 'cable' ? null : betterPort(snapshot, d);
    advice.push({ key: 'speed:' + d.id, kind: 'speed', deviceId: d.id, portRef: d.portRef || null,
      mbps: d.speedMbps, capableMbps: d.capableMbps, cause, better: better ? better.id : null });
  }
  for (const p of snapshot.ports) {
    if (p.watts && p.watts > budgetW(p) + 0.01) {
      advice.push({ key: 'power:' + p.id, kind: 'power', portRef: p.id, deviceId: p.deviceId || null, watts: p.watts, budgetW: budgetW(p) });
    }
  }
  snapshot.advice = advice;
}

/** Complète un instantané du collecteur (modifié sur place et renvoyé). */
function enrich(snapshot) {
  snapshot.devices = snapshot.devices || [];
  snapshot.ports = snapshot.ports || [];
  linkDisplays(snapshot);
  computePower(snapshot);
  computeAdvice(snapshot);
  return snapshot;
}

module.exports = { enrich, linkDisplays, computePower, computeAdvice, usbCCandidates, budgetW, EDID_TO_USB };
