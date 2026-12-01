use std::time::{Duration, Instant};

/// Nombre maximal d'exécutions pour un benchmark.
const MAX_ITERATIONS: usize = 100;

/// Budget temporel indicatif pour un benchmark.
const TIME_BUDGET: Duration = Duration::from_secs(2);

/// Statistiques obtenues après plusieurs exécutions.
#[derive(Debug)]
pub struct BenchmarkStats {
    pub iterations: usize,
    pub min: Duration,
    pub max: Duration,
    pub average: Duration,
    pub median: Duration,
}

impl BenchmarkStats {
    /// Calcule les statistiques à partir des durées mesurées.
    fn from_samples(mut samples: Vec<Duration>) -> Self {
        samples.sort_unstable();

        let iterations = samples.len();
        let total: Duration = samples.iter().copied().sum();

        // Pour un nombre pair de mesures, la médiane
        // correspond à la moyenne des deux valeurs centrales.
        let median = if iterations.is_multiple_of(2) {
            (samples[iterations / 2 - 1] + samples[iterations / 2]) / 2
        } else {
            samples[iterations / 2]
        };

        Self {
            iterations,
            min: samples[0],
            max: samples[iterations - 1],
            average: total / iterations as u32,
            median,
        }
    }

    /// Affiche les statistiques dans le terminal.
    pub fn print(&self) {
        println!("  Exécutions : {}", self.iterations);
        println!("  Minimum    : {}", format_duration(self.min));
        println!("  Maximum    : {}", format_duration(self.max));
        println!("  Moyenne    : {}", format_duration(self.average));
        println!("  Médiane    : {}", format_duration(self.median));
    }
}

/// Formate automatiquement une durée selon son ordre
/// de grandeur afin de conserver un affichage lisible.
pub fn format_duration(duration: Duration) -> String {
    let seconds = duration.as_secs_f64();

    if seconds >= 1.0 {
        format!("{seconds:.3} s")
    } else if seconds >= 0.001 {
        format!("{:.3} ms", seconds * 1_000.0)
    } else if seconds >= 0.000_001 {
        format!("{:.3} µs", seconds * 1_000_000.0)
    } else {
        format!("{} ns", duration.as_nanos())
    }
}

/// Exécute une fonction une seule fois et mesure sa durée.
pub fn measure<T>(operation: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let result = operation();

    (result, start.elapsed())
}

/// Exécute plusieurs fois une fonction afin de mesurer
/// ses performances et vérifier la stabilité du résultat.
///
/// Le benchmark s'arrête lorsque le nombre maximal
/// d'exécutions ou le budget temporel est atteint.
pub fn benchmark<T: PartialEq>(
    mut operation: impl FnMut() -> Result<T, String>,
) -> Result<(T, BenchmarkStats), String> {
    let benchmark_start = Instant::now();

    let (result, duration) = measure(&mut operation);
    let expected = result?;

    let mut samples = vec![duration];

    while samples.len() < MAX_ITERATIONS && benchmark_start.elapsed() < TIME_BUDGET {
        let (result, duration) = measure(&mut operation);
        let result = result?;

        // Une solution doit produire le même résultat
        // lorsqu'elle reçoit les mêmes données.
        if result != expected {
            return Err("Résultat incohérent pendant le benchmark.".to_string());
        }

        samples.push(duration);
    }

    Ok((expected, BenchmarkStats::from_samples(samples)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculate_statistics() {
        let samples = vec![
            Duration::from_millis(3),
            Duration::from_millis(1),
            Duration::from_millis(2),
        ];

        let stats = BenchmarkStats::from_samples(samples);

        assert_eq!(stats.iterations, 3);
        assert_eq!(stats.min, Duration::from_millis(1));
        assert_eq!(stats.max, Duration::from_millis(3));
        assert_eq!(stats.average, Duration::from_millis(2));
        assert_eq!(stats.median, Duration::from_millis(2));
    }

    #[test]
    fn calculate_even_median() {
        let stats =
            BenchmarkStats::from_samples(vec![Duration::from_millis(2), Duration::from_millis(4)]);

        assert_eq!(stats.median, Duration::from_millis(3));
    }

    #[test]
    fn measure_returns_result() {
        let (result, _) = measure(|| 42);

        assert_eq!(result, 42);
    }

    #[test]
    fn benchmark_returns_result() {
        let (result, stats) = benchmark(|| Ok(42)).unwrap();

        assert_eq!(result, 42);
        assert!(stats.iterations >= 1);
        assert!(stats.iterations <= MAX_ITERATIONS);
    }

    #[test]
    fn reject_inconsistent_results() {
        let mut counter = 0;

        let result = benchmark(|| {
            counter += 1;
            Ok(counter)
        });

        assert!(result.is_err());
    }

    #[test]
    fn propagate_solver_error() {
        let result =
            benchmark(|| -> Result<u64, String> { Err("Erreur de résolution".to_string()) });

        assert!(result.is_err());
    }

    #[test]
    fn format_durations() {
        assert_eq!(format_duration(Duration::from_secs(2)), "2.000 s");

        assert_eq!(format_duration(Duration::from_millis(5)), "5.000 ms");

        assert_eq!(format_duration(Duration::from_micros(10)), "10.000 µs");

        assert_eq!(format_duration(Duration::from_nanos(50)), "50 ns");
    }
}
