// PrimaPorts — passerelle sûre entre l'interface et le processus principal.
'use strict';
const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('primaports', {
  getState: () => ipcRenderer.invoke('state'),
  refresh: () => ipcRenderer.invoke('refresh'),
  setCharger: w => ipcRenderer.invoke('set-charger', w),
  clearHistory: () => ipcRenderer.invoke('clear-history'),
  setOpenAtLogin: on => ipcRenderer.invoke('set-open-at-login', on),
  setTheme: colors => ipcRenderer.invoke('set-theme', colors),
  setAppIcon: pngs => ipcRenderer.invoke('set-app-icon', pngs),
  setLang: pref => ipcRenderer.invoke('set-lang', pref),
  setPref: (key, value) => ipcRenderer.invoke('set-pref', key, value),
  setName: (id, name) => ipcRenderer.invoke('set-name', id, name),
  setMuted: (id, on) => ipcRenderer.invoke('set-muted', id, on),
  dismissAdvice: key => ipcRenderer.invoke('dismiss-advice', key),
  restoreAdvice: () => ipcRenderer.invoke('restore-advice'),
  eject: id => ipcRenderer.invoke('eject', id),
  saveFile: (name, content, filters) => ipcRenderer.invoke('save-file', { name, content, filters }),
  reportContentHeight: h => ipcRenderer.send('content-height', h),
  onSnapshot: cb => ipcRenderer.on('snapshot', (_e, payload) => cb(payload)),
});
