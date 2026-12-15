//! Nội dung của `action.yml` và `.github/workflows/release.yml`.
//! Việc chạy thật nằm ở workflow release (job verify, action-test); ở đây ghim những điều
//! Specification hứa, để sửa tệp mà quên lời hứa thì test đỏ.

fn read(rel: &str) -> Option<String> {
    // Crate bị chép riêng (cargo mutants) thì không có tệp ở gốc repo: bỏ qua.
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(rel),
    )
    .ok()
}

#[test]
fn action_chay_acf_check() {
    let Some(a) = read("action.yml") else { return };
    for part in [
        "using: composite",
        "acf check --base \"$BASE\"",
        "acf check --base \"origin/$BASE\"",
        "inputs.base || github.base_ref",
        "releases/download/$ACTION_REF/$asset",
        "--path \"$ACTION_PATH/acf\" --bin acf",
        "acf-x86_64-unknown-linux-musl.tar.gz",
        "acf-aarch64-apple-darwin.tar.gz",
    ] {
        assert!(a.contains(part), "action.yml lacks `{part}`");
    }
    // SR-31: build from source outside the caller's tree, so the pull request's
    // .cargo/config.toml or rust-toolchain.toml cannot control the build.
    let build = &a[a.find("else").expect("else branch")..];
    let cd = build.find("cd \"$RUNNER_TEMP\"\n");
    let install = build.find("cargo install");
    assert!(
        matches!((cd, install), (Some(c), Some(i)) if c < i),
        "action.yml must `cd \"$RUNNER_TEMP\"` before `cargo install`"
    );
}

#[test]
fn phat_hanh_ba_nen_tang() {
    let Some(r) = read(".github/workflows/release.yml") else {
        return;
    };
    for target in [
        "x86_64-pc-windows-msvc",
        "aarch64-apple-darwin",
        "x86_64-unknown-linux-musl",
    ] {
        assert_eq!(
            r.matches(&format!("target: {target}")).count(),
            2,
            "{target}: build and verify"
        );
    }
    for part in [
        "test \"v$v\" = \"$GITHUB_REF_NAME\"",
        "test \"$got\" = \"acf $v\"",
        "env -i out/",
        "statically linked",
        "needs: build",
        "needs: verify",
        "if: startsWith(github.ref, 'refs/tags/')",
        "steps.red.outcome != 'failure'",
    ] {
        assert!(r.contains(part), "release.yml lacks `{part}`");
    }
}
