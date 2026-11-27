use std::{env::Args, path::Path};

pub struct Arguments {
    pub should_exit: bool,
    pub executable_file_path: Option<String>,
    pub running_at_frequency_hz: Option<u32>,
    pub show_information: bool,
    pub no_vertical_synchronization: bool,
}

impl Arguments {
    pub fn parse() -> Self {
        let mut should_exit: bool = false;
        let mut is_help: bool = false;
        let mut arguments: Args = std::env::args();
        let path_string: String = arguments.next().unwrap();
        let path: &Path = Path::new(&path_string);
        let mut executable_file_path: Option<String> = None;
        let mut running_at_frequency_hz: Option<u32> = None;
        let mut show_information: bool = false;
        let mut no_vertical_synchronization: bool = false;

        // bit0: should_parse_executable, bit1: is_parsed_executable
        // bit2: should_parse_frequency, bit3: is_parsed_frequency
        let mut temp: u8 = 0;

        macro_rules! error_exit {
            ($($arg:tt)*) => {
                println!($($arg)*);
                should_exit = true;
                break;
            };
        }

        while let Some(argument) = arguments.next() {
            if argument == "--help" {
                println!(
                    "\x1b[0mA CHIP-8 virtual machine, running programs

\x1b[1;32mUsage: \x1b[1;96m{} \x1b[0;36m[OPTIONS]

\x1b[1;32mOptions:
  \x1b[1;96m-r\x1b[0m, \x1b[1;96m--run \x1b[0;36m<PATH>
      \x1b[0mThe path of the program to run

  \x1b[1;96m-f\x1b[0m, \x1b[1;96m--frequency \x1b[0;36m<FREQUENCY_HZ>
      \x1b[0mThe main frequency at which Tuff Virtual Machine will run. Leave empty to run at frequency of 500Hz by default. Type '\x1b[1;33m0\x1b[0m' to enable unlimited mode (unstable)

  \x1b[1;96m-i\x1b[0m, \x1b[1;96m--with-debug-information
      \x1b[0mShow debug information

      \x1b[1;96m--no-vertical-synchronization
      \x1b[0mDisable 60Hz frame synchronization. By default, the VM waits for the render thread

  \x1b[1;96m-h\x1b[0m, \x1b[1;96m--help
      \x1b[0mPrint help (see a summary with '\x1b[1;33m-h\x1b[0m')

  \x1b[1;96m-V\x1b[0m, \x1b[1;96m--version
      \x1b[0mPrint version\x1b[0m",
                    path.file_name().unwrap().to_str().unwrap()
                );
                should_exit = true;
                is_help = true;
                break;
            } else if argument == "--version" {
                println!("\x1b[0mTuff Virtual Machine {}", env!("CARGO_PKG_VERSION"));
                should_exit = true;
                is_help = true;
                break;
            } else if argument == "--frequency" {
                if temp & 0b0000_1000 != 0 {
                    error_exit!(
                        "\x1b[1;31merror: \x1b[0mthe argument '\x1b[1;33m--frequency <FREQUENCY_HZ>\x1b[0m' cannot be used multiple times"
                    );
                };
                if let Some(value) = arguments.next() {
                    match value.parse::<u32>() {
                        Ok(num) => {
                            running_at_frequency_hz = Some(num);
                            temp |= 0b0000_1000;
                        }
                        Err(error) => {
                            error_exit!(
                                "\x1b[1;31merror: \x1b[0minvalid value '\x1b[1;33m{}\x1b[0m' for '\x1b[1;33m--frequency <FREQUENCY_HZ>\x1b[0m': {}",
                                value,
                                error
                            );
                        }
                    };
                } else {
                    error_exit!(
                        "\x1b[1;31merror: \x1b[0ma value is required for '\x1b[1;33m--frequency <FREQUENCY_HZ>\x1b[0m' but none was supplied"
                    );
                };
            } else if argument == "--run" {
                if temp & 0b0000_0010 != 0 {
                    error_exit!(
                        "\x1b[1;31merror: \x1b[0mthe argument '\x1b[1;33m--run <PATH>\x1b[0m' cannot be used multiple times"
                    );
                };
                if let Some(value) = arguments.next() {
                    executable_file_path = Some(value);
                    temp |= 0b0000_0010;
                } else {
                    error_exit!(
                        "\x1b[1;31merror: \x1b[0ma value is required for '\x1b[1;33m--run <PATH>\x1b[0m' but none was supplied"
                    );
                };
            } else if argument == "--with-debug-information" {
                if show_information {
                    error_exit!(
                        "\x1b[1;31merror: \x1b[0mthe argument '\x1b[1;33m--with-debug-information\x1b[0m' cannot be used multiple times"
                    );
                };
                show_information = true;
            } else if argument == "--no-vertical-synchronization" {
                if no_vertical_synchronization {
                    error_exit!(
                        "\x1b[1;31merror: \x1b[0mthe argument '\x1b[1;33m--no-vertical-synchronization\x1b[0m' cannot be used multiple times"
                    );
                };
                no_vertical_synchronization = true;
            } else if argument.starts_with('-') && !argument.starts_with("--") {
                let rest: &str = &argument[1..];
                let characters: Vec<char> = rest.chars().collect();
                let mut i: usize = 0;
                while i < characters.len() {
                    let character: char = characters[i];
                    match character {
                        'h' => {
                            println!(
                                "\x1b[0mRuns CHIP-8 programs

\x1b[1;32mUsage: \x1b[1;96m{} \x1b[0;36m[OPTIONS]

\x1b[1;32mOptions:
  \x1b[1;96m-r\x1b[0m, \x1b[1;96m--run \x1b[0;36m<PATH>                   \x1b[0mThe path of the program to run
  \x1b[1;96m-f\x1b[0m, \x1b[1;96m--frequency \x1b[0;36m<FREQUENCY_HZ>     \x1b[0mThe main frequency at which Tuff Virtual Machine will run
  \x1b[1;96m-i\x1b[0m, \x1b[1;96m--with-debug-information       \x1b[0mShow debug information
      \x1b[1;96m--no-vertical-synchronization  \x1b[0mDisable 60Hz frame synchronization
  \x1b[1;96m-h\x1b[0m, \x1b[1;96m--help                         \x1b[0mPrint help (see more with '\x1b[1;33m--help\x1b[0m')
  \x1b[1;96m-V\x1b[0m, \x1b[1;96m--version                      \x1b[0mPrint version\x1b[0m",
                                path.file_name().unwrap().to_str().unwrap()
                            );
                            should_exit = true;
                            is_help = true;
                            break;
                        }
                        'V' => {
                            println!(
                                "\x1b[0mTuff Virtual Machine {}\x1b[0m",
                                env!("CARGO_PKG_VERSION")
                            );
                            should_exit = true;
                            is_help = true;
                            break;
                        }
                        'i' => {
                            if show_information {
                                error_exit!(
                                    "\x1b[1;31merror: \x1b[0mthe argument '\x1b[1;33m-i\x1b[0m' cannot be used multiple times"
                                );
                            };
                            show_information = true;
                        }
                        'f' => {
                            if temp & 0b0000_1000 != 0 {
                                error_exit!(
                                    "\x1b[1;31merror: \x1b[0mthe argument '\x1b[1;33m-f <FREQUENCY_HZ>\x1b[0m' cannot be used multiple times"
                                );
                            };
                            if i + 1 < characters.len() {
                                let value_string: String = characters[i + 1..].iter().collect();
                                match value_string.parse::<u32>() {
                                    Ok(number) => {
                                        running_at_frequency_hz = Some(number);
                                        temp |= 0b0000_1000;
                                        i = characters.len();
                                    }
                                    Err(error) => {
                                        error_exit!(
                                            "\x1b[1;31merror: \x1b[0minvalid value '\x1b[1;33m{}\x1b[0m' for '\x1b[1;33m-f <FREQUENCY_HZ>\x1b[0m': {}",
                                            value_string,
                                            error
                                        );
                                    }
                                };
                            } else {
                                if let Some(value) = arguments.next() {
                                    match value.parse::<u32>() {
                                        Ok(number) => {
                                            running_at_frequency_hz = Some(number);
                                            temp |= 0b0000_1000;
                                        }
                                        Err(error) => {
                                            error_exit!(
                                                "\x1b[1;31merror: \x1b[0minvalid value '\x1b[1;33m{}\x1b[0m' for '\x1b[1;33m-f <FREQUENCY_HZ>\x1b[0m': {}",
                                                value,
                                                error
                                            );
                                        }
                                    };
                                } else {
                                    error_exit!(
                                        "\x1b[1;31merror: \x1b[0ma value is required for '\x1b[1;33m-f <FREQUENCY_HZ>\x1b[0m' but none was supplied"
                                    );
                                }
                            }
                        }
                        'r' => {
                            if temp & 0b0000_0010 != 0 {
                                error_exit!(
                                    "\x1b[1;31merror: \x1b[0mthe argument '\x1b[1;33m-r <PATH>\x1b[0m' cannot be used multiple times"
                                );
                            };
                            if i + 1 < characters.len() {
                                let value_string: String = characters[i + 1..].iter().collect();
                                if value_string.starts_with('-') {
                                    error_exit!(
                                        "\x1b[1;31merror: \x1b[0munexpected argument '\x1b[1;33m{}\x1b[0m' found",
                                        value_string
                                    );
                                };
                                executable_file_path = Some(value_string);
                                temp |= 0b0000_0010;
                                i = characters.len();
                            } else {
                                if let Some(value) = arguments.next() {
                                    executable_file_path = Some(value);
                                    temp |= 0b0000_0010;
                                } else {
                                    error_exit!(
                                        "\x1b[1;31merror: \x1b[0ma value is required for '\x1b[1;33m-r <PATH>\x1b[0m' but none was supplied"
                                    );
                                };
                            };
                        }
                        _ => {
                            error_exit!(
                                "\x1b[1;31merror: \x1b[0munexpected argument '\x1b[1;33m-{}\x1b[0m' found",
                                character
                            );
                        }
                    };
                    if should_exit || is_help {
                        break;
                    };
                    i += 1;
                }
            } else if argument == "--" {
                break;
            } else {
                error_exit!(
                    "\x1b[1;31merror: \x1b[0munexpected argument '\x1b[1;33m{}\x1b[0m' found",
                    argument
                );
            };

            if should_exit || is_help {
                break;
            };
        }

        if should_exit && !is_help {
            println!(
                "\n\x1b[1;32mUsage: \x1b[1;36m{} \x1b[36m[OPTIONS]\n\n\x1b[0mFor more information, try '\x1b[1;36m--help\x1b[0m'.",
                path.file_name().unwrap().to_str().unwrap()
            );
        };

        Self {
            should_exit,
            executable_file_path,
            running_at_frequency_hz,
            show_information,
            no_vertical_synchronization,
        }
    }
}
