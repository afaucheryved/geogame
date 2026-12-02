# GeoGame · Version 1

La version de test met en scène un seul circuit sur l’île des Forges. Tout se joue en **Vue 1 · Détail**. Les modifications de la carte passent par le chat avec le MJ IA.

## Lancer

Depuis la racine du projet, lancer le moteur Rust puis ouvrir [GeoGame](http://127.0.0.1:4177/) dans Firefox.

    cargo run --release --offline --manifest-path version-1/Cargo.toml

Pour utiliser un deuxième port et conserver la session déjà ouverte :

    cargo run --release --offline --manifest-path version-1/Cargo.toml -- 4217

Le moteur fournit la carte, le calendrier, les règles de production, la circulation, la manutention et l’interprétation du chat. Le navigateur dessine la Vue Détail et affiche les panneaux. La simulation tourne en local avec la bibliothèque standard de Rust. Le chat utilise une session Codex connectée.

## Essayer la chaîne industrielle

- La mine et la carrière remplissent leurs stocks lorsqu’elles sont reliées à une gare active. Le train distribue le charbon à la centrale et à l’aciérie, puis livre le minerai.
- La centrale transforme **1 charbon** en **4 unités d’électricité**. L’aciérie dépense **1 charbon + 2 minerais + 2 unités d’électricité** pour produire **2 poutrelles**.
- Au terminal, la grue ferroviaire transfère les poutrelles du train au quai. La grue portuaire les charge une à une. Le cargo part quand sa soute est pleine. L’export est compté à la sortie du cadre et un cargo vide entre ensuite.
- Une gare et une voie continue sont nécessaires. Pour couper la desserte de l’aciérie, envoyer `coupe-rail 44 24`. Elle cesse de produire et conserve ses stocks. Envoyer `rail 44 24` pour rétablir la desserte.
- **Pause** fige la partie. **Recommencer** remet les stocks et les compteurs à zéro en gardant la carte modifiée. La commande MJ `restaure` recharge l’île initiale et ses compteurs.

## MJ et interface TCP

Le chat envoie une demande libre à un agent Codex. L’agent lit l’état courant, choisit les actions du jeu autorisées et remet les confirmations du moteur dans le chat. Le CLI Codex doit être connecté. La variable `GEOGAME_CODEX` permet de choisir l’exécutable. Le fournisseur reçoit la demande et l’état du monde nécessaire à sa décision.

Le moteur écoute aussi en TCP local, sur le port HTTP + 1. Une connexion traite une ligne et renvoie une réponse terminée par un saut de ligne. `ETAT` lit l’état JSON, `OUTILS` fournit le catalogue, et `ACTION <appel>` exécute un outil validé par le moteur.

    printf 'ETAT\n' | nc 127.0.0.1 4178
    printf 'ACTION rail 44 24\n' | nc 127.0.0.1 4178

### Exemples dans le chat

- « Coupe la voie qui dessert l’aciérie juste au sud de l’usine. »
- « Ajoute un train nommé renfort sur la voie d’évitement en 25, 20. »
- « Déplace la gare en 28, 25. »
- « Pourquoi ce train attend-il ? »

Les commandes exactes restent disponibles pour un client TCP et pour reproduire des essais. Un clic sur la carte donne la position à communiquer au MJ.

## Circulation contrôlée

Le prototype accorde un permis global à une rame. La recherche de chemin exclut l’emprise des autres rames et garde une marge autour des wagons. Une rame à l’arrêt qui barre un itinéraire utile peut se ranger automatiquement dans un cul-de-sac raccordé et assez long. Les voies de l’île prévoient des refuges en 25,20, 37,20 et 48,30. Une rame désactivée ou un réseau modifié sans refuge peut exiger une réparation ou un déplacement par le MJ.

La règle des arrêts hors aiguillage reprend les signaux de chemin d’[OpenTTD](https://wiki.openttd.org/en/Manual/Signals) et les signaux en chaîne de [Factorio](https://www.factorio.com/blog/post/fff-81). Pour un réseau plus dense, la réservation d’itinéraires dans l’espace et le temps est une piste décrite dans [Cooperative Pathfinding de David Silver](https://ocs.aaai.org/Papers/AIIDE/2005/AIIDE05-020.pdf).

## Vérifier

    cargo test --offline --manifest-path version-1/Cargo.toml

## Extension agricole et défense côtière

La partie nord-est de l’île accueille un champ de blé, un pâturage clôturé avec de petites vaches animées, une batteuse à vapeur et une gare agricole. Une voie relie cette gare au réseau. La batteuse doit être proche du champ. La gare agricole reçoit du charbon par train. Le champ et l’élevage consomment ce charbon à chaque cycle de production, puis le blé et la viande rejoignent l’ancienne gare par wagon. Les logements de cette gare absorbent régulièrement ces denrées. Le répartiteur réserve périodiquement des créneaux au fret agricole. Le panneau des ressources affiche ces deux produits.

Un cuirassé ami patrouille au sud. La démonstration du canon ferroviaire démarre automatiquement dès qu’un trajet sûr est disponible. La locomotive part de sa voie de stockage, gagne la voie côtière, s’immobilise, vise une corvette ennemie, tire un obus et revient. Le cycle suivant commence 60 secondes après son retour. Le fret attend le passage du convoi militaire pour éviter les collisions.

Les grilles modifiables des champs, de la machine, du canon et des navires sont dans `esquisses/agriculture/`.
