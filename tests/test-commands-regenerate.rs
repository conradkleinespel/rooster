mod helpers;

use crate::helpers::prelude::*;

#[test]
fn test_command_regenerate() {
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

    // Password exists
    assert_eq!(
        1,
        main_with_args(
            &["rooster", "generate", "-s", "Youtube", "yt@example.com"],
            &mut TestInputOutput::new("", "xxxx\n"),
            &rooster_file,
            &env
        )
    );

    let mut io_1 = TestInputOutput::new("", "xxxx\n");
    assert_eq!(
        0,
        main_with_args(
            &["rooster", "get", "-s", "youtube"],
            &mut io_1,
            &rooster_file,
            &env
        )
    );
    let output_1_as_vecu8 = io_1.stdout_cursor.into_inner();
    let output_1_as_string = String::from_utf8_lossy(output_1_as_vecu8.as_slice());

    assert_eq!(
        0,
        main_with_args(
            &["rooster", "regenerate", "-s", "Youtube"],
            &mut TestInputOutput::new("", "xxxx\n"),
            &rooster_file,
            &env
        )
    );

    let mut io_2 = TestInputOutput::new("", "xxxx\n");
    assert_eq!(
        0,
        main_with_args(
            &["rooster", "get", "-s", "youtube"],
            &mut io_2,
            &rooster_file,
            &env
        )
    );
    let output_2_as_vecu8 = io_2.stdout_cursor.into_inner();
    let output_2_as_string = String::from_utf8_lossy(output_2_as_vecu8.as_slice());

    assert_ne!(output_1_as_string, output_2_as_string);
}
