"""Rebâtit le diagramme autonome à partir des fiches Markdown du lore."""

import argparse
import json
from pathlib import Path
import re


LORE = Path(__file__).resolve().parents[1]
GROUPS = {
    "W": ("Monde", "01-monde.md"),
    "R": ("Ressources", "02-ressources.md"),
    "B": ("Bâtiments", "03-batiments.md"),
    "I": ("Infrastructures", "04-reseaux-et-objets.md"),
    "O": ("Objets", "04-reseaux-et-objets.md"),
    "M": ("Mécanismes", "05-mecanismes.md"),
    "T": ("Technologies", "06-technologies.md"),
    "E": ("Événements", "07-evenements.md"),
    "V": ("Vues de la carte", "11-vues-du-terrain.md"),
}
ID = r"[WRBIOMTEV]\d{2,}"
HEADING = re.compile(rf"^### ({ID}) — (.+)$", re.MULTILINE)
ANCHOR = re.compile(rf'^<a id="({ID})"></a>$', re.MULTILINE)
LINK = re.compile(rf"^- \*\*Lien\*\* \[({ID})\]\(([^#)]+)#({ID})\) — (.+)$")


def read_entities():
    entities = {}
    for filename in dict.fromkeys(source for _, source in GROUPS.values()):
        markdown = (LORE / filename).read_text(encoding="utf-8")
        headings = list(HEADING.finditer(markdown))
        anchors = ANCHOR.findall(markdown)
        if sorted(anchors) != sorted(match[1] for match in headings):
            raise ValueError(f"{filename} : les ancres et les titres diffèrent")
        for index, match in enumerate(headings):
            identifier, title = match.groups()
            group, expected_file = GROUPS[identifier[0]]
            if filename != expected_file or identifier in entities:
                raise ValueError(f"{filename} : identifiant mal placé ou répété {identifier}")
            end = headings[index + 1].start() if index + 1 < len(headings) else len(markdown)
            notes = []
            links = []
            for line in markdown[match.end():end].splitlines():
                if line.startswith("- **Lien**"):
                    link = LINK.fullmatch(line)
                    if not link:
                        raise ValueError(f"{identifier} : lien mal formé {line}")
                    target, target_file, anchor, effect = link.groups()
                    if anchor != target or GROUPS[target[0]][1] != target_file:
                        raise ValueError(f"{identifier} : chemin incorrect pour {target}")
                    links.append({"to": target, "label": effect})
                elif line.startswith("- "):
                    notes.append(line[2:])
            targets = [link["to"] for link in links]
            if not notes or not targets or len(targets) != len(set(targets)):
                raise ValueError(f"{identifier} : rôle ou liens manquants ou redondants")
            entities[identifier] = {
                "id": identifier,
                "title": title,
                "group": group,
                "file": filename,
                "text": " ".join(notes),
                "links": links,
            }
    for source in entities.values():
        for link in source["links"]:
            if link["to"] not in entities or link["to"] == source["id"]:
                raise ValueError(f"{source['id']} : cible invalide {link['to']}")
    return entities


def read_routes(entities):
    text = (LORE / "10-chaines.md").read_text(encoding="utf-8")
    headings = re.split(r"^## (.+)$", text, flags=re.MULTILINE)
    routes = []
    for title, body in zip(headings[1::2], headings[2::2]):
        match = re.search(r"^- \*\*Parcours\*\* (.+)$", body, re.MULTILINE)
        if not match:
            continue
        stops = [stop.strip().strip(chr(96)) for stop in match[1].split(" → ")]
        for stop in stops:
            if stop not in entities:
                raise ValueError(f"{title} : fiche inconnue {stop}")
        for origin, target in zip(stops, stops[1:]):
            if target not in {link["to"] for link in entities[origin]["links"]}:
                raise ValueError(f"{title} : relation absente {origin} → {target}")
        routes.append({"title": title, "stops": stops, "text": body[match.end():].strip()})
    return routes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Vérifier sans réécrire le HTML")
    args = parser.parse_args()
    entities = read_entities()
    routes = read_routes(entities)
    content = json.dumps(
        {"entities": entities, "routes": routes}, ensure_ascii=False, separators=(",", ":")
    ).replace("<", r"\u003c")
    template = (LORE / "diagramme" / "gabarit.html").read_text(encoding="utf-8")
    if template.count("__LORE_DATA__") != 1:
        raise ValueError("Le gabarit doit contenir exactement une zone de données")
    html = template.replace("__LORE_DATA__", content)
    output = LORE / "diagramme.html"
    if args.check:
        if not output.is_file() or output.read_text(encoding="utf-8") != html:
            raise SystemExit("Diagramme à régénérer")
    else:
        output.write_text(html, encoding="utf-8")
    edge_count = sum(len(entity["links"]) for entity in entities.values())
    print(f"{len(entities)} fiches, {edge_count} relations, {len(routes)} parcours")


if __name__ == "__main__":
    main()
