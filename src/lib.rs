mod interpreter;
mod utils;

pub fn run(input: &str) {
    interpreter::Brainfuck::new(input).run();
}
pub fn run_custom_memory(input: &str, memory_size: usize) {
    interpreter::Brainfuck::new_with_memory(input, memory_size).run();
}

pub fn run_from_file(input: &str) {
    let code = std::fs::read_to_string(input).expect("Failed to read file");
    interpreter::Brainfuck::new(&code).run();
}
pub fn run_from_file_custom_memory(input: &str, memory_size: usize) {
    let code = std::fs::read_to_string(input).expect("Failed to read file");
    interpreter::Brainfuck::new_with_memory(&code, memory_size).run();
}
