mod helpers;

use crate::helpers::prelude::*;

#[test]
fn test_command_get() {
    let rooster_file = tempfile();
    let env = MockEnv::new();
    assert_eq!(
        0,
        main_with_args(
            &["rooster", "init", "--force-for-tests"],
            &mut TestInputOutput::new("", "\nxxxx\n"),
            &rooster_file,
            &env
        )
    );

    assert_eq!(
        0,
        main_with_args(
            &["rooster", "add", "-s", "First Website", "first@example.com"],
            &mut TestInputOutput::new("", "xxxx\nabcd\n"),
            &rooster_file,
            &env
        )
    );
    assert_eq!(
        0,
        main_with_args(
            &[
                "rooster",
                "add",
                "-s",
                "Second Website",
                "second@example.com"
            ],
            &mut TestInputOutput::new("", "xxxx\nefgh\n"),
            &rooster_file,
            &env
        )
    );

    // Checking fuzzy-search and password selection
    let mut io = TestInputOutput::new("", "xxxx\n1\n");
    assert_eq!(
        0,
        main_with_args(
            &["rooster", "get", "-s", "wbst"],
            &mut io,
            &rooster_file,
            &env
        )
    );
    let output_as_vecu8 = io.stdout_cursor.into_inner();
    let output_as_string = String::from_utf8_lossy(output_as_vecu8.as_slice());
    assert!(output_as_string.contains("abcd"));
    assert!(output_as_string.contains("first@example.com"));

    // Checking fuzzy-search and password selection
    let mut io = TestInputOutput::new("", "xxxx\n2\n");
    assert_eq!(
        0,
        main_with_args(
            &["rooster", "get", "-s", "wbst"],
            &mut io,
            &rooster_file,
            &env
        )
    );
    let output_as_vecu8 = io.stdout_cursor.into_inner();
    let output_as_string = String::from_utf8_lossy(output_as_vecu8.as_slice());
    assert!(output_as_string.contains("efgh"));
    assert!(output_as_string.contains("second@example.com"));
}

#[cfg(all(unix, not(target_os = "macos")))]
mod clipboard_tests {
    use crate::helpers::prelude::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use tempfile::TempDir;

    const RECORDING_SCRIPT: &str = r#"for argument in "$@"; do
    printf '%s\n' "$argument"
done > "$0.args"
IFS= read -r secret || true
printf '%s' "$secret" > "$0.stdin"
"#;

    fn executable_file(directory: &Path, name: &str, contents: &str) -> PathBuf {
        let path = directory.join(name);
        fs::write(&path, contents).unwrap();
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&path, permissions).unwrap();
        path
    }

    fn fake_command(directory: &Path, name: &str, script: &str) -> PathBuf {
        executable_file(directory, name, &format!("#!/bin/sh\n{script}"))
    }

    fn recorded_path(command: &Path, suffix: &str) -> PathBuf {
        let mut path = command.as_os_str().to_os_string();
        path.push(suffix);
        path.into()
    }

    fn init_password_file(env: &MockEnv) -> PathBuf {
        let path = tempfile();
        assert_eq!(
            0,
            main_with_args(
                &["rooster", "init", "--force-for-tests"],
                &mut TestInputOutput::new("", "\nxxxx\n"),
                &path,
                env
            )
        );
        path
    }

    fn add_password(password_file: &Path, sensitive: &str, env: &MockEnv) -> TestInputOutput {
        let mut io = TestInputOutput::new("", &format!("xxxx\n{sensitive}\n"));
        assert_eq!(
            0,
            main_with_args(
                &["rooster", "add", "Example", "user@example.com"],
                &mut io,
                &password_file.to_path_buf(),
                env
            )
        );

        let stdout = String::from_utf8_lossy(io.stdout_cursor.get_ref());
        let stderr = String::from_utf8_lossy(io.stderr_cursor.get_ref());
        assert!(!stdout.contains(sensitive));
        assert!(!stderr.contains(sensitive));
        io
    }

    fn assert_recorded(command: &Path, args: &str, sensitive: &str) {
        assert_eq!(
            fs::read_to_string(recorded_path(command, ".args")).unwrap(),
            args
        );
        assert_eq!(
            fs::read(recorded_path(command, ".stdin")).unwrap(),
            sensitive.as_bytes()
        );
    }

    fn assert_not_called(command: &Path) {
        assert!(!recorded_path(command, ".args").exists());
        assert!(!recorded_path(command, ".stdin").exists());
    }

    fn assert_copy_succeeded(io: &TestInputOutput) {
        let stdout = String::from_utf8_lossy(io.stdout_cursor.get_ref());
        assert!(stdout.contains(
            "Alright! I've saved your new password. You can paste it anywhere with Ctrl+V."
        ));
    }

    #[test]
    fn wayland_uses_wl_copy_without_calling_x11_tools() {
        let temp = TempDir::new().unwrap();
        let env = MockEnv::new()
            .with_var("PATH", temp.path().to_str().unwrap())
            .with_var("XDG_SESSION_TYPE", "wayland");
        let password_file = init_password_file(&env);
        let wl_copy = fake_command(temp.path(), "wl-copy", RECORDING_SCRIPT);
        let xsel = fake_command(temp.path(), "xsel", RECORDING_SCRIPT);
        let xclip = fake_command(temp.path(), "xclip", RECORDING_SCRIPT);
        let sensitive = "fake value ' ; $HOME && echo nope";

        let io = add_password(&password_file, sensitive, &env);

        assert_copy_succeeded(&io);
        assert_recorded(&wl_copy, "", sensitive);
        assert_not_called(&xsel);
        assert_not_called(&xclip);
    }

    #[test]
    fn wayland_falls_back_to_xsel_when_wl_copy_is_unavailable() {
        let temp = TempDir::new().unwrap();
        let env = MockEnv::new()
            .with_var("PATH", temp.path().to_str().unwrap())
            .with_var("XDG_SESSION_TYPE", "wayland");
        let password_file = init_password_file(&env);
        let xsel = fake_command(temp.path(), "xsel", RECORDING_SCRIPT);
        let xclip = fake_command(temp.path(), "xclip", RECORDING_SCRIPT);
        let sensitive = "fake value when wl-copy is missing";

        let io = add_password(&password_file, sensitive, &env);

        assert_copy_succeeded(&io);
        assert_recorded(&xsel, "-ib\n", sensitive);
        assert_not_called(&xclip);
    }

    #[test]
    fn wayland_falls_back_to_xsel_and_passes_the_secret_only_through_stdin() {
        let temp = TempDir::new().unwrap();
        let env = MockEnv::new()
            .with_var("PATH", temp.path().to_str().unwrap())
            .with_var("XDG_SESSION_TYPE", "wayland");
        let password_file = init_password_file(&env);
        fake_command(temp.path(), "wl-copy", "exit 1\n");
        let xsel = fake_command(temp.path(), "xsel", RECORDING_SCRIPT);
        let xclip = fake_command(temp.path(), "xclip", RECORDING_SCRIPT);
        let sensitive = "fake value ' ; $HOME && echo nope";

        let io = add_password(&password_file, sensitive, &env);

        assert_copy_succeeded(&io);
        assert_recorded(&xsel, "-ib\n", sensitive);
        assert_not_called(&xclip);
    }

    #[test]
    fn x11_falls_back_to_xclip_when_xsel_is_unavailable() {
        let temp = TempDir::new().unwrap();
        let env = MockEnv::new()
            .with_var("PATH", temp.path().to_str().unwrap())
            .with_var("XDG_SESSION_TYPE", "x11");
        let password_file = init_password_file(&env);
        let xclip = fake_command(temp.path(), "xclip", RECORDING_SCRIPT);
        let sensitive = "another fake value with spaces";

        let io = add_password(&password_file, sensitive, &env);

        assert_copy_succeeded(&io);
        assert_recorded(&xclip, "-selection\nclipboard\n", sensitive);
    }

    #[test]
    fn x11_does_not_fall_back_to_xclip_when_xsel_fails() {
        let temp = TempDir::new().unwrap();
        let env = MockEnv::new()
            .with_var("PATH", temp.path().to_str().unwrap())
            .with_var("XDG_SESSION_TYPE", "x11");
        let password_file = init_password_file(&env);
        fake_command(temp.path(), "xsel", "exit 1\n");
        let xclip = fake_command(temp.path(), "xclip", RECORDING_SCRIPT);
        let sensitive = "yet another fake value";

        let io = add_password(&password_file, sensitive, &env);

        let stdout = String::from_utf8_lossy(io.stdout_cursor.get_ref());
        assert!(!stdout.contains("I've saved your new password"));
        assert_not_called(&xclip);
    }

    #[test]
    fn clipboard_command_spawn_failure_reports_an_error_without_falling_back() {
        let temp = TempDir::new().unwrap();
        let env = MockEnv::new()
            .with_var("PATH", temp.path().to_str().unwrap())
            .with_var("XDG_SESSION_TYPE", "x11");
        let password_file = init_password_file(&env);
        executable_file(
            temp.path(),
            "xsel",
            "#!/nonexistent-interpreter-for-rooster-test\n",
        );
        let xclip = fake_command(temp.path(), "xclip", RECORDING_SCRIPT);
        let sensitive = "fake value with an unspawnable xsel";

        let io = add_password(&password_file, sensitive, &env);

        let stdout = String::from_utf8_lossy(io.stdout_cursor.get_ref());
        assert!(stdout.contains(
            "Hmm, I tried to copy your new password to your clipboard, but something went wrong."
        ));
        assert!(!stdout.contains("I've saved your new password"));
        assert_not_called(&xclip);
    }

    #[test]
    fn clipboard_stdin_write_failure_reports_an_error() {
        let temp = TempDir::new().unwrap();
        let env = MockEnv::new()
            .with_var("PATH", temp.path().to_str().unwrap())
            .with_var("XDG_SESSION_TYPE", "x11");
        let password_file = init_password_file(&env);
        fake_command(temp.path(), "xsel", "exit 0\n");
        let xclip = fake_command(temp.path(), "xclip", RECORDING_SCRIPT);
        let sensitive = "x".repeat(1024 * 1024);

        let io = add_password(&password_file, &sensitive, &env);

        let stdout = String::from_utf8_lossy(io.stdout_cursor.get_ref());
        assert!(stdout.contains(
            "Hmm, I tried to copy your new password to your clipboard, but something went wrong."
        ));
        assert!(!stdout.contains("I've saved your new password"));
        assert_not_called(&xclip);
    }

    #[test]
    fn clipboard_failure_preserves_the_existing_cli_output() {
        let temp = TempDir::new().unwrap();
        let env = MockEnv::new()
            .with_var("PATH", temp.path().to_str().unwrap())
            .with_var("XDG_SESSION_TYPE", "x11");
        let password_file = init_password_file(&env);
        let sensitive = "fake value that must not leak";

        let io = add_password(&password_file, sensitive, &env);

        let stdout = String::from_utf8_lossy(io.stdout_cursor.get_ref());
        assert!(stdout.contains(
            "Hmm, I tried to copy your new password to your clipboard, but something went wrong."
        ));
        assert!(stdout.contains("Don't worry, it's saved"));
        assert!(!stdout.contains("I've saved your new password"));
    }
}
