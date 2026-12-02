# Esquisses pixel de GeoGame

[Ouvrir l’atelier](index.html) pour comparer les sprites à 1×, 2× ou 8× et changer les variantes dans la scène de 64 × 64.

[Voir les dix propositions réunies dans un bassin de 64 × 64](propositions.html).

[Voir la nouvelle planche des grands formats](grands-formats.html). Les navires y sont dessinés de dessus. Les bâtiments industriels et les navires ont un gabarit trois fois plus large et trois fois plus haut. Les anciens dessins de profil restent dans le lot de départ.

[Voir la planche de desserte](desserte.html) pour les trains modulaires, les pontons jointifs et la vapeur animée.

[Voir le terminal portuaire et sa desserte animée](terminal.html). Une voie relie le quai, le [puits de mine](desserte/chevalement-mine.txt) et la carrière équipée d’une [pelle à vapeur](desserte/pelle-vapeur.txt).

[Voir les premiers bâtiments et rues](bulding/README.md) du futur centre-ville.

## Le lot de départ

Les engins de ce premier lot sont de profil, légèrement vus du dessus. Les bâtiments utilisent des faces nettes et une lumière en haut à gauche. Contours encre, bois, acier, brique et laiton gardent la palette industrielle 1900–1945 de GeoGame. Les gabarits sont des essais pour la [vue Détail](../lor/11-vues-du-terrain.md#V01).

- **Rail** · [Locomotive A](ferroviaire/locomotive-a.txt), [Locomotive B](ferroviaire/locomotive-b.txt), [Wagon à charbon](ferroviaire/wagon-charbon.txt), [Voie ferrée](ferroviaire/rail-horizontal.txt), [Train de marchandises](ferroviaire/train-marchandises.txt), [Gare](ferroviaire/gare-marchandises.txt).
- **Navires et dirigeables** · [Cargo A](maritime/cargo-a.txt), [Cargo B](maritime/cargo-b.txt), [Cuirassé](maritime/cuirasse.txt), [Dirigeable](maritime/dirigeable.txt), [Mât de dirigeable](maritime/mat-dirigeable.txt).
- **Port** · [Quai en bois](port/quai-bois.txt), [Quai maçonné](port/quai-maconne.txt), [Grue simple](port/grue-simple.txt), [Grue à treillis](port/grue-treillis.txt), [Ponton avec grues](port/ponton-grues.txt).
- **Industrie** · [Aciérie](industrie/acierie.txt), [Centrale thermique](industrie/centrale-thermique.txt), [Entrepôt portuaire](industrie/entrepot.txt).
- **Terrain** · [Sol](terrain/sol.txt), [Mer](terrain/mer.txt), [Rivage](terrain/rivage.txt), [Route droite](terrain/route-droite.txt), [Carrefour](terrain/route-carrefour.txt).

## Modifier un essai

- Ouvrir le fichier `.txt`. Au-dessus de `---`, chaque lettre correspond à une couleur. En dessous, chaque caractère est un pixel. Le point `.` est transparent.
- Chaque fichier `*_1x.png` est l’export natif. Le fichier `*_view.png` est l’aperçu officiel du skill, avec grille grossie, fonds clair et sombre et silhouette.
- Garder les dimensions pour comparer deux variantes. Pour régénérer depuis la racine du projet, par exemple pour la locomotive A :

```bash
python3 -I esquisses/outils/grid.py render esquisses/ferroviaire/locomotive-a.txt esquisses/ferroviaire --size 8x5 --scale 12
```

Le moteur Grid requiert NumPy et Pillow. Une copie non modifiée de `grid.py` et sa licence MIT sont dans `outils/`. La planche HTML assemble et affiche les PNG déjà rendus. [Skill `junyudev/pixel-art`, révision `2ace363`](https://github.com/junyudev/pixel-art/tree/2ace363d12fb5109e0e4cae514d0aca61fba72ac/skills/pixel-art)

- [Agriculture et défense côtière](agriculture/README.md) : champ, élevage, batteuse à vapeur, canon ferroviaire et navires.
