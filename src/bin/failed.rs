use std::collections::HashMap;
use std::fs;

fn main() {
    let file_path = "src/demo.txt";
    let contents = fs::read_to_string(file_path).expect("Unable to read it!!!");
    let mut frequency_dict: HashMap<Vec<String>, i32> = HashMap::new();
    for word in contents.split_whitespace() {
        let mut symbols: Vec<String> = word.chars().map(|c| c.to_string()).collect();
        symbols.push("".to_string());
        *frequency_dict.entry(symbols).or_insert(0) += 1;
    }
    let mut pair_counter: HashMap<(String, String), i32> = HashMap::new();
    for (symbols, count) in &frequency_dict {
        for pair in symbols.windows(2) {
            let key = (pair[0].clone(), pair[1].clone());
            *pair_counter.entry(key).or_insert(0) += count;
        }
    }
    let winner = pair_counter
        .iter()
        .max_by_key(|entry| entry.1)
        .map(|(key, _value)| key.clone());
    let winner = match winner {
        Some(x) => x,
        None => (String::new(), String::new()),
    };
    // println!("Pair Frequencies: {:#?}", &pair_counter);
    // println!("Best Pair to Merge: {:#?}", winner);
    // println!("{:#?}", &frequency_dict);
    let winner_str = format!("{}{}", winner.0, winner.1).to_string();
    let mut new_frequncy_dict: HashMap<Vec<String>, i32 =
        HashMap::with_capacity(frequency_dict.len());
    for (tokens, count) in frequency_dict {
        let mut new_tokens = Vec::new();
        let mut i = 0;
        while i < tokens.len() {
            if i < tokens.len() - 1
                && tokens[i] == winner_str.chars().nth(0).unwrap().to_string()
                && tokens[i + 1] == winner_str.chars().nth(1).unwrap().to_string()
            {
                new_tokens.push(winner_str.clone());
                i += 2;
            } else {
                new_tokens.push(tokens[i].clone());
                i += 1;
            }
        }
        new_frequncy_dict.insert(new_tokens, count);
    }
    println!("{:#?}", new_frequncy_dict);
    println!("{}", winner_str);
}
