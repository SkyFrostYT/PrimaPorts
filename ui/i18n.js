// PrimaPorts — textes et mise en forme, en français et en anglais.
// Partagé par l'interface (window.I18N) et le processus principal (require) : notifications, menu de l'icône.
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.I18N = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  const STRINGS = {
    fr: {
      locale: 'fr-FR',
      'app.tagline': 'Ports actifs du PC',
      'bar.live': 'En direct', 'bar.liveTitle': 'Mise à jour en temps réel', 'bar.analyzing': 'Analyse du PC…',
      'bar.refresh': 'Réanalyser (F5)', 'bar.more': "Plus d'options", 'bar.themeLight': 'Thème clair', 'bar.themeDark': 'Thème sombre',
      'menu.export': 'Exporter', 'menu.csv': 'Tableur (.csv)', 'menu.json': 'Données (.json)', 'menu.txt': 'Rapport texte (.txt)',
      'menu.copy': 'Copier le rapport', 'menu.login': 'Lancer au démarrage de Windows',
      'menu.customize': 'Personnaliser l’apparence…', 'bar.customize': 'Personnaliser l’apparence',
      'style.title': 'Personnaliser', 'style.subtitle': 'Les changements s’appliquent tout de suite.', 'style.close': 'Fermer',
      'style.presets': 'Styles prêts à l’emploi', 'style.customized': 'Style personnalisé',
      'style.preset.prima': 'Prima', 'style.preset.prima.d': 'Le style d’origine',
      'style.preset.office': 'Bureau', 'style.preset.office.d': 'Bleu sur ardoise, compact',
      'style.preset.neon': 'Néon', 'style.preset.neon.d': 'Noir absolu et couleurs vives',
      'style.preset.retro': 'Rétro', 'style.preset.retro.d': 'Orange, police machine, coins carrés',
      'style.preset.candy': 'Bonbon', 'style.preset.candy.d': 'Rose, emoji, tout en rondeur',
      'style.preset.night': 'Nuit', 'style.preset.night.d': 'Indigo sur ardoise sombre',
      'style.mode': 'Mode', 'style.mode.auto': 'Automatique', 'style.mode.light': 'Clair', 'style.mode.dark': 'Sombre',
      'style.accent': 'Couleur d’accent', 'style.accent.green': 'Vert', 'style.accent.blue': 'Bleu', 'style.accent.indigo': 'Indigo',
      'style.accent.violet': 'Violet', 'style.accent.pink': 'Rose', 'style.accent.red': 'Rouge', 'style.accent.orange': 'Orange',
      'style.accent.teal': 'Turquoise', 'style.accent.custom': 'Couleur libre',
      'style.ambiance': 'Ambiance', 'style.ambiance.paper': 'Papier', 'style.ambiance.paper.d': 'Gris chaud, doux pour les yeux',
      'style.ambiance.neutral': 'Neutre', 'style.ambiance.neutral.d': 'Gris purs', 'style.ambiance.slate': 'Ardoise', 'style.ambiance.slate.d': 'Gris bleuté',
      'style.ambiance.black': 'Noir absolu', 'style.ambiance.black.d': 'Blanc pur ou noir profond (écrans OLED)',
      'style.icons': 'Pack d’icônes', 'style.icons.outline': 'Contour', 'style.icons.outline.d': 'Traits fins, sobre',
      'style.icons.duo': 'Duo', 'style.icons.duo.d': 'Teinté de la couleur d’accent', 'style.icons.color': 'Couleurs',
      'style.icons.color.d': 'Une couleur par type d’appareil', 'style.icons.emoji': 'Emoji', 'style.icons.emoji.d': 'Ludique',
      'style.logo': 'Pack de logo', 'style.logo.hint': 'Utilisé aussi pour l’icône près de l’horloge et dans la barre des tâches.',
      'style.logo.classic': 'Classique', 'style.logo.badge': 'Pastille', 'style.logo.outline': 'Contour', 'style.logo.trident': 'Trident USB',
      'style.shape': 'Forme et texte', 'style.corners': 'Coins', 'style.corners.square': 'Carrés', 'style.corners.soft': 'Doux',
      'style.corners.round': 'Arrondis', 'style.corners.pill': 'Très ronds', 'style.density': 'Densité',
      'style.density.comfortable': 'Confortable', 'style.density.compact': 'Compacte', 'style.font': 'Police',
      'style.font.system': 'Système', 'style.font.technical': 'Technique', 'style.font.mono': 'Machine',
      'style.reset': 'Revenir au style d’origine', 'style.done': 'Terminé',
      'menu.anonymize': 'Exports anonymes', 'menu.anonymizeHint': 'Retire le nom du PC, les numéros de série, les adresses MAC et Bluetooth, les noms des appareils Bluetooth et des volumes',
      'menu.switchLang': 'Switch to English',
      'ports.title': 'Prises du PC', 'ports.used': '{n} prise USB utilisée sur {total}', 'ports.usedMany': '{n} prises USB utilisées sur {total}',
      'ports.none': 'Aucune prise utilisée', 'ports.noneHint': 'Branchez un appareil : sa prise apparaîtra ici.',
      'ports.dpAlt': 'DisplayPort par USB‑C', 'ports.hub': 'Hub USB', 'ports.unknown': 'Appareil USB',
      'bar.lastScan': 'dernière analyse à {time}',
      'ev.scanned': 'Analyse terminée', 'ev.scannedOne': '{n} appareil connecté · {time}', 'ev.scannedMany': '{n} appareils connectés · {time}',
      'port.dp-usb4': 'DisplayPort (USB4 / Thunderbolt)', 'port.usb-display': 'Écran USB (DisplayLink)',
      'info.note.usbc-dp-alt': 'Branché en DisplayPort par cette prise USB‑C (mode alternatif)',
      'info.note.usbc-dp-probable': 'Très probablement branché en DisplayPort par cette prise USB‑C (mode alternatif)',
      'info.note.usbc-usb4': 'DisplayPort transporté par USB4 / Thunderbolt sur cette prise USB‑C',
      'info.supply': 'Alimentation', 'info.supply.usbc-pd': 'Un écran portable sans alimentation tire son courant du PC : Windows ne donne pas cette puissance, mais PrimaPorts la mesure sur batterie (bouton ci-dessous). Un écran branché sur secteur ne consomme rien sur le PC, et peut même le recharger par USB‑C : c’est alors visible dans le panneau Alimentation.',
      'info.byHub': 'fournie par le hub, qui a sa propre alimentation',
      'info.portPower': 'Puissance de la prise (max déclaré)',
      'ports.wireless': 'Sans fil', 'ports.many': '{n} appareils', 'ports.toBattery': '{w} W vers la batterie', 'ports.ac': 'Secteur',
      'ports.analog': 'Audio analogique', 'ports.wired': 'Réseau filaire', 'ports.videoOut': 'Sortie vidéo',
      'dev.title': 'Appareils connectés · {n}', 'dev.search': 'Rechercher', 'dev.searchLabel': 'Rechercher un appareil',
      'dev.details': 'Détails de {name}', 'dev.empty': 'Rien de branché', 'dev.emptyHint': 'Branchez un appareil : il apparaîtra ici.',
      'dev.noResult': 'Aucun résultat', 'dev.noResultHint': 'Rien ne correspond à « {q} ».', 'dev.maxPower': 'Puissance maximale déclarée',
      'dev.battery': "Batterie de l'appareil", 'dev.error': 'Analyse impossible',
      'err.collector-timeout': 'Windows met trop de temps à répondre ; le collecteur redémarre.',
      'err.collector-stopped': 'Le collecteur s’est arrêté ; il redémarre.',
      'err.collector-unavailable': 'Le collecteur démarre ou redémarre ; réessayez dans quelques secondes.',
      'err.collector-unreadable': 'Réponse illisible du collecteur.',
      'err.collector-tampered': 'Les fichiers de PrimaPorts ont été modifiés : analyse bloquée par sécurité. Réinstallez l’application.',
      'power.title': 'Alimentation', 'power.onAC': 'Sur secteur', 'power.charging': 'Sur secteur · en charge', 'power.onBattery': 'Sur batterie',
      'power.drawCap': 'consommés par le PC en ce moment (mesure réelle)', 'power.measuring': 'Mesure en cours…',
      'power.estCap': 'tirés du chargeur en ce moment (estimation)', 'power.of': 'sur {w} W',
      'power.chargeCap': 'entrent dans la batterie (recharge seule)', 'power.fullCap': 'Batterie pleine : la recharge est au repos.',
      'power.hint': "Pour connaître la consommation du PC, débranchez le chargeur une dizaine de secondes : PrimaPorts la mesure et s'en sert ensuite comme estimation sur secteur.",
      'power.pc': 'PC ≈ {w} W', 'power.recharge': 'Recharge {w} W', 'power.margin': 'Marge {w} W',
      'power.charger': 'Chargeur', 'power.chargerMax': '{w} W max', 'power.edit': 'Modifier', 'power.set': 'Indiquer sa puissance',
      'power.unplugged': 'Débranché', 'power.rechargeRow': 'Recharge batterie', 'power.idle': 'Au repos',
      'power.pcRow': 'PC (estimé)', 'power.measuredOn': 'mesuré sur batterie, {when}', 'power.notMeasured': 'Pas encore mesuré',
      'power.usbRow': 'Appareils USB (max déclaré)', 'power.battery': 'Batterie', 'power.energy': 'Énergie stockée',
      'power.voltage': 'Tension', 'power.runtime': 'Autonomie estimée', 'power.chargerInput': 'Puissance du chargeur en watts',
      'power.save': 'OK', 'power.cancel': 'Annuler', 'power.range': 'Puissance attendue entre 5 et 300 W.',
      'log.title': 'Activité', 'log.clear': 'Effacer', 'log.empty': 'Branchez ou débranchez un appareil : il apparaîtra ici.',
      'ev.added': 'Branché', 'ev.removed': 'Débranché', 'ev.exported': 'Exporté', 'ev.copied': 'Rapport copié', 'ev.clipboard': 'Presse-papiers',
      'cat.storage': 'Stockage', 'cat.display': 'Écran', 'cat.keyboard': 'Clavier', 'cat.mouse': 'Souris', 'cat.gamepad': 'Manette', 'cat.audio': 'Audio',
      'cat.camera': 'Caméra', 'cat.phone': 'Téléphone', 'cat.network': 'Réseau', 'cat.printer': 'Imprimante', 'cat.power': 'Alimentation',
      'cat.usb': 'Périphérique',
      'name.charger': 'Chargeur secteur', 'name.usbTether': 'Partage de connexion du téléphone (USB)',
      'name.dock': 'Station d’accueil USB‑C', 'name.dockUsb': 'Station d’accueil USB', 'name.dockTb': 'Station d’accueil Thunderbolt',
      'name.adapter': 'Adaptateur multiport USB‑C', 'cat.dock': 'Station d’accueil', 'port.thunderbolt': 'Thunderbolt',
      'info.dock': 'Branché sur', 'info.contents': 'Contenu', 'info.controller': 'Contrôleur USB',
      'info.note.usbc-dock': 'Relié à la station d’accueil (DisplayPort par USB‑C)',
      'info.note.dock-tb': 'Relié à la station d’accueil Thunderbolt',
      'info.note.usbc-or-dock': 'En DisplayPort, sur la station d’accueil ou directement sur le PC : Windows ne dit pas lequel. Indiquez-le dans « Branché sur » ci-dessous, PrimaPorts s’en souviendra.',
      'info.note.usbc-which': 'En DisplayPort par une des prises USB‑C du PC (mode alternatif) : Windows ne dit pas laquelle. Indiquez-la dans « Branché sur » ci-dessous, PrimaPorts s’en souviendra.',
      'info.note.usbc-dp-known': 'Branché en DisplayPort par cette prise USB‑C (sortie vidéo déjà reconnue)',
      'info.note.usbc-dp-user': 'Branché par cette prise USB‑C (indiqué par vous)',
      'info.note.pc-port': 'Branché sur une prise DisplayPort ou HDMI du PC (indiqué par vous)',
      'info.measured': 'Consommation mesurée', 'info.measuredValue': 'environ {w} W, tirés du PC (mesurée le {date})',
      'out.label': 'Branché sur', 'out.auto': 'Automatique (PrimaPorts devine)', 'out.port': 'Directement sur la prise {port}',
      'out.dock': 'La station d’accueil « {name} » ({port})', 'out.portDock': 'Directement sur la prise {port} : la « station » est le hub de l’écran',
      'out.other': 'Une prise DisplayPort ou HDMI du PC', 'out.help': 'Windows ne dit pas par quelle prise passe l’image : indiquez-la une fois, PrimaPorts la reconnaîtra ensuite pour tout écran branché au même endroit.',
      'act.measure': 'Mesurer sa consommation', 'act.remeasure': 'Mesurer à nouveau',
      'me.title': 'Consommation de {name}', 'me.intro': 'Windows ne donne pas la puissance qu’un écran tire du PC. PrimaPorts la mesure sur batterie : consommation du PC avec l’écran, puis sans. Comptez une minute et demie.',
      'me.step.battery': 'Sur batterie', 'me.step.with': 'Avec l’écran', 'me.step.without': 'Sans l’écran',
      'me.battery': 'Débranchez le chargeur du PC : Windows ne mesure la consommation que sur batterie.',
      'me.replug': 'Branchez l’écran pour commencer.', 'me.settle': 'Mesure dans un instant… Laissez le PC au repos.',
      'me.with': 'Mesure avec l’écran branché… Ne touchez à rien.', 'me.unplug': 'Débranchez maintenant l’écran (laissez le chargeur débranché).',
      'me.without': 'Mesure sans l’écran… Ne touchez à rien.', 'me.pc': 'Le PC consomme {w} W',
      'me.done': 'Votre écran consomme environ {w} W, tirés du PC.', 'me.none': 'L’écran ne tire presque rien du PC : il a sans doute sa propre alimentation.',
      'me.note': 'Mesure indicative : elle comprend le travail de la carte graphique pour cet écran. Vous pouvez rebrancher l’écran et le chargeur.',
      'me.fail': 'Windows ne donne pas la consommation de la batterie de ce PC : mesure impossible.', 'me.cancel': 'Annuler', 'me.close': 'Fermer',
      'dock.displays': '{n} écran', 'dock.displaysMany': '{n} écrans', 'dock.devices': '{n} appareil', 'dock.devicesMany': '{n} appareils',
      'dock.empty': 'Rien de branché dessus', 'dock.noPort': 'Prise Thunderbolt du PC',
      'port.n': ' n°{n}', 'port.power': "Prise d'alimentation", 'port.jack': 'Jack 3,5 mm', 'port.ethernet': 'Ethernet (RJ45)',
      'port.ethernet-usb': 'Ethernet (USB)', 'port.wifi': 'Wi‑Fi', 'port.cellular': 'Réseau mobile', 'port.usb-tether': 'Partage de connexion (USB)',
      'port.bluetooth-pan': 'Partage de connexion (Bluetooth)', 'port.wireless-display': 'Écran sans fil', 'port.video': 'Vidéo', 'port.ac': 'Secteur',
      'port.upTo': 'jusqu’à {v}', 'port.atLeast': '{v} ou plus',
      'info.port': 'Prise', 'info.speed': 'Vitesse négociée', 'info.power': 'Puissance demandée', 'info.powerValue': '{w} W max ({ma} mA sous 5 V)',
      'info.selfPowered': 'Alimentation propre (secteur ou batterie)', 'info.battery': 'Batterie', 'info.usbId': 'Identifiant',
      'info.functions': 'Fonctions', 'info.driver': 'Pilote', 'info.state': 'État', 'info.state.ok': 'Fonctionne correctement',
      'info.state.err': 'Erreur {n}', 'info.via': 'Via', 'info.capacity': 'Capacité', 'info.media': 'Type',
      'info.media.removable': 'Amovible', 'info.media.external': 'Disque externe', 'info.media.fixed': 'Fixe', 'info.serial': 'N° série',
      'info.volume': 'Volume {letter}', 'info.volumeValue': '{fs} · {free} libres sur {size} ({used} % utilisé)',
      'info.model': 'Modèle', 'info.diagonal': 'Diagonale', 'info.made': 'Fabriqué', 'info.madeValue': '{year}, semaine {week}',
      'info.note': 'Remarque', 'info.note.usbc-dp': 'Via la prise USB‑C (DisplayPort alternatif) ou un port DisplayPort',
      'info.btAddress': 'Adresse', 'info.audio': 'Audio', 'info.role': 'Rôle', 'info.role.in': 'Entrée (micro)', 'info.role.out': 'Sortie',
      'info.iface': 'Interface', 'info.mac': 'Adresse MAC', 'info.rate': 'Vitesse de la liaison',
      'info.ssid': 'Réseau Wi‑Fi', 'info.signal': 'Signal', 'info.signal.4': 'excellent', 'info.signal.3': 'bon', 'info.signal.2': 'moyen', 'info.signal.1': 'faible',
      'info.wifiGen': 'Norme', 'info.band': 'Bande', 'info.channel': 'Canal', 'info.txRate': 'Vitesse de la liaison (envoi)',
      'net.live': 'Débit en direct', 'net.down': 'Reçu', 'net.up': 'Envoyé', 'net.peak': 'Pointe sur une minute', 'net.wait': 'Mesure du débit…',
      'net.graph': 'Débit reçu et envoyé sur la dernière minute', 'info.charge': 'Recharge de la batterie',
      'info.charge.full': 'Batterie pleine, maintien', 'info.windowsId': 'Identifiant Windows',
      'size.units': ['o', 'Ko', 'Mo', 'Go', 'To'],
      'tray.open': 'Ouvrir PrimaPorts', 'tray.refresh': 'Réanalyser', 'tray.login': 'Lancer au démarrage de Windows', 'tray.quit': 'Quitter',
      'tray.tooltip': 'PrimaPorts — {n} port actif', 'tray.tooltipMany': 'PrimaPorts — {n} ports actifs',
      'notif.stillRunning': 'PrimaPorts reste actif', 'notif.stillRunningBody': 'Il continue de surveiller vos ports depuis la zone de notification.',
      'export.report': 'PrimaPorts — {name}', 'export.generated': 'Généré le {date}', 'export.ports': 'PRISES', 'export.free': 'libre',
      'export.devices': 'APPAREILS CONNECTÉS', 'export.power': 'ALIMENTATION', 'export.batteryAt': 'batterie {p} %',
      'export.recharge': 'Recharge : {w} W', 'export.draw': 'Consommation : {w} W', 'export.usb': 'Appareils USB (max déclaré) : {w} W',
      'export.cols': ['Appareil', 'Type', 'Marque', 'Prise', 'Vitesse', 'Puissance (W)', 'Batterie (%)', 'Identifiant'],
      'export.filter.csv': 'Tableur CSV', 'export.filter.json': 'Données JSON', 'export.filter.txt': 'Texte',
      'menu.settings': 'Paramètres…', 'bar.settings': 'Paramètres',
      'win.minimize': 'Réduire', 'win.maximize': 'Agrandir', 'win.close': 'Fermer (PrimaPorts reste près de l’horloge)',
      'tab.appearance': 'Apparence', 'tab.general': 'Paramètres',
      'set.notif': 'Notifications', 'set.notify': 'Notifications Windows', 'set.notify.d': 'Quand la fenêtre est cachée ou en arrière-plan.',
      'set.notifyPlug': 'Branchements et débranchements', 'set.notifyAdvice': 'Conseils (appareil ralenti, prise trop sollicitée)',
      'set.muted': 'Appareils silencieux', 'set.muted.none': 'Aucun. Coupez les notifications d’un appareil depuis sa fiche.', 'set.unmute': 'Réactiver',
      'set.advice': 'Conseils', 'set.advice.show': 'Afficher les conseils',
      'set.advice.d': 'Prise, câble ou hub qui ralentit un appareil ; prise qui doit fournir trop de courant.',
      'set.advice.restore': 'Réafficher les conseils masqués ({n})',
      'set.shortcut': 'Raccourci clavier', 'set.shortcut.on': 'Ouvrir PrimaPorts depuis n’importe où',
      'set.shortcut.d': 'Le raccourci affiche ou cache la fenêtre, même quand PrimaPorts est dans la zone de notification.',
      'set.startup': 'Démarrage',
      'err.shortcut-taken': 'Ce raccourci est déjà utilisé par un autre programme : choisissez-en un autre.',
      'err.eject-unknown': 'Ce disque n’est plus branché.', 'err.invalid-name': 'Nom trop long (60 caractères au plus).',
      'adv.title': 'Conseils', 'adv.dismiss': 'Masquer ce conseil',
      'adv.speed': 'Peut aller plus vite',
      'adv.speed.usb2-port': '{name} fonctionne à {rate} alors qu’il est compatible {cap} : la prise {port} est en USB 2.',
      'adv.speed.hub': '{name} fonctionne à {rate} alors qu’il est compatible {cap} : le hub sur lequel il est branché le ralentit.',
      'adv.speed.dock': '{name} fonctionne à {rate} alors qu’il est compatible {cap} : la station d’accueil le limite. Une prise USB 3 du PC lui ferait gagner du temps.',
      'adv.speed.cable': '{name} fonctionne à {rate} alors qu’il est compatible {cap} : le câble ou l’adaptateur est sans doute en USB 2.',
      'adv.speed.gen1': '{name} fonctionne à {rate} alors qu’il est compatible {cap} : la prise ou le câble le limitent.',
      'adv.speed.unknown': '{name} fonctionne à {rate} alors qu’il est compatible {cap}.',
      'adv.speed.better': 'À brancher plutôt sur la prise {port}.',
      'adv.power': 'Prise très sollicitée',
      'adv.power.text': 'Les appareils branchés sur {port} demandent jusqu’à {w} W, plus que les {max} W qu’elle garantit. Si l’un d’eux se déconnecte tout seul, utilisez un hub alimenté.',
      'act.rename': 'Renommer', 'act.rename.label': 'Nom de l’appareil', 'act.rename.reset': 'Nom d’origine',
      'act.save': 'OK', 'act.cancel': 'Annuler', 'act.mute': 'Couper les notifications', 'act.unmute': 'Réactiver les notifications',
      'act.eject': 'Éjecter', 'act.ejecting': 'Éjection…', 'dev.muted': 'Notifications coupées', 'info.originalName': 'Nom d’origine', 'info.advice': 'Conseil',
      'ej.ok': 'Peut être débranché', 'ej.okBody': '{name} peut être retiré en toute sécurité.', 'ej.busy': 'Éjection impossible',
      'ej.busyApp': '{app} utilise encore ce disque. Fermez-le puis réessayez.',
      'ej.busyAny': 'Un programme utilise encore ce disque. Fermez les fichiers ouverts puis réessayez.',
      'ej.gone': 'Le disque est déjà débranché.', 'ej.failed': 'Windows refuse d’éjecter ce disque pour le moment.',
      'map.list': 'Liste des prises', 'map.map': 'Schéma du PC', 'map.edit': 'Placer', 'map.done': 'Terminé',
      'map.left': 'Gauche', 'map.back': 'Arrière', 'map.right': 'Droite', 'map.front': 'Avant', 'map.unplaced': 'À placer',
      'map.hint': 'Glissez chaque prise sur le côté du PC où elle se trouve. Au clavier : flèches pour choisir le côté, Suppr pour la retirer.',
      'map.empty': 'Placez les prises de votre PC pour les retrouver d’un coup d’œil.', 'map.start': 'Placer les prises',
      'map.free': 'libre', 'map.short.power': 'Secteur', 'map.short.jack': 'Jack', 'map.short.ethernet': 'RJ45', 'map.short.video': 'Vidéo',
      'map.where.left': 'à gauche', 'map.where.back': 'à l’arrière', 'map.where.right': 'à droite', 'map.where.front': 'à l’avant',
    },
    en: {
      locale: 'en-US',
      'app.tagline': 'Active PC ports',
      'bar.live': 'Live', 'bar.liveTitle': 'Real-time updates', 'bar.analyzing': 'Scanning your PC…',
      'bar.refresh': 'Rescan (F5)', 'bar.more': 'More options', 'bar.themeLight': 'Light theme', 'bar.themeDark': 'Dark theme',
      'menu.export': 'Export', 'menu.csv': 'Spreadsheet (.csv)', 'menu.json': 'Data (.json)', 'menu.txt': 'Text report (.txt)',
      'menu.copy': 'Copy report', 'menu.login': 'Start with Windows',
      'menu.customize': 'Customize appearance…', 'bar.customize': 'Customize appearance',
      'style.title': 'Customize', 'style.subtitle': 'Changes apply right away.', 'style.close': 'Close',
      'style.presets': 'Ready-made styles', 'style.customized': 'Custom style',
      'style.preset.prima': 'Prima', 'style.preset.prima.d': 'The original look',
      'style.preset.office': 'Office', 'style.preset.office.d': 'Blue on slate, compact',
      'style.preset.neon': 'Neon', 'style.preset.neon.d': 'Pure black and bright colors',
      'style.preset.retro': 'Retro', 'style.preset.retro.d': 'Orange, typewriter font, square corners',
      'style.preset.candy': 'Candy', 'style.preset.candy.d': 'Pink, emoji, all rounded',
      'style.preset.night': 'Night', 'style.preset.night.d': 'Indigo on dark slate',
      'style.mode': 'Mode', 'style.mode.auto': 'Automatic', 'style.mode.light': 'Light', 'style.mode.dark': 'Dark',
      'style.accent': 'Accent color', 'style.accent.green': 'Green', 'style.accent.blue': 'Blue', 'style.accent.indigo': 'Indigo',
      'style.accent.violet': 'Violet', 'style.accent.pink': 'Pink', 'style.accent.red': 'Red', 'style.accent.orange': 'Orange',
      'style.accent.teal': 'Teal', 'style.accent.custom': 'Any color',
      'style.ambiance': 'Ambiance', 'style.ambiance.paper': 'Paper', 'style.ambiance.paper.d': 'Warm grey, easy on the eyes',
      'style.ambiance.neutral': 'Neutral', 'style.ambiance.neutral.d': 'Pure greys', 'style.ambiance.slate': 'Slate', 'style.ambiance.slate.d': 'Bluish grey',
      'style.ambiance.black': 'Pure black', 'style.ambiance.black.d': 'Pure white or deep black (OLED screens)',
      'style.icons': 'Icon pack', 'style.icons.outline': 'Outline', 'style.icons.outline.d': 'Thin lines, understated',
      'style.icons.duo': 'Duo', 'style.icons.duo.d': 'Tinted with the accent color', 'style.icons.color': 'Colors',
      'style.icons.color.d': 'One color per device type', 'style.icons.emoji': 'Emoji', 'style.icons.emoji.d': 'Playful',
      'style.logo': 'Logo pack', 'style.logo.hint': 'Also used for the tray icon and the taskbar.',
      'style.logo.classic': 'Classic', 'style.logo.badge': 'Badge', 'style.logo.outline': 'Outline', 'style.logo.trident': 'USB trident',
      'style.shape': 'Shape and text', 'style.corners': 'Corners', 'style.corners.square': 'Square', 'style.corners.soft': 'Soft',
      'style.corners.round': 'Rounded', 'style.corners.pill': 'Extra round', 'style.density': 'Density',
      'style.density.comfortable': 'Comfortable', 'style.density.compact': 'Compact', 'style.font': 'Font',
      'style.font.system': 'System', 'style.font.technical': 'Technical', 'style.font.mono': 'Typewriter',
      'style.reset': 'Back to the original style', 'style.done': 'Done',
      'menu.anonymize': 'Anonymous exports', 'menu.anonymizeHint': 'Removes the PC name, serial numbers, MAC and Bluetooth addresses, and Bluetooth device and volume names',
      'menu.switchLang': 'Passer en français',
      'ports.title': 'PC ports', 'ports.used': '{n} of {total} USB ports in use', 'ports.usedMany': '{n} of {total} USB ports in use',
      'ports.none': 'No port in use', 'ports.noneHint': 'Plug in a device: its port will show up here.',
      'ports.dpAlt': 'DisplayPort over USB‑C', 'ports.hub': 'USB hub', 'ports.unknown': 'USB device',
      'bar.lastScan': 'last scan at {time}',
      'ev.scanned': 'Scan complete', 'ev.scannedOne': '{n} connected device · {time}', 'ev.scannedMany': '{n} connected devices · {time}',
      'port.dp-usb4': 'DisplayPort (USB4 / Thunderbolt)', 'port.usb-display': 'USB display (DisplayLink)',
      'info.note.usbc-dp-alt': 'Connected as DisplayPort through this USB‑C port (alternate mode)',
      'info.note.usbc-dp-probable': 'Most likely connected as DisplayPort through this USB‑C port (alternate mode)',
      'info.note.usbc-usb4': 'DisplayPort carried over USB4 / Thunderbolt on this USB‑C port',
      'info.supply': 'Power', 'info.supply.usbc-pd': 'A portable display with no power supply draws its power from the PC: Windows does not report it, but PrimaPorts measures it on battery (button below). A mains-powered display draws nothing from the PC, and may even charge it over USB‑C: this then shows up in the Power panel.',
      'info.byHub': 'supplied by the hub, which has its own power',
      'info.portPower': 'Port power (declared max)',
      'ports.wireless': 'Wireless', 'ports.many': '{n} devices', 'ports.toBattery': '{w} W to the battery', 'ports.ac': 'Mains power',
      'ports.analog': 'Analog audio', 'ports.wired': 'Wired network', 'ports.videoOut': 'Video output',
      'dev.title': 'Connected devices · {n}', 'dev.search': 'Search', 'dev.searchLabel': 'Search for a device',
      'dev.details': '{name} details', 'dev.empty': 'Nothing plugged in', 'dev.emptyHint': 'Plug in a device: it will show up here.',
      'dev.noResult': 'No results', 'dev.noResultHint': 'Nothing matches “{q}”.', 'dev.maxPower': 'Maximum declared power',
      'dev.battery': 'Device battery', 'dev.error': 'Scan failed',
      'err.collector-timeout': 'Windows is taking too long to answer; the collector is restarting.',
      'err.collector-stopped': 'The collector stopped; it is restarting.',
      'err.collector-unavailable': 'The collector is starting; try again in a few seconds.',
      'err.collector-unreadable': 'Unreadable answer from the collector.',
      'err.collector-tampered': 'PrimaPorts files have been modified: scanning is blocked for safety. Please reinstall the app.',
      'power.title': 'Power', 'power.onAC': 'On AC power', 'power.charging': 'On AC power · charging', 'power.onBattery': 'On battery',
      'power.drawCap': 'used by the PC right now (measured)', 'power.measuring': 'Measuring…',
      'power.estCap': 'drawn from the charger right now (estimate)', 'power.of': 'of {w} W',
      'power.chargeCap': 'going into the battery (charging only)', 'power.fullCap': 'Battery full: charging is idle.',
      'power.hint': "To find out how much power your PC uses, unplug the charger for about ten seconds: PrimaPorts measures it and then uses it as an estimate on AC power.",
      'power.pc': 'PC ≈ {w} W', 'power.recharge': 'Charging {w} W', 'power.margin': 'Headroom {w} W',
      'power.charger': 'Charger', 'power.chargerMax': '{w} W max', 'power.edit': 'Edit', 'power.set': 'Set its wattage',
      'power.unplugged': 'Unplugged', 'power.rechargeRow': 'Battery charging', 'power.idle': 'Idle',
      'power.pcRow': 'PC (estimated)', 'power.measuredOn': 'measured on battery, {when}', 'power.notMeasured': 'Not measured yet',
      'power.usbRow': 'USB devices (declared max)', 'power.battery': 'Battery', 'power.energy': 'Stored energy',
      'power.voltage': 'Voltage', 'power.runtime': 'Estimated runtime', 'power.chargerInput': 'Charger wattage',
      'power.save': 'OK', 'power.cancel': 'Cancel', 'power.range': 'Expected between 5 and 300 W.',
      'log.title': 'Activity', 'log.clear': 'Clear', 'log.empty': 'Plug or unplug a device: it will show up here.',
      'ev.added': 'Plugged in', 'ev.removed': 'Unplugged', 'ev.exported': 'Exported', 'ev.copied': 'Report copied', 'ev.clipboard': 'Clipboard',
      'cat.storage': 'Storage', 'cat.display': 'Display', 'cat.keyboard': 'Keyboard', 'cat.mouse': 'Mouse', 'cat.gamepad': 'Controller', 'cat.audio': 'Audio',
      'cat.camera': 'Camera', 'cat.phone': 'Phone', 'cat.network': 'Network', 'cat.printer': 'Printer', 'cat.power': 'Power',
      'cat.usb': 'Device',
      'name.charger': 'AC charger', 'name.usbTether': 'Phone tethering (USB)',
      'name.dock': 'USB‑C dock', 'name.dockUsb': 'USB dock', 'name.dockTb': 'Thunderbolt dock',
      'name.adapter': 'USB‑C multiport adapter', 'cat.dock': 'Dock', 'port.thunderbolt': 'Thunderbolt',
      'info.dock': 'Plugged into', 'info.contents': 'Contents', 'info.controller': 'USB controller',
      'info.note.usbc-dock': 'Connected through the dock (DisplayPort over USB‑C)',
      'info.note.dock-tb': 'Connected through the Thunderbolt dock',
      'info.note.usbc-or-dock': 'Over DisplayPort, through the dock or straight into the PC: Windows does not say which. Set it in “Plugged into” below and PrimaPorts will remember.',
      'info.note.usbc-which': 'Over DisplayPort through one of the PC’s USB‑C ports (alternate mode): Windows does not say which. Set it in “Plugged into” below and PrimaPorts will remember.',
      'info.note.usbc-dp-known': 'Connected as DisplayPort through this USB‑C port (video output already recognized)',
      'info.note.usbc-dp-user': 'Connected through this USB‑C port (set by you)',
      'info.note.pc-port': 'Connected to a DisplayPort or HDMI port of the PC (set by you)',
      'info.measured': 'Measured consumption', 'info.measuredValue': 'about {w} W, drawn from the PC (measured on {date})',
      'out.label': 'Plugged into', 'out.auto': 'Automatic (PrimaPorts guesses)', 'out.port': 'Straight into the {port} port',
      'out.dock': 'The “{name}” dock ({port})', 'out.portDock': 'Straight into the {port} port: the “dock” is the display’s hub',
      'out.other': 'A DisplayPort or HDMI port of the PC', 'out.help': 'Windows does not say which port carries the picture: set it once and PrimaPorts will recognize it for any display plugged into the same place.',
      'act.measure': 'Measure its consumption', 'act.remeasure': 'Measure again',
      'me.title': '{name}: consumption', 'me.intro': 'Windows does not report the power a display draws from the PC. PrimaPorts measures it on battery: the PC’s consumption with the display, then without. It takes about a minute and a half.',
      'me.step.battery': 'On battery', 'me.step.with': 'With the display', 'me.step.without': 'Without the display',
      'me.battery': 'Unplug the PC’s charger: Windows only measures consumption on battery.',
      'me.replug': 'Plug the display in to start.', 'me.settle': 'Measuring in a moment… Leave the PC idle.',
      'me.with': 'Measuring with the display plugged in… Do not touch anything.', 'me.unplug': 'Now unplug the display (keep the charger unplugged).',
      'me.without': 'Measuring without the display… Do not touch anything.', 'me.pc': 'The PC draws {w} W',
      'me.done': 'Your display draws about {w} W from the PC.', 'me.none': 'The display draws almost nothing from the PC: it probably has its own power supply.',
      'me.note': 'Indicative measurement: it includes the graphics work for this display. You can plug the display and the charger back in.',
      'me.fail': 'Windows does not report this PC’s battery consumption: no measurement possible.', 'me.cancel': 'Cancel', 'me.close': 'Close',
      'dock.displays': '{n} display', 'dock.displaysMany': '{n} displays', 'dock.devices': '{n} device', 'dock.devicesMany': '{n} devices',
      'dock.empty': 'Nothing plugged in', 'dock.noPort': 'PC Thunderbolt port',
      'port.n': ' #{n}', 'port.power': 'Power input', 'port.jack': '3.5 mm jack', 'port.ethernet': 'Ethernet (RJ45)',
      'port.ethernet-usb': 'Ethernet (USB)', 'port.wifi': 'Wi‑Fi', 'port.cellular': 'Mobile network', 'port.usb-tether': 'Tethering (USB)',
      'port.bluetooth-pan': 'Tethering (Bluetooth)', 'port.wireless-display': 'Wireless display', 'port.video': 'Video', 'port.ac': 'Mains power',
      'port.upTo': 'up to {v}', 'port.atLeast': '{v} or more',
      'info.port': 'Port', 'info.speed': 'Negotiated speed', 'info.power': 'Requested power', 'info.powerValue': '{w} W max ({ma} mA at 5 V)',
      'info.selfPowered': 'Self-powered (mains or battery)', 'info.battery': 'Battery', 'info.usbId': 'Identifier',
      'info.functions': 'Functions', 'info.driver': 'Driver', 'info.state': 'Status', 'info.state.ok': 'Working properly',
      'info.state.err': 'Error {n}', 'info.via': 'Via', 'info.capacity': 'Capacity', 'info.media': 'Type',
      'info.media.removable': 'Removable', 'info.media.external': 'External drive', 'info.media.fixed': 'Fixed', 'info.serial': 'Serial number',
      'info.volume': 'Volume {letter}', 'info.volumeValue': '{fs} · {free} free of {size} ({used}% used)',
      'info.model': 'Model', 'info.diagonal': 'Diagonal', 'info.made': 'Manufactured', 'info.madeValue': '{year}, week {week}',
      'info.note': 'Note', 'info.note.usbc-dp': 'Through the USB‑C port (DisplayPort Alt Mode) or a DisplayPort port',
      'info.btAddress': 'Address', 'info.audio': 'Audio', 'info.role': 'Role', 'info.role.in': 'Input (microphone)', 'info.role.out': 'Output',
      'info.iface': 'Interface', 'info.mac': 'MAC address', 'info.rate': 'Link speed',
      'info.ssid': 'Wi‑Fi network', 'info.signal': 'Signal', 'info.signal.4': 'excellent', 'info.signal.3': 'good', 'info.signal.2': 'fair', 'info.signal.1': 'weak',
      'info.wifiGen': 'Standard', 'info.band': 'Band', 'info.channel': 'Channel', 'info.txRate': 'Link speed (upload)',
      'net.live': 'Live throughput', 'net.down': 'Received', 'net.up': 'Sent', 'net.peak': 'Peak over one minute', 'net.wait': 'Measuring throughput…',
      'net.graph': 'Received and sent throughput over the last minute', 'info.charge': 'Battery charging',
      'info.charge.full': 'Battery full, maintaining', 'info.windowsId': 'Windows identifier',
      'size.units': ['B', 'KB', 'MB', 'GB', 'TB'],
      'tray.open': 'Open PrimaPorts', 'tray.refresh': 'Rescan', 'tray.login': 'Start with Windows', 'tray.quit': 'Quit',
      'tray.tooltip': 'PrimaPorts — {n} active port', 'tray.tooltipMany': 'PrimaPorts — {n} active ports',
      'notif.stillRunning': 'PrimaPorts is still running', 'notif.stillRunningBody': 'It keeps watching your ports from the notification area.',
      'export.report': 'PrimaPorts — {name}', 'export.generated': 'Generated on {date}', 'export.ports': 'PORTS', 'export.free': 'free',
      'export.devices': 'CONNECTED DEVICES', 'export.power': 'POWER', 'export.batteryAt': 'battery {p}%',
      'export.recharge': 'Charging: {w} W', 'export.draw': 'Consumption: {w} W', 'export.usb': 'USB devices (declared max): {w} W',
      'export.cols': ['Device', 'Type', 'Brand', 'Port', 'Speed', 'Power (W)', 'Battery (%)', 'Identifier'],
      'export.filter.csv': 'CSV spreadsheet', 'export.filter.json': 'JSON data', 'export.filter.txt': 'Text',
      'menu.settings': 'Settings…', 'bar.settings': 'Settings',
      'win.minimize': 'Minimize', 'win.maximize': 'Maximize', 'win.close': 'Close (PrimaPorts stays in the notification area)',
      'tab.appearance': 'Appearance', 'tab.general': 'Settings',
      'set.notif': 'Notifications', 'set.notify': 'Windows notifications', 'set.notify.d': 'When the window is hidden or in the background.',
      'set.notifyPlug': 'Plugging and unplugging', 'set.notifyAdvice': 'Tips (slowed-down device, overloaded port)',
      'set.muted': 'Silenced devices', 'set.muted.none': 'None. Silence a device from its details.', 'set.unmute': 'Unsilence',
      'set.advice': 'Tips', 'set.advice.show': 'Show tips',
      'set.advice.d': 'A port, cable or hub slowing a device down; a port asked for too much power.',
      'set.advice.restore': 'Show hidden tips again ({n})',
      'set.shortcut': 'Keyboard shortcut', 'set.shortcut.on': 'Open PrimaPorts from anywhere',
      'set.shortcut.d': 'The shortcut shows or hides the window, even when PrimaPorts sits in the notification area.',
      'set.startup': 'Startup',
      'err.shortcut-taken': 'This shortcut is already used by another program: pick another one.',
      'err.eject-unknown': 'This drive is no longer plugged in.', 'err.invalid-name': 'Name too long (60 characters max).',
      'adv.title': 'Tips', 'adv.dismiss': 'Hide this tip',
      'adv.speed': 'Could be faster',
      'adv.speed.usb2-port': '{name} runs at {rate} although it supports {cap}: port {port} is USB 2.',
      'adv.speed.hub': '{name} runs at {rate} although it supports {cap}: the hub it is plugged into slows it down.',
      'adv.speed.dock': '{name} runs at {rate} although it supports {cap}: the dock limits it. A USB 3 port on the PC would make it faster.',
      'adv.speed.cable': '{name} runs at {rate} although it supports {cap}: the cable or adapter is probably USB 2.',
      'adv.speed.gen1': '{name} runs at {rate} although it supports {cap}: the port or the cable limits it.',
      'adv.speed.unknown': '{name} runs at {rate} although it supports {cap}.',
      'adv.speed.better': 'Better plug it into port {port}.',
      'adv.power': 'Port under strain',
      'adv.power.text': 'The devices on {port} ask for up to {w} W, more than the {max} W it guarantees. If one of them disconnects by itself, use a powered hub.',
      'act.rename': 'Rename', 'act.rename.label': 'Device name', 'act.rename.reset': 'Original name',
      'act.save': 'OK', 'act.cancel': 'Cancel', 'act.mute': 'Silence notifications', 'act.unmute': 'Unsilence notifications',
      'act.eject': 'Eject', 'act.ejecting': 'Ejecting…', 'dev.muted': 'Notifications silenced', 'info.originalName': 'Original name', 'info.advice': 'Tip',
      'ej.ok': 'Safe to unplug', 'ej.okBody': '{name} can be safely removed.', 'ej.busy': 'Cannot eject',
      'ej.busyApp': '{app} is still using this drive. Close it and try again.',
      'ej.busyAny': 'A program is still using this drive. Close any open files and try again.',
      'ej.gone': 'The drive is already unplugged.', 'ej.failed': 'Windows refuses to eject this drive for now.',
      'map.list': 'Port list', 'map.map': 'PC map', 'map.edit': 'Arrange', 'map.done': 'Done',
      'map.left': 'Left', 'map.back': 'Back', 'map.right': 'Right', 'map.front': 'Front', 'map.unplaced': 'To place',
      'map.hint': 'Drag each port to the side of the PC where it is. With the keyboard: arrows pick the side, Delete removes it.',
      'map.empty': 'Place your PC ports to find them at a glance.', 'map.start': 'Place the ports',
      'map.free': 'free', 'map.short.power': 'Power', 'map.short.jack': 'Jack', 'map.short.ethernet': 'RJ45', 'map.short.video': 'Video',
      'map.where.left': 'on the left', 'map.where.back': 'at the back', 'map.where.right': 'on the right', 'map.where.front': 'at the front',
    },
  };

  // Langue effective : réglage explicite, sinon langue du système (français si elle commence par « fr », anglais sinon)
  const resolve = (pref, systemLocale) => (pref === 'fr' || pref === 'en') ? pref : (/^fr/i.test(systemLocale || '') ? 'fr' : 'en');

  function create(lang) {
    const S = STRINGS[lang] || STRINGS.en;
    const t = (key, params) => {
      let s = S[key] ?? STRINGS.fr[key] ?? key;
      if (params && typeof s === 'string') s = s.replace(/\{(\w+)\}/g, (_, k) => (params[k] ?? ''));
      return s;
    };
    const num = (n, d = 1) => Number(n).toLocaleString(S.locale, { maximumFractionDigits: d });
    const size = bytes => {
      if (!bytes) return '';
      let v = bytes, i = 0;
      while (v >= 1000 && i < 4) { v /= 1000; i++; }
      return `${Number(v).toLocaleString(S.locale, { minimumFractionDigits: 1, maximumFractionDigits: 1 })} ${S['size.units'][i]}`;
    };
    const rate = mbps => mbps >= 1000 ? `${num(mbps / 1000)} Gbit/s` : `${num(mbps)} Mbit/s`;
    // Débit mesuré, en bits par seconde : « 850 kbit/s », « 12,4 Mbit/s »
    const bitrate = bps => {
      if (!(bps > 0)) return `0 kbit/s`;
      if (bps < 1e6) return `${num(bps / 1e3, bps < 1e4 ? 1 : 0)} kbit/s`;
      if (bps < 1e9) return `${num(bps / 1e6, bps < 1e8 ? 1 : 0)} Mbit/s`;
      return `${num(bps / 1e9, 2)} Gbit/s`;
    };
    const signal = v => `${v} % · ${t('info.signal.' + (v >= 80 ? 4 : v >= 60 ? 3 : v >= 40 ? 2 : 1))}`;
    const WIFI_IEEE = { 4: 'n', 5: 'ac', 6: 'ax', 7: 'be' };
    const usbGen = mbps => mbps >= 5000 ? 'USB 3' : mbps >= 480 ? 'USB 2.0' : 'USB 1.1';
    const speed = mbps => `${usbGen(mbps)} · ${rate(mbps)}`;

    // Nom d'une prise : « USB‑A 2.0 n°1 », « USB‑C », « HDMI », « Jack 3,5 mm »…
    function portLabel(p) {
      if (!p || !p.type) return '';
      const n = p.n ? t('port.n', { n: p.n }) : '';
      switch (p.type) {
        case 'usb-c': return 'USB‑C' + n;
        case 'usb-a': return (p.usb3 ? 'USB‑A 3' : 'USB‑A 2.0') + n;
        case 'hdmi': return 'HDMI';
        case 'dp': return 'DisplayPort';
        case 'dvi': return 'DVI';
        case 'vga': return 'VGA';
        case 'bluetooth': return 'Bluetooth';
        default: return t('port.' + p.type);
      }
    }
    // Windows ne dit pas si une prise USB 3 va jusqu'à 10 ou 20 Gbit/s : seul un appareil qui y tourne en
    // SuperSpeedPlus le révèle. On annonce donc un minimum plutôt qu'un maximum qui pourrait être faux.
    const portStandard = p => p.usb3
      ? `USB 3 · ${t('port.atLeast', { v: p.ssPlus ? '10 Gbit/s' : '5 Gbit/s' })}`
      : `USB 2.0 · ${t('port.upTo', { v: '480 Mbit/s' })}`;
    // Message lisible pour une erreur du moteur (codes « collector-… »), sinon le message brut
    const error = e => {
      const m = String((e && e.message) || e || '');
      const code = (m.match(/(collector|eject|shortcut|invalid)-[a-z]+/) || [])[0];
      return code ? t('err.' + code) : m;
    };
    const connLabel = c => ({ usb: 'USB', bluetooth: 'Bluetooth', 'bluetooth-le': 'Bluetooth LE', hdmi: 'HDMI', dp: 'DisplayPort', dvi: 'DVI', vga: 'VGA' }[c] || t('port.' + c));
    // Surnom choisi par l'utilisateur, sinon nom traduit (chargeur…) ou nom donné par Windows
    const deviceName = d => d.alias || (d.nameKey ? t('name.' + d.nameKey) : d.name);
    const originalName = d => d.nameKey ? t('name.' + d.nameKey) : d.name;

    /**
     * Conseil lisible : { title, text }.
     * @param {object} a conseil calculé par app/ports.js
     * @param {object} snap instantané (noms des appareils et des prises)
     * @param {(portId: string) => string} [where] emplacement d'une prise sur le PC (« côté droit »), si connu
     */
    function advice(a, snap, where) {
      const port = id => snap.ports.find(p => p.id === id);
      const place = p => p ? portLabel(p) + (where && where(p.id) ? ` (${where(p.id)})` : '') : '';
      if (a.kind === 'power') return { title: t('adv.power'), text: t('adv.power.text', { port: place(port(a.portRef)), w: num(a.watts), max: num(a.budgetW) }) };
      const d = snap.devices.find(x => x.id === a.deviceId);
      let text = t('adv.speed.' + a.cause, { name: d ? deviceName(d) : '', rate: rate(a.mbps), cap: rate(a.capableMbps), port: place(port(a.portRef)) });
      if (a.better && port(a.better)) text += ' ' + t('adv.speed.better', { port: place(port(a.better)) });
      return { title: t('adv.speed'), text };
    }
    const category = c => t('cat.' + c);

    // Lignes de détail d'un appareil : [libellé, valeur, police à chasse fixe ?]
    function infoRows(d, ports, devices) {
      const rows = [];
      if (d.alias) rows.push([t('info.originalName'), originalName(d)]);
      // Station d'accueil : ce qui est branché dessus ; appareil : la station (ou l'écran) qui le porte
      if (devices && d.category === 'dock') {
        const inside = devices.filter(x => x.dock === d.id).map(deviceName);
        rows.push([t('info.contents'), inside.length ? inside.join(' · ') : t('dock.empty')]);
      }
      const host = devices && d.dock ? devices.find(x => x.id === d.dock) : null;
      if (host) rows.push([t('info.dock'), deviceName(host)]);
      const port = ports && d.portRef ? ports.find(p => p.id === d.portRef) : null;
      if (port) rows.push([t('info.port'), `${portLabel(port)} (${port.display === d.id ? t('ports.dpAlt') : portStandard(port)})`]);
      if (port && port.watts && port.deviceId === d.id && port.display !== d.id) rows.push([t('info.portPower'), `${num(port.watts)} W`]);
      if (d.speedMbps) rows.push([d.category === 'network' ? t('info.rate') : t('info.speed'), d.portType && d.portType.startsWith('usb') ? speed(d.speedMbps) : rate(d.speedMbps)]);
      if (d.selfPowered) rows.push([t('info.power'), t('info.selfPowered')]);
      else if (d.watts != null && d.milliamps != null) rows.push([t('info.power'), t('info.powerValue', { w: num(d.watts), ma: d.milliamps }) + (d.poweredByHub ? ' · ' + t('info.byHub') : '')]);
      if (d.battery != null) rows.push([t('info.battery'), `${d.battery} %`]);
      const audio = [];
      for (const [k, v] of d.info || []) {
        switch (k) {
          case 'state': rows.push([t('info.state'), v === 'ok' ? t('info.state.ok') : t('info.state.err', { n: v })]); break;
          case 'capacity': rows.push([t('info.capacity'), size(v)]); break;
          case 'media': rows.push([t('info.media'), t('info.media.' + v)]); break;
          case 'volume': rows.push([t('info.volume', { letter: v.letter }), (v.label ? v.label + ' · ' : '') + t('info.volumeValue', {
            fs: v.fs, free: size(v.free), size: size(v.size), used: v.size ? Math.round(100 * (1 - v.free / v.size)) : '?' })]); break;
          case 'diagonal': rows.push([t('info.diagonal'), `${num(v)}"`]); break;
          case 'made': rows.push([t('info.made'), v.week && v.week < 54 ? t('info.madeValue', v) : String(v.year)]); break;
          case 'note': rows.push([t('info.note'), t('info.note.' + v)]); break;
          case 'role': rows.push([t('info.role'), t('info.role.' + v)]); break;
          case 'supply': rows.push([t('info.supply'), t('info.supply.' + v)]); break;
          case 'charge': rows.push([t('info.charge'), v === 'full' ? t('info.charge.full') : `${num(v)} W`]); break;
          case 'audio': audio.push(v); break;
          case 'via': if (!host) rows.push([t('info.via'), String(v)]); break;   // la station suffit
          case 'signal': rows.push([t('info.signal'), signal(v)]); break;
          // Wi‑Fi 6 sur la bande des 6 GHz : « Wi‑Fi 6E »
          case 'wifiGen': rows.push([t('info.wifiGen'), `Wi‑Fi ${v}${v === 6 && (d.info || []).some(([k, b]) => k === 'band' && b === '6') ? 'E' : ''}` + (WIFI_IEEE[v] ? ` (802.11${WIFI_IEEE[v]})` : '')]); break;
          case 'band': rows.push([t('info.band'), `${v === '2.4' ? num(2.4) : v} GHz`]); break;
          case 'txRate': rows.push([t('info.txRate'), rate(v)]); break;
          case 'measured': rows.push([t('info.measured'), t('info.measuredValue', { w: num(v.w), date: v.at ? new Date(v.at).toLocaleDateString(S.locale, { day: 'numeric', month: 'short' }) : '?' })]); break;
          default: rows.push([t('info.' + k), String(v), k === 'mac' || k === 'btAddress']);
        }
      }
      if (audio.length) rows.push([t('info.audio'), audio.join(' · ')]);
      rows.push([t('info.windowsId'), d.id, true]);
      return rows;
    }

    return { lang, locale: S.locale, t, num, size, rate, bitrate, signal, speed, portLabel, portStandard, connLabel, deviceName, originalName, category, infoRows, advice, error };
  }

  return { create, resolve, languages: ['fr', 'en'], keys: lang => Object.keys(STRINGS[lang] || {}) };
});
