mod argument;
mod initialization;
mod instruction;
mod memory;
mod random;
mod screen;
mod spin_sleep;
mod stderr_silencer;
mod virtual_machine;

use std::{
    io::Write,
    path::Path,
    print, println,
    time::{Duration, Instant},
};

use minifb::Key;

use crate::{argument::Arguments, spin_sleep::sleep};

const FREQUENCY_60HZ: Duration = Duration::from_nanos(1_000_000_000 / 60);
const DURATION_1_SECOND: Duration = Duration::from_secs(1);
const UNDER_RECOMMENDED_FREQUENCY_HZ: u16 = 1990;
const TICK_RATE: u8 = 60;
const INFORMATION_UPDATE_RATE: u8 = 100;
const DURATION_FRAME_INTERVAL: Duration = Duration::from_nanos(1_000_000_000 / TICK_RATE as u64);
const DURATION_INFORMATION_UPDATE_INTERVAL: Duration =
    Duration::from_nanos(1_000_000_000 / INFORMATION_UPDATE_RATE as u64);
const TASK_UPDATE_TIMER: usize = 0;
const TASK_RENDER: usize = 1;
const TASK_TICK: usize = 2;
const TASK_UPDATE_REAL_FREQUENCY: usize = 3;
const TASK_SHOW_INFORMATION: usize = 4;
const TASK_COUNT: usize = 5;

fn format_registers(registers: &[u8; 16]) -> String {
    registers
        .iter()
        .map(|&x| format!("0x{:02X}", x))
        .collect::<Vec<String>>()
        .join(" ")
}

fn format_call_stack(stack: &[u16; 16]) -> String {
    stack
        .iter()
        .map(|&x| format!("0x{:03X}", x))
        .collect::<Vec<String>>()
        .join(" ")
}

fn main() -> () {
    let argument: Arguments = Arguments::parse();

    if argument.should_exit {
        return;
    };

    print!("\x1b[2J\x1b[1;1H");
    std::io::stdout().flush().unwrap();

    let running_at_frequency_hz: u32 =
        *argument.running_at_frequency_hz.as_ref().unwrap_or(&500u32);
    let rom_file_path: Option<&Path> = if let Some(p) = argument.executable_file_path.as_ref() {
        Some(&Path::new(p))
    } else {
        None
    };
    let show_information: bool = argument.show_information;
    let no_vertical_synchronization: bool = argument.no_vertical_synchronization;

    let mut information_head: &str = "";
    if show_information {
        information_head = "\r\x1b[KWelcome to Tuff Virtual Machine! Press Escape to quit.\n";
    } else {
        println!(
            "\r\x1b[KWelcome to Tuff Virtual Machine!\nPress Escape to quit.\n{}{}",
            if no_vertical_synchronization
                && (440 > running_at_frequency_hz || running_at_frequency_hz > 520)
            {
                "\r\x1b[KNote: To simulate vertical synchronization, \
run Tuff Virtual Machine at frequency of around 500Hz.\n"
            } else {
                ""
            },
            if running_at_frequency_hz == 0
                || running_at_frequency_hz >= UNDER_RECOMMENDED_FREQUENCY_HZ as u32
            {
                format!(
                    "\
\r\x1b[KWarning: Running at high frequency (above {}Hz) may bring instability, \
high power consumption, and program crashes!
\r\x1b[KNote: Recommended frequency is below {}Hz for optimal stability.\n",
                    UNDER_RECOMMENDED_FREQUENCY_HZ, UNDER_RECOMMENDED_FREQUENCY_HZ
                )
            } else {
                "".to_string()
            }
        );
    };

    let (mut virtual_machine_instance, mut window) = initialization::initialize(rom_file_path);

    let mut tick_counter: u32 = 0;
    let mut real_frequency_hz: u32 = 0;

    let tick_interval: Duration = Duration::from_nanos(if running_at_frequency_hz == 0 {
        0
    } else {
        1_000_000_000 / running_at_frequency_hz as u64
    });

    let mut next_due: [Instant; TASK_COUNT] = [Instant::now(); TASK_COUNT];

    if running_at_frequency_hz == 0 {
        let mut drew: bool = false;

        while window.is_open() {
            if window.is_key_down(Key::Escape) {
                break;
            };

            let now: Instant = Instant::now();

            if next_due[TASK_UPDATE_TIMER] <= now {
                virtual_machine_instance.update_timer();
                next_due[TASK_UPDATE_TIMER] += FREQUENCY_60HZ;
            };

            let is_rendered: bool = next_due[TASK_RENDER] <= now;
            if is_rendered {
                let keys: u16 = ((window.is_key_down(Key::X) as u16) << 0x0)
                    | ((window.is_key_down(Key::Key1) as u16) << 0x1)
                    | ((window.is_key_down(Key::Key2) as u16) << 0x2)
                    | ((window.is_key_down(Key::Key3) as u16) << 0x3)
                    | ((window.is_key_down(Key::Q) as u16) << 0x4)
                    | ((window.is_key_down(Key::W) as u16) << 0x5)
                    | ((window.is_key_down(Key::E) as u16) << 0x6)
                    | ((window.is_key_down(Key::A) as u16) << 0x7)
                    | ((window.is_key_down(Key::S) as u16) << 0x8)
                    | ((window.is_key_down(Key::D) as u16) << 0x9)
                    | ((window.is_key_down(Key::Z) as u16) << 0xA)
                    | ((window.is_key_down(Key::C) as u16) << 0xB)
                    | ((window.is_key_down(Key::Key4) as u16) << 0xC)
                    | ((window.is_key_down(Key::R) as u16) << 0xD)
                    | ((window.is_key_down(Key::F) as u16) << 0xE)
                    | ((window.is_key_down(Key::V) as u16) << 0xF);
                virtual_machine_instance.set_current_key(keys);

                let _ = window.update_with_buffer(
                    virtual_machine_instance.get_screen().get_buffer(),
                    64,
                    32,
                );

                next_due[TASK_RENDER] = (next_due[TASK_RENDER] + DURATION_FRAME_INTERVAL)
                    .max(now + Duration::from_millis(1));
            };

            if no_vertical_synchronization || !drew || (drew && is_rendered) {
                virtual_machine_instance.tick();
                tick_counter += 1;
                drew = virtual_machine_instance.take_drew();
            };

            if next_due[TASK_UPDATE_REAL_FREQUENCY] <= now {
                real_frequency_hz = tick_counter;
                tick_counter = 0;
                next_due[TASK_UPDATE_REAL_FREQUENCY] += DURATION_1_SECOND;
            };

            if next_due[TASK_SHOW_INFORMATION] <= now {
                if show_information {
                    let virtual_machine_status_snapshot: (
                        [u8; 16],
                        [u16; 16],
                        usize,
                        u16,
                        usize,
                        u8,
                        u8,
                    ) = virtual_machine_instance.get_register();
                    let information: String = format!(
                        concat!(
                            "\x1b[1;1H{head}",
                            "\x1b[KReal Main Frequency: {frequency}Hz\n",
                            "\r\x1b[KRegisters (v0-vF):\n",
                            "\r\x1b[K{registers}\n",
                            "\r\x1b[KCall Stack (with Stack Pointer at 0x{stack_pointer:01X}, most recent call last):\n",
                            "\r\x1b[K{stack}\n",
                            "\r\x1b[KI = 0x{index_register:03X}, PC = 0x{program_counter:03X}, DT = 0x{delay_timer:02X}, ST = 0x{sound_timer:02X}\n",
                            "\x1b[J",
                        ),
                        head = information_head,
                        frequency = real_frequency_hz,
                        registers = format_registers(&virtual_machine_status_snapshot.0),
                        stack_pointer = virtual_machine_status_snapshot.2,
                        stack = format_call_stack(&virtual_machine_status_snapshot.1),
                        index_register = virtual_machine_status_snapshot.3,
                        program_counter = virtual_machine_status_snapshot.4,
                        delay_timer = virtual_machine_status_snapshot.5,
                        sound_timer = virtual_machine_status_snapshot.6,
                    );
                    print!("{}", information);
                    next_due[TASK_SHOW_INFORMATION] += DURATION_INFORMATION_UPDATE_INTERVAL;
                } else {
                    print!("\r\x1b[KReal Main Frequency: {}Hz", real_frequency_hz);
                    std::io::stdout().flush().unwrap();
                    next_due[TASK_SHOW_INFORMATION] += DURATION_1_SECOND;
                };
            };
        }
    } else {
        while window.is_open() {
            if window.is_key_down(Key::Escape) {
                break;
            };

            let now: Instant = Instant::now();

            if next_due[TASK_UPDATE_TIMER] <= now {
                virtual_machine_instance.update_timer();
                next_due[TASK_UPDATE_TIMER] += FREQUENCY_60HZ;
            };

            if next_due[TASK_RENDER] <= now {
                let keys: u16 = ((window.is_key_down(Key::X) as u16) << 0x0)
                    | ((window.is_key_down(Key::Key1) as u16) << 0x1)
                    | ((window.is_key_down(Key::Key2) as u16) << 0x2)
                    | ((window.is_key_down(Key::Key3) as u16) << 0x3)
                    | ((window.is_key_down(Key::Q) as u16) << 0x4)
                    | ((window.is_key_down(Key::W) as u16) << 0x5)
                    | ((window.is_key_down(Key::E) as u16) << 0x6)
                    | ((window.is_key_down(Key::A) as u16) << 0x7)
                    | ((window.is_key_down(Key::S) as u16) << 0x8)
                    | ((window.is_key_down(Key::D) as u16) << 0x9)
                    | ((window.is_key_down(Key::Z) as u16) << 0xA)
                    | ((window.is_key_down(Key::C) as u16) << 0xB)
                    | ((window.is_key_down(Key::Key4) as u16) << 0xC)
                    | ((window.is_key_down(Key::R) as u16) << 0xD)
                    | ((window.is_key_down(Key::F) as u16) << 0xE)
                    | ((window.is_key_down(Key::V) as u16) << 0xF);
                virtual_machine_instance.set_current_key(keys);

                let _ = window.update_with_buffer(
                    virtual_machine_instance.get_screen().get_buffer(),
                    64,
                    32,
                );

                next_due[TASK_RENDER] = (next_due[TASK_RENDER] + DURATION_FRAME_INTERVAL)
                    .max(now + Duration::from_millis(1));
            };

            if next_due[TASK_TICK] <= now {
                virtual_machine_instance.tick();
                tick_counter += 1;
                let drew: bool = virtual_machine_instance.take_drew();
                next_due[TASK_TICK] = if !no_vertical_synchronization && drew {
                    next_due[TASK_RENDER].max(next_due[TASK_TICK] + tick_interval)
                } else {
                    next_due[TASK_TICK] + tick_interval
                };
            };

            if next_due[TASK_UPDATE_REAL_FREQUENCY] <= now {
                real_frequency_hz = tick_counter;
                tick_counter = 0;
                next_due[TASK_UPDATE_REAL_FREQUENCY] += DURATION_1_SECOND;
            };

            if next_due[TASK_SHOW_INFORMATION] <= now {
                if show_information {
                    let virtual_machine_status_snapshot: (
                        [u8; 16],
                        [u16; 16],
                        usize,
                        u16,
                        usize,
                        u8,
                        u8,
                    ) = virtual_machine_instance.get_register();
                    let information: String = format!(
                        concat!(
                            "\x1b[1;1H{head}",
                            "\x1b[KReal Main Frequency: {frequency}Hz\n",
                            "\r\x1b[KRegisters (v0-vF):\n",
                            "\r\x1b[K{registers}\n",
                            "\r\x1b[KCall Stack (with Stack Pointer at 0x{stack_pointer:01X}, most recent call last):\n",
                            "\r\x1b[K{stack}\n",
                            "\r\x1b[KI = 0x{index_register:03X}, PC = 0x{program_counter:03X}, DT = 0x{delay_timer:02X}, ST = 0x{sound_timer:02X}\n",
                            "\x1b[J",
                        ),
                        head = information_head,
                        frequency = real_frequency_hz,
                        registers = format_registers(&virtual_machine_status_snapshot.0),
                        stack_pointer = virtual_machine_status_snapshot.2,
                        stack = format_call_stack(&virtual_machine_status_snapshot.1),
                        index_register = virtual_machine_status_snapshot.3,
                        program_counter = virtual_machine_status_snapshot.4,
                        delay_timer = virtual_machine_status_snapshot.5,
                        sound_timer = virtual_machine_status_snapshot.6,
                    );
                    print!("{}", information);
                    next_due[TASK_SHOW_INFORMATION] += DURATION_INFORMATION_UPDATE_INTERVAL;
                } else {
                    print!("\r\x1b[KReal Main Frequency: {}Hz", real_frequency_hz);
                    std::io::stdout().flush().unwrap();
                    next_due[TASK_SHOW_INFORMATION] += DURATION_1_SECOND;
                };
            };

            let sleep_until: Instant = next_due[0]
                .min(next_due[1])
                .min(next_due[2])
                .min(next_due[3]);
            let remain: Duration = sleep_until.saturating_duration_since(now);
            if remain > Duration::ZERO {
                sleep(remain);
            };
        }
    };

    println!("\nQuit.");
    std::process::exit(0);
}
