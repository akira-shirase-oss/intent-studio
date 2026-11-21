//! The shipped server's hardening, proved on the real binary: deleting the
//! `harden_process()` call in `main` fails this — a test that only exercises
//! the function cannot see whether the process entry point calls it. The
//! hardening itself lives in `intent_render::harden` (which the gate
//! Linux-clippy's); this only proves `main` invokes it. Off Linux the flag
//! does not exist, so the probe must refuse instead of pretending a state.

use std::process::Command;

#[test]
fn the_started_server_reports_non_dumpable() {
    let output = Command::new(env!("CARGO_BIN_EXE_intent-server"))
        .arg("probe-dumpable")
        .output()
        .unwrap();
    if cfg!(target_os = "linux") {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "NotDumpable",
            "the server did not go non-dumpable: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    } else {
        assert!(
            !output.status.success(),
            "the dumpable probe must refuse where the flag does not exist"
        );
    }
}
