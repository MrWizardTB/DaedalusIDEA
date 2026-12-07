//! Run (Shift+F10) in a folder with one source file and no run
//! configuration runs the open file (as Run Current File) for every
//! language the tutorials use, instead of pointing at Edit Configurations
//! (which Daedalus Academy does not have).

use daedalus_core::{AppState, Command};

#[test]
fn one_file_folders_run() {
    // Every language: the all-languages build, Lite and Academy. Other
    // editions run only their own languages.
    if daedalus_core::edition::is_curated() {
        return;
    }
    for (dir, file, text) in [
        ("py", "main.py", "print('hi')\n"),
        ("js", "main.js", "console.log('hi')\n"),
        ("rs", "main.rs", "fn main() { println!(\"hi\"); }\n"),
        ("go", "main.go", "package main\nfunc main() {}\n"),
        (
            "java",
            "Main.java",
            "public class Main { public static void main(String[] a) {} }\n",
        ),
        ("c", "main.c", "int main(void) { return 0; }\n"),
    ] {
        let root = std::env::temp_dir().join(format!("dd-run-{}-{dir}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join(file), text).unwrap();
        let mut s = AppState::default();
        s.apply(Command::OpenProject(root.clone()));
        s.apply(Command::OpenFile(root.join(file)));
        assert!(
            s.run.configs.is_empty(),
            "{dir}: a configuration was detected"
        );
        let started = s.apply(Command::Run);
        assert!(
            started
                .iter()
                .any(|c| matches!(c, Command::StartRun(l) if l.name == file)),
            "{dir}: Run started nothing"
        );
        assert!(
            !s.status.activity.starts_with("Nothing to run")
                && !s.status.activity.starts_with("Open a file"),
            "{dir}: {}",
            s.status.activity
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
