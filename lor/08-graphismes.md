# Charte graphique de GeoGame

## Références et échelle

- **Chootrain, de Strupf.** Référence principale pour le rapport pixels par objet et le thème industriel. Le jeu est une entrée *Steamy* au LOWREZJAM 2022, dont la règle était un écran de 64 × 64 pixels ou moins. Les budgets ci-dessous sont des hypothèses pour GeoGame. Les dimensions exactes du train de Strupf ne figurent pas dans sa fiche. [Chootrain](https://the-strupf.itch.io/chootrain) · [Règlement du LOWREZJAM 2022](https://itch.io/jam/lowrezjam-2022)
- **Pixel Dungeon de Watabou.** Référence pour les silhouettes compactes, le contraste local et la manière dont un objet se distingue du sol. [Site du jeu](https://pixeldungeon.watabou.ru/) · [Dépôt original de Watabou](https://github.com/watabou/pixel-dungeon)
- **Autres pistes LOWREZJAM.** *Legend of Xenia* illustre une carte d’exploration dans une vue de 64 × 64. *PRTs* donne une piste maritime dans la même contrainte. Observer l’espace laissé autour des repères et la lisibilité à taille réelle. [Sélection 64 × 64 sur itch.io](https://itch.io/games/tag-64x64/tag-lowrezjam) · [Legend of Xenia](https://baku.itch.io/legend-of-xenia) · [PRTs](https://lemonadode.itch.io/prts)

## Règles d’image proposées

- **Pixels natifs visibles.** Préparer une fenêtre témoin de 64 × 64 pour juger la densité d’une scène locale. La carte et l’interface de gestion ont leur propre espace. Vue fixe légèrement plongeante, relief 2,5D, coordonnées entières et tuiles de 8 × 8.
- **Vues et zoom.** Le détail et le territoire disposent chacun d’une représentation pixélisée. Le plan industriel utilise des tracés nets sur fond sombre. Les boutons choisissent entre les trois vues. La molette change seulement le grossissement de la vue active. Pour les deux vues pixélisées, utiliser le plus proche voisin et privilégier les facteurs entiers. [Règles et légende des trois vues](11-vues-du-terrain.md)
- **Une silhouette et un signe distinctif.** 3 à 5 couleurs opaques par petite forme, contours en pixels francs et lumière en haut à gauche. Fumée, eau ou activité en 2 à 3 images décalées d’un pixel entier. Sélection, fermeture et saturation ont aussi une forme ou un motif.
- **Palette de travail.** Mer profonde `#183735`, eau de surface `#336167`, terrain gris vert `#687451`, bois `#9C714C`, brique `#9B5541`, acier `#667A78`, chaux `#DDD2AA`, laiton `#D19B57`. Palette à ajuster une fois le premier lot réuni.
- **Interface.** Carte au centre, outils en barre basse et inspecteur à droite. Les informations longues restent aux panneaux. Les couches de flux s’affichent à la demande.

## Projection et emprise des grands formats

- **Tous les navires sont dessinés en vue orthographique de dessus.** La caméra est perpendiculaire au pont. La coque et les équipements sont lus en plan. Les embarcations fluviales suivent la même règle.
- **Les canons se lisent séparément des tourelles.** Donner une silhouette pleine à l’affût et réserver des cases à chaque tube et à l’espace entre les tubes. Les cales, passerelles et cuves donnent leur silhouette aux navires civils.
- **Gabarit d’essai ×3 par axe.** Les navires et bâtiments industriels ont neuf fois plus de cases par rapport au gabarit choisi. Le pixel natif garde sa taille commune. L’emprise des gros bâtiments peut couvrir plusieurs tuiles. Les bâtiments conservent leur relief 2,5D, avec cheminées, halles et zones de service lisibles.
- **Voir les six esquisses.** [Grands formats en vue Détail](../esquisses/grands-formats.html).

## Bibliothèque de formes et gabarits

Les tailles largeur × hauteur sont des gabarits de travail pour les sprites individuels de la vue 1, en pixels natifs. Lorsque deux tailles sont proposées, elles servent à comparer des variantes avant de retenir un gabarit. La molette conserve le sprite retenu. Un port ou une grande usine s’assemble à partir de petits modules.

- **Relief et forêt** (`W02`, `W03`, `W07`) — Tuile 8 × 8. Champs en deux lignes courtes. Arbres à pointe sombre, relief en marche claire et face sombre.
- **Voie et gare** (`I02`, `I03`) — Tronçon 8 × 8, deux filets et quelques traverses. Gare 10 × 7, toit oblong et quai fin parallèle au rail.
- **Locomotive à vapeur** (`O01`) — 8 × 5, variante 11 × 7. Avant court, chaudière en deux masses et cheminée. Wagon 5 × 4, chargement distinct par silhouette.
- **Camion et barge** (`O05`, `O06`) — 5 × 4 et 8 × 4. Une cabine séparée pour le camion. Une proue basse et un rectangle ouvert pour la barge.
- **Quai en bois** (`I04`) — Module 8 × 8, bord brun crénelé côté eau et quelques pieux. Les voies de fret aboutissent derrière.
- **Quai modernisé** (`I04`, `I05`) — Même ancrage. Maçonnerie claire, arête continue et grue à treillis. La version électrifiée ajoute un bras plus carré ou un petit portique et un boîtier de service. Si le courant tombe, arrêter le mouvement de la grue et afficher l’indicateur de panne.
- **Port de commerce** (`B27`) — Emprise recomposée par quai, entrepôt et grue. Grue simple 5 × 8, grue treillis 7 × 9. Caisses, fûts et sacs entre voie et mer.
- **Cargo** (`O07`, `O08`) — 42 × 21 dans l’essai. Pont observé de dessus, avec cales rectangulaires et passerelle à l’arrière. Distinguer les générations par la disposition des équipements de pont.
- **Cuirassé, escorteur et corvette** (`O12`, `O11`, `O19`) — Cuirassé effilé 68 × 20, vu de dessus avec trois tourelles et des paires de tubes espacées. Corvette 32 × 11, avec une seule tourelle avant. L’escorteur utilise une silhouette plus courte et plus étroite dans la même projection.
- **Pétrolier** (`O09`) — 48 × 21 à partir du gabarit proposé de 16 × 7. Cuves et conduites visibles en plan, passerelle en bout.
- **Dirigeable** (`O15`, `O16`) — 11 × 5, variante 15 × 7. Enveloppe allongée, empennage en deux pixels, nacelle sombre. L’ombre se dessine à part. Le mât se signale par un point d’accroche.
- **Mines et puits** (`B01` à `B03`) — emprise cible de 24 × 24 à partir du premier module de 8 × 8. Mine avec entrée sombre et chevalement triangulaire. Puits avec pompe ou derrick et une cuve rectangulaire.
- **Aciérie et ateliers** (`B12`, `B17`, `B19`) — 108 × 90 pour l’essai de site étendu. Aciérie à halles grises, façades basses, poutres métalliques et trois cheminées de brique. Atelier avec toit en dents de scie.
- **Centrales** (`B15`, `B16`) — 108 × 90 pour l’essai de la centrale à charbon. Centrale à charbon avec chaufferie, cheminée haute et parc à charbon. Hydraulique avec un barrage en travers de la rivière et un déversoir clair. Un tracé vers un poste électrique indique le raccordement.
- **Entrepôt portuaire** (`B24`) — 27 × 21 dans l’essai. Toit longitudinal, baies de chargement répétées et front de quai.
- **Villes et bâtiments de service** (`B31` à `B40`) — Modules 8 × 8 ou 10 × 9. Banque à entrée axiale, hôpital à deux ailes, école à toit rythmé, station d’eau avec bassins. Les quartiers se lisent par groupement.
- **Logos, biens et alertes** (`M12`, `O17`, `O18`) — 4 × 4 à 8 × 8. Caisse anguleuse, tonneau rond, tas irrégulier. Une identité d’entreprise conserve une silhouette de base et une couleur.

## Époque et premier lot

- **1900–1945, uchronie industrielle légère.** Bois sur quais anciens, briques, toits d’ateliers, chevalements, treillis rivetés, chaudières, réservoirs et mâts. La modernisation ajoute maçonnerie, béton, portiques, câbles et moteurs. L’inspiration Jules Verne passe notamment par les dirigeables, seuls engins aériens de GeoGame.
- **Éléments d’époque à montrer.** Caisses, sacs, palans et hangars. Écarter les conteneurs ISO omniprésents et les grues de porte-conteneurs contemporains.
- **Essais de lecture.** Comparer les navires et les grands sites industriels à 1× puis par agrandissement entier. La scène de 64 × 64 sert à juger une zone locale de la vue Détail. Plusieurs grands objets réunis occupent naturellement un espace plus large.

## Desserte, grandes grues et mouvement

- **Locomotive et wagons.** Dessins originaux en aplats francs et contours d’un pixel. La locomotive de 12 × 8 et les wagons de 9 × 8 sont assemblés bout à bout. Une rame de huit wagons atteint 84 pixels et peut traverser le cadre de 64 × 64 sans que les sprites soient réduits. Voie, auvent de gare et wagons reprennent la même densité. [Chootrain par Strupf](https://the-strupf.itch.io/chootrain) · [LOWREZJAM 2022](https://itch.io/jam/lowrezjam-2022)
- **Ponton et grues.** Un tablier répétable de 16 × 10 a les mêmes pixels à ses deux extrémités. Grande grue portuaire 22 × 27, grue de chantier 26 × 32, grue de chargement des wagons 26 × 22 à mât gris en treillis, flèche horizontale, chariot et crochet. La hauteur du sprite peut dépasser le tablier ou le pied de grue. L’ancrage au sol reste sur sa petite embase.
- **Flotte.** Le cuirassé effilé de 68 × 20 a un pont long et une proue nettement amincie. La corvette de 32 × 11 se reconnaît à sa seule tourelle avant. Les deux sont dessinés en plan strict, avec un pixel de séparation visible entre les tubes du cuirassé. [Photographie aérienne de l’USS Iowa, 1944](https://www.history.navy.mil/content/history/museums/nmusn/explore/photography/ships-us/ships-usn-i/uss-iowa-bb-61/80-g-421124.html) · [Plans de pont du National Maritime Museum](https://www.rmg.co.uk/collections/objects/rmgc-object-44850) · [Référence de sprites vus de dessus](https://falvey.itch.io/fleet-grid-battle-16-pixel-naval-grid-battle-kit)
- **Sites industriels étendus.** Gabarit de 108 × 90 et prise de vue plus haute, avec murs bas en brique et poutres métalliques. La tôle prend plusieurs nuances de gris. Quelques verrières carrées reprennent un verre industriel grisé. Les cheminées gardent leur brique. La centrale ajoute des cuves et des tuyaux dans l’esprit visuel d’une usine à gaz et conserve son parc à charbon. Le PNG est transparent en dehors du bâti et de son ombre légère.
- **Vapeur.** Douze grilles blanches de 28 × 24 suivent des volutes étirées qui s’amincissent et se dissipent. Des valeurs d’alpha par pixel donnent une queue plus légère. Les images successives se fondent sur un cycle de 4,2 s, commun aux cheminées, bateaux et locomotives. La couche peut être arrêtée pour inspecter les sprites ou suivre la préférence de réduction du mouvement.

[Planche de desserte et d’animations](../esquisses/desserte.html)

## Détail du terminal portuaire

- L’aciérie montre une façade basse et son pignon droit. Le toit gris a deux versants symétriques, un faîtage, des nervures et quelques verrières.
- La grue portuaire a un bras diagonal à treillis, une cabine et un contrepoids arrière. La petite cheminée émet un mince filet sombre.
- L’aire côté terre relie le ponton jointif au rail de chargement. Les cases accueillent caisses, poutres, charbon et minerai. Les groupes de silos distinguent le pétrole et les céréales. Les grues ferroviaires chargent les wagons depuis une flèche horizontale qui surplombe la voie terminée par une butée.
- Le fond gris de présentation aide à lire la vapeur. Les PNG de l’aciérie et du terminal restent transparents.

[Vue d’ensemble du terminal](../esquisses/terminal.html)
