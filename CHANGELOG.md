# Journal des changements

## 2.3.0 — Écrans USB‑C : la bonne prise, et leur consommation

- **Écran USB‑C affiché en « DisplayPort » : corrigé.** Un écran portable (sans hub ni appareil USB) ne laisse aucune trace USB. Sur un PC portable, qui n'a presque jamais de prise DisplayPort, il est maintenant affiché en USB‑C : sur la seule prise USB‑C libre quand il n'y en a qu'une, sinon « par une des prises USB‑C ».
- **« Branché sur » dans la fiche d'un écran** : choisissez la prise (une prise USB‑C du PC, la station d'accueil, ou une prise DisplayPort / HDMI). PrimaPorts retient la **sortie vidéo** du PC (carte graphique et connecteur), qui mène toujours à la même prise : tout écran branché ensuite au même endroit est reconnu, et s'il y a une station sur cette prise, l'écran est rangé dans la station.
- **Apprentissage automatique** : quand un écran est reconnu sur un indice sûr (son hub, son Billboard), sa sortie vidéo est mémorisée. Un autre écran, sans aucune trace USB, branché plus tard sur la même prise est alors placé directement, même avec une station branchée à côté. Un choix fait par vous n'est jamais remplacé.
- Le hub générique d'un écran que vous désignez comme « branché directement » n'est plus pris pour une station d'accueil.
- Une station sur une prise USB‑A (DisplayLink) ne rend plus ambiguë la place d'un écran DisplayPort.
- **Consommation d'un écran** : un écran portable sans alimentation tire son courant du PC, et Windows ne donne pas cette puissance. Le bouton « Mesurer sa consommation » de sa fiche la mesure sur batterie, guidé pas à pas (avec l'écran, puis sans) : environ une minute et demie. Le résultat est retenu pour ce modèle d'écran, affiché dans sa fiche et compté dans la puissance de la prise et des appareils USB.

## 2.2.0 — Réseau en direct, écrans mieux placés

- **Débit en direct de toutes les connexions** : Ethernet (carte du PC, adaptateur ou station USB), Wi‑Fi, réseau mobile 4G/5G, partage de connexion d'un téléphone (USB ou Bluetooth). Chaque connexion affiche son débit reçu et envoyé, mis à jour chaque seconde, et sa fiche un graphique de la dernière minute avec la pointe.
- **Wi‑Fi** : nom du réseau, qualité du signal (en direct), norme (Wi‑Fi 4, 5, 6, 6E, 7), bande (2,4 / 5 / 6 GHz), canal et vitesses de liaison en réception et en envoi.
- Le partage de connexion USB d'un téléphone est nommé comme tel (au lieu de « Remote NDIS based Internet Sharing Device »).
- Le débit n'est relevé que fenêtre ouverte : fenêtre fermée, aucun coût. Wi‑Fi et 4G/5G n'envoient ni notification ni ligne de journal (ils vont et viennent seuls). Le nom du réseau Wi‑Fi est retiré des exports anonymes.
- **Correction : écran branché directement sur une prise USB‑C du PC rangé à tort dans la station d'accueil.** Le hub intégré à un écran est maintenant reconnu même quand sa puce est générique (appareil du fabricant de l'écran ou à son nom derrière le hub), et un écran n'est attribué à une prise ou à une station que sur un indice sûr. Sinon, sa fiche dit qu'il peut être sur la station ou directement sur le PC.
- Le modèle d'une station peut aussi être lu sur l'une de ses parties (« Dell Dock WD19 »).

## 2.1.0 — Stations d'accueil

- **Stations d'accueil reconnues** : docks USB‑C (Lenovo ThinkPad, Dell, HP, Anker, UGREEN, génériques…), stations USB DisplayLink, stations Thunderbolt, adaptateurs multiport USB‑C. La station apparaît comme un seul appareil (« ThinkPad USB-C Dock Gen2 » quand Windows donne le modèle, sinon « Station d'accueil USB‑C » avec son fabricant), avec un résumé (« 2 écrans · 3 appareils ») et la liste de ce qu'elle contient.
- Les appareils branchés sur une station (ou sur le hub intégré d'un écran) sont rangés juste en dessous, en retrait, avec « Branché sur : … » dans leur fiche.
- **Plusieurs écrans sur une même station** : ils sont tous rattachés à la prise USB‑C de la station (avant, un seul écran par prise, et aucun quand la station en portait deux).
- **Stations Thunderbolt 3** : leur contrôleur USB n'ajoute plus de fausses prises au PC ; leurs appareils, leurs écrans et leur carte réseau sont rattachés à la station.
- Une seule notification quand une station est branchée ou débranchée, au lieu d'une par appareil.
- Conseil adapté : un disque ralenti par la station est signalé comme tel, avec une prise USB 3 du PC à utiliser.
- Diagnostic : l'export JSON indique les prises qui appartiennent à une station Thunderbolt.

## 2.0.0 — Réécrit en Rust : PrimaPorts ne consomme presque plus rien

Même application, mêmes fonctions, mais un moteur entièrement nouveau.

Mesuré sur la même machine Windows (intégration continue, workflow `bench.yml`) :

| | 1.3.0 (Electron) | 2.0.0 (Rust) |
| --- | --- | --- |
| Fenêtre cachée : processus | 8 | **1** |
| Fenêtre cachée : mémoire privée | 329 Mo | **2,7 Mo** |
| Fenêtre cachée : processeur sur 30 s au repos | 172 ms | **0 ms** |
| Fenêtre ouverte : mémoire privée | 364 Mo | **106 Mo** |
| Une analyse (lancement compris) | 2,6 s | **44 ms** |
| Installeur | 107 Mo | **1,8 Mo** |
| Version portable | 97 Mo | **5,7 Mo** |

- **Plus d'Electron** : l'application est construite avec Tauri 2 et utilise le moteur web WebView2 déjà présent dans Windows, au lieu d'embarquer son propre Chromium. Installeur et programme beaucoup plus petits.
- **Plus de PowerShell ni de WMI** : toute la collecte (prises USB, vitesse, puissance, écrans et EDID, batterie, réseau filaire, disques, audio, Bluetooth) est faite en Rust en appelant directement Windows. Une analyse prend quelques dizaines de millisecondes au lieu de ~0,4 s, sans lancer aucun processus.
- **Aucune analyse inutile** : Windows prévient PrimaPorts à chaque branchement, passage secteur / batterie, câble réseau ou prise jack. Entre deux événements, PrimaPorts dort (contrôle de sécurité toutes les 30 s fenêtre ouverte, toutes les 5 min sinon).
- **Fenêtre fermée, mémoire rendue** : la fenêtre est détruite 30 s après avoir été cachée et recréée instantanément à la réouverture. Il ne reste près de l'horloge qu'un programme de quelques mégaoctets.
- Nouvelle barre de titre intégrée (réduire, agrandir, fermer), déplaçable, double-clic pour agrandir. Zoom `Ctrl +` / `Ctrl -` / `Ctrl 0` conservé.
- Éjection des disques USB faite directement par Windows (Configuration Manager), sans script intermédiaire.
- Données conservées : journal, réglages, surnoms, appareils silencieux, puissance du chargeur restent dans `%APPDATA%\PrimaPorts`.
- **Mise à jour depuis la 1.x** : désinstaller d'abord la 1.x. L'apparence choisie et le schéma du PC sont à refaire une fois.
- Pour les développeurs : `primaports-collect` (instantané JSON, `--bench`), `tools/compare.ps1` (comparaison avec l'ancien collecteur), `tools/measure.ps1` (mémoire et processeur), workflow `bench.yml` (1.3.0 contre 2.0.0).

## 1.3.0 — Conseils, schéma du PC, vos appareils

- **Conseils** (sous les prises, discrets et masquables) :
  - **appareil ralenti** : un SSD ou une clé compatible USB 3 qui tourne à 480 Mbit/s est signalé, avec la cause probable (prise USB 2, hub, câble ou adaptateur USB 2) et une prise libre plus rapide quand il y en a une. Idem pour un appareil 10 Gbit/s limité à 5 Gbit/s ;
  - **prise trop sollicitée** : quand les appareils d'une prise (via un hub non alimenté) demandent plus que ce qu'elle garantit, PrimaPorts conseille un hub alimenté ;
  - la pastille de la prise passe à l'orange, et la fiche de l'appareil reprend le conseil. Une notification le signale au branchement.
- **Schéma du PC** : nouvelle vue des prises (bouton à côté du compteur). On place une fois chaque prise sur son côté (gauche, droite, arrière, avant) par glisser-déposer ou au clavier ; les prises libres restent visibles, et les conseils indiquent « à droite », « à l'arrière »… Les prises HDMI, jack, Ethernet ou secteur placées restent affichées une fois débranchées.
- **Renommer un appareil** : depuis sa fiche ; le surnom s'affiche partout (liste, prises, journal, notifications) et le nom d'origine reste dans les détails.
- **Éjecter un disque USB** en toute sécurité depuis sa fiche. Si Windows refuse, PrimaPorts dit pourquoi (« Lightroom utilise encore ce disque »). Seul un disque listé par le collecteur peut être éjecté.
- **Couper les notifications d'un appareil** depuis sa fiche (ni notification Windows, ni bulle).
- **Paramètres** (menu **…** ou `Ctrl ,`), onglet à côté de l'apparence : notifications Windows (branchements, conseils), appareils silencieux, conseils affichés ou non, raccourci global, lancement au démarrage de Windows.
- **Raccourci global** pour afficher / cacher PrimaPorts depuis n'importe où : désactivé par défaut, au choix `Ctrl + Alt + P`, `Ctrl + Shift + P` ou `Alt + Shift + P` ; un raccourci déjà pris par un autre programme est signalé.
- Exports anonymes : les surnoms, les identifiants USB servant à l'éjection et les données de diagnostic qui désignent un appareil précis sont aussi retirés.
- Réglages vérifiés au chargement : un `settings.json` abîmé ou modifié à la main ne peut pas activer un raccourci arbitraire.

## 1.2.1 — Écrans USB‑C

- **Écran branché en USB‑C (DisplayPort alternatif)** : il est maintenant rattaché à sa prise USB‑C, qui n'apparaît plus comme libre (« USB‑C · DisplayPort par USB‑C »). PrimaPorts s'appuie sur le hub USB de l'écran (même fabricant) ou sur l'appareil « Billboard » qui annonce le mode DisplayPort ; avec un seul écran et un seul hub USB‑C, le lien est signalé comme « très probable ».
- **Écrans USB4 / Thunderbolt** reconnus comme tels et rattachés à leur prise USB‑C.
- **Écrans DisplayLink** (stations d'accueil USB) : ils étaient ignorés ; ils apparaissent maintenant, rattachés à la prise de l'adaptateur.
- **Puissance par prise** : chaque prise USB indique la puissance maximale demandée par ce qui y est branché. Les appareils branchés sur le hub d'un écran ou d'une station alimentés séparément ne comptent plus dans la consommation USB du PC.
- Une prise occupée seulement par un hub USB n'apparaît plus comme libre.
- **Réanalyser** (bouton ⟳, `F5`) affiche maintenant « Analyse terminée » avec le nombre d'appareils ; l'heure de la dernière analyse s'affiche au survol de « En direct ».
- **Diagnostic** : l'export JSON contient les données brutes des prises USB et des écrans, pour comprendre un cas non reconnu.
- Windows ne communique pas la puissance échangée en USB Power Delivery : la fiche d'un écran USB‑C l'explique.

## 1.2.0 — Personnalisation

- **Nouveau panneau « Personnaliser »** (bouton palette en haut à droite, ou menu **…**) ; chaque changement s'applique tout de suite et reste mémorisé.
- **Six styles prêts à l'emploi** : Prima (d'origine), Bureau, Néon, Rétro, Bonbon, Nuit.
- **Mode** clair, sombre ou automatique (suit Windows).
- **Couleur d'accent** : vert, bleu, indigo, violet, rose, rouge, orange, turquoise, ou n'importe quelle couleur (ajustée automatiquement pour rester lisible).
- **Ambiances** : Papier, Neutre, Ardoise, Noir absolu (idéal pour les écrans OLED). La barre de titre Windows suit le fond choisi.
- **Packs d'icônes** : Contour, Duo (teinté de l'accent), Couleurs (une couleur par type d'appareil), Emoji.
- **Packs de logo** : Classique, Pastille, Contour, Trident USB — repris pour l'icône près de l'horloge et dans la barre des tâches.
- **Forme et texte** : coins carrés à très ronds, densité confortable ou compacte, police Système, Technique ou Machine.
- Toutes les combinaisons de couleurs sont vérifiées par les tests pour rester lisibles (contraste).

## 1.1.2 — Sécurité et fiabilité

### Sécurité
- **Electron 44.7.2 → 44.12.0** : corrige les failles connues de la version précédente.
- **Liens externes limités à `https:`** : l'application ne peut plus ouvrir un fichier local ou un protocole capable de lancer un programme (`file:`, `ms-msdt:`…).
- **Navigation bloquée** : un fichier `.html` glissé sur la fenêtre n'est plus chargé à la place de l'interface.
- **PowerShell lancé par son chemin complet** (`System32\WindowsPowerShell\v1.0`) : un faux `powershell.exe` placé dans le dossier courant ne peut plus être exécuté.
- **Collecteur protégé contre la modification** : son code est rangé dans l'archive de l'application (intégrité vérifiée par Electron) et transmis directement à PowerShell. Les deux petits lanceurs restés sur disque sont comparés à leur copie de l'archive avant chaque démarrage ; s'ils diffèrent, l'analyse est bloquée.
- **Messages internes filtrés** : le processus principal n'accepte que les demandes venant de l'interface de PrimaPorts, et vérifie le nom de fichier proposé à l'export.
- **Exports CSV** : une cellule commençant par `=`, `+`, `-` ou `@` n'est plus interprétée comme une formule par Excel.

### Vie privée
- **Exports anonymes** (menu **…**) : retire le nom du PC, les numéros de série, les adresses MAC et Bluetooth, les noms des appareils Bluetooth et ceux des volumes.

### Fiabilité
- Une analyse bloquée (WMI qui ne répond plus…) est abandonnée au bout de 30 s et le collecteur redémarre ; avant, l'application restait figée sur « Analyse du PC… ».
- Plus de plantage si le collecteur s'arrête pendant une analyse ou si PowerShell est introuvable ; les redémarrages sont espacés (1 s, 2 s, 4 s… 30 s).
- Journal et réglages écrits de façon atomique : un arrêt brutal ne les efface plus.
- **Version portable** : « Lancer au démarrage de Windows » vise le vrai fichier `.exe` (et plus le dossier temporaire qui disparaît).
- Un clic sur l'icône près de l'horloge masque bien la fenêtre quand elle est au premier plan.
- Moins d'écritures disque sur batterie (une mesure de consommation retenue toutes les 2 minutes au plus).
- Le journal affiché ne grossit plus indéfiniment quand l'application tourne des semaines.

### Corrections
- Un appareil Bluetooth sans nom n'est plus présenté comme la source de toutes les sorties audio du PC ; les noms contenant `[ ]` sont gérés.
- **L'analyse entière échouait** quand Windows signale un écran branché par une connexion « autre » (machines virtuelles, certains adaptateurs DisplayLink ou écrans virtuels) : il est maintenant affiché comme sortie vidéo.
- Débit des prises USB 3 : « 5 Gbit/s ou plus » (ou « 10 Gbit/s ou plus » quand un appareil y fonctionne à cette vitesse), au lieu d'un « jusqu'à 5 Gbit/s » faux sur les prises rapides.

### Développement
- Tests automatiques (`npm test`) et intégration continue GitHub Actions sous Windows : tests, collecte réelle, construction de l'installeur et de la version portable.
