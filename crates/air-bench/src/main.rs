mod ast_rules;
mod cases;
mod cases_240;
mod cases_novel;
mod gauntlet;

use air_slm::ModelFamily;
use gauntlet::{run_gauntlet_suite, AblationMode, SuiteSize};
use std::{hint::black_box, time::Instant};

fn parse_model_family(s: Option<&str>) -> ModelFamily {
    match s {
        Some("gemma4") | Some("gemma-4-e2b") => ModelFamily::Gemma4E2b,
        Some("smollm3") | Some("smollm3-3b") => ModelFamily::SmolLm3B,
        _ => ModelFamily::Qwen25Coder7B,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg1 = args.get(1).map(String::as_str);
    if arg1 == Some("retrieval") {
        if let Err(e) = retrieval() {
            eprintln!("{e}");
            std::process::exit(2);
        }
        return;
    }
    if arg1 == Some("gauntlet") || arg1 == Some("gauntlet-240") || arg1 == Some("gauntlet-novel") {
        let suite = if arg1 == Some("gauntlet-240") {
            SuiteSize::Cases240
        } else if arg1 == Some("gauntlet-novel") {
            SuiteSize::CasesNovel
        } else {
            SuiteSize::Cases30
        };
        let mode_str = args.get(2).map(String::as_str).unwrap_or("air-native");
        let mode = match AblationMode::parse(mode_str) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(2);
            }
        };
        let family = parse_model_family(args.get(3).map(String::as_str));
        let offset = args
            .get(4)
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        let limit = args.get(5).and_then(|s| s.parse::<usize>().ok());
        let report = run_gauntlet_suite(mode, family, suite, offset, limit);
        match serde_json::to_string_pretty(&report) {
            Ok(json) => println!("{json}"),
            Err(e) => {
                eprintln!("failed to serialize gauntlet report: {e}");
                std::process::exit(2);
            }
        }
        return;
    }

    let n: u64 = match arg1.unwrap_or("100000").parse() {
        Ok(n) if n > 0 => n,
        _ => {
            eprintln!("Expected positive iteration count");
            std::process::exit(2);
        }
    };
    let start = Instant::now();
    let mut x = 0u64;
    for i in 0..n {
        x = black_box(x.wrapping_add(black_box(i)));
    }
    println!(
        "{{\"kind\":\"harness_smoke\",\"iterations\":{},\"elapsed_ns\":{},\"checksum\":{}}}",
        n,
        start.elapsed().as_nanos(),
        x
    );
}

fn retrieval() -> air_core::indexed::Result<()> {
    use air_core::{
        indexed::{Indexed, Limits},
        store::{parse_tsv, Store},
    };
    use std::path::PathBuf;
    let args: Vec<_> = std::env::args().collect();
    let n: usize = args.get(2).ok_or("missing count")?.parse()?;
    if n == 0 || n > 100000 {
        return Err("count outside 1..100000".into());
    }
    let path = PathBuf::from(args.get(3).ok_or("missing new DB path")?);
    let _ = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    let start = Instant::now();
    let mut db = Indexed::create(&path, Limits::default())?;
    for i in 0..n {
        db.insert(&parse_tsv(
            &format!("item{i}\\tvalue\\t{i}\\tbench\\tfixture").replace("\\t", "\t"),
        )?)?;
    }
    let disk_build = start.elapsed().as_nanos();
    drop(db);
    let start = Instant::now();
    let mut store = Store::default();
    for i in 0..n {
        store.insert(parse_tsv(&format!("item{i}\tvalue\t{i}\tbench\tfixture"))?)?;
    }
    let memory_build = start.elapsed().as_nanos();
    let db = Indexed::open(&path, Limits::default())?;
    let queries = 1000;
    let start = Instant::now();
    for i in 0..queries {
        let k = format!("item{}", i % n);
        let r = db.lookup(&k, "value")?;
        if r.facts.len() != 1 {
            return Err("disk lookup mismatch".into());
        }
        black_box(r);
    }
    let disk = start.elapsed().as_nanos();
    let start = Instant::now();
    for i in 0..queries {
        let k = format!("item{}", i % n);
        let r = store.lookup(&k, "value", 1);
        if r.len() != 1 {
            return Err("memory lookup mismatch".into());
        }
        black_box(r);
    }
    let memory = start.elapsed().as_nanos();
    println!(
        "{{\"kind\":\"synthetic_retrieval\",\"records\":{n},\"queries\":{queries},\"disk_build_ns\":{disk_build},\"memory_build_ns\":{memory_build},\"disk_query_ns\":{disk},\"memory_query_ns\":{memory},\"db_bytes\":{}}}",
        std::fs::metadata(path)?.len()
    );
    Ok(())
}
