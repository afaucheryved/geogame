# Mécanismes principaux

Les systèmes partagent les mêmes stocks et contraintes. Une décision est intéressante quand on peut voir le coût, l’effet attendu et les conséquences sur d’autres acteurs.


## Production, marché et finances


<a id="M01"></a>

### M01 — Production et recettes

- Chaque site desservi transforme des entrées en sorties à une cadence bornée par stocks, travailleurs, énergie et entretien. Une usine dont la desserte est coupée s’arrête. Le panneau montre la contrainte réellement active.
- **Lien** [B12](03-batiments.md#B12) — fournit un exemple industriel
- **Lien** [W12](01-monde.md#W12) — borne la main-d’œuvre
- **Lien** [R05](02-ressources.md#R05) — peut limiter la cadence
- **Lien** [M03](05-mecanismes.md#M03) — reçoit la production
- **Lien** [M26](05-mecanismes.md#M26) — vérifie la desserte de l’usine

<a id="M02"></a>

### M02 — Affectation et débit logistiques

- Les lots choisissent un itinéraire satisfaisant le coût, le délai, les droits et la capacité. Les flux partagent les tronçons et le joueur peut fixer leur priorité.
- **Lien** [I02](04-reseaux-et-objets.md#I02) — utilise le rail
- **Lien** [I09](04-reseaux-et-objets.md#I09) — utilise les routes d’eau
- **Lien** [M05](05-mecanismes.md#M05) — doit tenir les délais
- **Lien** [M03](05-mecanismes.md#M03) — place les lots dans les stocks

<a id="M03"></a>

### M03 — Stocks, réserves et pertes

- Le volume en stock, en transit, perdu, produit ou livré est compté explicitement. Les réserves stratégiques limitent ce qui peut être vendu.
- **Lien** [B24](03-batiments.md#B24) — fournit le stockage
- **Lien** [B25](03-batiments.md#B25) — constitue les réserves céréalières
- **Lien** [R18](02-ressources.md#R18) — peut périmer
- **Lien** [M25](05-mecanismes.md#M25) — conserve des pièces pour l’entretien

<a id="M04"></a>

### M04 — Marchés et prix

- Chaque marché reflète offre, demande et prix rendu. Le tarif affiché inclut transport, droits et risque. Une différence de prix crée une opportunité seulement si la livraison est faisable.
- **Lien** [M02](05-mecanismes.md#M02) — calcule le prix rendu
- **Lien** [M06](05-mecanismes.md#M06) — applique les droits
- **Lien** [M10](05-mecanismes.md#M10) — oriente les nouvelles entreprises

<a id="M05"></a>

### M05 — Commande et contrat d’approvisionnement

- Bien, volume, prix, destination, calendrier, pénalité et durée. Le règlement suit la livraison définie au contrat, avec historique des retards.
- **Lien** [M02](05-mecanismes.md#M02) — réserve ou cherche du fret
- **Lien** [M15](05-mecanismes.md#M15) — influence la fiabilité perçue
- **Lien** [M07](05-mecanismes.md#M07) — crée des recettes
- **Lien** [E19](07-evenements.md#E19) — signale un défaut de livraison

<a id="M06"></a>

### M06 — Douanes, tarifs et péages

- Taxes et péages influencent le coût du trajet et les recettes des propriétaires. Un droit doit préciser le collecteur et le passage concerné.
- **Lien** [B38](03-batiments.md#B38) — applique les tarifs
- **Lien** [M04](05-mecanismes.md#M04) — modifie le prix rendu
- **Lien** [M09](05-mecanismes.md#M09) — peut financer l’ouvrage
- **Lien** [M16](05-mecanismes.md#M16) — peut réduire un droit

<a id="M07"></a>

### M07 — Budget national et fiscalité

- Recettes fiscales, dépenses d’exploitation, investissement et service de dette sont distincts. Le joueur voit le coût engagé et sa marge pour la période suivante.
- **Lien** [M08](05-mecanismes.md#M08) — règle le service de la dette
- **Lien** [B32](03-batiments.md#B32) — peut être financée publiquement
- **Lien** [M18](05-mecanismes.md#M18) — finance la flotte
- **Lien** [M09](05-mecanismes.md#M09) — finance les concessions

<a id="M08"></a>

### M08 — Crédit, dette et obligations

- Un emprunt a principal, échéance, intérêt et calendrier. Les banques prêtent selon liquidité et risque. L’État peut reporter des travaux, refinancer sous conditions ou rétablir sa marge.
- **Lien** [B31](03-batiments.md#B31) — octroie du crédit
- **Lien** [M07](05-mecanismes.md#M07) — paie les échéances
- **Lien** [E09](07-evenements.md#E09) — peut limiter le financement
- **Lien** [E20](07-evenements.md#E20) — peut signaler une dette sous pression

<a id="M09"></a>

### M09 — Concession et investissement étranger

- Le pays hôte décide d’accorder ouverture, part de l’exploitant, droit de transit et répartition des revenus pour une durée donnée. Une participation ne modifie pas les frontières.
- **Lien** [W18](01-monde.md#W18) — maintient la souveraineté
- **Lien** [B27](03-batiments.md#B27) — permet d’investir dans un port
- **Lien** [M07](05-mecanismes.md#M07) — finance et enregistre les revenus
- **Lien** [M16](05-mecanismes.md#M16) — négocie les clauses

<a id="M10"></a>

### M10 — Création et croissance des entreprises

- Une demande durable, un site raccordé, des travailleurs et un financement ouvrent un projet privé. Croissance, déménagement ou nouvelle implantation sortent de la même logique.
- **Lien** [M04](05-mecanismes.md#M04) — mesure les débouchés
- **Lien** [B31](03-batiments.md#B31) — finance les projets viables
- **Lien** [M12](05-mecanismes.md#M12) — crée une fiche d’exploitation
- **Lien** [W11](01-monde.md#W11) — crée des emplois en ville

<a id="M11"></a>

### M11 — Faillite et substitution

- Si une entreprise épuise sa trésorerie et perd son crédit, elle suspend ses sorties. Commandes, fournisseurs et acheteurs voient la cause et cherchent des alternatives.
- **Lien** [M12](05-mecanismes.md#M12) — suit les comptes
- **Lien** [E10](07-evenements.md#E10) — déclenche les conséquences
- **Lien** [B28](03-batiments.md#B28) — peut subir un retard
- **Lien** [M05](05-mecanismes.md#M05) — doit être renégociée

<a id="M12"></a>

### M12 — Fiche et identité d’entreprise

- Trésorerie, dette, marge, sites, stocks, emplois, fournisseurs et clients. Nom et marque courte modifiables, avec pictogramme pixel prévu dans la charte.
- **Lien** [M10](05-mecanismes.md#M10) — reçoit les nouvelles entreprises
- **Lien** [M11](05-mecanismes.md#M11) — révèle le risque de faillite
- **Lien** [B31](03-batiments.md#B31) — utilise les comptes pour le crédit

<a id="M13"></a>

### M13 — Emploi, urbanisation et migration

- L’emploi attire des travailleurs si logement et services suivent. Un bassin mal desservi perd de l’attractivité et peut manquer de personnel.
- **Lien** [W11](01-monde.md#W11) — fait grandir les villes
- **Lien** [B39](03-batiments.md#B39) — loge les travailleurs
- **Lien** [M24](05-mecanismes.md#M24) — affecte la couverture
- **Lien** [E13](07-evenements.md#E13) — peut perturber le travail

<a id="M14"></a>

### M14 — Recherche, formation et adoption

- Budget, personnel et institutions font progresser des projets. Une découverte ouvre une option, puis l’adoption demande équipement, accès et investissement.
- **Lien** [B32](03-batiments.md#B32) — forme les ingénieurs
- **Lien** [B33](03-batiments.md#B33) — mène la recherche
- **Lien** [T03](06-technologies.md#T03) — autorise la manutention avancée
- **Lien** [M16](05-mecanismes.md#M16) — peut mutualiser les projets


## Diplomatie, défense et déroulement


<a id="M15"></a>

### M15 — Relations, influence et confiance

- Mesurer fiabilité commerciale, exposition, accords tenus et tensions. Une relation évolue sur des actions observables, avec raison affichée.
- **Lien** [M05](05-mecanismes.md#M05) — augmente ou baisse la confiance
- **Lien** [M16](05-mecanismes.md#M16) — influe sur la négociation
- **Lien** [M21](05-mecanismes.md#M21) — contribue au succès économique

<a id="M16"></a>

### M16 — Négociation et traité

- Un accord peut combiner importations, transit, concession, recherche ou garanties. Les voisins jugent pénuries, revenu, risque et dépendance.
- **Lien** [W13](01-monde.md#W13) — calcule les intérêts de chaque bot
- **Lien** [M09](05-mecanismes.md#M09) — formalise un investissement
- **Lien** [M15](05-mecanismes.md#M15) — modifie l’acceptation
- **Lien** [M17](05-mecanismes.md#M17) — peut suspendre certains échanges

<a id="M17"></a>

### M17 — Embargo et restrictions

- Limiter un bien, un point de passage ou un partenaire change les trajets et marchés accessibles. Le jeu révèle les conséquences d’approvisionnement.
- **Lien** [B38](03-batiments.md#B38) — applique la restriction
- **Lien** [W06](01-monde.md#W06) — peut en être l’objet
- **Lien** [M04](05-mecanismes.md#M04) — peut répercuter la pénurie
- **Lien** [E11](07-evenements.md#E11) — peut en annoncer une

<a id="M18"></a>

### M18 — Missions et sécurité navales

- Escorte, présence, patrouille et retrait se jouent à l’échelle des routes. Disponibilité, ravitaillement et perception adverse déterminent leur intérêt.
- **Lien** [O11](04-reseaux-et-objets.md#O11) — assure certaines escortes
- **Lien** [O12](04-reseaux-et-objets.md#O12) — représente la présence lourde
- **Lien** [I09](04-reseaux-et-objets.md#I09) — peut être protégée
- **Lien** [M19](05-mecanismes.md#M19) — peut voir monter la tension

<a id="M19"></a>

### M19 — Conflit et règlement

- Un conflit ponctuel menace les marchés et ports. La paix peut rétablir le transit, prévoir des réparations ou rendre un territoire occupé. Les coûts apparaissent dans le budget et la diplomatie.
- **Lien** [M18](05-mecanismes.md#M18) — engage les flottes
- **Lien** [M16](05-mecanismes.md#M16) — permet le règlement
- **Lien** [M20](05-mecanismes.md#M20) — autorise une occupation selon le scénario
- **Lien** [M07](05-mecanismes.md#M07) — supporte les dépenses

<a id="M20"></a>

### M20 — Occupation, autonomie et annexion

- Contrôle temporaire, accès contractuel et souveraineté ont des effets différents. Une annexion exceptionnelle exige administration, acceptation et coûts diplomatiques.
- **Lien** [W18](01-monde.md#W18) — change les droits territoriaux selon le cas
- **Lien** [M15](05-mecanismes.md#M15) — réagit au changement
- **Lien** [E13](07-evenements.md#E13) — peut faire apparaître des tensions

<a id="M21"></a>

### M21 — Objectifs de partie

- Exemples pour une partie courte : fiabilité des livraisons, concession rentable, solvabilité ou avancée scientifique. Le bac à sable permet de changer de priorités.
- **Lien** [M05](05-mecanismes.md#M05) — mesure la livraison
- **Lien** [M09](05-mecanismes.md#M09) — mesure le projet transfrontalier
- **Lien** [M07](05-mecanismes.md#M07) — mesure la marge
- **Lien** [W15](01-monde.md#W15) — permet de poursuivre

<a id="M22"></a>

### M22 — Journal, alertes et explication

- Chaque changement important garde une cause, une date, un lieu et les effets suivants. Une alerte ouvre l’entité et expose les actions possibles.
- **Lien** [M02](05-mecanismes.md#M02) — montre le goulet
- **Lien** [E19](07-evenements.md#E19) — explique un retard
- **Lien** [W14](01-monde.md#W14) — donne le contexte au MJ
- **Lien** [W15](01-monde.md#W15) — se conserve en sauvegarde

<a id="M23"></a>

### M23 — Délégation au maître du jeu

- Proposer avec coût et résultat estimé, confirmer ou déléguer dans un mandat. En Découverte, offrir édition et recul de scénario. Les commandes et actions restent visibles dans le journal.
- **Lien** [W14](01-monde.md#W14) — porte les commandes
- **Lien** [M22](05-mecanismes.md#M22) — trace les actes
- **Lien** [M07](05-mecanismes.md#M07) — borne les actions déléguées

<a id="M24"></a>

### M24 — Santé, couverture et sécurité civile

- Santé et eau influencent présence au travail. Chaque bassin a couverture, fournitures et délai d’accès. Des institutions peuvent coopérer pour limiter les interruptions.
- **Lien** [B35](03-batiments.md#B35) — fournit les soins
- **Lien** [B37](03-batiments.md#B37) — améliore la salubrité
- **Lien** [B40](03-batiments.md#B40) — coordonne les interventions
- **Lien** [W12](01-monde.md#W12) — retrouve de la disponibilité

<a id="M25"></a>

### M25 — Entretien, usure et modernisation

- Un ouvrage consomme du temps et des pièces pour rester disponible. Les améliorations changent débit et aspect et peuvent entraîner une fermeture provisoire.
- **Lien** [R26](02-ressources.md#R26) — fournit les pièces
- **Lien** [I04](04-reseaux-et-objets.md#I04) — peut être agrandi
- **Lien** [I05](04-reseaux-et-objets.md#I05) — gagne en capacité
- **Lien** [B28](03-batiments.md#B28) — répare les navires

## Desserte et activité

<a id="M26"></a>

### M26 — Desserte industrielle obligatoire

- Une usine a besoin d’un trajet de fret utilisable jusqu’à son point de réception. Il doit être raccordé, praticable et ouvert au transport concerné. Sans desserte, l’usine est à l’arrêt. Si le trajet existe mais que la livraison tarde, les stocks effectivement reçus peuvent alimenter la production jusqu’à épuisement.
- **Lien** [M01](05-mecanismes.md#M01) — autorise la production sur un site desservi
- **Lien** [I01](04-reseaux-et-objets.md#I01) — peut utiliser la desserte routière d’une usine ordinaire
- **Lien** [I03](04-reseaux-et-objets.md#I03) — peut utiliser une gare de fret
- **Lien** [B27](03-batiments.md#B27) — peut utiliser un terminal portuaire
- **Lien** [M22](05-mecanismes.md#M22) — explique le raccordement ou l’accès manquant

<a id="M27"></a>

### M27 — Bonus de productivité urbaine

- Une ville qui reçoit des dessertes régulières et effectives bénéficie d’un gain de productivité locale. Le bonus suit la régularité des arrivées et perd de son effet lorsque la desserte se dégrade. Sa valeur reste un paramètre d’équilibrage. Les intrants et les accès exigés par chaque usine restent nécessaires.
- **Lien** [W11](01-monde.md#W11) — améliore la productivité d’une ville desservie
- **Lien** [M13](05-mecanismes.md#M13) — fait profiter le bassin d’emploi de la desserte
- **Lien** [I03](04-reseaux-et-objets.md#I03) — prend en compte les arrivées ferroviaires
- **Lien** [M02](05-mecanismes.md#M02) — s’appuie sur les arrivées effectivement réalisées

<a id="M28"></a>

### M28 — Livraison de charbon à la centrale

- Le stock de combustible de la centrale reçoit uniquement du charbon arrivé par train ou par bateau à un terminal raccordé. Le lot entre en stock après le déchargement. Un embranchement, un dépôt ou une manutention locale peuvent relier le terminal à la chaufferie.
- **Lien** [B15](03-batiments.md#B15) — alimente la chaufferie
- **Lien** [I03](04-reseaux-et-objets.md#I03) — accepte la livraison par train
- **Lien** [B27](03-batiments.md#B27) — accepte la livraison par bateau
- **Lien** [M03](05-mecanismes.md#M03) — incrémente le stock à réception
- **Lien** [I18](04-reseaux-et-objets.md#I18) — dépend du déchargement de la rame
