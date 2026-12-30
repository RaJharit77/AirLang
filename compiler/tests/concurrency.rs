use std::fs;
use std::path::Path;
use std::process::Command;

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

#[test]
fn spawns_and_joins_an_airlang_function() {
    if find_c_compiler().is_none() {
        eprintln!("aucun compilateur C : test ignoré");
        return;
    }
    let directory = std::env::temp_dir().join(format!("air_concurrency_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    let source_path = directory.join("thread.air");
    let source = "import concurrency\n\nfun square(value: Int) -> Int\n    return value * value\nend\n\nfun main()\n    handle = concurrency.spawn(square, 12)\n    output concurrency.join(handle)\nend\n\nmain()\n";
    fs::write(&source_path, source).unwrap();
    let executable = directory.join("thread");
    driver::build_binary(Path::new("thread.air"), source, &executable).unwrap();
    let output = Command::new(&executable).output().unwrap();
    assert!(
        output.status.success(),
        "programme de concurrence en échec : {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "144\n");
    let _ = fs::remove_dir_all(directory);
}
