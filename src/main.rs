
mod agent;
mod computer_control;
mod permissions;
use agent::Yuki;
use std::io::{self, Write};

fn main() {
    let mut yuki = Yuki::new("Yuki", "0.1.0", "meow");
    
    if let Err(error) = yuki.load_memory() {
        eprintln!("Не удалось загрузить память: {error}");
    }

    println!("Юки запущена! ❤️");
    println!("Команды: hello, status, version, memory, who, remember, get, forget,");
    println!("         clear_memory, online, sleep, offline, busy, angry, hungry, can_work, exit");

    loop {
        print!("\nВведи команду: ");
        if let Err(error) = io::stdout().flush() {
            eprintln!("Ошибка вывода: {error}");
        }

        let mut command = String::new();

        match io::stdin().read_line(&mut command) {
            Ok(0) => {
                println!("\nДо встречи! ❤️");
                break;
            }
            Ok(_) => {}
            Err(error) => {
                eprintln!("Не удалось прочитать команду: {error}");
                continue;
            }
        }

        let command = command.trim();

        if command == "exit" {
            println!("До встречи! ❤️");
            break;
        }

        yuki.handle_command(command);
    }
}

// This import keeps Status visible as an example of how the status enum can be used
// from another module when the project grows.
#[allow(unused_imports)]
use agent::Status as _Status;
 

#[allow(dead_code)]
fn test_computer_control() {
    println!("=== Тест управления компьютером ===");

    match computer_control::ComputerControl::list_windows() {
        Ok(windows) => println!("Окна:\n{}", windows),
        Err(error) => println!("Ошибка окон: {}", error),
    }

    match computer_control::ComputerControl::active_window() {
        Ok(window) => println!("Активное окно: {}", window),
        Err(error) => println!("Ошибка активного окна: {}", error),
    }

    match computer_control::ComputerControl::screenshot(
        "/tmp/yuki-rust-test.png",
    ) {
        Ok(()) => println!("Скриншот создан!"),
        Err(error) => println!("Ошибка скриншота: {}", error),
    }

   
    match permissions::confirm_action(
        "Переместить курсор в точку (500, 300)"
    ) {
        Ok(true) => {
            match computer_control::ComputerControl::move_mouse(500, 300) {
                Ok(()) => println!("Курсор перемещён!"),
                Err(error) => println!("Ошибка перемещения: {error}"),
            }
        }
        Ok(false) => println!("Юки не стала перемещать курсор."),
        Err(error) => eprintln!("Не удалось запросить разрешение: {error}"),
    }

    match permissions::confirm_action(
        "Нажать левую кнопку мыши"
    ) {
        Ok(true) => {
            match computer_control::ComputerControl::click(1) {
                Ok(()) => println!("Юки нажала левую кнопку!"),
                Err(error) => println!("Ошибка клика: {error}"),
            }
        }
        Ok(false) => println!("Юки отменила клик."),
        Err(error) => eprintln!("Не удалось запросить разрешение: {error}"),
    }
   match permissions::confirm_action(
        "Напечатать сообщение в активном окне"
    ) {
        Ok(true) => {
            println!("Переключись в текстовый редактор! У тебя 5 секунд.");
            std::thread::sleep(std::time::Duration::from_secs(5));

            match computer_control::ComputerControl::type_text(
                "Привет! Это Юки! ❤️"
            ) {
                Ok(()) => println!("Юки напечатала сообщение!"),
                Err(error) => println!("Ошибка ввода: {error}"),
            }
        }
        Ok(false) => println!("Юки отменила действие."),
        Err(error) => eprintln!("Не удалось запросить разрешение: {error}"),
    }
}

