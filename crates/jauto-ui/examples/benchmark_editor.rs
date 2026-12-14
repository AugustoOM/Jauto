//! Workloads matching the original performance.bench.ts in vue-tauri-backup-0.3.0.
use jauto_simulator::{Runner, RunnerKind, Status, TmOptions};
use jauto_ui::geometry::{RenderIndex, TopologyIndex, diagram_svg};
use serde_json::{Value, json};
use std::{hint::black_box, time::Instant};

fn measure<T>(mut run: impl FnMut() -> T) -> Value {
    for _ in 0..3 {
        black_box(run());
    }
    let mut samples: Vec<f64> = (0..21)
        .map(|_| {
            let start = Instant::now();
            black_box(run());
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    samples.sort_by(f64::total_cmp);
    json!({"median_ms":samples[10],"mean_ms":samples.iter().sum::<f64>()/samples.len() as f64,"min_ms":samples[0],"p95_ms":samples[19],"samples":samples.len()})
}
fn main() {
    let states:Vec<_>=(0..500).map(|i|json!({"id":format!("q{i}"),"name":format!("q{i}"),"x":(i%25)*100,"y":(i/25)*100,"isInitial":i==0,"isFinal":i==499})).collect();
    let edges:Vec<_>=(0..4000).map(|i|json!({"id":format!("t{i}"),"from":format!("q{}",i%500),"to":format!("q{}",(i*17+1)%500),"read":(i%2).to_string()})).collect();
    let machine: jauto_core::Automaton =
        serde_json::from_value(json!({"kind":"fa","states":states,"transitions":edges})).unwrap();
    let dfa = json!({"kind":"fa","states":[{"id":"q0","name":"q0","x":0,"y":0,"isInitial":true,"isFinal":true}],"transitions":[{"id":"loop","from":"q0","to":"q0","read":"a"}]});
    let input = "a".repeat(10000);
    let result = json!({
        "fixture":{"states":500,"transitions":4000,"dfa_steps":10000},
        "topology_index":measure(||TopologyIndex::new(&machine)),
        "render_index_with_geometry":measure(|| {let index=RenderIndex::new(&machine);assert_eq!(index.edges.len(),4000);index}),
        "complete_svg":measure(|| diagram_svg(&machine).unwrap()),
        "dfa_batch_summary":measure(|| {let mut runner=Runner::new(RunnerKind::Dfa,&dfa,&input,TmOptions::default()).unwrap();let result=runner.run_summary(10000.0).unwrap();assert_eq!(result["accepted"],true);result}),
        "dfa_step_snapshots":measure(|| {let mut runner=Runner::new(RunnerKind::Dfa,&dfa,&input,TmOptions::default()).unwrap();while runner.status()==Status::Running {black_box(runner.step());}assert_eq!(runner.status(),Status::Accepted);})
    });
    println!("{}", serde_json::to_string_pretty(&result).unwrap());
}
