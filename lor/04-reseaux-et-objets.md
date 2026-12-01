# Réseaux, ouvrages et objets

Un réseau relie des sites. Ses segments et ses nœuds mettent une limite commune aux cargaisons. Les objets affichés servent à lire ou à déplacer les flux.


## Réseaux et ouvrages


<a id="I01"></a>

### I01 — Route et piste

- Supporte les trajets locaux et le rabattement du fret. Les pistes sont moins chères, les routes aménagées plus fiables sous pluie.
- **Lien** [O05](04-reseaux-et-objets.md#O05) — transporte le fret routier
- **Lien** [B04](03-batiments.md#B04) — relie les carrières
- **Lien** [E04](07-evenements.md#E04) — peut être inondée

<a id="I02"></a>

### I02 — Chemin de fer

- Segment avec débit, pente, trajet, entretien et éventuel droit de passage. Doubler une voie améliore le débit si les nœuds suivent.
- **Lien** [I03](04-reseaux-et-objets.md#I03) — raccorde les gares
- **Lien** [I07](04-reseaux-et-objets.md#I07) — peut demander un tunnel
- **Lien** [O01](04-reseaux-et-objets.md#O01) — porte la traction vapeur
- **Lien** [T01](06-technologies.md#T01) — permet de le moderniser

<a id="I03"></a>

### I03 — Gare et triage

- Change les lots de mode ou de train. Un triage saturé retarde tous les flux qui partagent les mêmes créneaux.
- **Lien** [M02](05-mecanismes.md#M02) — limite le débit
- **Lien** [B24](03-batiments.md#B24) — reçoit les marchandises
- **Lien** [O03](04-reseaux-et-objets.md#O03) — assemble les wagons
- **Lien** [I18](04-reseaux-et-objets.md#I18) — utilise une petite grue de déchargement

<a id="I04"></a>

### I04 — Quai

- Emprise et accès nautique du poste à quai. Départ en bois, extension maçonnée et portée de grue accrue. Des pontons jointifs forment une aire de débarquement continue.
- **Lien** [B27](03-batiments.md#B27) — augmente la capacité du port
- **Lien** [I05](04-reseaux-et-objets.md#I05) — reçoit une grue
- **Lien** [E01](07-evenements.md#E01) — peut être fermé
- **Lien** [I16](04-reseaux-et-objets.md#I16) — peut être prolongé par un ponton jointif

<a id="I05"></a>

### I05 — Grue et manutention

- Capacité de chargement spécifique au fret. Variantes simple, treillis puis portique. Les grues électrifiées dépendent du réseau.
- **Lien** [I04](04-reseaux-et-objets.md#I04) — équipe le quai
- **Lien** [R05](02-ressources.md#R05) — peut consommer de l’électricité
- **Lien** [T03](06-technologies.md#T03) — améliore la cadence

<a id="I06"></a>

### I06 — Pont

- Relie deux rives, avec coût et charge admissible. Peut desservir route ou rail.
- **Lien** [I01](04-reseaux-et-objets.md#I01) — prolonge la route
- **Lien** [I02](04-reseaux-et-objets.md#I02) — prolonge le rail
- **Lien** [E04](07-evenements.md#E04) — peut couper l’accès

<a id="I07"></a>

### I07 — Tunnel et col aménagé

- Raccourci ferroviaire entre bassins. Le coût et le délai élevés se justifient par une voie plus directe ou plus sûre.
- **Lien** [W03](01-monde.md#W03) — franchit la montagne
- **Lien** [I02](04-reseaux-et-objets.md#I02) — ouvre une liaison
- **Lien** [E05](07-evenements.md#E05) — peut affecter les approches

<a id="I08"></a>

### I08 — Canal et écluse

- Rend des bassins navigables, avec largeur, saison et capacité d’éclusage. Le transit peut donner lieu à un péage.
- **Lien** [O06](04-reseaux-et-objets.md#O06) — rend le fret par barge possible
- **Lien** [M06](05-mecanismes.md#M06) — permet le péage
- **Lien** [E03](07-evenements.md#E03) — peut réduire le tirant d’eau

<a id="I09"></a>

### I09 — Route maritime ou fluviale

- Suite de ports et passages avec horaires, coûts, capacité de flotte, météo et accès. Une cargaison suit un trajet attribué.
- **Lien** [M02](05-mecanismes.md#M02) — porte les livraisons
- **Lien** [W06](01-monde.md#W06) — peut traverser un détroit
- **Lien** [M18](05-mecanismes.md#M18) — peut recevoir une escorte
- **Lien** [O07](04-reseaux-et-objets.md#O07) — utilise les lignes

<a id="I10"></a>

### I10 — Réseau électrique

- Connecte producteurs et consommateurs. Capacité limitée par tronçon et poste de distribution, avec priorités en cas de panne.
- **Lien** [R05](02-ressources.md#R05) — distribue l’électricité
- **Lien** [B15](03-batiments.md#B15) — reçoit la production thermique
- **Lien** [I05](04-reseaux-et-objets.md#I05) — alimente la manutention
- **Lien** [E17](07-evenements.md#E17) — peut connaître une panne

<a id="I11"></a>

### I11 — Adduction d’eau

- Répartit capacité, pertes et couverture entre quartiers et sites. Un raccordement n’augmente pas la production de la station.
- **Lien** [B36](03-batiments.md#B36) — dépend du traitement
- **Lien** [R28](02-ressources.md#R28) — distribue l’eau potable
- **Lien** [B35](03-batiments.md#B35) — alimente les hôpitaux

<a id="I12"></a>

### I12 — Assainissement

- Collecte les eaux usées et les achemine vers une station. La croissance incite à étendre la couverture et le débit.
- **Lien** [B37](03-batiments.md#B37) — nécessite une station
- **Lien** [W11](01-monde.md#W11) — protège les bassins urbains
- **Lien** [E14](07-evenements.md#E14) — réduit le risque sanitaire

<a id="I13"></a>

### I13 — Télégraphe et radio

- Diffusent les bulletins, avis de trafic et résultats d’observation. Les zones mal couvertes reçoivent des données plus anciennes.
- **Lien** [W17](01-monde.md#W17) — améliore la connaissance
- **Lien** [O15](04-reseaux-et-objets.md#O15) — transmet les observations
- **Lien** [T08](06-technologies.md#T08) — étend la couverture

<a id="I14"></a>

### I14 — Chenal, balises et brise-lames

- L’accès maritime fixe profondeur utile et robustesse du port. Dragage et balisage améliorent les possibilités de passage du scénario.
- **Lien** [B27](03-batiments.md#B27) — ouvre des accès
- **Lien** [O09](04-reseaux-et-objets.md#O09) — permet des navires à plus fort tirant d’eau
- **Lien** [E01](07-evenements.md#E01) — limite l’effet de la houle

<a id="I15"></a>

### I15 — Conduite pétrolière

- Transport spécialisé entre production, stockage et raffinage. Coût initial élevé pour un flux continu et un droit de passage explicite.
- **Lien** [B03](03-batiments.md#B03) — évacue le pétrole brut
- **Lien** [B14](03-batiments.md#B14) — alimente la raffinerie
- **Lien** [M16](05-mecanismes.md#M16) — peut nécessiter un accord


## Matériel roulant, maritime et aérien


<a id="O01"></a>

### O01 — Locomotive à vapeur

- Traction alimentée au charbon et en eau. Standard initial dans les bassins industriels, limitée par l’entretien et les pentes.
- **Lien** [R01](02-ressources.md#R01) — consomme du charbon
- **Lien** [I02](04-reseaux-et-objets.md#I02) — utilise le réseau ferré
- **Lien** [O03](04-reseaux-et-objets.md#O03) — tracte des wagons

<a id="O02"></a>

### O02 — Locomotive diesel

- Variante plus tardive suivant les recherches du scénario. Elle valorise les dépôts de liquide et le changement de filière énergétique.
- **Lien** [R04](02-ressources.md#R04) — consomme du gazole
- **Lien** [T04](06-technologies.md#T04) — permet son déploiement
- **Lien** [I02](04-reseaux-et-objets.md#I02) — utilise les voies existantes

<a id="O03"></a>

### O03 — Wagon de fret

- Variantes ouvert pour charbon et minerais, couvert pour sacs, plat pour pièces. Le mode choisit automatiquement une catégorie compatible.
- **Lien** [I03](04-reseaux-et-objets.md#I03) — utilise le triage
- **Lien** [M02](05-mecanismes.md#M02) — fournit la capacité du convoi
- **Lien** [R07](02-ressources.md#R07) — peut transporter l’acier

<a id="O04"></a>

### O04 — Wagon-citerne

- Matériel dédié aux liquides, contraint par les raccordements et les procédures du dépôt.
- **Lien** [R02](02-ressources.md#R02) — peut transporter du pétrole brut
- **Lien** [B26](03-batiments.md#B26) — exige un dépôt compatible

<a id="O05"></a>

### O05 — Camion

- Souple sur les trajets courts, assure les liaisons entre route, gare et usine. Le débit par véhicule reste inférieur au transport massifié.
- **Lien** [I01](04-reseaux-et-objets.md#I01) — dépend des routes
- **Lien** [I03](04-reseaux-et-objets.md#I03) — connecte le fret au rail
- **Lien** [R30](02-ressources.md#R30) — soutient l’entretien des pneus

<a id="O06"></a>

### O06 — Barge fluviale

- Fret pondéreux peu pressé. Utilise fleuves, canaux et ports adaptés.
- **Lien** [W04](01-monde.md#W04) — dépend du débit
- **Lien** [I08](04-reseaux-et-objets.md#I08) — utilise canaux et écluses
- **Lien** [R14](02-ressources.md#R14) — peut déplacer du bois

<a id="O07"></a>

### O07 — Cargo à vapeur

- Fret général ou vrac en lots. Cales, autonomie, charbon et durée de chargement bornent sa rotation.
- **Lien** [R01](02-ressources.md#R01) — utilise du charbon
- **Lien** [I09](04-reseaux-et-objets.md#I09) — parcourt le trajet
- **Lien** [B27](03-batiments.md#B27) — dépend du quai
- **Lien** [M05](05-mecanismes.md#M05) — peut honorer des commandes

<a id="O08"></a>

### O08 — Cargo diesel

- Cargo de même rôle avec coût, vitesse et autonomie distincts et réseau d’avitaillement différent.
- **Lien** [R04](02-ressources.md#R04) — consomme un carburant liquide
- **Lien** [T04](06-technologies.md#T04) — autorise son déploiement
- **Lien** [B26](03-batiments.md#B26) — organise l’avitaillement

<a id="O09"></a>

### O09 — Pétrolier

- Navire à cuves pour le brut ou une cargaison liquide compatible. Escales limitées par les terminaux et la profondeur.
- **Lien** [R02](02-ressources.md#R02) — transporte du brut
- **Lien** [B26](03-batiments.md#B26) — transborde aux dépôts
- **Lien** [I14](04-reseaux-et-objets.md#I14) — dépend du chenal

<a id="O10"></a>

### O10 — Chalutier

- Navire de capture. Rayon d’activité conditionné par le port d’attache, l’état de mer et les droits locaux.
- **Lien** [B10](03-batiments.md#B10) — rejoint le port de pêche
- **Lien** [W10](01-monde.md#W10) — exige l’accès à une zone
- **Lien** [R22](02-ressources.md#R22) — apporte les prises

<a id="O11"></a>

### O11 — Escorteur ou destroyer

- Petite unité militaire représentée par rôle et disponibilité. Escorte les convois selon une mission de jeu et un coût d’entretien.
- **Lien** [M18](05-mecanismes.md#M18) — peut protéger les navires marchands
- **Lien** [B29](03-batiments.md#B29) — se ravitaille en base
- **Lien** [O07](04-reseaux-et-objets.md#O07) — accompagne des cargos

<a id="O12"></a>

### O12 — Cuirassé

- Bâtiment de présence et de dissuasion, lent à financer, construire et entretenir. Sa disponibilité compte davantage que son nombre.
- **Lien** [B28](03-batiments.md#B28) — dépend du chantier naval
- **Lien** [M18](05-mecanismes.md#M18) — pèse sur les crises
- **Lien** [R07](02-ressources.md#R07) — concurrence les autres usages de l’acier

<a id="O13"></a>

### O13 — Croiseur

- Unité de présence sur des routes plus éloignées. Arbitre rayon de mission, entretien et coût politique.
- **Lien** [I09](04-reseaux-et-objets.md#I09) — patrouille une route
- **Lien** [B29](03-batiments.md#B29) — dépend d’une base
- **Lien** [M18](05-mecanismes.md#M18) — complète l’escorte

<a id="O14"></a>

### O14 — Remorqueur

- Service portuaire qui rend certaines manœuvres plus régulières. Peut réduire le temps passé au port par mauvais temps modéré.
- **Lien** [B27](03-batiments.md#B27) — soutient les opérations
- **Lien** [I04](04-reseaux-et-objets.md#I04) — augmente la disponibilité du quai

<a id="O15"></a>

### O15 — Dirigeable d’observation

- Éclaireur, relevés cartographiques et bulletins météorologiques. Le vent, les observations datées et le retour au mât bornent son efficacité.
- **Lien** [W17](01-monde.md#W17) — fournit de l’information
- **Lien** [B30](03-batiments.md#B30) — exige une base
- **Lien** [I13](04-reseaux-et-objets.md#I13) — transmet les rapports
- **Lien** [E01](07-evenements.md#E01) — peut rester au sol

<a id="O16"></a>

### O16 — Dirigeable de liaison

- Courrier, chercheurs ou pièces urgentes à faible volume. Le fret lourd reste l’affaire du rail et des navires.
- **Lien** [R26](02-ressources.md#R26) — peut livrer des pièces urgentes
- **Lien** [B30](03-batiments.md#B30) — exige deux points d’amarrage
- **Lien** [W16](01-monde.md#W16) — reste sensible au vent

<a id="O17"></a>

### O17 — Chargements et emballages d’époque

- Sacs, caisses, fûts et tas sont des unités visuelles modulaires. La caisse représente un lot de fret plutôt qu’une unité comptable imposée.
- **Lien** [B24](03-batiments.md#B24) — représente les réserves
- **Lien** [O07](04-reseaux-et-objets.md#O07) — montre le chargement
- **Lien** [I05](04-reseaux-et-objets.md#I05) — représente la manutention

<a id="O18"></a>

### O18 — Gabarit de signalisation

- Poteaux, signaux, lampes, bornes et balises marquent un état de route. Le panneau précise l’origine d’une restriction.
- **Lien** [I02](04-reseaux-et-objets.md#I02) — indique l’état ferroviaire
- **Lien** [I14](04-reseaux-et-objets.md#I14) — indique l’accès maritime
- **Lien** [M22](05-mecanismes.md#M22) — révèle les causes

## Pontons, grues et corvette

<a id="I16"></a>

### I16 — Ponton de débarquement modulaire

- Le tablier se raccorde bord à bord en modules de même largeur. Les grues et les caisses se posent sur des points d’ancrage du tablier. La longueur utile et le nombre de points de manutention déterminent le débit du débarquement.
- **Lien** [I04](04-reseaux-et-objets.md#I04) — prolonge l’aire de débarquement
- **Lien** [I05](04-reseaux-et-objets.md#I05) — reçoit la grande grue portuaire
- **Lien** [B27](03-batiments.md#B27) — étend le terminal marchand

<a id="I17"></a>

### I17 — Grue de chantier

- Grue à treillis pour les travaux de construction et de modernisation. Sa flèche passe au-dessus du chantier, à partir d’une petite embase.
- **Lien** [M25](05-mecanismes.md#M25) — équipe un chantier d’entretien ou de modernisation
- **Lien** [B19](03-batiments.md#B19) — utilise des pièces de l’atelier mécanique

<a id="I18"></a>

### I18 — Petite grue ferroviaire

- Petite grue près des voies qui décharge les wagons dans une zone de réception de gare ou de site industriel. La grue et la voie utilisée donnent le débit de transfert.
- **Lien** [I03](04-reseaux-et-objets.md#I03) — équipe le terminal ferroviaire
- **Lien** [M28](05-mecanismes.md#M28) — transfère les lots de charbon livrés par rail

<a id="O19"></a>

### O19 — Corvette

- Petit navire de présence locale, dessiné à la verticale avec une seule tourelle à l’avant. Il peut participer à une escorte. Le gabarit court distingue sa silhouette du cuirassé.
- **Lien** [M18](05-mecanismes.md#M18) — participe aux missions de présence ou d’escorte
- **Lien** [B29](03-batiments.md#B29) — rejoint une base pour l’entretien
