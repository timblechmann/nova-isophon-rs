use nova_isophon::{Phon, Spl, iso226, k_weighting};
use nova_sonometry::FloatLiterals;

fn main() {
    for phon in [40.0, 60.0] {
        println!("{phon:.0} phon:");
        for freq in [20.0, 100.0, 1000.0, 3150.0, 12_500.0] {
            let spl = iso226::spl(freq.hz(), Phon::new(phon)).unwrap();
            println!("  {freq:>7} Hz -> {:.1} dB SPL", spl.get());
        }
    }

    let level = iso226::phon(100.0.hz(), Spl::new(64.2)).unwrap();
    let threshold = iso226::threshold(100.0.hz()).unwrap();
    println!(
        "100 Hz at 64.2 dB SPL = {:.2} phon (threshold {:.1} dB SPL)",
        level.get(),
        threshold.get()
    );

    for freq in [20.0, 100.0, 1000.0, 10_000.0] {
        let gain = k_weighting::response(freq.hz()).unwrap();
        println!("K-weighting {freq:>7} Hz -> {:+.3} dB", gain.get());
    }
}
