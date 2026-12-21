#![allow(clippy::disallowed_methods)]

use liannu_cli::{run, CliInput, Command, PolicyAction};

#[test]
fn bundled_policy_examples_pass_in_ci() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/policy-tests");
    let input = CliInput {
        command: Command::Policy {
            action: PolicyAction::Test {
                path: path.display().to_string(),
            },
        },
        stdin: String::new(),
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let code = run(&input, &mut stdout, &mut stderr);
    assert_eq!(code, 0, "{}", String::from_utf8_lossy(&stderr));
    assert!(String::from_utf8(stdout)
        .expect("stdout")
        .contains("4 passed; 0 failed"));
}
