# Monde, acteurs et temps

La carte traduit des différences de ressources, de relief, d’accès et de souveraineté. Chaque entrée a un identifiant stable pour les liens.


## Relief et droits


<a id="W01"></a>

### W01 — Région

- Une unité de carte avec terrain, population, climat, gisements, routes et propriétaire politique. Les ressources et l’accès diffèrent au départ.
- **Lien** [W09](01-monde.md#W09) — contient les gisements
- **Lien** [W18](01-monde.md#W18) — fixe qui a droit d’agir
- **Lien** [W11](01-monde.md#W11) — peut accueillir une ville

<a id="W02"></a>

### W02 — Plaine

- Le terrain facile autorise des voies moins chères, des villes plus étendues et des terres mieux accessibles.
- **Lien** [I02](04-reseaux-et-objets.md#I02) — facilite le tracé
- **Lien** [W08](01-monde.md#W08) — accueille des cultures

<a id="W03"></a>

### W03 — Montagne

- Le relief concentre certains gisements, allonge les parcours et augmente coût et temps des travaux.
- **Lien** [I07](04-reseaux-et-objets.md#I07) — peut exiger un tunnel
- **Lien** [E05](07-evenements.md#E05) — peut interrompre les passages
- **Lien** [W09](01-monde.md#W09) — rend certains gisements attractifs

<a id="W04"></a>

### W04 — Fleuve

- Couloir navigable et réserve d’eau. Le débit dépend des saisons et rend certains franchissements coûteux.
- **Lien** [O06](04-reseaux-et-objets.md#O06) — permet la navigation fluviale
- **Lien** [B16](03-batiments.md#B16) — rend l’hydroélectricité possible
- **Lien** [I06](04-reseaux-et-objets.md#I06) — exige un pont pour le rail

<a id="W05"></a>

### W05 — Mer et littoral

- Les ports, zones de pêche et voies maritimes se partagent les mêmes accès à l’eau. La côte détermine les emplacements exploitables.
- **Lien** [B27](03-batiments.md#B27) — accueille les ports
- **Lien** [W10](01-monde.md#W10) — donne accès à la pêche
- **Lien** [I09](04-reseaux-et-objets.md#I09) — accueille les routes marchandes

<a id="W06"></a>

### W06 — Détroit et passage stratégique

- Raccourci maritime pouvant concentrer une grande part des échanges. Un voisin peut garantir le passage ou le restreindre.
- **Lien** [M16](05-mecanismes.md#M16) — devient objet de traité
- **Lien** [M17](05-mecanismes.md#M17) — peut subir une restriction
- **Lien** [M18](05-mecanismes.md#M18) — concentre la présence navale

<a id="W07"></a>

### W07 — Forêt

- La qualité et le renouvellement des boisements limitent la coupe. Le relief et le raccordement définissent le coût de sortie du bois.
- **Lien** [B05](03-batiments.md#B05) — fournit du bois
- **Lien** [E15](07-evenements.md#E15) — peut subir un incendie

<a id="W08"></a>

### W08 — Terres arables

- La fertilité et l’eau déterminent le rendement réel. Une terre agricole sert plusieurs cultures selon le climat.
- **Lien** [B07](03-batiments.md#B07) — favorise les grandes cultures
- **Lien** [B08](03-batiments.md#B08) — permet l’élevage
- **Lien** [E03](07-evenements.md#E03) — peut perdre du rendement

<a id="W09"></a>

### W09 — Gisement

- Stock souterrain, qualité, coût d’extraction et estimation. L’exploration améliore l’estimation puis l’exploitation réduit le stock accessible.
- **Lien** [B02](03-batiments.md#B02) — peut déclencher l’ouverture d’une mine
- **Lien** [E12](07-evenements.md#E12) — peut être découvert
- **Lien** [R02](02-ressources.md#R02) — peut contenir du pétrole

<a id="W10"></a>

### W10 — Zone de pêche et droits côtiers

- Les ressources halieutiques se renouvellent si les prises restent raisonnables. L’accès dépend des droits côtiers et des accords du scénario.
- **Lien** [B10](03-batiments.md#B10) — détermine les prises
- **Lien** [M16](05-mecanismes.md#M16) — permet de négocier l’accès
- **Lien** [E18](07-evenements.md#E18) — peut s’épuiser

<a id="W18"></a>

### W18 — Souveraineté et accès

- Un État décide des travaux chez lui. Propriété d’un quai, exploitation, transit et souveraineté sont des droits distincts.
- **Lien** [M09](05-mecanismes.md#M09) — permet le cofinancement étranger
- **Lien** [M20](05-mecanismes.md#M20) — règle les changements de territoire


## Habitants et acteurs


<a id="W11"></a>

### W11 — Ville industrielle

- Un bassin urbain demande du fret, de l’énergie et des services. Il grandit quand les emplois et l’offre de logements suivent. Une desserte régulière et effective augmente sa productivité locale.
- **Lien** [W12](01-monde.md#W12) — concentre la main-d’œuvre
- **Lien** [B39](03-batiments.md#B39) — reçoit des habitants
- **Lien** [B35](03-batiments.md#B35) — demande de la couverture médicale
- **Lien** [M27](05-mecanismes.md#M27) — gagne en productivité grâce à la desserte

<a id="W12"></a>

### W12 — Population et travailleurs

- Habitants et main-d’œuvre sont suivis par bassin, avec santé, emploi et qualification. La disponibilité borne production et travaux.
- **Lien** [M13](05-mecanismes.md#M13) — alimente emploi et migration
- **Lien** [M01](05-mecanismes.md#M01) — limite la production
- **Lien** [M24](05-mecanismes.md#M24) — affecte les services

<a id="W13"></a>

### W13 — Pays voisins

- Chaque bot a des priorités, des stocks, des entreprises et une tolérance au risque. Il négocie et construit en utilisant les règles communes.
- **Lien** [M15](05-mecanismes.md#M15) — évalue la confiance
- **Lien** [M16](05-mecanismes.md#M16) — négocie les traités
- **Lien** [M10](05-mecanismes.md#M10) — peut créer des entreprises

<a id="W14"></a>

### W14 — Maître du jeu

- Consulte l’état courant, explique un événement et propose des commandes. En Découverte, il peut éditer le scénario et revenir à un point de contrôle.
- **Lien** [M23](05-mecanismes.md#M23) — délègue ou exécute une commande
- **Lien** [M22](05-mecanismes.md#M22) — lit les causes de la partie
- **Lien** [W15](01-monde.md#W15) — change de mode

<a id="W19"></a>

### W19 — État joueur

- Fixe les budgets, les priorités publiques, la recherche, les accords et les missions navales. L’activité privée reste simulée.
- **Lien** [M07](05-mecanismes.md#M07) — arbitre le budget
- **Lien** [M14](05-mecanismes.md#M14) — finance la recherche
- **Lien** [M16](05-mecanismes.md#M16) — mène les négociations
- **Lien** [M18](05-mecanismes.md#M18) — confie les missions


## Temps et scénario


<a id="W15"></a>

### W15 — Partie, pause et reprise

- Jeu accélérable et pausable. Mode court autour de 30 minutes, bac à sable sans fin imposée et mode Découverte. La sauvegarde reprend stocks, ordres, météo et journal.
- **Lien** [W20](01-monde.md#W20) — charge la carte et les règles de départ
- **Lien** [M21](05-mecanismes.md#M21) — détermine les objectifs
- **Lien** [M22](05-mecanismes.md#M22) — conserve la chronologie

<a id="W16"></a>

### W16 — Climat, météo et saisons

- Saisons connues, événements variables selon latitude, relief et graine. Les bulletins préviennent une partie des risques.
- **Lien** [E01](07-evenements.md#E01) — peut produire une tempête
- **Lien** [E02](07-evenements.md#E02) — peut produire du gel
- **Lien** [B07](03-batiments.md#B07) — conditionne la récolte
- **Lien** [O15](04-reseaux-et-objets.md#O15) — borne les sorties

<a id="W17"></a>

### W17 — Information et visibilité

- Les informations locales sont fiables. Les stocks, routes et positions étrangères sont connus par partenaires, observations et bulletins datés.
- **Lien** [O15](04-reseaux-et-objets.md#O15) — élargit l’observation
- **Lien** [I13](04-reseaux-et-objets.md#I13) — transmet les rapports
- **Lien** [M16](05-mecanismes.md#M16) — peut partager des informations

<a id="W20"></a>

### W20 — Carte et positions de départ

- Point de départ possible en 1924 dans un estuaire fictif, avec Brumefort charbonnier, Montfer ferrifère et Riveclaire portuaire. Chaque pays a une voie non militaire vers ses objectifs.
- **Lien** [W01](01-monde.md#W01) — distribue les contraintes
- **Lien** [W13](01-monde.md#W13) — choisit les voisins
- **Lien** [M21](05-mecanismes.md#M21) — fixe les objectifs initiaux
- **Lien** [V04](11-vues-du-terrain.md#V04) — peut être lue dans trois vues choisies par le joueur

## Pays du bassin de départ


<a id="W21"></a>

### W21 — Brumefort

- Bassin charbonnier vieillissant. Les compagnies et ouvriers du rail ont du poids. Le pays peut s’enrichir en exportant le charbon ou monter en gamme avec l’acier. Il manque de fer et de quais de secours.
- **Lien** [R01](02-ressources.md#R01) — possède la ressource de départ
- **Lien** [B12](03-batiments.md#B12) — ambitionne de produire de l’acier
- **Lien** [W22](01-monde.md#W22) — doit obtenir du minerai
- **Lien** [W23](01-monde.md#W23) — a besoin de son accès maritime

<a id="W22"></a>

### W22 — Montfer

- Pays de montagne riche en fer et cuivre, avec des ateliers et des concessions ferroviaires. Un tunnel peut diversifier ses clients, tandis que des contrats longs sécurisent ses revenus.
- **Lien** [R06](02-ressources.md#R06) — exporte du fer
- **Lien** [R09](02-ressources.md#R09) — peut développer la transformation locale
- **Lien** [I07](04-reseaux-et-objets.md#I07) — peut créer un autre débouché
- **Lien** [W21](01-monde.md#W21) — est un acheteur important

<a id="W23"></a>

### W23 — Riveclaire

- État côtier, pêcheur et marchand, riche en ports et pauvre en matières premières industrielles. Son arbitrage oppose revenus de transit, indépendance du quai et rivalité navale.
- **Lien** [W06](01-monde.md#W06) — possède le passage stratégique du scénario
- **Lien** [B27](03-batiments.md#B27) — dépend de l’activité portuaire
- **Lien** [M09](05-mecanismes.md#M09) — peut rechercher du capital étranger
- **Lien** [M18](05-mecanismes.md#M18) — surveille le détroit
