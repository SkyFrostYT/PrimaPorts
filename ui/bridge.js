// PrimaPorts — passerelle entre l'interface et le programme Rust (Tauri).
// Expose la même API `window.primaports` que la version Electron : le reste de l'interface ne change pas.
(function () {
  'use strict';
  const T = window.__TAURI__;
  if (!T || window.primaports) return;
  const invoke = (cmd, args) => T.core.invoke(cmd, args);
  window.primaports = Object.freeze({
    getState: () => invoke('get_state'),
    refresh: () => invoke('refresh'),
    netStats: () => invoke('net_stats'),
    powerNow: () => invoke('power_now'),
    setOutput: (key, to) => invoke('set_output', { key, to: to || null }),
    setMeasured: (model, w) => invoke('set_measured', { model, w: w == null ? null : w }),
    setCharger: w => invoke('set_charger', { w }),
    clearHistory: () => invoke('clear_history'),
    setOpenAtLogin: on => invoke('set_open_at_login', { on: !!on }),
    setTheme: colors => invoke('set_theme', { colors: { bg: colors.bg || '', ink: colors.ink || '' } }),
    setAppIcon: pngs => invoke('set_app_icon', { pngs }),
    setLang: pref => invoke('set_lang', { pref }),
    setPref: (key, value) => invoke('set_pref', { key, value }),
    setName: (id, name) => invoke('set_name', { id, name }),
    setMuted: (id, on) => invoke('set_muted', { id, on: !!on }),
    dismissAdvice: key => invoke('dismiss_advice', { key }),
    restoreAdvice: () => invoke('restore_advice'),
    eject: id => invoke('eject', { id }),
    saveFile: (name, content, filters) => invoke('save_file', { name, content, filters }),
    reportContentHeight: h => { invoke('report_content_height', { h }).catch(() => {}); },
    onSnapshot: cb => { T.event.listen('snapshot', e => cb(e.payload)); },
    windowAction: action => invoke('window_action', { action }).catch(() => {}),
    setZoom: step => invoke('set_zoom', { step }),
  });
})();
