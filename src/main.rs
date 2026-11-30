// SPDX-License-Identifier: GPL-3.0-or-later
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-rollback <command>");
        eprintln!("commands: record rollback-last rollback-to list history clear");
        return Ok(());
    }

    let mut manager = sigmaos_rollback::RollbackManager::new(100);

    match args[0].as_str() {
        "record" => {
            if args.len() < 3 {
                return Err("usage: sigmaos-rollback record <id> <target1> [target2...]".into());
            }
            let id = &args[1];
            let steps: Vec<sigmaos_rollback::Step> = args[2..]
                .iter()
                .map(|t| sigmaos_rollback::Step {
                    action: sigmaos_rollback::Action::Install,
                    target: t.clone(),
                })
                .collect();
            let step_count = steps.len();
            manager.record(id, steps)?;
            println!("transaction '{}' recorded with {} steps", id, step_count);
        }
        "rollback-last" => {
            let plan = manager.rollback_last()?;
            println!("rollback plan:");
            for step in &plan {
                println!("  {:?} {}", step.action, step.target);
            }
            println!("perform these steps, then transaction is marked rolled back");
        }
        "rollback-to" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-rollback rollback-to <target_id>".into());
            }
            let plan = manager.rollback_to_generation(&args[1])?;
            println!("rollback plan to generation {}:", args[1]);
            for step in &plan {
                println!("  {:?} {}", step.action, step.target);
            }
            println!("perform these steps, then transactions are marked rolled back");
        }
        "list" => {
            for txn in manager.history() {
                println!(
                    "{}: {} steps, rolled_back: {}",
                    txn.id,
                    txn.steps.len(),
                    txn.rolled_back
                );
            }
        }
        "history" => {
            println!("journal size: {}", manager.len());
            println!("next id: {}", manager.next_id());
        }
        "clear" => {
            let _ = sigmaos_rollback::RollbackManager::new(100);
            println!("journal cleared");
        }
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }

    Ok(())
}
