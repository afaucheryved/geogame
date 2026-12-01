# Bâtiments et sites de production

Chaque site a des intrants, une capacité, un exploitant et un raccordement. Les groupes réunissent les variantes qui partagent les mêmes décisions de jeu.


## Extraction et récolte


<a id="B01"></a>

### B01 — Mine de charbon

- Accès au gisement, main-d’œuvre et débouché fixent le débit. Un stock plein force la baisse de production.
- **Lien** [R01](02-ressources.md#R01) — fournit du charbon
- **Lien** [I03](04-reseaux-et-objets.md#I03) — évacue le minerai par gare
- **Lien** [W09](01-monde.md#W09) — détermine la qualité du gisement

<a id="B02"></a>

### B02 — Mine de minerais

- Variantes fer, cuivre et phosphate selon le gisement. Les équipements et le transport changent le seuil de rentabilité.
- **Lien** [R06](02-ressources.md#R06) — extrait du fer
- **Lien** [R08](02-ressources.md#R08) — extrait du cuivre
- **Lien** [R10](02-ressources.md#R10) — extrait du phosphate

<a id="B03"></a>

### B03 — Puits pétrolier

- Boîtier, pompe et réservoir représentent l’exploitation. Un puits rentable exige une sortie régulière vers un dépôt ou une raffinerie.
- **Lien** [R02](02-ressources.md#R02) — fournit le brut
- **Lien** [I15](04-reseaux-et-objets.md#I15) — relie au réseau de conduites
- **Lien** [B26](03-batiments.md#B26) — constitue une interface de stockage

<a id="B04"></a>

### B04 — Carrière et sablière

- Production lourde et bon marché quand les chantiers sont proches. Les carrières ont des variantes selon la matière du site.
- **Lien** [R12](02-ressources.md#R12) — fournit du sable
- **Lien** [R13](02-ressources.md#R13) — fournit pierre et argile
- **Lien** [I01](04-reseaux-et-objets.md#I01) — permet l’enlèvement local

<a id="B05"></a>

### B05 — Exploitation forestière

- Les concessions de coupe et l’accès limitent l’activité. Les volumes durables évitent de perdre la ressource régionale.
- **Lien** [W07](01-monde.md#W07) — dépend des peuplements
- **Lien** [R14](02-ressources.md#R14) — fournit du bois
- **Lien** [B06](03-batiments.md#B06) — approvisionne la scierie

<a id="B06"></a>

### B06 — Scierie

- Transforme le bois avec ouvriers, outillage et énergie. Un dépôt évite qu’un à-coup des coupes bloque les chantiers.
- **Lien** [R14](02-ressources.md#R14) — consomme du bois brut
- **Lien** [R15](02-ressources.md#R15) — fournit des planches
- **Lien** [I04](04-reseaux-et-objets.md#I04) — fournit le bois de construction

<a id="B07"></a>

### B07 — Ferme et grandes cultures

- Produit des céréales ou cultures sucrières selon les terres, intrants et saisons. Les récoltes arrivent par vagues.
- **Lien** [R16](02-ressources.md#R16) — produit des céréales
- **Lien** [R19](02-ressources.md#R19) — produit les cultures sucrières
- **Lien** [R11](02-ressources.md#R11) — utilise des engrais
- **Lien** [W16](01-monde.md#W16) — suit les saisons

<a id="B08"></a>

### B08 — Élevage

- Convertit terres, fourrage et temps en cheptel. Un surplus de transport permet de vendre davantage aux villes.
- **Lien** [R17](02-ressources.md#R17) — fournit du bétail
- **Lien** [R16](02-ressources.md#R16) — peut consommer des céréales
- **Lien** [B23](03-batiments.md#B23) — fournit la filière de transformation

<a id="B09"></a>

### B09 — Plantation

- Culture tropicale ou spécialisée avec lente installation, liée au climat. Les débouchés souffrent si le port est éloigné.
- **Lien** [R21](02-ressources.md#R21) — récolte du latex
- **Lien** [R19](02-ressources.md#R19) — peut récolter de la canne
- **Lien** [W16](01-monde.md#W16) — dépend du climat

<a id="B10"></a>

### B10 — Port de pêche

- Reçoit les prises et fournit glace, entretien et accès aux débarcadères.
- **Lien** [R22](02-ressources.md#R22) — débarque du poisson
- **Lien** [O10](04-reseaux-et-objets.md#O10) — utilise des chalutiers
- **Lien** [W10](01-monde.md#W10) — dépend des droits de pêche


## Industries et énergie


<a id="B11"></a>

### B11 — Cokerie

- Transforme du charbon approprié en coke. Partage souvent les voies et réserves avec l’aciérie.
- **Lien** [M28](05-mecanismes.md#M28) — exige une livraison par rail ou bateau
- **Lien** [R01](02-ressources.md#R01) — consomme du charbon
- **Lien** [R03](02-ressources.md#R03) — fournit du coke
- **Lien** [B12](03-batiments.md#B12) — alimente l’aciérie

<a id="B12"></a>

### B12 — Aciérie

- Consomme minerai, coke et capacité industrielle. Les livraisons d’acier sont prioritaires selon les commandes et stocks disponibles.
- **Lien** [R06](02-ressources.md#R06) — consomme du minerai
- **Lien** [R03](02-ressources.md#R03) — consomme du coke
- **Lien** [R07](02-ressources.md#R07) — fournit de l’acier
- **Lien** [B28](03-batiments.md#B28) — approvisionne le chantier naval
- **Lien** [M26](05-mecanismes.md#M26) — s’arrête sans desserte utilisable

<a id="B13"></a>

### B13 — Fonderie de cuivre

- Produit cuivre utilisable dans les câbles ou machines selon la qualité des intrants.
- **Lien** [R08](02-ressources.md#R08) — consomme du minerai
- **Lien** [R09](02-ressources.md#R09) — produit le cuivre
- **Lien** [I10](04-reseaux-et-objets.md#I10) — alimente les travaux électriques

<a id="B14"></a>

### B14 — Raffinerie

- Reçoit du brut et remplit des lots de combustibles. Le dépôt voisin limite la saturation en sortie.
- **Lien** [R02](02-ressources.md#R02) — consomme du brut
- **Lien** [R04](02-ressources.md#R04) — fournit des combustibles
- **Lien** [B26](03-batiments.md#B26) — transfère vers un dépôt

<a id="B15"></a>

### B15 — Centrale à charbon

- Fournit de l’électricité avec charbon, eau et entretien. Le charbon arrive uniquement en train ou par bateau à un terminal raccordé. La production s’arrête si la desserte est coupée ou si le stock de charbon s’épuise.
- **Lien** [R01](02-ressources.md#R01) — consomme du charbon
- **Lien** [R27](02-ressources.md#R27) — demande de l’eau
- **Lien** [R05](02-ressources.md#R05) — fournit de l’électricité
- **Lien** [I10](04-reseaux-et-objets.md#I10) — distribue la capacité

<a id="B16"></a>

### B16 — Centrale hydraulique

- Transforme un débit d’eau en capacité électrique. Les saisons et la sécheresse affectent la puissance disponible.
- **Lien** [W04](01-monde.md#W04) — dépend du débit
- **Lien** [R05](02-ressources.md#R05) — fournit de l’électricité
- **Lien** [E03](07-evenements.md#E03) — réduit sa capacité

<a id="B17"></a>

### B17 — Briqueterie et cimenterie

- Variante brique ou liant selon matière et énergie. Une production proche réduit le fret lourd des chantiers.
- **Lien** [R13](02-ressources.md#R13) — consomme le matériau de carrière
- **Lien** [R12](02-ressources.md#R12) — utilise du sable si recette adaptée
- **Lien** [R24](02-ressources.md#R24) — fournit des matériaux

<a id="B18"></a>

### B18 — Verrerie

- Consomme sable et énergie pour des biens utilisés autant par l’habitat que la recherche.
- **Lien** [R12](02-ressources.md#R12) — consomme du sable
- **Lien** [R25](02-ressources.md#R25) — fournit du verre
- **Lien** [B33](03-batiments.md#B33) — alimente les laboratoires

<a id="B19"></a>

### B19 — Atelier mécanique

- Fabrique pièces et machines pour les chantiers, grues et transports. L’outillage disponible borne les réparations.
- **Lien** [R07](02-ressources.md#R07) — consomme de l’acier
- **Lien** [R09](02-ressources.md#R09) — peut consommer du cuivre
- **Lien** [R26](02-ressources.md#R26) — fournit des pièces
- **Lien** [M25](05-mecanismes.md#M25) — répare les équipements

<a id="B20"></a>

### B20 — Filature et atelier textile

- Convertit les fibres en produits pour l’habillement et les ateliers spécialisés.
- **Lien** [R29](02-ressources.md#R29) — traite les fibres
- **Lien** [B30](03-batiments.md#B30) — soutient la filière dirigeables

<a id="B21"></a>

### B21 — Moulin et minoterie

- Transforme les céréales pour les villes. Placé près d’un silo ou sur un parcours bien desservi.
- **Lien** [R16](02-ressources.md#R16) — consomme des céréales
- **Lien** [R23](02-ressources.md#R23) — libère de la farine
- **Lien** [B25](03-batiments.md#B25) — dépend du stockage

<a id="B22"></a>

### B22 — Sucrerie

- Travaille par campagne, avec embauche et fret concentrés près de la récolte.
- **Lien** [R19](02-ressources.md#R19) — consomme canne ou betterave
- **Lien** [R20](02-ressources.md#R20) — produit du sucre
- **Lien** [I02](04-reseaux-et-objets.md#I02) — peut écouler la production

<a id="B23"></a>

### B23 — Abattoir, conserverie et entrepôt froid

- Variantes de transformation viande ou poisson. Le froid réduit les pertes et ouvre des débouchés plus éloignés.
- **Lien** [R17](02-ressources.md#R17) — transforme le bétail en viande
- **Lien** [R18](02-ressources.md#R18) — fournit des denrées carnées
- **Lien** [R22](02-ressources.md#R22) — traite le poisson
- **Lien** [R32](02-ressources.md#R32) — fournit des conserves
- **Lien** [R05](02-ressources.md#R05) — peut alimenter le froid

<a id="B41"></a>

### B41 — Atelier du caoutchouc

- Prépare le latex pour pneus, joints et isolation. Vulnérable aux ruptures de l’importation tropicale.
- **Lien** [R21](02-ressources.md#R21) — consomme du latex
- **Lien** [R30](02-ressources.md#R30) — produit du caoutchouc
- **Lien** [O05](04-reseaux-et-objets.md#O05) — alimente la filière du camion

<a id="B42"></a>

### B42 — Usine d’engrais

- Produit des engrais pour les campagnes connectées. Travaille par saison ou contrats à terme.
- **Lien** [R10](02-ressources.md#R10) — consomme du phosphate
- **Lien** [R11](02-ressources.md#R11) — fournit des engrais
- **Lien** [B07](03-batiments.md#B07) — soutient les rendements agricoles

<a id="B43"></a>

### B43 — Laboratoire pharmaceutique

- Fabrique en lots des fournitures médicales, avec énergie, chercheurs et équipements. Les commandes publiques peuvent stabiliser la cadence.
- **Lien** [R31](02-ressources.md#R31) — fournit les lots de soins
- **Lien** [B34](03-batiments.md#B34) — s’appuie sur la formation
- **Lien** [B35](03-batiments.md#B35) — fournit les hôpitaux


## Interfaces et services


<a id="B24"></a>

### B24 — Entrepôt

- Stock général avec espace, manutention et coût. Peut être public ou exploité à titre commercial.
- **Lien** [M03](05-mecanismes.md#M03) — met en réserve
- **Lien** [I03](04-reseaux-et-objets.md#I03) — connecte le fret
- **Lien** [R26](02-ressources.md#R26) — garde des pièces disponibles

<a id="B25"></a>

### B25 — Silo à céréales

- Stockage spécialisé près de la gare, de la ferme ou du port. La capacité suit les lots de grains et les arrivées de saison.
- **Lien** [R16](02-ressources.md#R16) — reçoit les céréales
- **Lien** [B21](03-batiments.md#B21) — régularise l’approvisionnement
- **Lien** [M03](05-mecanismes.md#M03) — constitue la réserve

<a id="B26"></a>

### B26 — Dépôt de carburant

- Stockage spécialisé avec plusieurs cuves. Un contrat de réserve stratégique peut prioriser flotte ou services publics.
- **Lien** [R04](02-ressources.md#R04) — contient les carburants
- **Lien** [O09](04-reseaux-et-objets.md#O09) — transborde le brut ou carburant compatible
- **Lien** [M18](05-mecanismes.md#M18) — arbitre l’avitaillement

<a id="B27"></a>

### B27 — Port commercial

- **Lien** [M28](05-mecanismes.md#M28) — décharge le charbon livré à la centrale par bateau
- Complexe par lequel le fret entre ou sort effectivement. Quais, accès terrestres, stockage, droits, tirant d’eau et manutention déterminent ce qui passe.
- **Lien** [I04](04-reseaux-et-objets.md#I04) — charge les navires
- **Lien** [I05](04-reseaux-et-objets.md#I05) — règle la manutention
- **Lien** [I09](04-reseaux-et-objets.md#I09) — rejoint le marché
- **Lien** [M09](05-mecanismes.md#M09) — peut être cofinancé

<a id="B28"></a>

### B28 — Chantier naval

- Assemble ou répare les navires par cale disponible et files de commande. Les ruptures d’acier retardent les contrats.
- **Lien** [R07](02-ressources.md#R07) — dépend de l’acier
- **Lien** [R26](02-ressources.md#R26) — dépend des pièces
- **Lien** [O07](04-reseaux-et-objets.md#O07) — construit des cargos
- **Lien** [O12](04-reseaux-et-objets.md#O12) — peut construire des cuirassés
- **Lien** [M25](05-mecanismes.md#M25) — répare les navires

<a id="B29"></a>

### B29 — Base navale et arsenal

- Point d’attache, maintenance et ravitaillement. L’état d’un port militaire influence la disponibilité d’une flotte.
- **Lien** [O11](04-reseaux-et-objets.md#O11) — accueille des escorteurs
- **Lien** [O12](04-reseaux-et-objets.md#O12) — accueille les cuirassés
- **Lien** [B26](03-batiments.md#B26) — dépend du ravitaillement
- **Lien** [M18](05-mecanismes.md#M18) — prépare les missions

<a id="B30"></a>

### B30 — Mât et hangar à dirigeables

- Amarrage, maintenance et suspension des sorties en vents forts. Oriente l’effet de visibilité vers les régions desservies.
- **Lien** [O15](04-reseaux-et-objets.md#O15) — sert de base d’observation
- **Lien** [O16](04-reseaux-et-objets.md#O16) — accueille des liaisons légères
- **Lien** [E01](07-evenements.md#E01) — peut suspendre les sorties

<a id="B31"></a>

### B31 — Banque

- Ouvre dans des bassins crédibles et associés à l’épargne ou aux affaires. Répartit crédit privé et achats de dette publique.
- **Lien** [M08](05-mecanismes.md#M08) — prête et porte des obligations
- **Lien** [E09](07-evenements.md#E09) — peut se trouver en crise
- **Lien** [M10](05-mecanismes.md#M10) — finance certaines entreprises

<a id="B32"></a>

### B32 — École d’ingénieurs

- Forme une main-d’œuvre qualifiée et soutient les recherches ferroviaires, mécaniques et d’énergie.
- **Lien** [M14](05-mecanismes.md#M14) — fournit de la capacité de recherche
- **Lien** [T03](06-technologies.md#T03) — aide à moderniser les quais
- **Lien** [W12](01-monde.md#W12) — forme les travailleurs

<a id="B33"></a>

### B33 — Institut national et laboratoires

- Porte programmes publics et échanges scientifiques. La recherche dépend de personnel et de matériel.
- **Lien** [M14](05-mecanismes.md#M14) — héberge les projets
- **Lien** [R26](02-ressources.md#R26) — demande de l’outillage
- **Lien** [M16](05-mecanismes.md#M16) — permet un accord de recherche

<a id="B34"></a>

### B34 — Faculté de médecine

- Forme du personnel de santé et fait progresser les méthodes sanitaires.
- **Lien** [B35](03-batiments.md#B35) — fournit des soignants
- **Lien** [T09](06-technologies.md#T09) — soutient les progrès sanitaires
- **Lien** [B43](03-batiments.md#B43) — contribue à la filière médicale

<a id="B35"></a>

### B35 — Hôpital

- Soins bornés par personnel, fournitures, eau et accès. Une grande ville sans réseau de transport garde des zones peu couvertes.
- **Lien** [R31](02-ressources.md#R31) — dépend des fournitures
- **Lien** [R28](02-ressources.md#R28) — dépend de l’eau potable
- **Lien** [M24](05-mecanismes.md#M24) — restaure la disponibilité de main-d’œuvre

<a id="B36"></a>

### B36 — Station de potabilisation

- Pompe, traite et alimente des zones desservies. Un bassin sec ou pollué réduit la production utile.
- **Lien** [R27](02-ressources.md#R27) — prélève de l’eau brute
- **Lien** [R28](02-ressources.md#R28) — distribue de l’eau potable
- **Lien** [I11](04-reseaux-et-objets.md#I11) — alimente les conduites

<a id="B37"></a>

### B37 — Station d’épuration

- Traite les eaux usées du bassin. Réduit le risque sanitaire en aval si la capacité suffit.
- **Lien** [I12](04-reseaux-et-objets.md#I12) — traite les effluents
- **Lien** [E14](07-evenements.md#E14) — réduit le risque sanitaire
- **Lien** [E16](07-evenements.md#E16) — peut éviter une dégradation des eaux

<a id="B38"></a>

### B38 — Poste douanier

- Applique droits de passage, taxes et restrictions à une frontière ou à un port.
- **Lien** [M06](05-mecanismes.md#M06) — calcule les taxes
- **Lien** [M17](05-mecanismes.md#M17) — applique une restriction
- **Lien** [I09](04-reseaux-et-objets.md#I09) — contrôle un accès d’échange

<a id="B39"></a>

### B39 — Logements et services municipaux

- Logements, marchés et services de proximité se développent avec le bassin d’emploi et l’accès aux réseaux.
- **Lien** [W11](01-monde.md#W11) — autorise la croissance urbaine
- **Lien** [R28](02-ressources.md#R28) — demande de l’eau
- **Lien** [M13](05-mecanismes.md#M13) — facilite l’arrivée de travailleurs

<a id="B40"></a>

### B40 — Office de santé

- Veille sanitaire, réserves et coordination entre régions. Peut coopérer avec des institutions étrangères.
- **Lien** [M24](05-mecanismes.md#M24) — organise la couverture
- **Lien** [R31](02-ressources.md#R31) — met des soins en réserve
- **Lien** [M16](05-mecanismes.md#M16) — permet une coopération étrangère
