//! Programs the IDE starts never see the variables it set on itself to pick
//! its GPU driver (daedalus-app/src/gpu.rs). The test binary runs itself
//! again with those variables, as the restarted IDE has them; no `unsafe`.
#![cfg(unix)]

use daedalus_services::lsp::{RENDERER_ENV, tool_command};

const CHILD: &str = "DAEDALUS_RENDERER_ENV_TEST_CHILD";

/// Runs `test` of this binary again with `vars` set.
fn rerun(test: &str, vars: &[(&str, &str)]) -> bool {
    std::process::Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact", "--nocapture", "--include-ignored"])
        .env(CHILD, "1")
        .envs(vars.iter().copied())
        .status()
        .unwrap()
        .success()
}

fn child_env() -> String {
    let out = tool_command("env").output().expect("env runs");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn children_do_not_inherit_the_renderer_variables() {
    assert!(rerun(
        "set_by_the_ide_child",
        &[
            ("KEPT", "yes"),
            ("DAEDALUS_GPU", "selected"),
            ("WGPU_BACKEND", "vulkan"),
            ("VK_DRIVER_FILES", "/x/intel_icd.json"),
            ("VK_ICD_FILENAMES", "/x/intel_icd.json"),
        ],
    ));
}

#[test]
#[ignore = "run by children_do_not_inherit_the_renderer_variables"]
fn set_by_the_ide_child() {
    let text = child_env();
    for k in RENDERER_ENV {
        let leaked = text.lines().any(|l| l.starts_with(&format!("{k}=")));
        assert!(!leaked, "{k} leaked:\n{text}");
    }
    assert!(
        text.lines().any(|l| l == "KEPT=yes"),
        "other variables are kept"
    );
}

#[test]
fn the_users_own_choice_is_passed_on() {
    // DAEDALUS_GPU=all or a user's WGPU_BACKEND: the IDE set nothing itself.
    assert!(rerun(
        "user_choice_child",
        &[("DAEDALUS_GPU", "all"), ("WGPU_BACKEND", "gl")],
    ));
}

#[test]
#[ignore = "run by the_users_own_choice_is_passed_on"]
fn user_choice_child() {
    let text = child_env();
    assert!(text.lines().any(|l| l == "WGPU_BACKEND=gl"), "{text}");
    assert!(text.lines().any(|l| l == "DAEDALUS_GPU=all"), "{text}");
}
