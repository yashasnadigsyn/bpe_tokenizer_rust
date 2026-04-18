use std::collections::HashMap;
use std::fs;

type TokenId = u32;

struct BpeModel {
    string_to_id: HashMap<String, TokenId>,
    id_to_string: HashMap<TokenId, String>,
    merge_rules: Vec<(TokenId, TokenId, TokenId)>,
    unk_id: TokenId,
    eow_id: TokenId,
}

// Take a list of tokens and replace winner adjacent pair with new id
fn apply_merge(tokens: &[TokenId], p1: TokenId, p2: TokenId, new_id: TokenId) -> Vec<TokenId> {
    let mut new_tokens = Vec::with_capacity(tokens.len());
    let mut i = 0;

    while i < tokens.len() {
        if i < tokens.len() - 1 && tokens[i] == p1 && tokens[i + 1] == p2 {
            new_tokens.push(new_id);
            i += 2;
        } else {
            new_tokens.push(tokens[i]);
            i += 1;
        }
    }
    new_tokens
}

fn register_token(
    s: &str,
    string_to_id: &mut HashMap<String, TokenId>,
    id_to_string: &mut HashMap<TokenId, String>,
    next_id: &mut TokenId,
) -> TokenId {
    if let Some(&id) = string_to_id.get(s) {
        return id;
    } else {
        let id = *next_id;
        string_to_id.insert(s.to_string(), id);
        id_to_string.insert(id, s.to_string());
        *next_id += 1;
        id
    }
}

impl BpeModel {
    fn tokenize(&self, text: &str) -> Vec<TokenId> {
        let mut final_tokens = Vec::new();

        for word in text.split_whitespace() {
            let mut word_tokens: Vec<TokenId> = word
                .chars()
                .map(|c| {
                    let char_str = c.to_string();
                    *self.string_to_id.get(&char_str).unwrap_or(&self.unk_id)
                })
                .collect();

            word_tokens.push(self.eow_id);

            for &(p1, p2, replacement) in &self.merge_rules {
                word_tokens = apply_merge(&word_tokens, p1, p2, replacement);
                if word_tokens.len() <= 1 {
                    break;
                }
            }
            final_tokens.extend(word_tokens);
        }
        final_tokens
    }
}

fn main() {
    let file_path = "src/demo.txt";
    let contents = fs::read_to_string(file_path).unwrap_or_else(|_| "File not found!".to_string());

    let mut string_to_id: HashMap<String, TokenId> = HashMap::new();
    let mut id_to_string: HashMap<TokenId, String> = HashMap::new();
    let mut next_id: TokenId = 0;

    let unk_id = register_token("<unk>", &mut string_to_id, &mut id_to_string, &mut next_id);
    let eow_id = register_token("</w>", &mut string_to_id, &mut id_to_string, &mut next_id);

    let mut freq_dict: HashMap<Vec<TokenId>, i32> = HashMap::new();

    for word in contents.split_whitespace() {
        let mut tokens: Vec<TokenId> = word
            .chars()
            .map(|c| {
                register_token(
                    &c.to_string(),
                    &mut string_to_id,
                    &mut id_to_string,
                    &mut next_id,
                )
            })
            .collect();
        tokens.push(eow_id);

        *freq_dict.entry(tokens).or_insert(0) += 1;
    }

    let mut merge_rules = Vec::new();

    for _ in 0..100 {
        let mut pair_counts = HashMap::new();

        for (tokens, &count) in &freq_dict {
            for pair in tokens.windows(2) {
                *pair_counts.entry((pair[0], pair[1])).or_insert(0) += count;
            }
        }

        if let Some((&(p1, p2), _)) = pair_counts.iter().max_by_key(|&(_, c)| c) {
            let new_str = format!("{}{}", id_to_string[&p1], id_to_string[&p2]);

            let new_id =
                register_token(&new_str, &mut string_to_id, &mut id_to_string, &mut next_id);

            merge_rules.push((p1, p2, new_id));

            let mut next_freq = HashMap::with_capacity(freq_dict.len());
            for (tokens, count) in freq_dict {
                let merged_tokens = apply_merge(&tokens, p1, p2, new_id);
                next_freq.insert(merged_tokens, count);
            }
            freq_dict = next_freq;
        }
    }

    let model = BpeModel {
        string_to_id,
        id_to_string,
        merge_rules,
        unk_id,
        eow_id,
    };

    let input = "Hello, This character(^^) does not exist in vocab!!!";
    let tokens = model.tokenize(input);

    println!("Input Text: {}", input);
    println!("Token IDs: {:?}", tokens);

    let decoded: Vec<_> = tokens.iter().map(|id| &model.id_to_string[id]).collect();
    println!("Decoded: {:?}", decoded);
}
