use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use air::airc::driver;

fn find_c_compiler() -> Option<String> {
    for compiler in ["gcc", "cc", "clang"] {
        if Command::new(compiler)
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
        {
            return Some(compiler.to_string());
        }
    }
    None
}

fn accept_with_timeout(listener: &TcpListener) -> std::net::TcpStream {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match listener.accept() {
            Ok((stream, _)) => return stream,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(Instant::now() < deadline, "connexion loopback non reçue");
                thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("accept loopback : {error}"),
        }
    }
}

#[test]
fn tcp_and_http_work_on_loopback() {
    if find_c_compiler().is_none() {
        eprintln!("aucun compilateur C : test ignoré");
        return;
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = thread::spawn(move || {
        let mut http = accept_with_timeout(&listener);
        let mut request = [0u8; 2048];
        let count = http.read(&mut request).unwrap();
        let request_text = String::from_utf8_lossy(&request[..count]);
        assert!(request_text.starts_with("GET /test HTTP/1.0"), "requête inattendue : {request_text}");
        http.write_all(
            b"HTTP/1.0 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello",
        )
        .unwrap();
        drop(http);

        let mut tcp = accept_with_timeout(&listener);
        let count = tcp.read(&mut request).unwrap();
        assert_eq!(&request[..count], b"ping");
        tcp.write_all(b"pong").unwrap();
    });

    let directory = std::env::temp_dir().join(format!("air_net_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    let source_path = directory.join("network.air");
    let source = format!(
        "import http\nimport net\n\nfun main()\n    response = http.get(\"http://127.0.0.1:{port}/test\")\n    output http.status(response)\n    output http.body(response)\n    socket = net.connect(\"127.0.0.1\", {port})\n    output net.send(socket, \"ping\")\n    output net.recv(socket, 4)\n    net.close(socket)\nend\n\nmain()\n"
    );
    fs::write(&source_path, source).unwrap();
    let executable = directory.join("network");
    driver::build_binary(Path::new("network.air"), &fs::read_to_string(&source_path).unwrap(), &executable)
        .unwrap();
    let output = Command::new(&executable).output().unwrap();
    assert!(
        output.status.success(),
        "programme réseau en échec : {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "200\nhello\n4\npong\n"
    );
    server.join().unwrap();
    let _ = fs::remove_dir_all(directory);
}

#[test]
fn http_rejects_unsafe_urls() {
    if find_c_compiler().is_none() {
        eprintln!("aucun compilateur C : test ignoré");
        return;
    }
    let directory = std::env::temp_dir().join(format!("air_http_invalid_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    let source_path = directory.join("invalid.air");
    let source = "import http\n\nfun main()\n    http.get(\"http://127.0.0.1:80/bad path\")\nend\n\nmain()\n";
    fs::write(&source_path, source).unwrap();
    let executable = directory.join("invalid");
    driver::build_binary(Path::new("invalid.air"), source, &executable).unwrap();
    let output = Command::new(&executable).output().unwrap();
    assert!(!output.status.success(), "une URL avec espace aurait dû être refusée");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("espace"),
        "message d'erreur inattendu : {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let _ = fs::remove_dir_all(directory);
}
