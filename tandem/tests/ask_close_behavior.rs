use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_tandem"))
}

fn output(root: &std::path::Path, args: &[&str]) -> Output {
    bin().current_dir(root).args(args).output().unwrap()
}

fn run(root: &std::path::Path, args: &[&str]) -> String {
    let output = output(root, args);
    assert!(
        output.status.success(),
        "{args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn root(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "tandem-cli-ask-close-{name}-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

/// An `ask` closes only by a human's answer: complete and cancel refuse it
/// without a reviewer, leave it on the Board, and succeed once one is named.
#[test]
fn ask_task_closes_only_with_a_reviewer() {
    let root_dir = root("reviewer");
    std::fs::create_dir_all(&root_dir).unwrap();
    run(&root_dir, &["init", "--title", "ask close"]);
    run(&root_dir, &["add", "task", "Asked", "--tag", "ask"]);
    run(&root_dir, &["add", "task", "Plain"]);

    for args in [
        vec!["complete", "task-1"],
        vec!["complete", "task-1", "--reviewer", "  "],
        vec!["cancel", "task-1", "--note", "no"],
    ] {
        let refused = output(&root_dir, &args);
        assert!(!refused.status.success(), "{args:?} unexpectedly succeeded");
        assert!(
            String::from_utf8_lossy(&refused.stderr).contains("an ask closes only"),
            "{args:?}: {}",
            String::from_utf8_lossy(&refused.stderr)
        );
        assert!(root_dir.join(".tandem/tasks/task-1.md").exists());
        assert!(!root_dir.join(".tandem/logs/task-1.md").exists());
    }

    run(&root_dir, &["complete", "task-2"]);
    run(&root_dir, &["complete", "task-1", "--reviewer", "Algorant"]);
    assert!(root_dir.join(".tandem/logs/task-1.md").exists());
    assert!(!root_dir.join(".tandem/tasks/task-1.md").exists());

    std::fs::remove_dir_all(root_dir).unwrap();
}
