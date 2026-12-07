// PrimaPorts — personnalisation de l'apparence : styles prêts à l'emploi, couleurs, ambiances, packs
// d'icônes et de logos, forme. Données pures et validation ; l'application au document est faite par app.js.
// Partagé par l'interface (window.Style) et les tests (require).
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.Style = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  // Couleur d'accent : [mode clair, mode sombre]. Contraste ≥ 3:1 sur le fond des cartes dans les deux modes.
  const ACCENTS = {
    green: ['#16a35a', '#35d07f'],
    blue: ['#2563eb', '#60a5fa'],
    indigo: ['#4f46e5', '#818cf8'],
    violet: ['#9333ea', '#c084fc'],
    pink: ['#db2777', '#f472b6'],
    red: ['#dc2626', '#f87171'],
    orange: ['#ea580c', '#fb923c'],
    teal: ['#0d9488', '#2dd4bf'],
  };

  // Ambiance : teintes neutres (fond, cartes, textes, traits) en clair et en sombre
  const N = (bg, card, sunk, ink, ink2, muted, line, line2) => ({ bg, card, sunk, ink, 'ink-2': ink2, muted, line, 'line-2': line2 });
  const AMBIANCES = {
    paper: {
      light: N('#f5f5f2', '#ffffff', '#f1f1ed', '#16181d', '#444852', '#6f737c', '#e8e7e2', '#d9d8d1'),
      dark: N('#0f1114', '#16191d', '#1c2025', '#ecebe7', '#c3c4c6', '#868b94', '#23272d', '#2f343b'),
    },
    neutral: {
      light: N('#f4f4f5', '#ffffff', '#ededef', '#18181b', '#3f3f46', '#6b6b74', '#e4e4e7', '#d4d4d8'),
      dark: N('#09090b', '#131316', '#1c1c20', '#fafafa', '#d4d4d8', '#8b8b93', '#232327', '#2e2e33'),
    },
    slate: {
      light: N('#eef2f7', '#ffffff', '#e6ecf3', '#0f172a', '#334155', '#5f6e85', '#dfe6ef', '#cbd5e1'),
      dark: N('#0b1120', '#111a2e', '#18223a', '#e2e8f0', '#cbd5e1', '#7c8aa5', '#1e293b', '#2b3a55'),
    },
    black: {
      light: N('#ffffff', '#ffffff', '#f4f4f4', '#000000', '#3a3a3a', '#6b6b6b', '#e6e6e6', '#d0d0d0'),
      dark: N('#000000', '#0a0a0a', '#151515', '#f5f5f5', '#cfcfcf', '#8a8a8a', '#1d1d1d', '#2a2a2a'),
    },
  };

  // Pack « Couleurs » : une teinte par type d'appareil (icône blanche, contraste ≥ 3:1)
  const CATEGORY_COLORS = {
    storage: '#ea580c', display: '#2563eb', keyboard: '#7c3aed', mouse: '#db2777', gamepad: '#dc2626', audio: '#0d9488',
    camera: '#9333ea', phone: '#0e7490', network: '#4f46e5', printer: '#64748b', power: '#16a34a', usb: '#475569',
    dock: '#0f766e',
  };
  const EMOJI = {
    storage: '💾', display: '🖥️', keyboard: '⌨️', mouse: '🖱️', gamepad: '🎮', audio: '🎧',
    camera: '📷', phone: '📱', network: '🌐', printer: '🖨️', power: '🔌', usb: '🔗',
    dock: '🧩',
  };

  const OPTIONS = {
    mode: ['auto', 'light', 'dark'],
    accent: [...Object.keys(ACCENTS), 'custom'],
    ambiance: Object.keys(AMBIANCES),
    icons: ['outline', 'duo', 'color', 'emoji'],
    logo: ['classic', 'badge', 'outline', 'trident'],
    corners: ['square', 'soft', 'round', 'pill'],
    density: ['comfortable', 'compact'],
    font: ['system', 'technical', 'mono'],
  };
  const CORNERS = { square: 0.25, soft: 0.6, round: 1, pill: 1.6 };
  const FONTS = {
    system: ['"Segoe UI Variable Text", "Segoe UI", system-ui, -apple-system, sans-serif', '"Segoe UI Variable Display", "Segoe UI", system-ui, sans-serif'],
    technical: ['Bahnschrift, "DIN Alternate", "Segoe UI", system-ui, sans-serif', 'Bahnschrift, "DIN Alternate", "Segoe UI", system-ui, sans-serif'],
    mono: ['"Cascadia Mono", Consolas, ui-monospace, monospace', '"Cascadia Mono", Consolas, ui-monospace, monospace'],
  };

  const DEFAULT = { mode: 'auto', accent: 'green', custom: '#16a35a', ambiance: 'paper', icons: 'outline', logo: 'classic', corners: 'round', density: 'comfortable', font: 'system' };

  // Styles prêts à l'emploi : chaque réglage, sauf la couleur libre
  const PRESETS = {
    prima: { ...DEFAULT },
    office: { mode: 'auto', accent: 'blue', ambiance: 'slate', icons: 'outline', logo: 'classic', corners: 'soft', density: 'compact', font: 'system' },
    neon: { mode: 'dark', accent: 'teal', ambiance: 'black', icons: 'color', logo: 'badge', corners: 'pill', density: 'comfortable', font: 'system' },
    retro: { mode: 'light', accent: 'orange', ambiance: 'paper', icons: 'outline', logo: 'trident', corners: 'square', density: 'compact', font: 'mono' },
    candy: { mode: 'light', accent: 'pink', ambiance: 'neutral', icons: 'emoji', logo: 'badge', corners: 'pill', density: 'comfortable', font: 'system' },
    night: { mode: 'dark', accent: 'indigo', ambiance: 'slate', icons: 'duo', logo: 'outline', corners: 'soft', density: 'comfortable', font: 'technical' },
  };
  for (const p of Object.values(PRESETS)) delete p.custom;

  const isHex = v => typeof v === 'string' && /^#[0-9a-f]{6}$/i.test(v);

  // Réglages lus (stockage local, ancienne version…) → réglages valides, complétés par défaut
  function normalize(pref) {
    const p = pref && typeof pref === 'object' ? pref : {};
    const out = {};
    for (const [k, allowed] of Object.entries(OPTIONS)) out[k] = allowed.includes(p[k]) ? p[k] : DEFAULT[k];
    out.custom = isHex(p.custom) ? p.custom.toLowerCase() : DEFAULT.custom;
    return out;
  }

  // Style prêt à l'emploi correspondant exactement aux réglages, sinon null (« personnalisé »)
  function presetOf(pref) {
    const p = normalize(pref);
    return Object.keys(PRESETS).find(id => Object.entries(PRESETS[id]).every(([k, v]) => p[k] === v)) || null;
  }

  // ---------------------------------------------------------------- couleurs
  const rgb = hex => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));
  const toHex = c => '#' + c.map(v => Math.round(Math.max(0, Math.min(255, v))).toString(16).padStart(2, '0')).join('');
  const mix = (a, b, t) => toHex(rgb(a).map((v, i) => v + (rgb(b)[i] - v) * t));
  function luminance(hex) {
    const [r, g, b] = rgb(hex).map(v => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  }
  function contrast(a, b) {
    const [x, y] = [luminance(a), luminance(b)].sort((m, n) => n - m);
    return (x + 0.05) / (y + 0.05);
  }
  // Couleur libre : éclaircie ou assombrie jusqu'à rester lisible sur les cartes (contraste ≥ 3:1)
  function readable(hex, card) {
    const towards = luminance(card) > 0.5 ? '#000000' : '#ffffff';
    let c = hex;
    for (let t = 0.08; contrast(c, card) < 3 && t <= 1; t += 0.08) c = mix(hex, towards, t);
    return c;
  }

  /**
   * Variables CSS de l'apparence choisie.
   * @param {object} pref réglages (normalisés ou non)
   * @param {boolean} dark mode sombre effectif (réglage « auto » résolu par l'appelant)
   */
  function vars(pref, dark) {
    const p = normalize(pref);
    const n = AMBIANCES[p.ambiance][dark ? 'dark' : 'light'];
    const accent = p.accent === 'custom' ? readable(p.custom, n.card) : ACCENTS[p.accent][dark ? 1 : 0];
    const [font, display] = FONTS[p.font];
    const v = {};
    for (const [k, c] of Object.entries(n)) v['--' + k] = c;
    v['--led'] = accent;
    v['--led-soft'] = accent + '1f';
    v['--accent-tint'] = mix(n.card, accent, dark ? 0.18 : 0.12);
    v['--rk'] = String(CORNERS[p.corners]);
    v['--font'] = font;
    v['--display'] = display;
    return v;
  }

  // ---------------------------------------------------------------- logos (SVG 32×32)
  /**
   * @param {string} id logo
   * @param {{ink: string, bg: string, accent: string}} c couleurs (valeurs ou var(--…))
   * @param {boolean} [solid] version pour icône (zone de notification, barre des tâches) : toujours un fond plein,
   *   visible sur une barre des tâches claire comme sombre
   */
  function logo(id, c, solid = false) {
    const socket = (stroke, sw = 2) => `<rect x="8.5" y="12" width="15" height="9" rx="2.5" fill="none" stroke="${stroke}" stroke-width="${sw}"/><path d="M12.5 16.5h7" stroke="${stroke}" stroke-width="${sw}" stroke-linecap="round"/>`;
    let body;
    switch (id) {
      case 'badge':
        body = `<circle cx="16" cy="16" r="13.5" fill="${c.accent}"/>${socket('#ffffff')}`;
        break;
      case 'outline':
        body = `<rect x="4" y="4" width="24" height="24" rx="8" fill="${solid ? c.bg : 'none'}" stroke="${c.ink}" stroke-width="2.2"/>${socket(c.ink)}<circle cx="23" cy="9" r="3" fill="${c.accent}"${solid ? ` stroke="${c.bg}" stroke-width="1.2"` : ''}/>`;
        break;
      case 'trident':
        body = `<rect x="3" y="3" width="26" height="26" rx="8" fill="${c.ink}"/><g fill="none" stroke="${c.bg}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 9.5v12"/><path d="m13.6 11.8 2.4-2.6 2.4 2.6"/><path d="M16 19.2l-4.2-2.4v-2.2"/><path d="M16 17.4l4.2-1.9v-2.1"/></g><circle cx="16" cy="23.2" r="1.9" fill="${c.bg}"/><circle cx="23" cy="8.5" r="2.4" fill="${c.accent}"/>`;
        break;
      default: // classic
        body = `<rect x="3" y="3" width="26" height="26" rx="8" fill="${c.ink}"/>${socket(c.bg)}<circle cx="23" cy="8.5" r="2.4" fill="${c.accent}"/>`;
    }
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">${body}</svg>`;
  }

  return { ACCENTS, AMBIANCES, CATEGORY_COLORS, EMOJI, OPTIONS, PRESETS, DEFAULT, normalize, presetOf, vars, logo, contrast, readable, isHex };
});
