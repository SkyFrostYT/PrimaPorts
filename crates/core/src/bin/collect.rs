//! `primaports-collect` : affiche l'instantané du PC en JSON (diagnostic, comparaison, mesure de vitesse).
//!   primaports-collect            instantané enrichi (prises, conseils), en JSON
//!   primaports-collect --raw      sortie brute du collecteur
//!   primaports-collect --bench N  durée de N collectes (médiane, en millisecondes)
#[cfg(windows)]
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--bench") {
        let n: usize = args.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(20);
        let mut c = primaports_core::collect::Collector::new();
        let mut times = Vec::new();
        for _ in 0..n.max(1) {
            let t = std::time::Instant::now();
            let s = c.collect();
            times.push(t.elapsed().as_secs_f64() * 1000.0);
            std::hint::black_box(s);
        }
        times.sort_by(|a, b| a.total_cmp(b));
        println!(
            "collectes: {}  médiane: {:.1} ms  min: {:.1} ms  max: {:.1} ms",
            times.len(),
            times[times.len() / 2],
            times[0],
            times[times.len() - 1]
        );
        return;
    }
    let mut s = primaports_core::collect::Collector::new().collect();
    if !args.iter().any(|a| a == "--raw") {
        primaports_core::ports::enrich(&mut s);
    }
    println!("{}", serde_json::to_string_pretty(&s).unwrap());
}

#[cfg(not(windows))]
fn main() {
    eprintln!("primaports-collect ne fonctionne que sous Windows.");
    std::process::exit(2);
}
