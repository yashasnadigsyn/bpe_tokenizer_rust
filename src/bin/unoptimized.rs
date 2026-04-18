use std::collections::HashMap;
use std::collections::HashSet;
use std::fs;

fn main() {
    let file_path = "src/demo.txt";
    let contents = fs::read_to_string(file_path).expect("Unable to read it!!!");
    let mut vocab: HashSet<_> = HashSet::new();
    let mut frequency_dict: HashMap<Vec<String>, i32> = HashMap::new();

    for word in contents.split_whitespace() {
        let mut symbols: Vec<String> = word.chars().map(|c| c.to_string()).collect();
        symbols.push("</w>".to_string());
        for symbol in &symbols {
            vocab.insert(symbol.clone());
        }
        *frequency_dict.entry(symbols).or_insert(0) += 1;
    }
    // println!("{:#?}", vocab);
    let mut merge_list: Vec<(String, String)> = Vec::new();

    for _ in 0..10 {
        let mut pair_counter: HashMap<(String, String), i32> = HashMap::new();
        for (symbols, count) in &frequency_dict {
            for pair in symbols.windows(2) {
                let key = (pair[0].clone(), pair[1].clone());
                *pair_counter.entry(key).or_insert(0) += count;
            }
        }

        let winner = pair_counter.iter().max_by_key(|entry| entry.1);

        let (first, second) = match winner {
            Some((pair, &count)) if count > 1 => pair.clone(),
            Some((_pair, _value)) => {
                println!("All remaining pairs occur only once!!!");
                break;
            }
            None => break,
        };

        // println!("Pair Frequencies: {:#?}", &pair_counter);
        merge_list.push((first.clone(), second.clone()));
        vocab.insert(format!("{}{}", first.clone(), second.clone()));
        // println!("Best Pair to Merge: {:#?}", winner);
        // println!("{:#?}", &frequency_dict);;

        let mut new_frequency_dict: HashMap<Vec<String>, i32> =
            HashMap::with_capacity(frequency_dict.len());

        for (tokens, count) in &frequency_dict {
            let mut new_tokens = Vec::new();
            let mut i = 0;

            while i < tokens.len() {
                if i < tokens.len() - 1 && tokens[i] == first && tokens[i + 1] == second {
                    new_tokens.push(format!("{}{}", first, second));
                    i += 2;
                } else {
                    new_tokens.push(tokens[i].clone());
                    i += 1;
                }
            }
            new_frequency_dict.insert(new_tokens, count.clone());
        }

        frequency_dict = new_frequency_dict;
        // println!("{:#?}", new_frequncy_dict);
        // println!("{:#?}", merge_list);
        println!("{:#?}", vocab);
    }

    let new_sentence: String = "Hello, I am Yashas!&^^^ d t ".to_string();
    let mut frequency_dict: HashMap<Vec<String>, i32> = HashMap::new();

    for word in new_sentence.split_whitespace() {
        let mut symbols: Vec<String> = word.chars().map(|c| c.to_string()).collect();
        symbols.push("</w>".to_string());
        *frequency_dict.entry(symbols).or_insert(0) += 1;
    }

    let mut current_token_map = frequency_dict;

    for (first, second) in merge_list {
        let mut next_iteration_map = HashMap::new();

        for (tokens, count) in current_token_map {
            let mut new_tokens = Vec::new();
            let mut i = 0;

            while i < tokens.len() {
                if i < tokens.len() - 1 && tokens[i] == first && tokens[i + 1] == second {
                    new_tokens.push(format!("{}{}", first, second));
                    i += 2;
                } else {
                    new_tokens.push(tokens[i].clone());
                    i += 1;
                }
            }
            next_iteration_map.insert(new_tokens, count.clone());
        }
        current_token_map = next_iteration_map;
    }
    println!("{:#?}", current_token_map);
}
