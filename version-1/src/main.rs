mod agent;
mod mj;
mod world;

use std::fmt::Write as FmtWrite;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use world::{DT, HEIGHT, WIDTH, World};

struct Game {
    world: World,
    playing: bool,
    speed: u8,
}

fn quoted(out: &mut String, value: &str) {
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            _ => out.push(c),
        }
    }
    out.push('"');
}

fn snapshot(game: &Game) -> String {
    let w = &game.world;
    let mut out = String::with_capacity(13000);
    let _ = write!(
        out,
        "{{\"width\":{WIDTH},\"height\":{HEIGHT},\"time\":{:0.2},\"revision\":{},\"playing\":{},\"speed\":{},\"terrain\":\"",
        w.time, w.revision, game.playing, game.speed
    );
    for &p in &w.terrain {
        out.push(char::from(p));
    }
    out.push_str("\",\"rail\":\"");
    for &v in &w.rail {
        out.push(if v { '1' } else { '0' });
    }
    let _ = write!(
        out,
        "\",\"ledger\":{{\"stock\":{:?},\"made\":{:?},\"used\":{:?},\"exported\":{:?}}},\"sites\":[",
        w.stocks(),
        w.ledger.made,
        w.ledger.used,
        w.ledger.exported
    );
    for (i, s) in w.sites.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"id\":{},\"kind\":\"{}\",\"x\":{},\"y\":{},\"enabled\":{},\"linked\":{},\"stock\":{:?},\"capacity\":{},\"period\":{:0.2},\"worked\":{:0.2},\"name\":",
            s.id,
            s.kind.code(),
            s.pos.0,
            s.pos.1,
            s.enabled,
            w.linked(s),
            s.stock,
            s.capacity,
            s.period,
            s.worked
        );
        quoted(&mut out, &s.name);
        out.push_str(",\"status\":");
        quoted(&mut out, w.status(s));
        out.push('}');
    }
    out.push_str("],\"trains\":[");
    for (i, t) in w.trains.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let [x, y] = t.location();
        let _ = write!(
            out,
            "{{\"id\":{},\"x\":{x:0.3},\"y\":{y:0.3},\"heading\":{:?},\"wagons\":{:?},\"stock\":{:?},\"puff\":{:0.3}}}",
            t.id,
            t.heading(),
            t.wagons(),
            t.stock,
            t.puff
        );
    }
    out.push_str("],\"ships\":[");
    for (i, s) in w.ships.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let [x, y] = s.location();
        let _ = write!(
            out,
            "{{\"id\":{},\"x\":{x:0.3},\"y\":{y:0.3},\"heading\":{:?},\"stock\":{},\"phase\":",
            s.id, s.direction, s.stock
        );
        quoted(&mut out, s.phase());
        out.push('}');
    }
    let c = &w.combat;
    let _ = write!(
        out,
        "],\"combat\":{{\"stage\":\"{}\",\"position\":{:?},\"direction\":{:?},\"enemy\":{:?},\"shot_at\":{:0.2},\"aim_since\":{:0.2}}},\"effects\":[",
        c.stage, c.position, c.direction, c.enemy, c.shot_at, c.aim_since
    );
    for (i, e) in w.effects.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"kind\":\"{}\",\"at\":[{},{}],\"to\":[{},{}],\"resource\":{},\"progress\":{:0.3}}}",
            e.kind,
            e.at.0,
            e.at.1,
            e.to.0,
            e.to.1,
            e.resource,
            ((w.time - e.since) / e.duration).clamp(0., 1.)
        );
    }
    out.push_str("]}");
    out
}

fn control(game: &mut Game, action: &str) -> Result<String, String> {
    match action {
        "pause" => game.playing = false,
        "play" => game.playing = true,
        "restart" => game.world.restart(),
        "speed 1" => game.speed = 1,
        "speed 2" => game.speed = 2,
        "speed 4" => game.speed = 4,
        "speed 8" => game.speed = 8,
        _ => return Err("Commande de lecture inconnue.".into()),
    }
    Ok(String::new())
}

struct Request {
    method: String,
    route: String,
    body: String,
    marker: bool,
}

fn request(stream: &mut TcpStream) -> Option<Request> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    if line.len() > 4096 {
        return None;
    }
    let mut start = line.split_whitespace();
    let method = start.next()?.to_owned();
    let route = start.next()?.split('?').next()?.to_owned();
    let mut length = 0usize;
    let mut marker = false;
    for _ in 0..50 {
        line.clear();
        let bytes = reader.read_line(&mut line).ok()?;
        if bytes == 0 || bytes > 4096 {
            return None;
        }
        if line == "\r\n" || line == "\n" {
            let mut body = vec![0; length];
            reader.read_exact(&mut body).ok()?;
            return Some(Request {
                method,
                route,
                body: String::from_utf8(body).ok()?,
                marker,
            });
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        if key.eq_ignore_ascii_case("content-length") {
            length = value.trim().parse().ok()?;
            if length > 2048 {
                return None;
            }
        }
        if key.eq_ignore_ascii_case("x-geogame") {
            marker = value.trim() == "1";
        }
    }
    None
}

fn reply(stream: &mut TcpStream, status: &str, mime: &str, data: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        data.len()
    );
    let _ = stream
        .write_all(header.as_bytes())
        .and_then(|_| stream.write_all(data));
}

fn serve(mut stream: TcpStream, game: &Arc<Mutex<Game>>, folder: &Path, mj_address: SocketAddr) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));
    let Some(req) = request(&mut stream) else {
        reply(
            &mut stream,
            "400 Bad Request",
            "text/plain; charset=utf-8",
            b"Requete invalide.",
        );
        return;
    };
    if req.route == "/api/etat" && req.method == "GET" {
        let data = snapshot(&game.lock().unwrap());
        reply(
            &mut stream,
            "200 OK",
            "application/json; charset=utf-8",
            data.as_bytes(),
        );
        return;
    }
    if req.route == "/api/mj" || req.route == "/api/controle" {
        if req.method != "POST" || !req.marker {
            reply(
                &mut stream,
                "403 Forbidden",
                "text/plain; charset=utf-8",
                b"Interface GeoGame requise.",
            );
            return;
        }
        let result = if req.route == "/api/mj" {
            agent::ask(mj_address, req.body.trim())
        } else {
            control(&mut game.lock().unwrap(), req.body.trim())
        };
        let success = result.is_ok();
        let mut data = format!("{{\"ok\":{success},\"message\":");
        quoted(&mut data, &result.unwrap_or_else(|message| message));
        data.push('}');
        reply(
            &mut stream,
            "200 OK",
            "application/json; charset=utf-8",
            data.as_bytes(),
        );
        return;
    }
    let local = match req.route.as_str() {
        "/" | "/index.html" | "/version-1/" => "version-1/index.html",
        route => route.trim_start_matches('/'),
    };
    let path = Path::new(local);
    let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");
    let allowed = req.method == "GET"
        && path.components().all(|p| matches!(p, Component::Normal(_)))
        && ((local.starts_with("version-1/")
            && matches!(extension, "html" | "css" | "js" | "png" | "ttf"))
            || (local.starts_with("esquisses/") && extension == "png"));
    if allowed && let Ok(data) = fs::read(folder.join(path)) {
        let mime = match extension {
            "html" => "text/html; charset=utf-8",
            "css" => "text/css; charset=utf-8",
            "js" => "text/javascript; charset=utf-8",
            "png" => "image/png",
            "ttf" => "font/ttf",
            _ => "application/octet-stream",
        };
        reply(&mut stream, "200 OK", mime, &data);
    } else {
        reply(
            &mut stream,
            "404 Not Found",
            "text/plain; charset=utf-8",
            b"Fichier absent.",
        );
    }
}

fn main() -> std::io::Result<()> {
    let port = std::env::args()
        .nth(1)
        .map(|p| p.parse::<u16>().expect("port valide"))
        .unwrap_or(4177);
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let socket = TcpListener::bind(("127.0.0.1", port))?;
    let game = Arc::new(Mutex::new(Game {
        world: World::preset(),
        playing: true,
        speed: 2,
    }));
    let mj_port = socket
        .local_addr()?
        .port()
        .checked_add(1)
        .ok_or_else(|| std::io::Error::other("Port MJ indisponible"))?;
    let mj_listener = TcpListener::bind(("127.0.0.1", mj_port))?;
    let mj_address = mj_listener.local_addr()?;
    agent::start(mj_listener, Arc::clone(&game));
    let simulation = Arc::clone(&game);
    thread::spawn(move || {
        let mut time = Instant::now();
        let mut debt = 0.0;
        loop {
            thread::sleep(Duration::from_millis(25));
            let elapsed = time.elapsed().as_secs_f32();
            time = Instant::now();
            let mut g = simulation.lock().unwrap();
            if g.playing {
                debt += (elapsed.min(0.25)) * f32::from(g.speed);
                while debt >= DT {
                    g.world.step(DT);
                    debt -= DT;
                }
            } else {
                debt = 0.;
            }
        }
    });
    println!("GeoGame · Version 1  http://{}/", socket.local_addr()?);
    for opened in socket.incoming() {
        let Ok(stream) = opened else {
            continue;
        };
        let game = Arc::clone(&game);
        let folder = folder.clone();
        thread::spawn(move || serve(stream, &game, &folder, mj_address));
    }
    Ok(())
}
