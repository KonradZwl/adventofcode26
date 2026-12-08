use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::error::Error;
use std::fs;
use std::io;
use std::path::Path;

// Run function of this excercise
pub fn run() -> Result<(), Box<dyn Error>> {
    let contents = read_input(r"inputs\input1.txt")?;
    let input = contents
        .split_whitespace()
        .map(str::parse::<i32>)
        .collect::<Result<Vec<_>, _>>()?;

    top_k_frequent(input, 3);
    Ok(())
}

// A method or reading the input
pub fn read_input(path: impl AsRef<Path>) -> io::Result<String> {
    let mut contents = fs::read_to_string(path)?;
    if contents.starts_with('\u{feff}') {
        contents.remove(0);
    }
    Ok(contents)
}

pub fn top_k_frequent(list_of_items: Vec<i32>, k: usize) {
    // Creates mutable HashMap for the Counts for each Number
    let mut counts = HashMap::new();
    for item in list_of_items {
        *counts.entry(item).or_insert(0) += 1;
    }

    // Create a BinearyHeap
    let mut min_heap = BinaryHeap::new();

    // Iterate over the dictionary
    for (item, count) in counts {
        min_heap.push(Reverse((count, item)));
        // If length exceeds k, remove the smallest node
        if min_heap.len() > k {
            min_heap.pop();
        }
    }

    // Multiply all the values together
    let total_product: i32 = min_heap
        .into_iter()
        .map(|Reverse((_, item))| item)
        .product();

    println!("{total_product}");
}
