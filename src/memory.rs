use std::{fs::File, io::Read, path::Path};

pub struct RAM<const C: usize> {
    content: [u8; C],
}

#[allow(unused)]
impl<const C: usize> RAM<C> {
    pub fn new() -> Self {
        RAM { content: [0; C] }
    }

    pub fn load_from_file(self: &mut Self, file_path: &Path, offset: usize) -> () {
        let mut file: File = match File::open(file_path) {
            Ok(file) => file,
            Err(error) => {
                println!(
                    "Failed to open program file \"{}\": {}",
                    file_path.display(),
                    error
                );
                std::process::exit(1);
            }
        };
        let mut file_content: Vec<u8> = Vec::new();
        if let Err(error) = file.read_to_end(&mut file_content) {
            println!(
                "Failed to read program file \"{}\": {}",
                file_path.display(),
                error
            );
            std::process::exit(1);
        };
        self.load_from_array(&file_content, offset);
    }

    pub fn load_from_array(self: &mut Self, content: &[u8], offset: usize) -> () {
        // A program loaded at `offset` must fit entirely inside the memory, not
        // merely be shorter than the whole memory.
        if let Some(end) = offset.checked_add(content.len()) {
            if end <= C {
                self.content[offset..end].copy_from_slice(content);
                return;
            };
        };
        println!(
            "Overflowed while loading {} bytes at address 0x{:03X}, \
            which does not fit in the {} bytes of memory ({} bytes available).",
            content.len(),
            offset,
            C,
            C.saturating_sub(offset)
        );
        std::process::exit(1);
    }

    #[inline(always)]
    pub fn get(self: &Self, address: usize) -> Option<u8> {
        self.content.get(address).copied()
    }

    #[inline(always)]
    pub fn set(self: &mut Self, address: usize, value: u8) -> Result<(), ()> {
        if address < C {
            self.content[address] = value;
            Ok(())
        } else {
            Err(())
        }
    }
}
