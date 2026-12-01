# Événements et réponses du joueur

Un événement précise sa cause, son lieu, sa durée, l’entité touchée et les mesures possibles. Le journal distingue saison prévisible, tirage et conséquence d’une décision.


## Saisons, météo et terrain


<a id="E01"></a>

### E01 — Tempête et fermeture du quai

- Risque annoncé selon saison et climat. Le quai perd de la capacité ou ferme quelques périodes. Le joueur peut stocker, différer ou rediriger le fret.
- **Lien** [I04](04-reseaux-et-objets.md#I04) — suspend des créneaux
- **Lien** [I09](04-reseaux-et-objets.md#I09) — détourne les cargos
- **Lien** [O15](04-reseaux-et-objets.md#O15) — suspend les sorties

<a id="E02"></a>

### E02 — Gel et banquise côtière

- L’hiver ferme certains accès ou réduit le débit du fret fluvial. Le détour par rail devient compétitif.
- **Lien** [I08](04-reseaux-et-objets.md#I08) — réduit le transit
- **Lien** [I09](04-reseaux-et-objets.md#I09) — peut devenir impraticable
- **Lien** [I02](04-reseaux-et-objets.md#I02) — reçoit les détours

<a id="E03"></a>

### E03 — Sécheresse et étiage

- Faible débit et fertilité utile réduite. Arbitrage entre eau potable, culture et production hydraulique.
- **Lien** [B07](03-batiments.md#B07) — réduit la récolte
- **Lien** [B16](03-batiments.md#B16) — baisse la puissance
- **Lien** [R27](02-ressources.md#R27) — subit des tensions de prélèvement
- **Lien** [I08](04-reseaux-et-objets.md#I08) — limite le passage

<a id="E04"></a>

### E04 — Crue et coupure de voie

- Un événement lié au fleuve interrompt certaines infrastructures. Une inspection rend l’estimation de remise en service plus précise.
- **Lien** [I06](04-reseaux-et-objets.md#I06) — peut fermer
- **Lien** [I01](04-reseaux-et-objets.md#I01) — force le détour
- **Lien** [M25](05-mecanismes.md#M25) — ouvre une réparation

<a id="E05"></a>

### E05 — Glissement ou neige au col

- Un col perd temporairement de la capacité. Les réserves consommées révèlent la valeur d’un deuxième trajet.
- **Lien** [W03](01-monde.md#W03) — contient les zones de risque
- **Lien** [I02](04-reseaux-et-objets.md#I02) — réduit le débit
- **Lien** [I07](04-reseaux-et-objets.md#I07) — peut servir d’alternative selon le site

<a id="E06"></a>

### E06 — Mauvaise récolte

- Le rendement d’une culture chute localement. Les prix et importations remplacent une partie de la production si l’accès suit.
- **Lien** [B07](03-batiments.md#B07) — perd du rendement
- **Lien** [B25](03-batiments.md#B25) — fournit un tampon
- **Lien** [M04](05-mecanismes.md#M04) — reflète la rareté

<a id="E18"></a>

### E18 — Pêche en recul

- Pression de pêche ou cycle défavorable réduit les prises. Coopérer sur les droits ou ajuster les quotas a un effet sur les prises futures.
- **Lien** [W10](01-monde.md#W10) — dépend de la gestion des zones
- **Lien** [R22](02-ressources.md#R22) — perd du volume
- **Lien** [M16](05-mecanismes.md#M16) — ouvre une négociation


## Économie et société


<a id="E07"></a>

### E07 — Pénurie dans la ville

- Stocks bas, rupture de fret ou prix rendu élevé. Emploi et satisfaction baissent jusqu’au retour des livraisons.
- **Lien** [W11](01-monde.md#W11) — subit la pénurie
- **Lien** [R23](02-ressources.md#R23) — soutient l’approvisionnement
- **Lien** [M13](05-mecanismes.md#M13) — peut réduire l’attractivité

<a id="E08"></a>

### E08 — Hausse soudaine de la demande

- Un acheteur lance une commande nouvelle. Les prix et implantations réagissent, avec concurrence entre débouchés.
- **Lien** [M04](05-mecanismes.md#M04) — change les prix locaux
- **Lien** [M10](05-mecanismes.md#M10) — peut créer une activité
- **Lien** [M05](05-mecanismes.md#M05) — reçoit une nouvelle commande

<a id="E09"></a>

### E09 — Crise bancaire

- Liquidité faible et défauts conduisent au resserrement du crédit. Autres banques ou crédit public peuvent prendre le relais sous conditions.
- **Lien** [B31](03-batiments.md#B31) — réduit les prêts
- **Lien** [M08](05-mecanismes.md#M08) — durcit le financement
- **Lien** [M11](05-mecanismes.md#M11) — peut déclencher une faillite

<a id="E10"></a>

### E10 — Faillite d’un fournisseur

- Une entreprise ferme ou suspend. Ses stocks réellement disponibles restent traçables. Un appel d’offres ou une reprise peut relancer la filière.
- **Lien** [B12](03-batiments.md#B12) — peut arrêter ses sorties
- **Lien** [B28](03-batiments.md#B28) — peut accumuler du retard
- **Lien** [M11](05-mecanismes.md#M11) — identifie les alternatives

<a id="E12"></a>

### E12 — Découverte ou révision d’un gisement

- Une exploration améliore l’estimation ou corrige un optimisme initial. Elle peut attirer une ligne de transport.
- **Lien** [W09](01-monde.md#W09) — change les réserves estimées
- **Lien** [B02](03-batiments.md#B02) — peut susciter une mine
- **Lien** [M10](05-mecanismes.md#M10) — peut déclencher un projet privé

<a id="E13"></a>

### E13 — Grève ou départ de main-d’œuvre

- Des salaires, des conditions ou des pénuries réduisent la disponibilité selon le scénario. L’approvisionnement, les services et le dialogue offrent des leviers.
- **Lien** [W12](01-monde.md#W12) — perd de la disponibilité
- **Lien** [M01](05-mecanismes.md#M01) — réduit sa cadence
- **Lien** [M13](05-mecanismes.md#M13) — oriente la réaction sociale

<a id="E14"></a>

### E14 — Crise sanitaire urbaine

- Une interruption de soins ou de salubrité réduit la disponibilité des travailleurs. Le coût et le temps de couverture comptent.
- **Lien** [B35](03-batiments.md#B35) — augmente les soins
- **Lien** [B37](03-batiments.md#B37) — réduit un facteur de risque
- **Lien** [M24](05-mecanismes.md#M24) — coordonne la réponse

<a id="E15"></a>

### E15 — Incendie industriel ou forestier

- Un site perd des stocks et une part de sa capacité. L’entretien et la répartition des stocks aident à absorber la perte.
- **Lien** [B24](03-batiments.md#B24) — peut perdre un dépôt
- **Lien** [W07](01-monde.md#W07) — peut perdre du bois
- **Lien** [M25](05-mecanismes.md#M25) — lance la remise en service

<a id="E16"></a>

### E16 — Pollution d’un bassin

- Une usine ou une station dépassée augmente la pression sur l’eau. Épuration, maintenance et débits de secours réduisent les interruptions.
- **Lien** [R27](02-ressources.md#R27) — perd de l’eau utilisable
- **Lien** [B37](03-batiments.md#B37) — permet le traitement
- **Lien** [B36](03-batiments.md#B36) — doit ajuster le prélèvement

<a id="E17"></a>

### E17 — Panne de courant

- Une centrale ou ligne hors service réduit le débit électrique en aval. Les priorités d’alimentation départagent les usages.
- **Lien** [I10](04-reseaux-et-objets.md#I10) — distribue moins de courant
- **Lien** [I05](04-reseaux-et-objets.md#I05) — peut ralentir la grue
- **Lien** [B35](03-batiments.md#B35) — peut avoir priorité

<a id="E19"></a>

### E19 — Contrat livré en retard

- Un lot livré hors fenêtre déclenche pénalité ou renégociation. Le journal distingue absence de stock, retard de transport et accès coupé.
- **Lien** [M05](05-mecanismes.md#M05) — calcule la conséquence
- **Lien** [M22](05-mecanismes.md#M22) — affiche la cause
- **Lien** [M15](05-mecanismes.md#M15) — peut perdre de la confiance

<a id="E20"></a>

### E20 — Échéance de dette sous pression

- Une baisse des revenus menace l’échéance. Le joueur arbitre entre étaler le prêt, geler un chantier et améliorer les recettes.
- **Lien** [M08](05-mecanismes.md#M08) — traite le financement
- **Lien** [M07](05-mecanismes.md#M07) — affiche la marge
- **Lien** [M09](05-mecanismes.md#M09) — peut modifier les revenus de concession


## Diplomatie et navigation


<a id="E11"></a>

### E11 — Embargo ou suspension de transit

- Décision d’un voisin après tensions ou rupture d’accord. La fermeture s’applique à un passage, un partenaire ou un bien.
- **Lien** [M17](05-mecanismes.md#M17) — applique la mesure
- **Lien** [W06](01-monde.md#W06) — peut perdre le transit
- **Lien** [M16](05-mecanismes.md#M16) — peut négocier un rétablissement

<a id="E21"></a>

### E21 — Crise autour d’un détroit

- La hausse des incidents et de la présence navale change le risque des routes et les propositions diplomatiques.
- **Lien** [W06](01-monde.md#W06) — concentre la crise
- **Lien** [M18](05-mecanismes.md#M18) — peut donner une mission
- **Lien** [M16](05-mecanismes.md#M16) — peut proposer une garantie

<a id="E22"></a>

### E22 — Proposition de concession

- Un voisin manque de financement ou de débouché et cherche un partenaire. L’accord lie apports, droits, durée et partage des recettes.
- **Lien** [M09](05-mecanismes.md#M09) — détermine les clauses
- **Lien** [B27](03-batiments.md#B27) — peut recevoir les travaux
- **Lien** [M07](05-mecanismes.md#M07) — prévoit l’investissement

<a id="E23"></a>

### E23 — Avarie et appel au remorquage

- Une indisponibilité de navire ou un quai encombré retarde le départ. Remorqueur, atelier et capacité de substitution évitent la cascade.
- **Lien** [O14](04-reseaux-et-objets.md#O14) — peut intervenir
- **Lien** [B28](03-batiments.md#B28) — peut réparer un navire
- **Lien** [M25](05-mecanismes.md#M25) — paie le temps de réparation
