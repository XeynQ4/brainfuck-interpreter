use std::io::{self, Read};

use crate::utils;

const DEFAULT_MEMORY_SIZE: usize = 30000;

pub struct Brainfuck {
    memory: Vec<u8>,
    pointer: usize,
    code: Vec<char>,
    bracket_map: Vec<usize>,
}

impl Brainfuck {
    pub fn new(code: &str) -> Self {
        Self::new_with_memory(code, DEFAULT_MEMORY_SIZE)
    }
    pub fn new_with_memory(code: &str, memory_size: usize) -> Self {
        let clean_code = utils::clean_input(code);
        let bracket_map = match utils::bracket_match(&clean_code) {
            Ok(bracket_map) => bracket_map,
            Err(e) => panic!("{}", e),
        };
        Self {
            memory: vec![0; memory_size],
            pointer: 0,
            code: clean_code,
            bracket_map,
        }
    }

    pub fn run(&mut self) {
        let mut i = 0;
        while i < self.code.len() {
            match self.code[i] {
                '>' => self.pointer += 1,
                '<' => self.pointer -= 1,
                '+' => self.memory[self.pointer] = self.memory[self.pointer].wrapping_add(1),
                '-' => self.memory[self.pointer] = self.memory[self.pointer].wrapping_sub(1),
                '.' => print!("{}", self.memory[self.pointer] as char),
                ',' => {
                    let mut buf = [0u8; 1];
                    io::stdin().read_exact(&mut buf).unwrap();
                    self.memory[self.pointer] = buf[0];
                }
                '[' => {
                    if self.memory[self.pointer] == 0 {
                        i = self.bracket_map[i];
                    }
                }
                ']' => {
                    if self.memory[self.pointer] != 0 {
                        i = self.bracket_map[i];
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }
}
