#![forbid(unsafe_code)]

use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    process::Command,
};

use redstack_compiler::{compile, compile_scenario, validate_topology};
use redstack_ir::{Scenario, Topology};
use redstack_recon::analyze;

const INDEX: &str = include_str!("../../../frontend/index.html");
const STYLES: &str = include_str!("../../../frontend/styles.css");
const APP: &str = include_str!("../../../frontend/app.js");
const SPLASH_ART: &[u8] =
    include_bytes!("../../../Crimson-eyed jaguar in tropical hacker noir.png");
const EXAMPLES: &[(&str, &str, &str)] = &[
    (
        "defense-starter",
        "Defense · Starter",
        include_str!("../../../blueprints/defense-starter.json"),
    ),
    (
        "defense-enterprise-ad",
        "Defense · Enterprise AD",
        include_str!("../../../blueprints/defense-enterprise-ad.json"),
    ),
    (
        "defense-kubernetes",
        "Defense · Kubernetes observability",
        include_str!("../../../blueprints/defense-kubernetes-observability.json"),
    ),
    (
        "defense-hybrid",
        "Defense · Hybrid identity + Kubernetes",
        include_str!("../../../blueprints/defense-hybrid-identity-kubernetes.json"),
    ),
    (
        "defense-massive-triage",
        "Defense · Massive DMZ triage map",
        include_str!("../../../blueprints/defense-massive-dmz-triage.json"),
    ),
    (
        "defense-cidr-tomcat",
        "Defense · /24 NAT Tomcat + RMQ + DB2",
        include_str!("../../../blueprints/defense-cidr-tomcat-db2-rmq.json"),
    ),
    (
        "defense-soc-ha-dr",
        "Defense · SOC HA + DR + storage",
        include_str!("../../../blueprints/defense-soc-ha-dr-storage.json"),
    ),
    (
        "defense-casino-greko",
        "Defense · Casino GREKO federation",
        include_str!("../../../blueprints/defense-casino-greko.json"),
    ),
    (
        "vector-rdp",
        "Vector Lab · Exposed RDP",
        include_str!("../../../blueprints/defense-vector-rdp-exposure.json"),
    ),
    (
        "vector-ssh",
        "Vector Lab · Flat SSH administration",
        include_str!("../../../blueprints/defense-vector-ssh-flat-network.json"),
    ),
    (
        "vector-web-data",
        "Vector Lab · Public web to data",
        include_str!("../../../blueprints/defense-vector-public-web-data.json"),
    ),
    (
        "vector-k8s-supply",
        "Vector Lab · Kubernetes supply chain",
        include_str!("../../../blueprints/defense-vector-k8s-supply-chain.json"),
    ),
    (
        "vector-ransomware",
        "Vector Lab · Ransomware recovery",
        include_str!("../../../blueprints/defense-vector-ransomware-recovery.json"),
    ),
    (
        "offense-minimal",
        "Offense planning · Minimal exercise",
        include_str!("../../../blueprints/offense-planning-minimal.json"),
    ),
    (
        "offense-segmented",
        "Offense planning · Segmented architecture",
        include_str!("../../../blueprints/offense-planning-segmented.json"),
    ),
    (
        "offense-kubernetes",
        "Offense planning · Kubernetes assessment",
        include_str!("../../../blueprints/offense-kubernetes-assessment.json"),
    ),
];
const MAX_REQUEST: usize = 2 * 1024 * 1024;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = "127.0.0.1:7878";
    let listener = TcpListener::bind(address)?;
    let url = format!("http://{address}");
    println!("redStackPro visual canvas: {url}");
    println!("local compiler only; no deployment execution or credential handling");
    if !std::env::args().any(|argument| argument == "--no-open") {
        open_browser(&url);
    }
    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                if let Err(error) = handle(&mut stream) {
                    eprintln!("request failed: {error}");
                }
            }
            Err(error) => eprintln!("connection failed: {error}"),
        }
    }
    Ok(())
}

fn handle(stream: &mut TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    let request = read_request(stream)?;
    let first_line = request.headers.lines().next().unwrap_or_default();
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let path = parts.next().unwrap_or_default();
    match (method, path) {
        ("GET", "/") => respond(stream, 200, "text/html; charset=utf-8", INDEX),
        ("GET", "/styles.css") => respond(stream, 200, "text/css; charset=utf-8", STYLES),
        ("GET", "/app.js") => respond(stream, 200, "text/javascript; charset=utf-8", APP),
        ("GET", "/splash-art.png") => respond_bytes(stream, 200, "image/png", SPLASH_ART),
        ("GET", "/Crimson-eyed%20jaguar%20in%20tropical%20hacker%20noir.png") => {
            respond_bytes(stream, 200, "image/png", SPLASH_ART)
        }
        ("GET", "/api/health") => respond(stream, 200, "application/json", r#"{"ok":true}"#),
        ("GET", "/api/examples") => api_examples(stream),
        ("POST", "/api/validate") => api_validate(stream, &request.body),
        ("POST", "/api/compile") => api_compile(stream, &request.body),
        ("POST", "/api/compile-scenario") => api_compile_scenario(stream, &request.body),
        ("POST", "/api/recon") => api_recon(stream, &request.body),
        _ => respond(stream, 404, "application/json", r#"{"error":"not found"}"#),
    }
}

#[derive(serde::Deserialize)]
struct ScenarioCompileRequest {
    topology: Topology,
    scenario: Scenario,
}

fn api_compile_scenario(
    stream: &mut TcpStream,
    body: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    match serde_json::from_slice::<ScenarioCompileRequest>(body) {
        Ok(request) => match compile_scenario(request.topology, request.scenario) {
            Ok(output) => json(stream, 200, &output),
            Err(error) => json(
                stream,
                422,
                &serde_json::json!({"error": error.to_string()}),
            ),
        },
        Err(error) => json(
            stream,
            400,
            &serde_json::json!({"error": error.to_string()}),
        ),
    }
}

fn api_examples(stream: &mut TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    let examples = EXAMPLES
        .iter()
        .map(|(id, label, source)| {
            Ok(serde_json::json!({
                "id": id,
                "label": label,
                "topology": serde_json::from_str::<Topology>(source)?,
            }))
        })
        .collect::<Result<Vec<_>, serde_json::Error>>()?;
    json(stream, 200, &serde_json::json!({ "examples": examples }))
}

struct HttpRequest {
    headers: String,
    body: Vec<u8>,
}

fn read_request(stream: &mut TcpStream) -> Result<HttpRequest, Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    let mut buffer = [0_u8; 8192];
    let header_end = loop {
        let count = stream.read(&mut buffer)?;
        if count == 0 {
            return Err("connection closed before request completed".into());
        }
        bytes.extend_from_slice(&buffer[..count]);
        if bytes.len() > MAX_REQUEST {
            return Err("request exceeds 2 MiB limit".into());
        }
        if let Some(position) = bytes.windows(4).position(|window| window == b"\r\n\r\n") {
            break position + 4;
        }
    };
    let headers = String::from_utf8(bytes[..header_end].to_vec())?;
    let content_length = headers
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(0);
    if content_length > MAX_REQUEST {
        return Err("request body exceeds 2 MiB limit".into());
    }
    while bytes.len() - header_end < content_length {
        let count = stream.read(&mut buffer)?;
        if count == 0 {
            return Err("connection closed before body completed".into());
        }
        bytes.extend_from_slice(&buffer[..count]);
    }
    Ok(HttpRequest {
        headers,
        body: bytes[header_end..header_end + content_length].to_vec(),
    })
}

fn api_validate(stream: &mut TcpStream, body: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    match serde_json::from_slice::<Topology>(body) {
        Ok(topology) => match validate_topology(topology) {
            Ok((graph, validation)) => json(
                stream,
                200,
                &serde_json::json!({"graph": graph, "validation": validation}),
            ),
            Err(error) => json(
                stream,
                422,
                &serde_json::json!({"error": error.to_string()}),
            ),
        },
        Err(error) => json(
            stream,
            400,
            &serde_json::json!({"error": error.to_string()}),
        ),
    }
}

fn api_compile(stream: &mut TcpStream, body: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    match serde_json::from_slice::<Topology>(body) {
        Ok(topology) => match compile(topology) {
            Ok(output) => json(stream, 200, &output),
            Err(error) => json(
                stream,
                422,
                &serde_json::json!({"error": error.to_string()}),
            ),
        },
        Err(error) => json(
            stream,
            400,
            &serde_json::json!({"error": error.to_string()}),
        ),
    }
}

fn api_recon(stream: &mut TcpStream, body: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    match serde_json::from_slice::<Topology>(body) {
        Ok(topology) => match validate_topology(topology) {
            Ok((graph, validation)) if !validation.has_errors() => {
                json(stream, 200, &analyze(&graph))
            }
            Ok((_, validation)) => json(
                stream,
                422,
                &serde_json::json!({"error": format!("model has {} validation error(s)", validation.error_count())}),
            ),
            Err(error) => json(
                stream,
                422,
                &serde_json::json!({"error": error.to_string()}),
            ),
        },
        Err(error) => json(
            stream,
            400,
            &serde_json::json!({"error": error.to_string()}),
        ),
    }
}

fn json(
    stream: &mut TcpStream,
    status: u16,
    value: &impl serde::Serialize,
) -> Result<(), Box<dyn std::error::Error>> {
    respond(
        stream,
        status,
        "application/json; charset=utf-8",
        &serde_json::to_string(value)?,
    )
}

fn respond(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    respond_bytes(stream, status, content_type, body.as_bytes())
}

fn respond_bytes(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        422 => "Unprocessable Entity",
        _ => "Error",
    };
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'self'; img-src 'self'; script-src 'self'; style-src 'self'\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)?;
    Ok(())
}

fn open_browser(url: &str) {
    let result = if cfg!(target_os = "macos") {
        Command::new("open").arg(url).spawn()
    } else if cfg!(target_os = "windows") {
        Command::new("cmd").args(["/C", "start", url]).spawn()
    } else {
        Command::new("xdg-open").arg(url).spawn()
    };
    if result.is_err() {
        eprintln!("open {url} in a browser");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_examples_parse_validate_and_compile() {
        for (id, _, source) in EXAMPLES {
            let topology: Topology = serde_json::from_str(source).expect("example must parse");
            let (_, report) = validate_topology(topology.clone()).expect("example must normalize");
            assert!(!report.has_errors(), "{id} has validation errors");
            let output = compile(topology).expect("example must compile");
            assert!(!output.files.is_empty(), "{id} emitted no files");
        }
    }
}
