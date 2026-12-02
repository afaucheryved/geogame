use crate::world::{Kind, MATERIALS, Pos, RESOURCE_LABELS, World};

fn normalize(input: &str) -> String {
    input
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'à' | 'â' | 'ä' => 'a',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            ',' | '(' | ')' | ':' | '=' | '«' | '»' | ';' => ' ',
            _ => c,
        })
        .collect()
}
fn coord(words: &[&str]) -> Result<Pos, String> {
    let [x, y] = words else {
        return Err("Indique deux coordonnées entières, par exemple 44 24.".into());
    };
    Ok(Pos(
        x.parse().map_err(|_| "Coordonnée X invalide.")?,
        y.parse().map_err(|_| "Coordonnée Y invalide.")?,
    ))
}
fn kind(s: &str) -> Option<Kind> {
    Kind::from(match s {
        "usine" => "acierie",
        "puits" => "mine",
        "excavation" => "carriere",
        "station" => "gare",
        "grue-ferroviaire" => "grue-rail",
        "grue-portuaire" => "grue-port",
        "bateau" => "cargo",
        "champ-de-ble" => "champ",
        "paturage" => "elevage",
        "batteuse" => "machine",
        _ => s,
    })
}
fn id(world: &World, s: &str) -> Result<u32, String> {
    world
        .find(s)
        .map(|p| p.id)
        .ok_or_else(|| format!("Élément « {s} » introuvable. Essaie liste."))
}
fn name_for(world: &World, kind: Kind) -> String {
    let prefix = kind.code();
    if world.find(prefix).is_none() {
        return prefix.into();
    }
    (2..)
        .map(|n| format!("{prefix}-{n}"))
        .find(|n| world.find(n).is_none())
        .unwrap()
}
fn resource(s: &str) -> Option<usize> {
    MATERIALS.iter().position(|&r| {
        r == match s {
            "acier" | "poutre" => "poutrelles",
            "minerai" => "fer",
            "energie" => "electricite",
            _ => s,
        }
    })
}
pub fn command(world: &mut World, input: &str) -> Result<String, String> {
    let raw = normalize(input);
    let mut args: Vec<_> = raw
        .split_whitespace()
        .filter(|s| {
            !matches!(
                *s,
                "en" | "a"
                    | "au"
                    | "de"
                    | "des"
                    | "du"
                    | "la"
                    | "le"
                    | "les"
                    | "un"
                    | "une"
                    | "vers"
                    | "case"
                    | "voie"
                    | "->"
            )
        })
        .collect();
    let Some(verb) = args.first().copied() else {
        return Err("Écris une commande ou demande « aide ».".into());
    };
    args.remove(0);
    match (verb,args.as_slice()) {
        ("aide"|"help",[]) => Ok("Je peux placer, déplacer, retirer et régler les objets. Exemples : place gare gare-nord 25 21 · déplace gare 28 25 · modifie acierie cadence 2 · modifie centrale actif non · stock acierie fer 8 · coupe-rail 44 24 · rail 44 24 · inspecte port. Les types sont mine, carrière, centrale, aciérie, gare, port, ponton, grue-rail, grue-port, train, cargo, champ, elevage et machine.".into()),
        ("liste"|"elements",[]) => Ok(world.sites.iter().map(|s|format!("{} · {} ({}, {})",s.name,s.kind.code(),s.pos.0,s.pos.1)).collect::<Vec<_>>().join("\n")),
        ("inspecte"|"etat", [name]) => {
            let s=world.site(id(world,name)?).unwrap();
            let state=world.status(s);
            let stock=world.trains.iter().find(|t|t.id==s.id).map(|t|t.stock)
                .or_else(||world.ships.iter().find(|v|v.id==s.id).map(|v|[0,0,v.stock,0,0,0])).unwrap_or(s.stock);
            let goods=stock.iter().zip(RESOURCE_LABELS).filter(|(q,_)|**q>0)
                .map(|(q,n)|format!("{n} {q}")).collect::<Vec<_>>().join(", ");
            Ok(format!("{} ({}, {}) · {} · capacité {} · {}",s.name,s.pos.0,s.pos.1,state,s.capacity,
                if goods.is_empty() {"stock vide".into()} else {goods}))
        }
        ("restaure"|"ile-initiale",[]) => {
            let revision=world.revision;
            *world=World::preset();
            world.revision+=revision+1;
            Ok("L’île initiale et ses compteurs sont rétablis.".into())
        }
        ("place"|"ajoute"|"cree",["rail"|"rails", rest @ ..]) => edit_rail(world,rest,true),
        ("rail"|"rails"|"reconnecte",rest) => edit_rail(world,rest,true),
        ("coupe-rail"|"retire-rail",rest) => edit_rail(world,rest,false),
        ("coupe",["rail"|"rails",rest @ ..]) => edit_rail(world,rest,false),
        ("coupe",rest) if rest.len()==2 || rest.len()==4 => edit_rail(world,rest,false),
        ("place"|"ajoute"|"cree",[typ,rest @ ..]) => {
            let kind=kind(typ).ok_or("Type inconnu. Demande « aide » pour la liste.")?;
            let (name,coords)=match rest {
                [_,_] => (name_for(world,kind),rest),
                [name,_,_] => ((*name).into(),&rest[1..3]),
                _ => return Err(format!("Format : place {typ} [nom] x y.")),
            };
            if name.len()>28 || name.parse::<u32>().is_ok() || !name.chars().all(|c|c.is_ascii_alphanumeric()|| c=='-'||c=='_') {
                return Err("Utilise un nom court formé de lettres, chiffres et tirets.".into());
            }
            let p=coord(coords)?;
            world.add(kind,&name,p)?;
            Ok(format!("{name} placé en ({}, {}).",p.0,p.1))
        }
        ("deplace"|"bouge",[name,coords @ ..]) => {
            let p=coord(coords)?;
            world.relocate(id(world,name)?,p)?;
            Ok(format!("{name} déplacé en ({}, {}).",p.0,p.1))
        }
        ("retire"|"supprime"|"enleve",["rail"|"rails",rest @ ..]) => edit_rail(world,rest,false),
        ("retire"|"supprime"|"enleve",[name]) => {
            world.remove(id(world,name)?);
            Ok(format!("{name} retiré."))
        }
        ("terrain",[x,y,v]) => {
            let p=coord(&[x,y])?;
            let terrain=match *v { "terre"|"plaine"=>b'g',"eau"|"mer"=>b'~',"foret"=>b'f',
                "roche"=>b'r',"plage"=>b's',_=>return Err("Choix : terre, mer, forêt, roche, plage.".into()) };
            world.terrain_at(p,terrain)?;
            Ok(format!("Terrain ({x}, {y}) : {v}."))
        }
        ("regle"|"modifie",[name,"actif",v]) => {
            let active=match *v { "oui"|"on"|"1"=>true,"non"|"off"|"0"=>false,_=>return Err("Choisis oui ou non.".into()) };
            world.enable(id(world,name)?,active);
            Ok(format!("{name} {}.",if active {"réactivé"} else {"désactivé"}))
        }
        ("regle"|"modifie",[name,"cadence",v]) => {
            let value:f32=v.parse().map_err(|_|"Indique le temps d’un cycle en secondes.")?;
            if !(0.3..=60.).contains(&value) { return Err("Cadence admise : de 0,3 à 60 secondes.".into()); }
            world.set_period(id(world,name)?,value);
            Ok(format!("{name} : un cycle toutes les {value} s."))
        }
        ("regle"|"modifie",[name,"capacite",v]) => {
            let value:u32=v.parse().map_err(|_|"Indique une capacité entière.")?;
            if !(1..=999).contains(&value) { return Err("Capacité admise : de 1 à 999 unités.".into()); }
            world.set_capacity(id(world,name)?,value)?;
            Ok(format!("{name} : capacité {value}."))
        }
        ("stock",[name,mat,v]) | ("modifie",[name,"stock",mat,v]) => {
            let r=resource(mat).ok_or("Ressource inconnue : charbon, fer, poutrelles ou électricité.")?;
            let value=v.parse().map_err(|_|"Indique un stock entier positif ou nul.")?;
            world.set_stock(id(world,name)?,r,value)?;
            Ok(format!("{name} : {} = {value}.",RESOURCE_LABELS[r]))
        }
        _ => Err("Commande non reconnue. Essaie « aide » ou clique sur une case pour obtenir ses coordonnées.".into()),
    }
}
fn edit_rail(world: &mut World, words: &[&str], add: bool) -> Result<String, String> {
    let (a, b) =
        match words {
            [_, _] => {
                let p = coord(words)?;
                (p, p)
            }
            [_, _, _, _] => (coord(&words[..2])?, coord(&words[2..])?),
            _ => return Err(
                "Indique une case ou deux extrémités, par exemple rail 44 24 ou rail 44 23 44 25."
                    .into(),
            ),
        };
    world.edit_rail(a, b, add)?;
    Ok(format!(
        "Voie {} entre ({}, {}) et ({}, {}).",
        if add { "posée" } else { "retirée" },
        a.0,
        a.1,
        b.0,
        b.1
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chat_preserves_state_on_invalid_edits() {
        let mut game = World::preset();
        let position = game.find("gare").unwrap().pos;
        assert!(command(&mut game, "déplace la gare en 71, 39").is_err());
        assert_eq!(game.find("gare").unwrap().pos, position);
        command(&mut game, "coupe-rail 44 24").unwrap();
        assert_eq!(
            game.status(game.find("acierie").unwrap()),
            "Hors réseau ferroviaire"
        );
        command(&mut game, "rail 44 24").unwrap();
        assert!(game.linked(game.find("acierie").unwrap()));
        command(&mut game, "place gare annexe 25 21").unwrap();
        assert!(game.find("annexe").is_some());
        command(&mut game, "déplace annexe en 25, 22").unwrap();
        assert_eq!(game.find("annexe").unwrap().pos, Pos(25, 22));
    }
}
