use anyhow::Result;
use std::io::{self, Write};

pub fn confirm_action(action: &str) -> Result<bool> {
    println!("\nЮки хочет выполнить действие:");
    println!("  {action}");
    print!("Разрешить? (y/n): ");

    io::stdout().flush()?;

    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;

    Ok(matches!(
        answer.trim().to_lowercase().as_str(),
        "y" | "yes"
    ))
}
