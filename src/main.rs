mod params;

use mpz_core::{Block, lpn::LpnParameters, lpn::LpnType};
use mpz_ot_core::{
    ferret::{self, FerretConfig},
    ideal::rcot::IdealRCOT,
    rcot::{RCOTReceiver, RCOTSender},
};
use params::LPN_PARAMS;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha12Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

const RESULTS_FILE: &str = "results.json";
const WARMUP_ITERATIONS: u32 = 2;
const MIN_BENCH_TIME: Duration = Duration::from_secs(10);

#[derive(Serialize, Deserialize, Default)]
struct Results {
    /// Key: "n_k_t" -> throughput in elements/sec
    throughputs: HashMap<String, f64>,
}

impl Results {
    fn load() -> Self {
        if Path::new(RESULTS_FILE).exists() {
            let content = fs::read_to_string(RESULTS_FILE).unwrap_or_default();
            serde_json::from_str(&content).unwrap_or_default()
        } else {
            Self::default()
        }
    }

    fn save(&self) {
        let content = serde_json::to_string_pretty(self).unwrap();
        fs::write(RESULTS_FILE, content).unwrap();
    }

    fn key(p: &LpnParameters) -> String {
        format!("{}_{}_{}", p.n, p.k, p.t)
    }

    fn has(&self, p: &LpnParameters) -> bool {
        self.throughputs.contains_key(&Self::key(p))
    }

    fn insert(&mut self, p: &LpnParameters, throughput: f64) {
        self.throughputs.insert(Self::key(p), throughput);
    }
}

/// Calculate the COT cost for a given LPN parameter set (Regular type).
fn iteration_cost(param: &LpnParameters) -> usize {
    assert!(param.n.is_multiple_of(param.t) && (param.n / param.t).is_power_of_two());
    const CSP: usize = 128;
    param.t * ((param.n / param.t).ilog2() as usize) + param.k + CSP
}

fn run_ferret(param: &LpnParameters, rng: &mut ChaCha12Rng, delta: Block) {
    let test_param = *param;
    let mut builder = FerretConfig::builder();
    builder.lpn_type(LpnType::Regular);
    builder.reserve_bootstrap(false);
    builder.param_selector(move |_, _, _| test_param);
    let config = builder.build().unwrap();

    let mut cot = IdealRCOT::new(rng.random(), delta);

    // Calculate the actual cost for this param and generate enough COTs
    let iteration_cost = iteration_cost(param);

    cot.alloc(iteration_cost);
    cot.flush().unwrap();
    let (sender, receiver) = cot.transfer(iteration_cost).unwrap();
    let keys = sender.keys;
    let choices = receiver.choices;
    let msgs = receiver.msgs;

    let mut sender = ferret::Sender::new(rng.random(), config.clone(), cot.clone());
    let mut receiver = ferret::Receiver::new(rng.random(), config.clone(), cot);

    // Set the COTs.
    sender.set_keys(keys);
    receiver.set_choices_and_macs(choices, msgs);

    let init = receiver.initialize().unwrap();
    sender.initialize(init).unwrap();

    sender.alloc(param.n).unwrap();
    receiver.alloc(param.n).unwrap();

    while sender.wants_extend() && receiver.wants_extend() {
        sender.start_extend().unwrap();
        let msg = receiver.start_extend().unwrap();
        let msg = sender.extend(msg).unwrap();
        let msg = receiver.extend(msg).unwrap();
        let msg = sender.check(msg).unwrap();
        receiver.finish_extend(msg).unwrap();
        sender.finish_extend().unwrap();
    }

    std::hint::black_box((sender, receiver));
}

fn bench_param(param: &LpnParameters) -> f64 {
    let mut rng = ChaCha12Rng::seed_from_u64(0);
    let delta = Block::random(&mut rng);

    // Warmup
    for _ in 0..WARMUP_ITERATIONS {
        run_ferret(param, &mut rng, delta);
    }

    // Benchmark: run for at least MIN_BENCH_TIME
    let mut iterations = 0u64;
    let start = Instant::now();
    while start.elapsed() < MIN_BENCH_TIME {
        run_ferret(param, &mut rng, delta);
        iterations += 1;
    }
    let elapsed = start.elapsed();

    let total_elements = param.n as f64 * iterations as f64;
    total_elements / elapsed.as_secs_f64()
}

fn main() {
    let mut results = Results::load();
    let total = LPN_PARAMS.len();

    println!("LPN Parameter Benchmark");
    println!("=======================");
    println!("Total params: {}", total);
    println!("Already completed: {}", results.throughputs.len());
    println!();

    for (i, param) in LPN_PARAMS.iter().enumerate() {
        if results.has(param) {
            println!(
                "[{}/{}] SKIP n={} k={} t={} (already computed)",
                i + 1,
                total,
                param.n,
                param.k,
                param.t
            );
            continue;
        }

        println!(
            "[{}/{}] BENCH n={} k={} t={} ...",
            i + 1,
            total,
            param.n,
            param.k,
            param.t
        );

        let throughput = bench_param(param);

        results.insert(param, throughput);
        results.save(); // Save after each to handle interrupts

        println!(
            "         -> {:.2e} elements/sec ({:.2} M/s)",
            throughput,
            throughput / 1_000_000.0
        );
    }

    println!();
    println!("Done! Results saved to {}", RESULTS_FILE);
}
