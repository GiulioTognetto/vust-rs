use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tiny_http::{Header, Response, Server};
use wasm_bindgen_cli_support::Bindgen;

pub fn serve(pkg_name: &str, addr: &str, title: &str, root_selector: &str) {
    // Find the package directory (where Cargo.toml for this package is)
    let package_dir = find_package_dir(pkg_name);
    let dist_dir = package_dir.join("dist");
    let target_dir = find_target_dir();
    fs::create_dir_all(&dist_dir).expect("failed to create dist dir");

    println!("[vust] Compiling `{pkg_name}` for wasm32-unknown-unknown...");
    let status = Command::new("cargo")
        .args([
            "build",
            "-p",
            pkg_name,
            "--target",
            "wasm32-unknown-unknown",
            "--target-dir",
            target_dir.to_str().unwrap(),
        ])
        .status()
        .expect("failed to execute cargo build");

    assert!(status.success(), "[vust] WASM build failed");

    let bin_name = pkg_name.replace('-', "_");
    let wasm_path = target_dir
        .join("wasm32-unknown-unknown")
        .join("debug")
        .join(format!("{bin_name}.wasm"));

    println!("[vust] Generating JS bindings...");
    Bindgen::new()
        .input_path(&wasm_path)
        .web(true)
        .expect("failed to configure web target")
        .generate(&dist_dir)
        .expect("wasm-bindgen generation failed");

    // Write index.html to dist dir
    let app_id = root_selector.trim_start_matches('#');
    let index_html = format!(
        r#"<!DOCTYPE html>
<html lang="it">
<head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>{title}</title>
</head>
<body>
    <div id="{app_id}"></div>
    <script type="module">
        import init from "./{bin_name}.js";
        init("./{bin_name}_bg.wasm");
    </script>
</body>
</html>"#
    );
    fs::write(dist_dir.join("index.html"), index_html).expect("failed to write index.html");

    let server = Server::http(addr).expect("failed to bind HTTP server");
    println!("[vust] Serving `{pkg_name}` at http://{addr}");

    for request in server.incoming_requests() {
        let url_path = request.url().split('?').next().unwrap_or("/");

        let response = match url_path {
            "/" | "/index.html" => Response::from_file(
                fs::File::open(dist_dir.join("index.html")).unwrap()
            ).with_header(
                Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap(),
            ).boxed(),
            path => {
                let rel = path.trim_start_matches('/');
                let file_path = dist_dir.join(rel);
                if file_path.is_file() {
                    let bytes = fs::read(&file_path).unwrap_or_default();
                    let mime = if rel.ends_with(".js") {
                        "application/javascript; charset=utf-8"
                    } else if rel.ends_with(".wasm") {
                        "application/wasm"
                    } else if rel.ends_with(".css") {
                        "text/css; charset=utf-8"
                    } else if rel.ends_with(".html") {
                        "text/html; charset=utf-8"
                    } else {
                        "application/octet-stream"
                    };
                    Response::from_data(bytes)
                        .with_header(Header::from_bytes(&b"Content-Type"[..], mime.as_bytes()).unwrap())
                        .with_header(Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap())
                        .with_chunked_threshold(usize::MAX)
                        .boxed()
                } else {
                    Response::from_string("404 Not Found").with_status_code(404).boxed()
                }
            }
        };

        let _ = request.respond(response);
    }
}

fn find_target_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("CARGO_TARGET_DIR") {
        return PathBuf::from(dir);
    }
    let mut cur = std::env::current_dir().unwrap();
    loop {
        let candidate = cur.join("target");
        if candidate.is_dir() {
            return candidate;
        }
        if !cur.pop() {
            return Path::new("target").to_path_buf();
        }
    }
}

fn find_package_dir(pkg_name: &str) -> PathBuf {
    // First try: look for Cargo.toml with matching package name
    let mut cur = std::env::current_dir().unwrap();
    loop {
        let cargo_toml = cur.join("Cargo.toml");
        if cargo_toml.is_file() {
            let content = fs::read_to_string(&cargo_toml).unwrap_or_default();
            if content.contains(&format!("name = \"{pkg_name}\"")) || content.contains(&format!("name = '{pkg_name}'")) {
                return cur;
            }
        }
        if !cur.pop() {
            break;
        }
    }
    // Fallback: look in examples/{pkg_name}
    let examples_dir = std::env::current_dir().unwrap().join("examples").join(pkg_name);
    if examples_dir.is_dir() {
        return examples_dir;
    }
    // Final fallback: current directory
    std::env::current_dir().unwrap()
}