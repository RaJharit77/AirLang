use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn find_c_compiler() -> bool {
    for cc in ["gcc", "cc", "clang"] {
        if Command::new(cc)
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
        {
            return true;
        }
    }
    false
}

fn project_dir() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let directory = std::env::temp_dir().join(format!(
        "air_io_test_{}_{nonce}",
        std::process::id()
    ));
    fs::create_dir_all(&directory).unwrap();
    directory
}

#[test]
fn mkdir_and_getenv_work() {
    if !find_c_compiler() {
        eprintln!("aucun compilateur C : test ignoré");
        return;
    }
    let directory = project_dir();
    let source = directory.join("main.air");
    fs::write(directory.join("file"), "pas un dossier").unwrap();
    fs::write(
        &source,
        "import io\n\
         directory = io.getenv(\"WIND_IO_TEST_DIR\") + \"/nested\"\n\
         created = io.mkdir(directory)\n\
         output created\n\
         output io.mkdir(directory)\n\
         output io.mkdir(io.getenv(\"WIND_IO_TEST_DIR\") + \"/file\")\n\
         output io.exists(directory)\n\
         output io.getenv(\"WIND_IO_TEST_VALUE\")\n\
         output \"[\" + io.getenv(\"WIND_IO_TEST_MISSING\") + \"]\"\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_air"))
        .arg("run")
        .arg(&source)
        .current_dir(&directory)
        .env("WIND_IO_TEST_DIR", &directory)
        .env("WIND_IO_TEST_VALUE", "valeur")
        .env_remove("WIND_IO_TEST_MISSING")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "air run a échoué :\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "true\ntrue\nfalse\ntrue\nvaleur\n[]\n"
    );
    assert!(directory.join("nested").is_dir());
    let _ = fs::remove_dir_all(directory);
}
