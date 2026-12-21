use std::process::Command;

fn check(args: &[&str], code: i32) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_virtual-qa"))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(code));
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn demo_a_loads_only_active_items() {
    let items = check(&["DEMO_A", "r1", "kiểm thử đăng nhập"], 0);
    assert!(items.contains("fixture-a#1") && items.contains("negative@1"));
    assert_eq!(items.lines().count(), 2);
}

#[test]
fn demo_b_does_not_inherit_demo_a() {
    let items = check(&["DEMO_B", "r1", "LOGIN"], 0);
    assert!(items.contains("fixture-b#1"));
    assert_eq!(items.lines().count(), 1);
}

#[test]
fn draft_unknown_and_missing_scope_do_not_return_content() {
    assert!(check(&["DEMO_A", "r2", "login"], 2).is_empty());
    assert!(check(&["DEMO_A", "r1", "unknown"], 2).is_empty());
    assert!(check(&["OTHER", "r1", "login"], 2).is_empty());
    assert!(check(&[], 1).is_empty());
}
