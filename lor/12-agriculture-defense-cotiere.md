# Agriculture et défense côtière — Version 1

## Implantation

L’île s’étend désormais vers le nord-est. Le champ de blé, le pâturage clôturé et la batteuse à vapeur occupent des espaces distincts. La gare agricole est reliée au tronc ferroviaire. Une courte voie de stockage rejoint la voie côtière du canon. Le port et les industries gardent leur place au sud.

## Chaîne agricole

```mermaid
flowchart LR
  M[Mine de charbon] -->|wagon de charbon| G[Gare agricole]
  G -->|charbon consommé| B[Batteuse à vapeur + champ]
  G -->|charbon consommé| E[Élevage]
  B -->|blé| G
  E -->|viande| G
  G -->|wagons de denrées| V[Gare de la ville]
  V -->|consommation locale| C[Habitants]
```

Le champ produit seulement si une batteuse active se trouve à quatre cases et si la gare agricole dispose de charbon. L’élevage requiert également cette gare alimentée en charbon. Chaque cycle de production agricole consomme une unité de charbon. Le blé et la viande passent par la gare agricole, puis sont livrés par rail à la gare de la ville, où une demande régulière libère le stockage. Le répartiteur accorde périodiquement la priorité aux denrées pour que la chaîne industrielle continue aussi de fonctionner.

## Démonstration du canon ferroviaire

```mermaid
flowchart LR
  D[Voie de stockage près de la gare] --> R[Réseau ferré]
  R --> P[Position côtière]
  P --> V[Arrêt et visée]
  V --> T[Tir d'un obus]
  T --> N[Naufrage de la corvette ennemie]
  N --> D
```

La locomotive tracte un wagon canon long de deux wagons. Le canon ne tire qu'à l'arrêt. Un obus gris avec une courte traînée jaune traverse l'eau. Le convoi retourne à sa voie de départ et attend 60 secondes avant un nouveau cycle. Le fret est retenu pendant la manœuvre du canon pour éviter les collisions. Un cuirassé ami patrouille au sud de l'île.

## Représentation visuelle

Les grilles de sprites éditables se trouvent dans [les esquisses agricoles et navales](../esquisses/agriculture/README.md). Les rues pavées, avenues et chemins ont une chaussée d'environ huit pixels, proche de la largeur de la voie ferrée. Le chemin présente des variations déterministes de teinte sur ses bords.
