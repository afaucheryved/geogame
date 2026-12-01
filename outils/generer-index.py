"""Construit l’accueil GeoGame à partir des fichiers du projet."""

import argparse
import json
from pathlib import Path
import re
import struct


ROOT = Path(__file__).resolve().parents[1]
PAGES = (
    (".lavish/geogame-croquis.html", "Croquis de conception", "Conception", "Carte annotée et décisions du joueur."),
    (".lavish/geogame-plan.html", "Dossier de conception", "Conception", "Premières pistes et jeux de référence."),
    (".lavish/geogame-carte.png", "Carte du bassin industriel", "Conception", "Croquis de Brumefort, Montfer et Riveclaire."),
    ("lor/diagramme.html", "Diagramme du lore", "Lore", "Fiches reliées, recherches et chaînes de jeu."),
    ("esquisses/terminal.html", "Terminal portuaire complet", "Esquisses", "Quai et silos, puits et carrière reliés par une desserte ferroviaire animée."),
    ("esquisses/desserte.html", "Desserte et nouveaux sprites", "Esquisses", "Train modulaire, grues, pontons, flotte et vapeur."),
    ("esquisses/grands-formats.html", "Grands formats", "Esquisses", "Navires de dessus, ponts et bâtiments industriels en gabarit triple."),
    ("esquisses/propositions.html", "Dix propositions pixel", "Esquisses", "Les sprites du bassin de 64 × 64 côte à côte."),
    ("esquisses/index.html", "Atelier de sprites", "Esquisses", "Variantes du train, du cargo et du quai."),
)
FAMILIES = {
    "ferroviaire": "Rail",
    "bulding": "Bâtiments et rues",
    "desserte": "Desserte et nouveaux sprites",
    "grands-formats": "Grands formats",
    "industrie": "Industrie",
    "maritime": "Navires et dirigeables",
    "port": "Port",
    "terrain": "Terrain",
}
SPRITE_TITLES = {
    "acierie": "Aciérie · petit gabarit",
    "terminal-integre": "Terminal portuaire · image intégrée",
    "butee-ferroviaire": "Butée ferroviaire",
    "chevalement-mine": "Puits de mine · chevalement à molettes",
    "pelle-vapeur": "Pelle à vapeur de carrière",
    "loco-saline": "Locomotive Saline · chaudière grise",
    "silo-cereales": "Silo à céréales",
    "silo-petrole": "Silo à pétrole",
    "acierie-etendue": "Usine sidérurgique · site étendu",
    "centrale-charbon-etendue": "Centrale à charbon · site étendu",
    "corvette-dessus": "Corvette · vue de dessus",
    "cuirasse-effile": "Cuirassé effilé · vue de dessus",
    "ponton-module": "Ponton jointif",
    "grue-port-haute": "Grande grue portuaire",
    "grue-train": "Grue de chargement ferroviaire",
    "acierie-3x": "Aciérie · grand format",
    "cargo-a": "Cargo A · profil initial",
    "cargo-b": "Cargo B · profil initial",
    "cargo-dessus": "Cargo · vue de dessus",
    "centrale-charbon-3x": "Centrale à charbon · grand format",
    "centrale-thermique": "Centrale à charbon · petit gabarit",
    "cuirasse": "Cuirassé · profil initial",
    "cuirasse-dessus": "Cuirassé · vue de dessus",
    "entrepot-portuaire-3x": "Entrepôt portuaire · grand format",
    "petrolier-dessus": "Pétrolier · vue de dessus",
    "gare-marchandises": "Gare de marchandises",
    "grue-treillis": "Grue à treillis",
    "locomotive-a": "Locomotive A",
    "locomotive-b": "Locomotive B",
    "mat-dirigeable": "Mât de dirigeable",
    "ponton-grues": "Ponton à deux grues",
    "quai-bois": "Quai en bois",
    "quai-maconne": "Quai maçonné",
    "rail-horizontal": "Voie ferrée",
    "train-marchandises": "Train de marchandises",
    "wagon-charbon": "Wagon à charbon",
}
IMAGE_EXTENSIONS = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg"}


def relative(file):
    return file.relative_to(ROOT).as_posix()


def project_file(file):
    return file.is_file() and not file.is_symlink() and file.resolve().is_relative_to(ROOT)


def visible_files(folder, suffixes):
    for file in sorted(folder.rglob("*")):
        parts = file.relative_to(folder).parts
        if (
            file.suffix.lower() in suffixes
            and not any(part.startswith(".") or part == "outils" for part in parts)
            and project_file(file)
        ):
            yield file


def markdown_entry(file, domain, title=None):
    text = file.read_text(encoding="utf-8")
    heading = re.search(r"^# (.+)$", text, re.MULTILINE)
    return {
        "path": relative(file),
        "title": title or (heading[1] if heading else file.stem),
        "domain": domain,
        "type": "Texte",
        "text": text,
    }


def image_size(file):
    if file.suffix.lower() == ".png":
        with file.open("rb") as source:
            header = source.read(24)
        if len(header) == 24 and header[:8] == b"\x89PNG\r\n\x1a\n":
            return struct.unpack(">II", header[16:24])
    return None


def scratch_entries():
    folder = ROOT / "esquisses"
    entries = []
    paired = set()
    for file in visible_files(folder, {".txt"}):
        native = file.with_name(f"{file.stem}_1x.png")
        preview = file.with_name(f"{file.stem}_view.png")
        paired.update({native, preview})
        family = file.relative_to(folder).parts[0] if file.parent != folder else ""
        entry = {
            "path": relative(file),
            "title": SPRITE_TITLES.get(file.stem, file.stem.replace("-", " ").capitalize()),
            "domain": "Esquisses",
            "type": "Sprite",
            "family": FAMILIES.get(family, family.replace("-", " ").capitalize()),
            "text": file.read_text(encoding="utf-8"),
        }
        if project_file(native):
            entry.update(native=relative(native), size=image_size(native))
        if project_file(preview):
            entry["preview"] = relative(preview)
        entries.append(entry)

    for file in visible_files(folder, IMAGE_EXTENSIONS):
        if file not in paired:
            entries.append({
                "path": relative(file),
                "title": file.stem.replace("-", " ").capitalize(),
                "domain": "Esquisses",
                "type": "Image",
                "size": image_size(file),
            })
    return entries


def inventory():
    entries = [markdown_entry(ROOT / "prompt.md", "Conception", "Brief de départ")]
    for path, title, domain, description in PAGES:
        file = ROOT / path
        if project_file(file):
            entries.append({
                "path": path,
                "title": title,
                "domain": domain,
                "type": "Page" if file.suffix == ".html" else "Image",
                "description": description,
            })
    entries.extend(
        markdown_entry(file, "Lore", "Sommaire du lore" if file.name == "README.md" else None)
        for file in sorted(visible_files(ROOT / "lor", {".md"}), key=lambda path: path.name != "README.md")
    )
    sketches = ROOT / "esquisses" / "README.md"
    if project_file(sketches):
        entries.append(markdown_entry(sketches, "Esquisses", "Sommaire des esquisses"))
    entries.extend(scratch_entries())
    order = {"Conception": 0, "Lore": 1, "Esquisses": 2}
    return sorted(entries, key=lambda entry: order[entry["domain"]])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Vérifier sans réécrire")
    args = parser.parse_args()
    entries = inventory()
    template = (ROOT / "outils" / "accueil-gabarit.html").read_text(encoding="utf-8")
    if template.count("__PROJECT_FILES__") != 1:
        raise ValueError("Le gabarit doit contenir exactement une zone de données")
    data = json.dumps(entries, ensure_ascii=False, separators=(",", ":")).replace("<", r"\u003c")
    html = template.replace("__PROJECT_FILES__", data)
    output = ROOT / "index.html"
    if args.check:
        if not output.is_file() or output.read_text(encoding="utf-8") != html:
            raise SystemExit("Accueil à régénérer")
    else:
        output.write_text(html, encoding="utf-8")
    print(f"{len(entries)} éléments indexés dans {output.name}.")


if __name__ == "__main__":
    main()
