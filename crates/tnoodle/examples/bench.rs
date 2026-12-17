//! In-process benchmark for one puzzle (normal, unseeded mode).
//!
//! Usage: bench <puzzle-key> <N> [max-warm-seconds]
//!        bench --startup
//! Prints one JSON line: cold = first scramble in this process (registry lookup +
//! table building + scramble), warm = N further scrambles (median/mean ms), and
//! peak RSS (VmHWM). The warm loop stops early after max-warm-seconds (default 120).
use std::time::Instant;
use tnoodle::registry;

fn peak_rss_mb() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok())
        })
        .map(|kb| kb / 1024.0)
        .unwrap_or(-1.0)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--startup") {
        println!(
            "{{\"engine\":\"rust-native\",\"startup\":true,\"peak_rss_mb\":{:.1}}}",
            peak_rss_mb()
        );
        return;
    }
    let key = args
        .first()
        .expect("usage: bench <puzzle-key> <N> [max-warm-seconds]");
    let n: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(50);
    let max_s: f64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(120.0);

    let t0 = Instant::now();
    let puzzle = registry::get(key).expect("unknown puzzle key");
    let first = puzzle.generate_scramble().expect("scramble failed");
    let cold_ms = t0.elapsed().as_secs_f64() * 1e3;
    assert!(!first.is_empty());

    let mut times = Vec::with_capacity(n);
    let warm_start = Instant::now();
    for _ in 0..n {
        let t = Instant::now();
        let s = puzzle.generate_scramble().expect("scramble failed");
        times.push(t.elapsed().as_secs_f64() * 1e3);
        std::hint::black_box(s);
        if warm_start.elapsed().as_secs_f64() > max_s {
            break;
        }
    }
    let done = times.len();
    let mean = times.iter().sum::<f64>() / done.max(1) as f64;
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = if done == 0 {
        0.0
    } else if done % 2 == 1 {
        times[done / 2]
    } else {
        (times[done / 2 - 1] + times[done / 2]) / 2.0
    };
    let (min, max) = (
        times.first().copied().unwrap_or(0.0),
        times.last().copied().unwrap_or(0.0),
    );
    println!(
        "{{\"engine\":\"rust-native\",\"key\":\"{key}\",\"n_requested\":{n},\"n\":{done},\"cold_ms\":{cold_ms:.3},\"warm_median_ms\":{median:.3},\"warm_mean_ms\":{mean:.3},\"warm_min_ms\":{min:.3},\"warm_max_ms\":{max:.3},\"peak_rss_mb\":{:.1}}}",
        peak_rss_mb()
    );
}
