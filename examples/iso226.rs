use nova_isophon::{Phon, Spl, iso226, k_weighting};
use nova_sonometry::Frequency;

fn main() {
    for phon in [40.0, 60.0] {
        println!("{phon:.0} phon:");
        for freq in [20.0, 100.0, 1000.0, 3150.0, 12_500.0] {
            let spl = iso226::spl(Frequency::hertz(freq), Phon::new(phon)).unwrap();
            println!("  {freq:>7} Hz -> {:.1} dB SPL", spl.get());
        }
    }

    let level = iso226::phon(Frequency::hertz(100.0), Spl::new(64.2)).unwrap();
    let threshold = iso226::threshold(Frequency::hertz(100.0)).unwrap();
    println!(
        "100 Hz at 64.2 dB SPL = {:.2} phon (threshold {:.1} dB SPL)",
        level.get(),
        threshold.get()
    );

    for freq in [20.0, 100.0, 1000.0, 10_000.0] {
        let gain = k_weighting::response(Frequency::hertz(freq)).unwrap();
        println!("K-weighting {freq:>7} Hz -> {:+.3} dB", gain.get());
    }
}
