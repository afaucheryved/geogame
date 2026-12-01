# Les trois vues du terrain

La carte a deux commandes indépendantes. Les boutons **1 · Détail**, **2 · Territoire** et **3 · Plan** changent la représentation. La molette agrandit ou réduit la représentation active. Les vues 1 et 2 conservent leurs pixels natifs à tous leurs grossissements. La vue 3 garde ses tracés, ses hachures et ses symboles nets, à l’échelle d’un bassin ou d’un seul quai.

## Règles d’usage

- **Même endroit.** Proposer de conserver le centre et l’emprise visible lors d’un changement de vue, dans les limites du cadrage disponible. Une voie et son terminus restent au même endroit dans les trois représentations.
- **Même contenu quand on zoome.** Un train s’affiche comme sprite en vue 1. En vue 2, la molette agrandit la voie sans faire apparaître le train. La vue 3 conserve sa grammaire de plan quand on zoome jusqu’à une gare.
- **Lecture de la densité.** En vue 2, la continuité bâtie suffit à montrer l’étalement d’une ville. Plusieurs usines en activité peuvent produire quelques panaches de fumée regroupés. Les voies principales restent visibles, même lorsque les véhicules et sites isolés disparaissent.
- **Bateau dans le vide.** Au large, un navire connu et important garde un petit repère en vue 2. Proposition de symboles : losange bleu clair pour un marchand, triangle ocre pour un bâtiment militaire. Un clic ouvre la fiche. Dans une zone chargée comme un port, privilégier la lecture du groupe et de la liaison. Les règles de visibilité du jeu restent applicables.
- **Intérêt pour le rendu.** La molette peut réutiliser les mêmes tuiles, sprites et agrégats à un grossissement différent. Préparer séparément les couches de terrain et les objets dynamiques permet de charger ou redessiner la portion visible sans reconstruire la représentation à chaque cran.

## Légende proposée pour le plan industriel

Le plan évoque un dessin technique sur fond anthracite `#141A1E`. Les couleurs sont des propositions. Le trait, la forme et les hachures restent distinctifs avec les couleurs désactivées.

- **Zones industrielles.** Jaune ambre `#E5B85F`, aplat discret et hachures obliques. Un quartier avec aciérie et centrales se lit par son emprise.
- **Zones urbaines.** Bleu `#72B5EB`, aplat discret et trame fine sur l’emprise habitée.
- **Terrain neutre.** Aucun remplissage thématique. Limites et relief en lignes gris atténué `#768288` sur le fond sombre.
- **Frontières.** Rouge `#E47770`, fine bande hachurée qui suit le tracé de la frontière, lisible par-dessus les zones sans recouvrir le territoire entier.
- **Voies ferrées et gares.** Double trait clair ou traverses régulières, avec un carré au point de liaison.
- **Routes et carrefours.** Ligne continue gris clair, cercle vide au carrefour principal.
- **Voies maritimes et ports.** Tirets cyan `#71D0D0`, symbole d’ancre aux ports. Fleuves et canaux conservent leur tracé d’ouvrage.
- **Liaisons et aérodromes de dirigeables.** Pointillés violets `#B7A1E8`, mât dans un losange au point d’amarrage. Une base de dirigeables se repère par le mât et le hangar.
- **Superposition.** Afficher les surfaces en dessous, les voies au-dessus, puis les nœuds et leurs libellés. Un port ferroviaire montre le raccordement des deux réseaux.

## Une scène, trois lectures

À Riveclaire, les grues, entrepôts, trains et cargos s’observent en **Détail**. En **Territoire**, on lit la continuité entre les quartiers et le bassin industriel, la voie principale jusqu’au port et un repère de cargo dans le détroit. En **Plan**, le port devient un nœud entre rail et route maritime, les emprises industrielles et urbaines ressortent et la frontière se suit à grande distance comme de près. Passer de Territoire à Détail permet d’inspecter le train au même endroit.

## Fiches reliées dans le diagramme

<a id="V01"></a>

### V01 — Vue 1 · Détail

- Vue artistique en pixel art très basse définition. Chaque élément visible a son propre sprite. On observe trains, navires, bâtiments, grues et activité par site. Les navires sont dessinés en vue strictement verticale et les bâtiments industriels emploient des emprises plus grandes.
- **Lien** [O01](04-reseaux-et-objets.md#O01) — montre la locomotive individuellement
- **Lien** [O07](04-reseaux-et-objets.md#O07) — dessine le cargo à son emplacement
- **Lien** [B12](03-batiments.md#B12) — rend visible l’activité de l’aciérie
- **Lien** [I05](04-reseaux-et-objets.md#I05) — montre la manutention au quai

<a id="V02"></a>

### V02 — Vue 2 · Territoire

- Vue d’ensemble pixélisée. Elle montre l’étalement bâti, les zones industrielles, les principales voies et des signes d’activité regroupés. Les bâtiments isolés, trains et coques individuelles sont masqués.
- **Lien** [W11](01-monde.md#W11) — montre l’étalement continu de la ville
- **Lien** [I02](04-reseaux-et-objets.md#I02) — garde les grandes voies ferrées
- **Lien** [I01](04-reseaux-et-objets.md#I01) — garde les routes structurantes
- **Lien** [V05](11-vues-du-terrain.md#V05) — conserve un repère pour les navires importants

<a id="V03"></a>

### V03 — Vue 3 · Plan industriel

- Dessin technique sombre à n’importe quel zoom, avec traits et hachures non pixelisés. Les surfaces, frontières, voies et nœuds ont des codes distincts.
- **Lien** [W18](01-monde.md#W18) — dessine les frontières et la souveraineté
- **Lien** [W11](01-monde.md#W11) — délimite les surfaces urbaines
- **Lien** [I02](04-reseaux-et-objets.md#I02) — trace le rail
- **Lien** [I01](04-reseaux-et-objets.md#I01) — trace les routes
- **Lien** [I03](04-reseaux-et-objets.md#I03) — marque les gares
- **Lien** [I09](04-reseaux-et-objets.md#I09) — trace la voie maritime
- **Lien** [B27](03-batiments.md#B27) — marque les ports et leurs raccordements
- **Lien** [B30](03-batiments.md#B30) — marque les mâts et hangars de dirigeables

<a id="V04"></a>

### V04 — Sélecteur de vue et grossissement

- Les trois modes se choisissent par boutons. La molette change le grossissement de la carte active. Aucun seuil de zoom ne transforme la vue 2 en vue 1 ni la vue 3 en rendu pixelisé.
- **Lien** [V01](11-vues-du-terrain.md#V01) — ouvre le détail par action explicite
- **Lien** [V02](11-vues-du-terrain.md#V02) — ouvre la représentation agrégée par action explicite
- **Lien** [V03](11-vues-du-terrain.md#V03) — ouvre le plan à son grossissement courant

<a id="V05"></a>

### V05 — Repère maritime prioritaire

- Pictogramme ou point avec code couleur pour un mouvement important dans un espace peu chargé. Il indique une position connue et une catégorie, avec une fiche accessible.
- **Lien** [O07](04-reseaux-et-objets.md#O07) — peut signaler un cargo au large
- **Lien** [O12](04-reseaux-et-objets.md#O12) — peut signaler un bâtiment militaire
- **Lien** [W17](01-monde.md#W17) — dépend des informations dont dispose le joueur
