#![forbid(unsafe_code)]
//! SigmaOS-data-ml — ML pipeline model CLI.
//!
//! Commands:
//!   feature add <id> <name> <numerical|categorical|binary|text>
//!   feature list | feature get <id>
//!   step add <id> <name> [param...] | step list | step get <id>
//!   stats
//! Store: --store PATH | $SIGMAOS_DATA_ML_STORE | $XDG_STATE_HOME/sigmaos/data-ml.json

use sigmaos_data_ml::{Feature, FeatureType, MlPipeline, PipelineStep};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

fn out(s: &str) {
    let _ = writeln!(std::io::stdout().lock(), "{s}");
}

fn store_path(args: &[String]) -> PathBuf {
    if let Some(i) = args.iter().position(|a| a == "--store") {
        if let Some(p) = args.get(i + 1) {
            return PathBuf::from(p);
        }
    }
    if let Ok(p) = std::env::var("SIGMAOS_DATA_ML_STORE") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/state")
        });
    base.join("sigmaos").join("data-ml.json")
}

fn load(args: &[String]) -> Result<MlPipeline, String> {
    let p = store_path(args);
    if p.exists() {
        MlPipeline::load_from(&p)
    } else {
        Ok(MlPipeline::new("default"))
    }
}

fn save(p: &MlPipeline, args: &[String]) -> Result<(), String> {
    let path = store_path(args);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    p.save_to(&path).map_err(|e| e.to_string())
}

fn positional(args: &[String]) -> Vec<String> {
    let mut pos = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--store" {
            it.next();
            continue;
        }
        if !a.starts_with('-') {
            pos.push(a.clone());
        }
    }
    pos
}

fn feature_type(s: &str) -> Option<FeatureType> {
    match s.to_ascii_lowercase().as_str() {
        "numerical" | "num" => Some(FeatureType::Numerical),
        "categorical" | "cat" => Some(FeatureType::Categorical),
        "binary" | "bool" => Some(FeatureType::Binary),
        "text" => Some(FeatureType::Text),
        _ => None,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pos = positional(&args);
    if pos.is_empty() {
        eprintln!("usage: sigmaos-data-ml feature|step add|list|get ... | stats [--store PATH]");
        return ExitCode::from(2);
    }
    let kind = pos[0].as_str();
    if kind == "stats" {
        return match load(&args) {
            Ok(p) => {
                out(&format!(
                    "name={} features={} steps={} store={}",
                    p.name,
                    p.feature_count(),
                    p.step_count(),
                    store_path(&args).display()
                ));
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        };
    }

    if kind != "feature" && kind != "step" {
        eprintln!("unknown kind: {kind}");
        return ExitCode::from(2);
    }
    if pos.len() < 2 {
        eprintln!("usage: sigmaos-data-ml {kind} add|list|get ...");
        return ExitCode::from(2);
    }
    let action = pos[1].as_str();
    let rest = &pos[2..];

    match action {
        "add" => {
            let mut p = match load(&args) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if kind == "feature" {
                if rest.len() < 3 {
                    eprintln!("usage: sigmaos-data-ml feature add <id> <name> <type>");
                    return ExitCode::from(2);
                }
                let Some(ft) = feature_type(&rest[2]) else {
                    eprintln!("bad type: {}", rest[2]);
                    return ExitCode::from(2);
                };
                let f = Feature {
                    id: rest[0].clone(),
                    name: rest[1].clone(),
                    feature_type: ft,
                };
                if let Err(e) = p.add_feature(f) {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            } else {
                if rest.len() < 2 {
                    eprintln!("usage: sigmaos-data-ml step add <id> <name> [param...]");
                    return ExitCode::from(2);
                }
                p.add_step(PipelineStep {
                    id: rest[0].clone(),
                    name: rest[1].clone(),
                    parameters: rest[2..].to_vec(),
                });
            }
            match save(&p, &args) {
                Ok(()) => {
                    out("added");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "list" => match load(&args) {
            Ok(p) => {
                if kind == "feature" {
                    for f in p.features() {
                        out(&format!("{}\t{}\t{:?}", f.id, f.name, f.feature_type));
                    }
                } else {
                    for s in p.steps() {
                        out(&format!("{}\t{}\t{}", s.id, s.name, s.parameters.join(",")));
                    }
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        },
        "get" => {
            if rest.is_empty() {
                eprintln!("usage: sigmaos-data-ml {kind} get <id>");
                return ExitCode::from(2);
            }
            match load(&args) {
                Ok(p) => {
                    let found = if kind == "feature" {
                        p.feature(&rest[0])
                            .map(|f| format!("{}\t{}\t{:?}", f.id, f.name, f.feature_type))
                    } else {
                        p.step(&rest[0])
                            .map(|s| format!("{}\t{}\t{}", s.id, s.name, s.parameters.join(",")))
                    };
                    match found {
                        Some(line) => {
                            out(&line);
                            ExitCode::SUCCESS
                        }
                        None => {
                            eprintln!("not found: {}", rest[0]);
                            ExitCode::FAILURE
                        }
                    }
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("unknown action: {action}");
            ExitCode::from(2)
        }
    }
}
