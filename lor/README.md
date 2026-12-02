# Lore et catalogue de GeoGame

GeoGame se déroule entre **1900 et 1945**, dans un monde industriel légèrement uchronique. Un pays se développe quand il relie ses ressources aux bonnes usines et aux bons débouchés. Son influence tient aux contrats, aux financements et à l’accès aux passages. La flotte protège ou conteste ces accès. Les dirigeables apportent une information et des liaisons légères.

**[Ouvrir le diagramme interactif](diagramme.html).** Chercher une fiche ou suivre une chaîne. Les flèches montrent les relations directes depuis la fiche sélectionnée et vers elle.

## Fiches éditables

- [01 · Monde, acteurs, pays et temps](01-monde.md)
- [02 · Ressources, biens et services](02-ressources.md)
- [03 · Bâtiments, ateliers, ports et établissements](03-batiments.md)
- [04 · Réseaux, ouvrages et objets mobiles](04-reseaux-et-objets.md)
- [05 · Mécanismes, économie et diplomatie](05-mecanismes.md)
- [06 · Technologies, adoption et modernisation](06-technologies.md)
- [07 · Événements et crises](07-evenements.md)
- [08 · Charte pixel art et description des futurs sprites](08-graphismes.md)
- [09 · Skills et outils de dessin par cellules](09-outils-pixel.md)
- [10 · Chaînes et situations de jeu](10-chaines.md)
- [11 · Vues du terrain et légende du plan industriel](11-vues-du-terrain.md)

## Modifier le lore

- Chaque fiche commence par un titre `### ID — Intitulé` précédé de son ancre HTML. Les préfixes sont `W` pour le monde, `R` pour les ressources, `B` pour les bâtiments, `I` pour les infrastructures, `O` pour les objets, `M` pour les mécanismes, `T` pour les technologies, `E` pour les événements et `V` pour les vues de la carte.
- Les lignes `- **Lien** [ID](fichier.md#ID) — effet` sont dirigées. Exemple dans la fiche de la mine, le lien vers le charbon veut dire « fournit du charbon ». Les liens entrants apparaissent automatiquement dans le diagramme.
- Pour ajouter une fiche, reprendre l’ossature d’une fiche du même fichier, choisir un ID libre, puis ajouter son rôle et ses relations. Garder les IDs quand les intitulés évoluent. Modifier les parcours dans `10-chaines.md` de la même façon.
- Régénérer le diagramme depuis la racine du projet avec `python3 lor/diagramme/generer.py`. Le script vérifie les identifiants, les liens et les parcours. Le fichier HTML s’ouvre localement et sans réseau. Les fiches Markdown restent les sources.

## Points de départ à discuter

- **À garder.** L’époque industrielle, le pixel art très basse définition, la logistique physique, la diplomatie commerciale, les entreprises autonomes, la possibilité de reprendre une partie, la guerre surtout navale et les dirigeables.
- **Hypothèses.** Trois pays fictifs, un estuaire comme premier terrain, des réserves par site, des ordres par lot et des accords par infrastructure. Les valeurs d’exemple et les gabarits servent à comparer des choix.
- **Choix à mûrir.** Le détail des recettes et des unités, la place du temps réel, la liberté du privé, la fréquence des crises, l’échelle de l’annexion et la définition d’une réussite courte.

- [Agriculture et défense côtière](12-agriculture-defense-cotiere.md) : extension de la Version 1, fret agricole et canon ferroviaire.
