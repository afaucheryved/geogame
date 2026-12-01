# GeoGame

Prototype de jeu de gestion industrielle et géopolitique, situé dans une époque inspirée de 1900 à 1945.

## Contenu

- [Version 1](version-1/README.md) : simulation d’une chaîne charbon, minerai, acier, rail et port, avec interface pixel art et agent MJ connecté en TCP.
- [Esquisses](esquisses/README.md) : sprites pixel art éditables, références de dimensions et premières propositions d’architecture urbaine.
- [Dossier de conception](lor/README.md) : mécanismes, ressources, infrastructures et diagramme du jeu.

## Lancer le prototype

Une toolchain Rust récente est nécessaire. Depuis la racine du dépôt :

```sh
cargo run --release --manifest-path version-1/Cargo.toml
```

Le serveur affiche l’adresse locale de l’interface et expose le pont TCP de l’agent MJ sur le port suivant. L’agent utilise le CLI Codex local s’il est installé et authentifié.

Pour rendre le catalogue d’esquisses :

```sh
python3 outils/generer-index.py
```
