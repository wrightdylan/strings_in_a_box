use indicatif::ParallelProgressIterator;
use rand::prelude::*;
use rayon::prelude::*;
use std::io;

fn simulate_box(num_strings: usize) -> usize {
    let mut loops = 0;
    let mut rng = rand::rng();

    for k in (1..=num_strings).rev() {
        let ends = 2 * k - 1;
        
        if rng.random_range(0..ends) == 0 {
            loops += 1;
        }
    }

    loops
}

fn main() {
    println!("Enter number of strings: ");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read");

    let num_strings: usize = input.trim().parse().expect("Please type a number!");

    println!("Enter number of simulations: ");
    input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read");

    let num_runs: usize = input.trim().parse().expect("Please type a number!");

    println!("Starting {} simulations with {} strings each...", num_runs, num_strings);

    let (total_sum, total_sum_sq): (usize, usize) = (0..num_runs)
        .into_par_iter()
        .progress_count(num_runs as u64)
        .map(|_| {
            let res = simulate_box(num_strings);
            (res, res * res)
        })
        .reduce(
            || (0, 0), 
            |a, b| (a.0 + b.0, a.1 + b.1)
        );

    let n = num_runs as f64;
    let mean = total_sum as f64 / n;
    let mean_sq = total_sum_sq as f64 / n;
    let variance = mean_sq - (mean * mean);
    let std_dev = variance.sqrt();
    let z_score = 1.96;
    let standard_error = std_dev / n.sqrt();
    let margin_of_error = z_score * standard_error;

    println!("\n--- Statistical Report ---");
    println!("Total Runs (N):       {}", num_runs);
    println!("Average (Mean):       {:.8}", mean);
    println!("Standard Deviation:   {:.8}", std_dev);
    println!("95% CI Range:         [{:.8}, {:.8}]", mean - margin_of_error, mean + margin_of_error);
    println!("Margin of Error:      ±{:.8}", margin_of_error);
}
