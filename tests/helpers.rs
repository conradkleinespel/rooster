use rooster::{CliInputOutput, OutputType};
use rpassword::{ConfigBuilder, prompt_password_with_config, read_password_with_config};
use rprompt::{prompt_reply_with_config, read_reply_with_config};
use rtoolbox::safe_string::SafeString;
use std::io::Result as IoResult;
use std::io::{Cursor, Write};

/// Struct similar to `RegularInputOutput` but that reads and writes from cursors, useful for tests
#[derive(Default)]
pub struct TestInputOutput {
    #[allow(dead_code)]
    pub stdin_cursor: Cursor<Vec<u8>>,
    pub ttyin_cursor: Cursor<Vec<u8>>,
    pub stdout_cursor: Cursor<Vec<u8>>,
    pub stderr_cursor: Cursor<Vec<u8>>,
    pub ttyout_cursor: Cursor<Vec<u8>>,
}

impl TestInputOutput {
    pub fn new(stdin: &str, ttyin: &str) -> TestInputOutput {
        TestInputOutput {
            stdin_cursor: Cursor::new(stdin.as_bytes().to_owned()),
            ttyin_cursor: Cursor::new(ttyin.as_bytes().to_owned()),
            stdout_cursor: Cursor::new(Vec::new()),
            stderr_cursor: Cursor::new(Vec::new()),
            ttyout_cursor: Cursor::new(Vec::new()),
        }
    }
}

impl CliInputOutput for TestInputOutput {
    fn read_line(&mut self) -> IoResult<String> {
        let config = rprompt::ConfigBuilder::new()
            .input_reader(&mut self.ttyin_cursor)
            .build();
        read_reply_with_config(config)
    }

    fn prompt_line(&mut self, prompt: impl ToString) -> IoResult<String> {
        let config = rprompt::ConfigBuilder::new()
            .input_reader(&mut self.ttyin_cursor)
            .output_writer(&mut self.ttyout_cursor)
            .build();
        prompt_reply_with_config(prompt, config)
    }

    fn read_password(&mut self) -> IoResult<SafeString> {
        let config = ConfigBuilder::new()
            .input_reader(&mut self.ttyin_cursor)
            .output_discard()
            .build();
        read_password_with_config(config).map(SafeString::from_string)
    }

    fn prompt_password(&mut self, prompt: impl ToString) -> IoResult<SafeString> {
        let config = ConfigBuilder::new()
            .input_reader(&mut self.ttyin_cursor)
            .output_writer(&mut self.ttyout_cursor)
            .build();
        prompt_password_with_config(prompt, config).map(SafeString::from_string)
    }

    fn nl(&mut self, output_type: OutputType) {
        match output_type {
            OutputType::Standard => {
                self.stdout_cursor.write_all(b"\n").unwrap();
                self.stdout_cursor.flush().unwrap();
            }
            OutputType::Error => {
                self.stderr_cursor.write_all(b"\n").unwrap();
                self.stderr_cursor.flush().unwrap();
            }
        }
    }

    fn write(&mut self, s: impl ToString, output_type: OutputType) {
        match output_type {
            OutputType::Standard => {
                self.stdout_cursor
                    .write_all(s.to_string().as_bytes())
                    .unwrap();
                self.stdout_cursor.flush().unwrap();
            }
            OutputType::Error => {
                self.stderr_cursor
                    .write_all(s.to_string().as_bytes())
                    .unwrap();
                self.stderr_cursor.flush().unwrap();
            }
        }
    }

    fn writeln(&mut self, s: impl ToString, output_type: OutputType) {
        match output_type {
            OutputType::Standard => {
                self.stdout_cursor
                    .write_all(s.to_string().as_bytes())
                    .unwrap();
                self.stdout_cursor.write_all(b"\n").unwrap();
                self.stdout_cursor.flush().unwrap();
            }
            OutputType::Error => {
                self.stderr_cursor
                    .write_all(s.to_string().as_bytes())
                    .unwrap();
                self.stderr_cursor.write_all(b"\n").unwrap();
                self.stderr_cursor.flush().unwrap();
            }
        }
    }
}

pub mod prelude {
    pub use super::TestInputOutput;
    pub use rooster::main_with_args;
    pub use rtoolbox::env::MockEnv;
    pub fn tempfile() -> PathBuf {
        tempfile::NamedTempFile::new().unwrap().path().to_path_buf()
    }
    use std::path::PathBuf;
}
