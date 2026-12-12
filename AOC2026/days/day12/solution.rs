#[path = "parser.rs"]
mod parser;

#[path = "graph.rs"]
mod graph;

#[path = "recursive.rs"]
mod recursive;

#[cfg(test)]
fn solve_part1_v1(input: &str) -> Result<u128, String> {
    recursive::solve(input, 8)
}

/// Resolution de la premiere partie.
pub fn part1(input: &str) -> Result<String, String> {
    optimized::solve(input, 5).map(|result| result.to_string())
}

/// La seconde partie est une conclusion narrative.
/// L'etoile est attribuee sur Advent of Code.
pub fn part2(_input: &str) -> Result<String, String> {
    Ok("Livraison des fournitures - Joyeux Noel !".into())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[path = "optimized.rs"]
mod optimized;

#[cfg(test)]
#[path = "optimized_tests.rs"]
mod optimized_tests;

#[cfg(test)]
#[path = "benchmark.rs"]
mod benchmark;
