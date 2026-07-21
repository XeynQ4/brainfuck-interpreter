pub fn clean_input(input: &str) -> Vec<char> {
    input
        .chars()
        .filter(|c| matches!(c, '>' | '<' | '+' | '-' | '.' | ',' | '[' | ']'))
        .collect()
}

pub fn bracket_match(input: &Vec<char>) -> Result<Vec<usize>, &'static str> {
    let error = Err("Invalid brackets");
    let mut stack = Vec::new();
    let mut bracket_map = vec![0; input.len()];
    for i in 0..input.len() {
        if input[i] == '[' {
            stack.push(i);
        }
        if input[i] == ']' {
            match stack.pop() {
                Some(j) => {
                    bracket_map[i] = j;
                    bracket_map[j] = i;
                }
                None => return error,
            }
        }
    }
    if !stack.is_empty() {
        return error;
    }
    Ok(bracket_map)
}
