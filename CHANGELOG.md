# Journal des changements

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
