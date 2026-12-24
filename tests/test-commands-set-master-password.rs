mod helpers;

use crate::helpers::prelude::*;

#[test]
fn test_command_set_master_password() {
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
            &["rooster", "set-master-password"],
            &mut TestInputOutput::new("", "xxxx\nabcd\nabcd\n"),
            &rooster_file,
            &env
        )
    );

    assert_eq!(
        1,
        main_with_args(
            &["rooster", "list"],
            &mut TestInputOutput::new("", "xxxx\n"),
            &rooster_file,
            &env
        )
    );
    assert_eq!(
        0,
        main_with_args(
            &["rooster", "list"],
            &mut TestInputOutput::new("", "abcd\n"),
            &rooster_file,
            &env
        )
    );
}
