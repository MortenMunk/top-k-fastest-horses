use std::{
    collections::{HashMap, VecDeque},
    io,
};

fn min_races(total: usize, race_size: usize, top_k: usize) -> u32 {}

fn main() {
    let mut n = String::new();
    let mut x = String::new();
    let mut k = String::new();
    println!("Please input total amount of horses");
    io::stdin()
        .read_line(&mut n)
        .expect("Failed to read amount of horses");
    println!("Please input amount of horses pr. race");
    io::stdin()
        .read_line(&mut x)
        .expect("Failed to read amount of horses pr. race");
    println!("Please input top amount of fastest horses");
    io::stdin()
        .read_line(&mut k)
        .expect("Failed to read top amount of fastest horses");

    let n = n.trim().parse::<usize>().expect("Invalid Number");
    let x = x.trim().parse::<usize>().expect("Invalid Number");
    let k = k.trim().parse::<usize>().expect("Invalid Number");
    let result = min_races(n, x, k);
    println!("minimum amount of races: {}", result);
}
