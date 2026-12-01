# Ressources, marchandises et services

Les biens transportables suivent des lots et des réserves. Les unités, recettes et tailles des stocks sont des paramètres de scénario. Les services distribués dépendent directement d’un réseau.


## Énergie et services


<a id="R01"></a>

### R01 — Charbon

- Combustible en tonnes. Ressource bon marché quand une mine est raccordée, avec dépendance au rail, aux stocks et aux quais.
- **Lien** [B11](03-batiments.md#B11) — produit le coke
- **Lien** [B15](03-batiments.md#B15) — alimente les chaudières
- **Lien** [O01](04-reseaux-et-objets.md#O01) — alimente la traction à vapeur
- **Lien** [O07](04-reseaux-et-objets.md#O07) — alimente la navigation à vapeur

<a id="R02"></a>

### R02 — Pétrole brut

- Matière première en tonnes dont l’extraction et le raffinage sont distincts. Le coût augmente quand il faut l’importer ou le transborder.
- **Lien** [B14](03-batiments.md#B14) — doit être raffiné
- **Lien** [I15](04-reseaux-et-objets.md#I15) — circule dans les conduites
- **Lien** [O09](04-reseaux-et-objets.md#O09) — se transporte en pétrolier

<a id="R03"></a>

### R03 — Coke

- Intrant sidérurgique issu du charbon. Le rendement de la cokerie et les réserves sont visibles.
- **Lien** [B12](03-batiments.md#B12) — sert à la sidérurgie

<a id="R04"></a>

### R04 — Carburants liquides

- Famille de lots incluant gazole et mazout, séparables si le raffinage devient un enjeu. Chaque véhicule accepte le combustible prévu.
- **Lien** [B26](03-batiments.md#B26) — nécessite un stockage dédié
- **Lien** [O02](04-reseaux-et-objets.md#O02) — donne de l’autonomie
- **Lien** [O08](04-reseaux-et-objets.md#O08) — donne de l’autonomie
- **Lien** [M18](05-mecanismes.md#M18) — impose un coût à l’escorte

<a id="R05"></a>

### R05 — Électricité

- Capacité délivrée sur le réseau pendant une période. Une panne ou saturation réduit les services des sites raccordés.
- **Lien** [I10](04-reseaux-et-objets.md#I10) — suit les raccordements
- **Lien** [I05](04-reseaux-et-objets.md#I05) — augmente le débit des grues électriques
- **Lien** [B35](03-batiments.md#B35) — alimente les services
- **Lien** [B19](03-batiments.md#B19) — alimente les ateliers

<a id="R27"></a>

### R27 — Eau brute

- Eau de surface ou souterraine, saisonnière. L’irrigation et la consommation urbaine se disputent les prélèvements.
- **Lien** [B36](03-batiments.md#B36) — alimente la potabilisation
- **Lien** [B07](03-batiments.md#B07) — soutient l’irrigation
- **Lien** [E03](07-evenements.md#E03) — rend l’eau rare

<a id="R28"></a>

### R28 — Eau potable

- Service distribué, suivi par couverture et capacité. Les ruptures touchent ville, hôpital et production.
- **Lien** [W11](01-monde.md#W11) — améliore la couverture de la ville
- **Lien** [B35](03-batiments.md#B35) — assure le service médical
- **Lien** [I11](04-reseaux-et-objets.md#I11) — doit atteindre les usagers


## Minerais et matériaux


<a id="R06"></a>

### R06 — Minerai de fer

- Matière première en tonnes. Les bassins et la qualité du minerai rendent certains fournisseurs privilégiés.
- **Lien** [B12](03-batiments.md#B12) — doit atteindre l’aciérie
- **Lien** [M16](05-mecanismes.md#M16) — motive les accords d’approvisionnement

<a id="R07"></a>

### R07 — Acier

- Produit de l’aciérie, mesuré en tonnes. Les chantiers, pièces et commandes navales se disputent les stocks.
- **Lien** [B28](03-batiments.md#B28) — retarde ou accélère les navires
- **Lien** [B19](03-batiments.md#B19) — entre dans l’outillage
- **Lien** [I02](04-reseaux-et-objets.md#I02) — permet l’extension du rail
- **Lien** [M05](05-mecanismes.md#M05) — peut être livré à l’export

<a id="R08"></a>

### R08 — Minerai de cuivre

- Matière première moins abondante, transportée vers la fonderie.
- **Lien** [B13](03-batiments.md#B13) — doit être traité

<a id="R09"></a>

### R09 — Cuivre

- Conducteur employé pour les câbles, moteurs et équipements de transmission.
- **Lien** [I10](04-reseaux-et-objets.md#I10) — permet l’extension du réseau
- **Lien** [I13](04-reseaux-et-objets.md#I13) — équipe les communications
- **Lien** [B19](03-batiments.md#B19) — entre dans les moteurs

<a id="R10"></a>

### R10 — Phosphate

- Intrant minier pour les engrais. Les régions agricoles acheteuses peuvent être éloignées de la mine.
- **Lien** [B42](03-batiments.md#B42) — alimente la fabrication d’engrais

<a id="R11"></a>

### R11 — Engrais

- Améliore les rendements dans les terres appropriées, sous réserve d’eau et de transport.
- **Lien** [B07](03-batiments.md#B07) — améliore la récolte
- **Lien** [W08](01-monde.md#W08) — augmente la productivité accessible

<a id="R12"></a>

### R12 — Sable

- Produit local lourd et peu rentable à longue distance, employé pour le verre et la construction.
- **Lien** [B17](03-batiments.md#B17) — entre dans les matériaux
- **Lien** [B18](03-batiments.md#B18) — permet la verrerie

<a id="R13"></a>

### R13 — Pierre, calcaire et argile

- Matériaux de carrière, réunis en famille avec sous-types selon le gisement. Soutiennent la maçonnerie et la fabrication de liants.
- **Lien** [B17](03-batiments.md#B17) — alimente la briqueterie ou cimenterie
- **Lien** [I04](04-reseaux-et-objets.md#I04) — soutient les ouvrages de quai

<a id="R14"></a>

### R14 — Bois brut

- Stock coupé dans les forêts et livré par route, rail ou barge. Le renouvellement limite la production durable.
- **Lien** [B06](03-batiments.md#B06) — doit passer par la scierie

<a id="R15"></a>

### R15 — Planches

- Bois scié pour traverses, entrepôts, petites coques et premiers quais.
- **Lien** [I02](04-reseaux-et-objets.md#I02) — sert aux travaux ferroviaires
- **Lien** [I04](04-reseaux-et-objets.md#I04) — sert aux quais légers
- **Lien** [B24](03-batiments.md#B24) — entre dans les entrepôts

<a id="R24"></a>

### R24 — Briques, ciment et béton

- Famille de construction. Briques pour murs, ciment comme liant, béton pour ouvrages, modélisés à la précision requise par le scénario.
- **Lien** [I04](04-reseaux-et-objets.md#I04) — permet la modernisation
- **Lien** [B39](03-batiments.md#B39) — alimente le logement
- **Lien** [I06](04-reseaux-et-objets.md#I06) — soutient les ouvrages d’art

<a id="R25"></a>

### R25 — Verre

- Produit manufacturé pour bâtiments, instruments et contenants.
- **Lien** [B33](03-batiments.md#B33) — entre dans l’équipement du laboratoire
- **Lien** [B39](03-batiments.md#B39) — fournit des composants de construction

<a id="R26"></a>

### R26 — Outillage et pièces

- Lots de rails et pièces, moteurs et équipements, séparables après validation de la chaîne. Les ouvrages et véhicules en demandent pour fonctionner.
- **Lien** [B28](03-batiments.md#B28) — conditionne la construction navale
- **Lien** [I05](04-reseaux-et-objets.md#I05) — permet l’installation et la réparation de grues
- **Lien** [M25](05-mecanismes.md#M25) — entretient le réseau

<a id="R30"></a>

### R30 — Caoutchouc

- Produit préparé à partir du latex. Utile pour pneus, joints et isolants industriels.
- **Lien** [O05](04-reseaux-et-objets.md#O05) — fournit les pneus
- **Lien** [I10](04-reseaux-et-objets.md#I10) — sert à l’isolement
- **Lien** [B19](03-batiments.md#B19) — équipe certains assemblages


## Alimentation et biens civils


<a id="R16"></a>

### R16 — Céréales

- Récoltées suivant la saison, stockables dans un silo. Réparties entre alimentation, semences, exportation et élevage.
- **Lien** [B25](03-batiments.md#B25) — forme des réserves
- **Lien** [B21](03-batiments.md#B21) — alimente les moulins
- **Lien** [B08](03-batiments.md#B08) — sert de complément à l’élevage

<a id="R17"></a>

### R17 — Bétail

- Cheptel ou lots d’animaux, dépendants du fourrage et du transport. La croissance du troupeau est plus lente qu’un cycle de fret.
- **Lien** [B08](03-batiments.md#B08) — renouvelle le cheptel
- **Lien** [B23](03-batiments.md#B23) — fournit la filière viande

<a id="R18"></a>

### R18 — Viande

- Denrée périssable. Le froid et le temps de trajet déterminent la part qui arrive à la consommation.
- **Lien** [W11](01-monde.md#W11) — soutient la demande urbaine
- **Lien** [T07](06-technologies.md#T07) — prolonge sa conservation

<a id="R19"></a>

### R19 — Canne et betterave

- Cultures sucrières adaptées à des climats différents. Les récoltes partent vers les transformateurs proches.
- **Lien** [B22](03-batiments.md#B22) — alimente la sucrerie
- **Lien** [W16](01-monde.md#W16) — fixe les saisons adaptées

<a id="R20"></a>

### R20 — Sucre

- Bien de consommation et d’export, transformé et plus facile à stocker que la récolte brute.
- **Lien** [M04](05-mecanismes.md#M04) — alimente le commerce
- **Lien** [B24](03-batiments.md#B24) — peut être mis en réserve

<a id="R21"></a>

### R21 — Latex

- Récolte des plantations de caoutchouc. Importée par les régions industrielles dont le climat ne convient pas à l’hévéa.
- **Lien** [B41](03-batiments.md#B41) — doit être préparé
- **Lien** [M16](05-mecanismes.md#M16) — motive un contrat fournisseur

<a id="R22"></a>

### R22 — Poisson

- Frais puis conservé si la chaîne du froid ou la conserverie suit. Les prises dépendent des saisons et droits d’accès.
- **Lien** [B23](03-batiments.md#B23) — alimente les ateliers alimentaires
- **Lien** [W11](01-monde.md#W11) — soutient l’alimentation
- **Lien** [W10](01-monde.md#W10) — dépend des zones ouvertes

<a id="R23"></a>

### R23 — Farine et denrées de base

- Intrants et produits nourriciers suivis en lots. Leur accès régulier stabilise coût de la vie et main-d’œuvre.
- **Lien** [W11](01-monde.md#W11) — satisfait la demande quotidienne
- **Lien** [E07](07-evenements.md#E07) — peut déclencher une tension sociale

<a id="R29"></a>

### R29 — Fibres et textiles

- Fibres locales ou importées, transformées en tissu. Entrent dans les biens civils et les fabrications d’époque.
- **Lien** [B20](03-batiments.md#B20) — soutient le textile
- **Lien** [B30](03-batiments.md#B30) — fournit des tissus pour le service dirigeable

<a id="R31"></a>

### R31 — Médicaments et fournitures médicales

- Lots de soins, dont la disponibilité dépend d’une production ou de contrats et d’une chaîne de stockage.
- **Lien** [B35](03-batiments.md#B35) — améliore la capacité de soin
- **Lien** [B40](03-batiments.md#B40) — sert aux réserves sanitaires

<a id="R32"></a>

### R32 — Sel et conserves

- Sel de conservation et lots de denrées en conserve. Famille optionnelle pour rendre la conservation et le fret naval visibles.
- **Lien** [B23](03-batiments.md#B23) — prolonge la durée de vente
- **Lien** [B24](03-batiments.md#B24) — permet la réserve alimentaire
