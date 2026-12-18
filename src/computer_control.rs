
use anyhow::{Context, Result};
use std::process::Command;

pub struct ComputerControl;

impl ComputerControl {
    fn run(program: &str, args: &[&str]) -> Result<String> {
        let output = Command::new(program)
            .args(args)
            .output()
            .with_context(|| format!("Не удалось запустить {program}"))?;

        if !output.status.success() {
            anyhow::bail!(
                "{program} завершился с ошибкой: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    pub fn list_windows() -> Result<String> {
        Self::run("wmctrl", &["-l"])
    }

    pub fn active_window() -> Result<String> {
        Self::run("xdotool", &["getactivewindow"])
    }

    pub fn screenshot(path: &str) -> Result<()> {
        Self::run("maim", &[path])?;
        Ok(())
    }

    pub fn move_mouse(x: i32, y: i32) -> Result<()> {
        Self::run(
            "xdotool",
            &["mousemove", &x.to_string(), &y.to_string()],
        )?;
        Ok(())
    }

    pub fn click(button: u8) -> Result<()> {
        if !(1..=3).contains(&button) {
            anyhow::bail!("Допустимые кнопки мыши: 1, 2, 3");
        }

        Self::run("xdotool", &["click", &button.to_string()])?;
        Ok(())
    }

    pub fn type_text(text: &str) -> Result<()> {
        Self::run("xdotool", &["type", "--clearmodifiers", "--delay", "100", text])?;
        Ok(())
    }
}

