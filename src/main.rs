use anyhow::{Result, ensure};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" {
        println!("{}", include_str!("../README.md"));
        return Ok(());
    }
    run(&args)
}

use serde_json::json;
use sysinfo::{ProcessesToUpdate, System};
use tiny_http::{Header, Response, Server};
fn allowed(host: &str) -> bool {
    host == "127.0.0.1:7719"
}
fn run(a: &[String]) -> Result<()> {
    ensure!(a[0] == "live", "see --help");
    let server = Server::http("127.0.0.1:7719").map_err(|e| anyhow::anyhow!("{e}"))?;
    println!("X-Ray  /  http://127.0.0.1:7719");
    let mut sys = System::new();
    let mut last = None;
    let mut body = String::new();
    for req in server.incoming_requests() {
        let host = req
            .headers()
            .iter()
            .any(|h| h.field.equiv("Host") && allowed(h.value.as_str()));
        if req.method() != &tiny_http::Method::Get || !host || !matches!(req.url(), "/" | "/data") {
            let _ = req.respond(Response::empty(404));
            continue;
        }
        let (mime, text) = if req.url() == "/" {
            (
                "text/html; charset=utf-8",
                include_str!("atlas.html").to_owned(),
            )
        } else {
            let now = std::time::Instant::now();
            if last.is_none_or(|t| now.duration_since(t).as_millis() > 800) {
                last = Some(now);
                sys.refresh_processes(ProcessesToUpdate::All, true);
                let mut list: Vec<_> = sys.processes().values().collect();
                list.sort_by(|a, b| b.cpu_usage().total_cmp(&a.cpu_usage()));
                body = serde_json::to_string(
                    &list
                        .iter()
                        .take(80)
                        .map(|p| {
                            let io = p.disk_usage();
                            json!([
                                p.name().to_string_lossy(),
                                p.pid().as_u32(),
                                p.cpu_usage(),
                                p.memory(),
                                io.total_read_bytes,
                                io.total_written_bytes
                            ])
                        })
                        .collect::<Vec<_>>(),
                )?;
            }
            ("application/json", body.clone())
        };
        let mut r = Response::from_string(text);
        for (k, v) in [
            ("Content-Type", mime),
            ("Cache-Control", "no-store"),
            ("Cross-Origin-Resource-Policy", "same-origin"),
            ("Referrer-Policy", "no-referrer"),
            ("X-Frame-Options", "DENY"),
            ("X-Content-Type-Options", "nosniff"),
        ] {
            r.add_header(Header::from_bytes(k, v).unwrap())
        }
        let _ = req.respond(r);
    }
    Ok(())
}
#[test]
fn reject_other_hosts() {
    assert!(!allowed("example.com"));
    assert!(allowed("127.0.0.1:7719"))
}
