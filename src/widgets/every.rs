use std::process::Command;

use anyhow::Context;

pub fn render(command: &[String]) -> anyhow::Result<String> {
    let (program, args) = command.split_first().context("no command given")?;
    let output = Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("could not run {program}"))?;
    Ok(format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    ))
}
