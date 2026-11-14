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
    cmp::Reverse,
    collections::BinaryHeap,
    io::Write,
    path::Path,
    print, println,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use minifb::Key;

use crate::{argument::Arguments, screen::Screen, spin_sleep::sleep};

const FREQUENCY_60HZ: Duration = Duration::from_nanos(1_000_000_000 / 60);
const DURATION_1_SECOND: Duration = Duration::from_secs(1);
const UNDER_RECOMMENDED_FREQUENCY_HZ: u16 = 1990;
const TICK_RATE: u8 = 60;
const DURATION_FRAME_INTERVAL: Duration = Duration::from_nanos(1_000_000_000 / TICK_RATE as u64);

#[derive(Eq, Ord, PartialEq, PartialOrd)]
enum Task {
    Render,
    UpdateTimer,
    ShowInformation,
    Tick,
}

struct Scheduler {
    tasks: BinaryHeap<Reverse<(Instant, u64, Task)>>,
    next_task_id: u64,
}

impl Scheduler {
    fn new() -> Self {
        Self {
            tasks: BinaryHeap::new(),
            next_task_id: 0,
        }
    }

    fn schedule(self: &mut Self, due: Instant, task: Task) -> () {
        self.tasks.push(Reverse((due, self.next_task_id, task)));
        self.next_task_id += 1;
    }

    fn next_due(self: &Self) -> Option<Instant> {
        self.tasks.peek().map(|Reverse((due, _, _))| *due)
    }

    fn pop_due(self: &mut Self, now: Instant) -> Vec<Task> {
        let mut due: Vec<Task> = Vec::new();
        while let Some(Reverse((t, _, _))) = self.tasks.peek() {
            if *t > now {
                break;
            };
            due.push(self.tasks.pop().unwrap().0.2);
        }
        due
    }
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
\r\x1b[KWarning: Running at high frequency (above {}KHz) may bring instability, \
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

    let current_key: Arc<Mutex<[bool; 16]>> = Arc::new(Mutex::new([false; 16]));

    let screen: Arc<Mutex<Screen>> = Arc::new(Mutex::new(Screen::new()));

    let mut screen_buffer: [u32; 64 * 32] = [0; 64 * 32];

    let mut scheduler: Scheduler = Scheduler::new();
    let mut tick_counter: u32 = 0;
    let mut real_frequency_hz: u32;
    let mut virtual_machine_status_snapshot: ([u8; 16], [u16; 16], usize, u16, usize, u8, u8);

    let tick_interval: Duration = Duration::from_nanos(if running_at_frequency_hz == 0 {
        0
    } else {
        1_000_000_000 / running_at_frequency_hz as u64
    });

    let first_due: Instant = Instant::now();
    scheduler.schedule(first_due, Task::UpdateTimer);
    scheduler.schedule(first_due, Task::Tick);
    scheduler.schedule(first_due, Task::Render);
    scheduler.schedule(first_due + DURATION_1_SECOND, Task::ShowInformation);

    let mut next_render_due: Instant = Instant::now() + DURATION_FRAME_INTERVAL;
    while window.is_open() {
        let now: Instant = Instant::now();

        for task in scheduler.pop_due(now) {
            match task {
                Task::UpdateTimer => {
                    virtual_machine_instance.update_timer();
                    scheduler.schedule(now + FREQUENCY_60HZ, Task::UpdateTimer);
                }
                Task::Tick => {
                    virtual_machine_instance.tick();
                    tick_counter += 1;
                    let next_tick_due: Instant =
                        if !no_vertical_synchronization && virtual_machine_instance.take_drew() {
                            (next_render_due + Duration::from_nanos(1)).max(now + tick_interval)
                        } else {
                            now + tick_interval
                        };
                    scheduler.schedule(next_tick_due, Task::Tick);
                }
                Task::Render => {
                    if window.is_key_down(Key::Escape) {
                        println!("\nQuit.");
                        std::process::exit(0);
                    };

                    if let Ok(mut keys) = current_key.lock() {
                        keys[0x0] = window.is_key_down(Key::X);
                        keys[0x1] = window.is_key_down(Key::Key1);
                        keys[0x2] = window.is_key_down(Key::Key2);
                        keys[0x3] = window.is_key_down(Key::Key3);
                        keys[0x4] = window.is_key_down(Key::Q);
                        keys[0x5] = window.is_key_down(Key::W);
                        keys[0x6] = window.is_key_down(Key::E);
                        keys[0x7] = window.is_key_down(Key::A);
                        keys[0x8] = window.is_key_down(Key::S);
                        keys[0x9] = window.is_key_down(Key::D);
                        keys[0xA] = window.is_key_down(Key::Z);
                        keys[0xB] = window.is_key_down(Key::C);
                        keys[0xC] = window.is_key_down(Key::Key4);
                        keys[0xD] = window.is_key_down(Key::R);
                        keys[0xE] = window.is_key_down(Key::F);
                        keys[0xF] = window.is_key_down(Key::V);
                        virtual_machine_instance.set_current_key(&keys);
                    };

                    if let Ok(mut s) = screen.lock() {
                        *s = virtual_machine_instance.get_screen().clone();
                        let original_buffer: [bool; 64 * 32] = s.get_buffer();
                        let mut converted_buffer: [u32; 64 * 32] = [0; 64 * 32];
                        for (i, pixel) in original_buffer.iter().enumerate() {
                            converted_buffer[i] = (*pixel as u32) * 0xFFFFFF;
                        }
                        screen_buffer = converted_buffer;
                    };

                    let _: Result<(), minifb::Error> =
                        window.update_with_buffer(&screen_buffer, 64, 32);

                    next_render_due = now + DURATION_FRAME_INTERVAL;
                    scheduler.schedule(next_render_due, Task::Render);
                }
                Task::ShowInformation => {
                    real_frequency_hz = tick_counter;
                    tick_counter = 0;
                    if show_information {
                        virtual_machine_status_snapshot = virtual_machine_instance.get_register();
                        let information: String = format!(
                            "\x1b[1;1H{}\
\x1b[KReal Main Frequency: {}Hz
\r\x1b[KRegisters (v0-vF):
\r\x1b[K{}
\r\x1b[KCall Stack (with Stack Pointer at 0x{:01X}, most recent call last):
\r\x1b[K{}
\r\x1b[KI = 0x{:03X}, PC = 0x{:03X}, DT = 0x{:02X}, ST = 0x{:02X}\n\x1b[J",
                            information_head,
                            real_frequency_hz,
                            virtual_machine_status_snapshot
                                .0
                                .iter()
                                .map(|&x| format!("0x{:02X}", x))
                                .collect::<Vec<String>>()
                                .join(" "),
                            virtual_machine_status_snapshot.2,
                            virtual_machine_status_snapshot
                                .1
                                .iter()
                                .map(|&x| format!("0x{:03X}", x))
                                .collect::<Vec<String>>()
                                .join(" "),
                            virtual_machine_status_snapshot.3,
                            virtual_machine_status_snapshot.4,
                            virtual_machine_status_snapshot.5,
                            virtual_machine_status_snapshot.6
                        );
                        print!("{}", information);
                    } else {
                        print!("\r\x1b[KReal Main Frequency: {}Hz", real_frequency_hz);
                        std::io::stdout().flush().unwrap();
                    };
                    scheduler.schedule(now + DURATION_1_SECOND, Task::ShowInformation);
                }
            };
        }

        if let Some(due) = scheduler.next_due() {
            let remain: Duration = due.saturating_duration_since(Instant::now());
            if remain > Duration::ZERO {
                sleep(remain);
            };
        };
    }
}
