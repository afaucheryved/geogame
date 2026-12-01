use crate::{Game, mj, quoted, snapshot};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

const TOOLS: &str = "place <type> [nom] x y; deplace <nom> x y; retire <nom>; \
rail x y [x2 y2]; coupe-rail x y [x2 y2]; terrain x y terre|mer|foret|roche|plage; \
modifie <nom> actif oui|non; modifie <nom> cadence <secondes>; \
modifie <nom> capacite <nombre>; stock <nom> charbon|fer|poutrelles|electricite <quantité>; \
inspecte <nom>; liste; restaure. Types: mine, carriere, centrale, acierie, gare, port, ponton, \
grue-rail, grue-port, train, cargo.";

const SCHEMA: &str = r#"{"type":"object","properties":{"message":{"type":"string"},"actions":{"type":"array","items":{"type":"string"}}},"required":["message","actions"],"additionalProperties":false}"#;

pub fn start(listener: TcpListener, game: Arc<Mutex<Game>>) {
    thread::spawn(move || {
        for incoming in listener.incoming() {
            let Ok(mut stream) = incoming else {
                continue;
            };
            let game = Arc::clone(&game);
            thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));
                let mut line = String::new();
                let mut reader = BufReader::new(&mut stream).take(1500);
                if reader.read_line(&mut line).is_err() || !line.ends_with('\n') {
                    return;
                }
                let line = line.trim_end();
                let output = match line {
                    "ETAT" => snapshot(&game.lock().unwrap()),
                    "OUTILS" => TOOLS.into(),
                    action if action.starts_with("ACTION ") => {
                        let action = &action["ACTION ".len()..];
                        let result = mj::command(&mut game.lock().unwrap().world, action);
                        envelope(result)
                    }
                    _ => envelope(Err(
                        "Méthodes TCP disponibles : ETAT, OUTILS, ACTION <outil>.".into(),
                    )),
                };
                let _ = stream.write_all(output.as_bytes());
                let _ = stream.write_all(b"\n");
            });
        }
    });
}

fn envelope(result: Result<String, String>) -> String {
    let mut output = format!("{{\"ok\":{},\"message\":", result.is_ok());
    quoted(&mut output, &result.unwrap_or_else(|e| e));
    output.push('}');
    output
}

fn call(address: SocketAddr, request: &str) -> Result<String, String> {
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(2))
        .map_err(|_| "Canal TCP du jeu indisponible.")?;
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .map_err(|_| "Canal TCP indisponible.")?;
    stream
        .write_all(format!("{request}\n").as_bytes())
        .map_err(|_| "Action TCP interrompue.")?;
    let mut data = String::new();
    BufReader::new(stream)
        .take(128_000)
        .read_line(&mut data)
        .map_err(|_| "Réponse TCP illisible.")?;
    if data.is_empty() {
        return Err("Le jeu n’a renvoyé aucune réponse TCP.".into());
    }
    Ok(data)
}

// Extract the two values from the strictly constrained model output.
fn value<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    let (_, suffix) = s.split_once(&format!("\"{key}\""))?;
    Some(suffix.trim_start().strip_prefix(':')?.trim_start())
}
fn json_string(source: &str) -> Option<(String, &str)> {
    let inner = source.trim_start().strip_prefix('"')?;
    let mut chars = inner.char_indices();
    let mut result = String::new();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((result, &inner[i + 1..])),
            '\\' => {
                let (_, escape) = chars.next()?;
                result.push(match escape {
                    '"' | '\\' | '/' => escape,
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    'u' => {
                        let mut code = 0;
                        for _ in 0..4 {
                            code = code * 16 + chars.next()?.1.to_digit(16)?;
                        }
                        char::from_u32(code)?
                    }
                    _ => return None,
                });
            }
            c => result.push(c),
        }
    }
    None
}
fn decode(source: &str) -> Option<(String, Vec<String>)> {
    let message = json_string(value(source, "message")?)?.0;
    let mut actions = Vec::new();
    let mut next = value(source, "actions")?.strip_prefix('[')?.trim_start();
    if next.starts_with(']') {
        return Some((message, actions));
    }
    loop {
        let (action, remainder) = json_string(next)?;
        if actions.len() >= 8 || action.len() > 280 || action.contains(['\r', '\n', '\0']) {
            return None;
        }
        actions.push(action);
        let suffix = remainder.trim_start();
        if suffix.starts_with(']') {
            return Some((message, actions));
        }
        next = suffix.strip_prefix(',')?.trim_start();
    }
}

fn model(prompt: &str) -> Result<(String, Vec<String>), String> {
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("geogame-mj-{}-{sequence}", std::process::id()));
    fs::create_dir(&path).map_err(|_| "Le MJ ne peut pas préparer sa requête.")?;
    let response_path = path.join("response.json");
    let schema_path = path.join("schema.json");
    let result = (|| {
        fs::write(&schema_path, SCHEMA).map_err(|_| "Le MJ ne peut pas écrire le schéma.")?;
        let executable = std::env::var_os("GEOGAME_CODEX").unwrap_or_else(|| "codex".into());
        let mut child = Command::new(executable)
            .current_dir(&path)
            .args([
                "-a",
                "never",
                "exec",
                "--ephemeral",
                "--skip-git-repo-check",
                "--sandbox",
                "read-only",
                "--color",
                "never",
                "-c",
                "model_reasoning_effort=\"low\"",
                "--output-schema",
            ])
            .arg(&schema_path)
            .arg("--output-last-message")
            .arg(&response_path)
            .arg("-")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "Agent Codex introuvable. Vérifie que le CLI est installé et connecté.")?;
        if child
            .stdin
            .take()
            .ok_or("Entrée de l’agent indisponible.")?
            .write_all(prompt.as_bytes())
            .is_err()
        {
            let _ = child.kill();
            let _ = child.wait();
            return Err("L’agent n’a pas reçu la demande.".into());
        }
        let deadline = Instant::now() + Duration::from_secs(75);
        loop {
            if let Some(status) = child
                .try_wait()
                .map_err(|_| "Le processus du MJ ne répond plus.")?
            {
                if !status.success() {
                    return Err(
                        "Le fournisseur IA n’a pas répondu. Vérifie la connexion du CLI Codex."
                            .into(),
                    );
                }
                break;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Le modèle a dépassé le délai de réponse.".into());
            }
            thread::sleep(Duration::from_millis(100));
        }
        let output = fs::read_to_string(response_path)
            .map_err(|_| "Le modèle n’a produit aucune décision.")?;
        decode(&output)
            .ok_or_else(|| "Décision de l’agent illisible. Aucune action transmise.".into())
    })();
    let _ = fs::remove_dir_all(path);
    result
}

pub fn ask(address: SocketAddr, message: &str) -> Result<String, String> {
    if message.trim().is_empty() {
        return Err("Écris une demande au MJ.".into());
    }
    let tools = call(address, "OUTILS")?;
    let state = call(address, "ETAT")?;
    let prompt = format!(
        "Tu es le maître du jeu GeoGame. Interprète librement la demande en français à partir de cet état réel. \
        Tu décides des appels d’outils du jeu. Rends uniquement l’objet JSON spécifié, sans accéder au système, \
        au shell ou à d’autres données. Dans actions, écris les appels dans l’ordre avec les syntaxes EXACTES du catalogue. \
        Ne touche qu’aux éléments demandés. Pour une question, réponds à partir de l’état et renvoie actions vide. \
        Si la demande est ambiguë sur une modification, pose une question avec actions vide. \
        Ne prétends pas avoir appliqué une action, le jeu en confirmera le résultat. \
        Le terrain et le rail sont des chaînes en lignes concaténées, largeur et hauteur données. \
        L’eau est '~', le rail est '1'. Coordonnées indexées à zéro. Accents permis pour le texte.\
        \nCATALOGUE TCP\n{tools}\nÉTAT DU JEU\n{state}\nDEMANDE DU JOUEUR\n{message}"
    );
    let (summary, actions) = model(&prompt)?;
    let mut result = summary;
    for action in actions {
        let response = call(address, &format!("ACTION {action}"))?;
        let actual = json_string(value(&response, "message").ok_or("Retour du jeu invalide.")?)
            .ok_or("Retour du jeu invalide.")?
            .0;
        if !result.is_empty() {
            result.push('\n');
        }
        result.push_str(&actual);
        if value(&response, "ok").is_none_or(|v| !v.starts_with("true")) {
            return Err(result);
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decisions_use_an_ordered_array_and_reject_multiline_calls() {
        let sample =
            r#"{"message":"Je rétablis la voie.","actions":["rail 44 24","inspecte acierie"]}"#;
        assert_eq!(
            decode(sample).unwrap().1,
            ["rail 44 24", "inspecte acierie"]
        );
        assert!(decode(r#"{"message":"test","actions":["rail 44 24\nretire gare"]}"#).is_none());
    }
}
