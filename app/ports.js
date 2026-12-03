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

/** Complète un instantané du collecteur (modifié sur place et renvoyé). */
function enrich(snapshot) {
  snapshot.devices = snapshot.devices || [];
  snapshot.ports = snapshot.ports || [];
  linkDisplays(snapshot);
  computePower(snapshot);
  return snapshot;
}

module.exports = { enrich, linkDisplays, computePower, usbCCandidates, EDID_TO_USB };
