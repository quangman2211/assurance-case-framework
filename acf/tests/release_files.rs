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
    assert!(
        builds_outside_caller(&a),
        "action.yml must `cd \"$RUNNER_TEMP\"` on the line before `cargo install`"
    );
}

/// SR-31: in the "Install acf" step, after the line `else`, the line right before
/// `cargo install` is `cd "$RUNNER_TEMP"`, so the caller's .cargo/config.toml or
/// rust-toolchain.toml cannot control the build. Lines are compared whole.
fn builds_outside_caller(action: &str) -> bool {
    let lines: Vec<&str> = action.lines().map(str::trim).collect();
    let Some(step) = lines.iter().position(|l| *l == "- name: Install acf") else {
        return false;
    };
    let step = &lines[step + 1..];
    let step = &step[..step
        .iter()
        .position(|l| l.starts_with("- name:"))
        .unwrap_or(step.len())];
    let Some(e) = step.iter().position(|l| *l == "else") else {
        return false;
    };
    let after = &step[e + 1..];
    match after.iter().position(|l| l.starts_with("cargo install ")) {
        Some(i) if i > 0 => after[i - 1] == "cd \"$RUNNER_TEMP\"",
        _ => false,
    }
}

#[test]
fn sr31_build_ngoai_cay() {
    let good = "    - name: Install acf\n      run: |\n        if x; then\n          y\n        else\n          # comment\n          cd \"$RUNNER_TEMP\"\n          cargo install --path p\n        fi\n    - name: acf check\n";
    assert!(builds_outside_caller(good));
    for bad in [
        good.replace("cd \"$RUNNER_TEMP\"", "# cd \"$RUNNER_TEMP\""),
        good.replace(
            "        else\n          # comment",
            "        # else\n          # comment",
        ),
        good.replace(
            "cargo install --path",
            "RUSTC_WRAPPER=w cargo install --path",
        ),
        good.replace("cd \"$RUNNER_TEMP\"\n          cargo", "cargo"),
        good.replace("- name: Install acf", "- name: Other"),
    ] {
        assert!(!builds_outside_caller(&bad), "{bad}");
    }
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
