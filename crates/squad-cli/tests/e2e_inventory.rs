use clap::CommandFactory;
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path};

fn walk(command: &clap::Command, path: &str, inherited: &BTreeSet<String>, rows: &mut Vec<Value>) {
    rows.push(json!({"id":format!("cli.command.{}", path.replace(' ', ".")), "feature":path, "area":if path.contains(" mcp") {"mcp-data"} else {"cli"}}));
    for alias in command.get_all_aliases() {
        rows.push(json!({"id":format!("cli.command-alias.{}.{alias}", path.replace(' ', ".")), "feature":format!("{path} alias {alias}"), "area":if path.contains(" mcp") {"mcp-data"} else {"cli"}}));
    }
    let mut globals = inherited.clone();
    for arg in command.get_arguments() {
        // Global arguments are recorded once, at their defining command.
        if arg.is_global_set() {
            if inherited.contains(arg.get_id().as_str()) {
                continue;
            }
            globals.insert(arg.get_id().to_string());
        }
        let mut name = arg
            .get_long()
            .map(|v| format!("--{v}"))
            .or_else(|| arg.get_short().map(|v| format!("-{v}")))
            .unwrap_or_else(|| format!("<{}>", arg.get_id()));
        if arg.get_long().is_some()
            && let Some(short) = arg.get_short()
        {
            name.push_str(&format!(" / -{short}"));
        }
        rows.push(json!({"id":format!("cli.arg.{}.{}", path.replace(' ', "."), arg.get_id()), "feature":format!("{path} {name}"), "area":if path.contains(" mcp") {"mcp-data"} else {"cli"}}));
        if arg.get_action().takes_values() {
            for value in arg.get_possible_values() {
                rows.push(json!({"id":format!("cli.value.{}.{}.{}", path.replace(' ', "."), arg.get_id(), value.get_name()), "feature":format!("{path} {name} {}", value.get_name()), "area":if path.contains(" mcp") {"mcp-data"} else {"cli"}}));
            }
        }
        for alias in arg.get_all_aliases().unwrap_or_default() {
            rows.push(json!({"id":format!("cli.alias.{}.{alias}",path.replace(' ', ".")),"feature":format!("{path} --{alias}"),"area":if path.contains(" mcp") {"mcp-data"} else {"cli"}}));
        }
        for alias in arg.get_all_short_aliases().unwrap_or_default() {
            rows.push(json!({"id":format!("cli.alias.{}.short-{alias}",path.replace(' ', ".")),"feature":format!("{path} -{alias}"),"area":if path.contains(" mcp") {"mcp-data"} else {"cli"}}));
        }
    }
    for child in command.get_subcommands() {
        walk(
            child,
            &format!("{path} {}", child.get_name()),
            &globals,
            rows,
        );
    }
}

#[test]
fn every_parser_command_and_argument_has_an_inventory_row() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut command = squad_cli::args::Cli::command();
    command.build();
    let mut rows = Vec::new();
    walk(&command, "squad", &BTreeSet::new(), &mut rows);
    for mode in squad_protocol::parser::Verb::NAMES {
        let verb = squad_protocol::parser::Verb::from_name(mode).unwrap();
        let prefix = if verb.reserved() {
            "verb.reserved"
        } else if *mode == "why_it_fails" {
            "verb.alias"
        } else {
            "mode"
        };
        rows.push(
            json!({"id":format!("{prefix}.{mode}"),"feature":format!("${mode}"),"area":"cli"}),
        );
    }
    for (name, usage) in squad_protocol::parser::SLASH_COMMANDS {
        rows.push(json!({"id":format!("tui.slash.{}", &name[1..]),"feature":format!("{name} {usage}"),"area":"tui"}));
    }
    for variable in squad_protocol::parser::VARIABLE_INVENTORY {
        rows.push(json!({"id":format!("setting.{}", variable.name.as_str()),"feature":variable.name.as_str(),"area":"cli"}));
    }
    for binding in squad_tui::help::bindings::BINDINGS {
        let context = format!("{:?}", binding.context);
        let identity = format!("{:?}.{:?}.{}", binding.context, binding.action, binding.key);
        rows.push(json!({"id":format!("tui.key.{identity}"),"feature":format!("{context}: {} — {}",binding.key,binding.description),"area":"tui"}));
    }
    let surface = root.join("scripts/e2e/cli-surface.json");
    if std::env::var_os("E2E_UPDATE_INVENTORY").is_some() {
        std::fs::write(
            &surface,
            format!("{}\n", serde_json::to_string_pretty(&rows).unwrap()),
        )
        .unwrap();
        return;
    }
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(surface).unwrap()).unwrap();
    assert_eq!(
        json!(rows),
        expected,
        "CLI surface changed; regenerate the inventory and add process coverage"
    );
    let inventory = std::fs::read_to_string(root.join("docs/e2e/FEATURES.md")).unwrap();
    for row in rows {
        assert!(
            inventory.contains(&format!("| `{}` |", row["id"].as_str().unwrap())),
            "missing row: {row}"
        );
    }
}

#[test]
fn source_inventory_is_current() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let status = std::process::Command::new("python3")
        .arg(root.join("scripts/e2e/inventory.py"))
        .arg("--check")
        .status()
        .unwrap();
    assert!(
        status.success(),
        "source inventory changed; run scripts/e2e/inventory.py after assigning coverage"
    );
}

#[test]
fn installed_runner_selects_the_supplied_artifact_and_reports_missing_support() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let status = std::process::Command::new("python3")
        .arg(root.join("scripts/e2e/test_runner.py"))
        .status()
        .unwrap();
    assert!(status.success(), "installed-binary runner contracts failed");
}

#[test]
fn request_observer_forwards_bodies_without_capturing_headers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let status = std::process::Command::new("python3")
        .args([
            "-m",
            "unittest",
            "discover",
            "-s",
            "scripts/e2e",
            "-p",
            "test_recording_proxy.py",
        ])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success(), "request-observer contract failed");
}
