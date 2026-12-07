mod dashboard;
mod json;
mod prompt;
mod provider;
mod report;
mod runner;
mod target;
mod tasks;

use std::env;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use dyan_core::lang::{self, Variant};

use provider::{ApiConfig, Provider};
use report::Record;
use target::Target;
use tasks::Task;

const HELP: &str = "\
dyan-bench - benchmark language variants on coding tasks

Usage:
  dyan-bench [options]

Options:
  --tasks DIR            Task directory (default: tasks)
  --variants LIST        Comma list: en,zh,hy (default: en,zh,hy)
  --runs N               Repetitions per task/variant (default: 1)
  --provider NAME        mock | api (default: mock)
  --model NAME           API model id (default: $DYAN_BENCH_MODEL or deepseek-v4.1-flash)
  --base-url URL         OpenAI-compatible base (default: $DYAN_BASE_URL or https://api.deepseek.com)
  --price-in USD         Input price per 1M tokens (default: $DYAN_PRICE_INPUT)
  --price-out USD        Output price per 1M tokens (default: $DYAN_PRICE_OUTPUT)
  --max-attempts N       Override per-task repair budget
  --mock-fail-first      Mock only: force attempt 1 to fail (tests repair path)
  --baseline rust        Also run a plain-Rust baseline for every task
  --dashboard PATH       Write an interactive HTML dashboard after the run
  --out DIR              Results directory (default: bench/results)
  --work DIR             Generated-code directory (default: bench/work)
  -h, --help

API keys are read only from the environment: DYAN_API_KEY or DEEPSEEK_API_KEY.
The mock provider renders checked-in fixtures; it validates the harness and is
not a model benchmark.
";

struct Options {
    tasks: PathBuf,
    variants: Vec<String>,
    runs: u32,
    provider: String,
    model: String,
    base_url: String,
    price_in: Option<f64>,
    price_out: Option<f64>,
    max_attempts: Option<u32>,
    mock_fail_first: bool,
    baseline_rust: bool,
    dashboard: Option<PathBuf>,
    out: PathBuf,
    work: PathBuf,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("dyan-bench: {e}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<(), String> {
    let opts = parse_args()?;
    let tasks = tasks::load_all(&opts.tasks)?;

    let mut variants: Vec<&'static Variant> = Vec::new();
    for id in &opts.variants {
        let v = lang::variant(id).ok_or_else(|| format!("unknown variant `{id}`"))?;
        if !variants.iter().any(|x| x.id == v.id) {
            variants.push(v);
        }
    }

    let provider = build_provider(&opts)?;
    let mut targets: Vec<Target> = variants.iter().map(|v| Target::Dyan(v)).collect();
    if opts.baseline_rust {
        targets.push(Target::Rust);
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| format!("{}-{}", d.as_secs(), d.subsec_millis()))
        .unwrap_or_else(|_| "run".to_string());
    let out_dir = opts.out.join(format!("session-{stamp}"));
    let work_dir = opts.work.join(format!("session-{stamp}"));
    fs::create_dir_all(&out_dir)
        .map_err(|e| format!("cannot create {}: {e}", out_dir.display()))?;
    fs::create_dir_all(&work_dir)
        .map_err(|e| format!("cannot create {}: {e}", work_dir.display()))?;

    let jsonl_path = out_dir.join("results.jsonl");
    let md_path = out_dir.join("summary.md");
    let mut jsonl = BufWriter::new(
        File::create(&jsonl_path)
            .map_err(|e| format!("cannot create {}: {e}", jsonl_path.display()))?,
    );

    let total = tasks.len() * targets.len() * opts.runs as usize;
    let mut done = 0usize;
    let mut records = Vec::new();

    for task in &tasks {
        for target in &targets {
            for run in 1..=opts.runs {
                let record = run_once(&opts, &provider, task, *target, run, &work_dir);
                done += 1;
                let status = if record.success { "PASS" } else { "FAIL" };
                println!(
                    "[{done}/{total}] {:<12} {:<4} run {}: {} attempts={} tokens={} time={}ms",
                    record.task,
                    record.variant,
                    record.run,
                    status,
                    record.attempts,
                    record.input_tokens + record.output_tokens,
                    record.elapsed_ms
                );
                if !record.success {
                    if let Some(err) = &record.error {
                        let first = err.lines().next().unwrap_or("");
                        println!("    {}", truncate(first, 160));
                    }
                }
                writeln!(jsonl, "{}", record.json_line())
                    .map_err(|e| format!("cannot write results: {e}"))?;
                records.push(record);
            }
        }
    }
    jsonl
        .flush()
        .map_err(|e| format!("cannot flush results: {e}"))?;

    let summary = report::markdown(&records, provider.label(), provider.model());
    fs::write(&md_path, &summary)
        .map_err(|e| format!("cannot write {}: {e}", md_path.display()))?;

    if let Some(path) = &opts.dashboard {
        let html = dashboard::render(&records, provider.label(), provider.model());
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
            }
        }
        fs::write(path, html).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }

    println!("\n{summary}");
    println!("results: {}", jsonl_path.display());
    println!("summary: {}", md_path.display());
    if let Some(path) = &opts.dashboard {
        println!("dashboard: {}", path.display());
    }
    Ok(())
}

fn build_provider(opts: &Options) -> Result<Provider, String> {
    match opts.provider.as_str() {
        "mock" => Ok(Provider::Mock {
            fail_first: opts.mock_fail_first,
        }),
        "api" => {
            let api_key = env::var("DYAN_API_KEY")
                .or_else(|_| env::var("DEEPSEEK_API_KEY"))
                .map_err(|_| {
                    "api provider needs DYAN_API_KEY or DEEPSEEK_API_KEY in the environment"
                        .to_string()
                })?;
            if api_key.trim().is_empty() {
                return Err("API key is empty".to_string());
            }
            Ok(Provider::Api(ApiConfig {
                base_url: opts.base_url.clone(),
                api_key,
                model: opts.model.clone(),
                price_in: opts.price_in,
                price_out: opts.price_out,
            }))
        }
        other => Err(format!("unknown provider `{other}` (expected mock or api)")),
    }
}

fn run_once(
    opts: &Options,
    provider: &Provider,
    task: &Task,
    target: Target,
    run: u32,
    work_root: &Path,
) -> Record {
    let started = Instant::now();
    let max_attempts = opts.max_attempts.unwrap_or(task.max_attempts).max(1);

    let mut input_tokens = 0u64;
    let mut output_tokens = 0u64;
    let mut generation_ms = 0u128;
    let mut attempts = 0u32;
    let mut last_failure: Option<String> = None;
    let mut transport_error: Option<String> = None;
    let mut exec = None;

    let mut prompt = prompt::initial(task, target);
    for attempt in 1..=max_attempts {
        attempts = attempt;
        let dir = work_root
            .join(format!("{}-{}-run{}", task.id, target.id(), run))
            .join(format!("attempt-{attempt}"));
        let tag = format!("{}-{}-run{}-attempt{}", task.id, target.id(), run, attempt);

        let generation = match provider.generate(&prompt, task, target, &dir, &tag) {
            Ok(g) => g,
            Err(e) => {
                transport_error = Some(e);
                break;
            }
        };
        input_tokens += generation.input_tokens;
        output_tokens += generation.output_tokens;
        generation_ms += generation.generation_ms;

        if let Err(e) = fs::create_dir_all(&dir) {
            transport_error = Some(format!("cannot create {}: {e}", dir.display()));
            break;
        }
        let candidate_name = if target.is_rust() {
            "candidate.rs"
        } else {
            "candidate.dy"
        };
        if let Err(e) = fs::write(dir.join(candidate_name), &generation.code) {
            transport_error = Some(format!("cannot write candidate: {e}"));
            break;
        }

        let result = if target.is_rust() {
            runner::run_rust_candidate(&generation.code, task, &dir)
        } else {
            runner::run_candidate(&generation.code, task, &dir)
        };
        let passed = result.passed;
        let failure = result.failure.clone();
        exec = Some(result);
        if passed {
            break;
        }
        last_failure = failure;
        if attempt < max_attempts {
            prompt = prompt::repair(
                task,
                target,
                &generation.code,
                last_failure.as_deref().unwrap_or("unknown failure"),
            );
        }
    }

    let (success, compile_ok, rustc_ok, tests_ok) = match &exec {
        Some(r) => (r.passed, r.compiled && r.rustc_ok, r.rustc_ok, r.passed),
        None => (false, false, false, false),
    };
    let error = if success {
        None
    } else {
        transport_error
            .or(last_failure)
            .or_else(|| Some("no attempt completed".to_string()))
    };

    Record {
        task: task.id.clone(),
        kind: task.kind.clone(),
        variant: target.id().to_string(),
        run,
        provider: provider.label().to_string(),
        model: provider.model().to_string(),
        success,
        compile_ok,
        rustc_ok,
        tests_ok,
        attempts,
        input_tokens,
        output_tokens,
        cost_usd: provider.cost(input_tokens, output_tokens),
        elapsed_ms: started.elapsed().as_millis(),
        generation_ms,
        error,
    }
}

fn parse_args() -> Result<Options, String> {
    let mut opts = Options {
        tasks: PathBuf::from("tasks"),
        variants: vec!["en".into(), "zh".into(), "hy".into()],
        runs: 1,
        provider: "mock".into(),
        model: env::var("DYAN_BENCH_MODEL").unwrap_or_else(|_| "deepseek-v4.1-flash".into()),
        base_url: env::var("DYAN_BASE_URL").unwrap_or_else(|_| "https://api.deepseek.com".into()),
        price_in: env_price("DYAN_PRICE_INPUT")?,
        price_out: env_price("DYAN_PRICE_OUTPUT")?,
        max_attempts: None,
        mock_fail_first: env::var("DYAN_MOCK_FAIL_FIRST")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false),
        baseline_rust: false,
        dashboard: None,
        out: PathBuf::from("bench/results"),
        work: PathBuf::from("bench/work"),
    };

    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        let mut value = || -> Result<String, String> {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("`{arg}` needs a value"))
        };
        match arg {
            "-h" | "--help" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "--tasks" => opts.tasks = PathBuf::from(value()?),
            "--variants" => {
                opts.variants = value()?
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
            "--runs" => opts.runs = parse_u32("--runs", &value()?)?,
            "--provider" => opts.provider = value()?,
            "--model" => opts.model = value()?,
            "--base-url" => opts.base_url = value()?,
            "--price-in" => opts.price_in = Some(parse_price("--price-in", &value()?)?),
            "--price-out" => opts.price_out = Some(parse_price("--price-out", &value()?)?),
            "--max-attempts" => opts.max_attempts = Some(parse_u32("--max-attempts", &value()?)?),
            "--mock-fail-first" => opts.mock_fail_first = true,
            "--baseline" => {
                let v = value()?;
                if v != "rust" {
                    return Err(format!("unknown baseline `{v}` (only `rust` is supported)"));
                }
                opts.baseline_rust = true;
            }
            "--dashboard" => opts.dashboard = Some(PathBuf::from(value()?)),
            "--out" => opts.out = PathBuf::from(value()?),
            "--work" => opts.work = PathBuf::from(value()?),
            other => return Err(format!("unknown argument `{other}` (try --help)")),
        }
        i += 1;
    }
    if opts.runs == 0 {
        return Err("--runs must be at least 1".to_string());
    }
    Ok(opts)
}

fn parse_u32(flag: &str, value: &str) -> Result<u32, String> {
    value
        .parse::<u32>()
        .map_err(|_| format!("{flag} needs a non-negative integer, got `{value}`"))
}

fn parse_price(flag: &str, value: &str) -> Result<f64, String> {
    let p = value
        .parse::<f64>()
        .map_err(|_| format!("{flag} needs a number, got `{value}`"))?;
    if p < 0.0 {
        return Err(format!("{flag} cannot be negative"));
    }
    Ok(p)
}

fn env_price(name: &str) -> Result<Option<f64>, String> {
    match env::var(name) {
        Ok(v) if !v.trim().is_empty() => parse_price(name, v.trim()).map(Some),
        _ => Ok(None),
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let head: String = s.chars().take(max).collect();
        format!("{head}…")
    }
}
