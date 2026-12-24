mod helpers;

use crate::helpers::prelude::*;

#[test]
fn test_command_change() {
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
            &["rooster", "generate", "-s", "Youtube", "yt@example.com"],
            &mut TestInputOutput::new("", "xxxx\n"),
            &rooster_file,
            &env
        )
    );

    assert_eq!(
        0,
        main_with_args(
            &["rooster", "change", "-s", "youtube"],
            &mut TestInputOutput::new("", "xxxx\nabcd\n"),
            &rooster_file,
            &env
        )
    );

    let mut io = TestInputOutput::new("", "xxxx\n");
    assert_eq!(
        0,
        main_with_args(
            &["rooster", "get", "-s", "youtube"],
            &mut io,
            &rooster_file,
            &env
        )
    );
    let output_as_vecu8 = io.stdout_cursor.into_inner();
    let output_as_string = String::from_utf8_lossy(output_as_vecu8.as_slice());
    assert!(output_as_string.contains("abcd"));
    assert!(output_as_string.contains("yt@example.com"));

    // Empty passwords are disallowed
    assert_eq!(
        1,
        main_with_args(
            &["rooster", "change", "-s", "youtube"],
            &mut TestInputOutput::new("", "xxxx\n\n"),
            &rooster_file,
            &env
        )
    );
}
