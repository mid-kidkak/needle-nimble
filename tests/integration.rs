use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("needle_nimble")
        .unwrap()
        .assert()
        .success();
}