use rand::Rng;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

#[derive(Debug)]
struct HuffmanNode {
    count: u32,
    data: NodeData,
}

#[derive(Debug)]
enum NodeData {
    Leaf(char),
    Internal(Box<HuffmanNode>, Box<HuffmanNode>),
}

impl Eq for HuffmanNode {}

impl PartialEq for HuffmanNode {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count
    }
}

impl Ord for HuffmanNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.count.cmp(&self.count)
    }
}

impl PartialOrd for HuffmanNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn get_code_lengths(node: &HuffmanNode, depth: u32, lengths: &mut HashMap<char, u32>) {
    match &node.data {
        NodeData::Leaf(ch) => {
            lengths.insert(*ch, if depth == 0 { 1 } else { depth });
        }
        NodeData::Internal(left, right) => {
            get_code_lengths(left, depth + 1, lengths);
            get_code_lengths(right, depth + 1, lengths);
        }
    }
}

fn main() {
    let path = Path::new("holmes.txt");
    let display = path.display();

    let mut file = match File::open(&path) {
        Err(why) => panic!("couldn't open {}: {}", display, why),
        Ok(file) => file,
    };

    let mut s = String::new();
    match file.read_to_string(&mut s) {
        Err(why) => panic!("couldn't read {}: {}", display, why),
        Ok(_) => print!("{} contains:\n{}", display, s),
    }

    // 1-1: 出現回数
    let mut char_count: HashMap<char, u32> = HashMap::new();

    for c in s.chars() {
        let lower_c = c.to_ascii_lowercase();
        *char_count.entry(lower_c).or_insert(0) += 1;
    }

    for (ch, count) in &char_count {
        println!("'{}': {}", ch, count);
    }

    // 1-2: エントロピー
    let total: u32 = char_count.values().sum();
    println!("\nTotal characters: {}", total);

    let mut entropy: f64 = 0.0;
    for (_ch, &count) in &char_count {
        let p = count as f64 / total as f64;
        if p > 0.0 {
            entropy -= p * p.log2();
        }
    }

    println!("Entropy: {:.4} bits/symbol\n", entropy);

    // 1-3: ハフマン符号化
    let mut heap = BinaryHeap::new();
    for (&ch, &count) in &char_count {
        heap.push(HuffmanNode {
            count,
            data: NodeData::Leaf(ch),
        });
    }

    while heap.len() > 1 {
        let left = heap.pop().unwrap();
        let right = heap.pop().unwrap();
        let merged = HuffmanNode {
            count: left.count + right.count,
            data: NodeData::Internal(Box::new(left), Box::new(right)),
        };
        heap.push(merged);
    }

    let root = heap.pop().unwrap();
    let mut code_lengths: HashMap<char, u32> = HashMap::new();
    get_code_lengths(&root, 0, &mut code_lengths);

    let mut avg_length: f64 = 0.0;
    for (&ch, &count) in &char_count {
        let p = count as f64 / total as f64;
        let len = code_lengths.get(&ch).unwrap();
        avg_length += p * (*len as f64);
    }

    println!("Average codeword length: {:.4} bits/symbol\n", avg_length);

    // 1-5: 100個の文字を生成する
    // 累積確率分布を構築
    let mut cumulative: Vec<(char, f64)> = Vec::new();
    let mut cum_prob = 0.0;
    for (&ch, &count) in &char_count {
        let p = count as f64 / total as f64;
        cum_prob += p;
        cumulative.push((ch, cum_prob));
    }

    // 100文字を生成
    let mut rng = rand::thread_rng();
    let mut generated = String::new();
    for _ in 0..100 {
        let r: f64 = rng.r#gen();
        for &(ch, cum_p) in &cumulative {
            if r <= cum_p {
                generated.push(ch);
                break;
            }
        }
    }

    println!("{}\n", generated);

    // 1-6: 2次ブロック化、シャノン・ファノ符号
    let mut block2_probs: HashMap<(char, char), f64> = HashMap::new();
    for (&ch1, &count1) in &char_count {
        for (&ch2, &count2) in &char_count {
            let p1 = count1 as f64 / total as f64;
            let p2 = count2 as f64 / total as f64;
            let p_pair = p1 * p2;
            block2_probs.insert((ch1, ch2), p_pair);
        }
    }

    let mut entropy_2: f64 = 0.0;
    for (_, &p) in &block2_probs {
        if p > 0.0 {
            entropy_2 -= p * p.log2();
        }
    }
    println!("2nd-order entropy H2 = {:.4} bits/block", entropy_2);
    println!(
        "H2/2 = {:.4} bits/symbol (should equal H1 = {:.4})",
        entropy_2 / 2.0,
        entropy
    );

    let mut shannon_fano_avg: f64 = 0.0;
    for (_, &p) in &block2_probs {
        if p > 0.0 {
            let code_length = (-p.log2()).ceil();
            shannon_fano_avg += p * code_length;
        }
    }
    println!(
        "Shannon-Fano average codeword length L = {:.4} bits/block",
        shannon_fano_avg
    );
    println!("Per symbol L/2 = {:.4} bits/symbol", shannon_fano_avg / 2.0);
}
