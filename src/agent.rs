use crate::computer_control::ComputerControl;
use crate::permissions;

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Online,
    Offline,
    Busy,
    Sleeping,
    Angry,
    Hungry,
}

pub struct Yuki {
    pub name: &'static str,
    pub version: &'static str,
    pub developer: &'static str,
    pub status: Status,
    pub memory: HashMap<String, String>,
    confirming_clear: bool,
    memory_path: String,
}

impl Yuki {
    pub fn new(name: &'static str, version: &'static str, developer: &'static str) -> Self {
        Self {
            name,
            version,
            developer,
            status: Status::Online,
            memory: HashMap::new(),
            confirming_clear: false,
            memory_path: "memory.txt".to_string(),
        }
    }

    pub fn greet(&self) {
        println!("Привет, {}", self.developer);
        println!("Я {}, версия {}.", self.name, self.version);
    }

    pub fn load_memory(&mut self) -> io::Result<()> {
        if !Path::new(&self.memory_path).exists() {
            println!("Память Юки пока пуста.");
            return Ok(());
        }

        let contents = fs::read_to_string(&self.memory_path)?;
        self.memory.clear();

        for line in contents.lines() {
            if let Some((key, value)) = line.split_once('=') {
                self.memory.insert(
                    decode(key),
                    decode(value),
                );
            }
        }

        println!("Юки загрузила память!");
        Ok(())
    }

    pub fn save_memory(&self) -> io::Result<()> {
        let mut contents = String::new();

        for (key, value) in &self.memory {
            contents.push_str(&encode(key));
            contents.push('=');
            contents.push_str(&encode(value));
            contents.push('\n');
        }

        fs::write(&self.memory_path, contents)
    }

    pub fn remember(&mut self, key: &str, value: &str) {
        self.memory.insert(key.to_string(), value.to_string());

        match self.save_memory() {
            Ok(()) => println!("Юки запомнила и сохранила: {} = {}", key, value),
            Err(error) => println!(
                "Юки запомнила это только до завершения программы. Ошибка сохранения: {error}"
            ),
        }
    }

    pub fn get_memory(&self, key: &str) {
        match self.memory.get(key) {
            Some(value) => println!("{}: {}", key, value),
            None => println!("Юки ничего не знает о: {}", key),
        }
    }

    pub fn show_memory(&self) {
        if self.memory.is_empty() {
            println!("Память Юки пуста.");
            return;
        }

        println!("Воспоминания Юки:");
        for (key, value) in &self.memory {
            println!("{} = {}", key, value);
        }
    }

    pub fn who(&self) {
        self.get_memory("name");
    }

    pub fn check_status(&self) {
        match self.status {
            Status::Online => println!("Юки работает!"),
            Status::Offline => println!("Юки не в сети!"),
            Status::Busy => println!("Юки занята!"),
            Status::Sleeping => println!("Юки сладко спит."),
            Status::Angry => println!("Юки сердится!"),
            Status::Hungry => println!("Юки хочет кушать!"),
        }
    }

    pub fn show_version(&self) {
        println!("Версия ядра: {}", self.version);
    }

    pub fn set_status(&mut self, new_status: Status) {
        self.status = new_status;
    }

    pub fn can_work(&self) -> bool {
        matches!(self.status, Status::Online)
    }

    pub fn forget(&mut self, key: &str) {
        match self.memory.remove(key) {
            Some(_) => match self.save_memory() {
                Ok(()) => println!("Юки забыла: {}", key),
                Err(error) => println!(
                    "Запись удалена из текущей сессии, но файл памяти не обновлён: {error}"
                ),
            },
            None => println!("Юки ничего не помнит о: {}", key),
        }
    }

    pub fn clear_memory(&mut self) {
        let previous = self.memory.clone();
        self.memory.clear();

        match self.save_memory() {
            Ok(()) => println!("Вся память Юки очищена! ❤️"),
            Err(error) => {
                self.memory = previous;
                println!("Не удалось очистить файл памяти: {error}");
                println!("Я восстановила записи в текущей сессии.");
            }
        }
    }

    pub fn handle_command(&mut self, command: &str) {
        let command = command.trim();

        if self.confirming_clear {
            match command {
                
       
                "confirm_clear" => {
                    self.confirming_clear = false;
                    self.clear_memory();
                }
                "cancel_clear" => {
                    self.confirming_clear = false;
                    println!("Очистка памяти отменена.");
                }
                _ => println!("Введи confirm_clear или cancel_clear."),
            }
            return;
        }

        if command == "clear_memory" {
            self.confirming_clear = true;
            println!("Ты действительно хочешь очистить всю память?");
            println!("Введи confirm_clear для подтверждения.");
            println!("Или cancel_clear для отмены.");
            return;
        }

        if command == "windows" {
            match ComputerControl::list_windows() {
                Ok(windows) => println!("Открытые окна:\n{windows}"),
                Err(error) => println!("Ошибка: {error}"),
            }
            return;
        }

        if command == "active_window" {
            match ComputerControl::active_window() {
                Ok(window) => println!("Активное окно: {window}"),
                Err(error) => println!("Ошибка: {error}"),
            }
            return;
        }

        if command == "screenshot" {
            match permissions::confirm_action("Сделать скриншот экрана") {
                Ok(true) => {
                    match ComputerControl::screenshot("/tmp/yuki-screenshot.png") {
                        Ok(()) => println!("Скриншот сохранён: /tmp/yuki-screenshot.png"),
                        Err(error) => println!("Ошибка скриншота: {error}"),
                    }
                }
                Ok(false) => println!("Создание скриншота отменено."),
                Err(error) => eprintln!("Ошибка разрешения: {error}"),
            }
            return;
        }

        if let Some(coords) = command.strip_prefix("move ") {
            let mut parts = coords.split_whitespace();

            let x = parts.next().and_then(|v| v.parse::<i32>().ok());
            let y = parts.next().and_then(|v| v.parse::<i32>().ok());

            match (x, y, parts.next()) {
                (Some(x), Some(y), None) => {
                    match permissions::confirm_action(
                        &format!("Переместить курсор в точку ({x}, {y})")
                    ) {
                        Ok(true) => {
                            match ComputerControl::move_mouse(x, y) {
                                Ok(()) => println!("Курсор перемещён!"),
                                Err(error) => println!("Ошибка: {error}"),
                            }
                        }
                        Ok(false) => println!("Перемещение отменено."),
                        Err(error) => eprintln!("Ошибка разрешения: {error}"),
                    }
                }
                _ => println!("Использование: move X Y"),
            }
            return;
        }

        if let Some(text) = command.strip_prefix("type ") {
            if text.trim().is_empty() {
                println!("Нельзя отправить пустой текст.");
                return;
            }

            match permissions::confirm_action(
                &format!("Напечатать текст: {text}")
            ) {
                Ok(true) => {
                    match ComputerControl::type_text(text) {
                        Ok(()) => println!("Текст напечатан!"),
                        Err(error) => println!("Ошибка ввода: {error}"),
                    }
                }
                Ok(false) => println!("Ввод текста отменён."),
                Err(error) => eprintln!("Ошибка разрешения: {error}"),
            }
            return;
        }

        if let Some(button) = command.strip_prefix("click ") {
            match button.parse::<u8>() {
                Ok(button @ 1..=3) => {
                    match permissions::confirm_action(
                        &format!("Нажать кнопку мыши №{button}")
                    ) {
                        Ok(true) => {
                            match ComputerControl::click(button) {
                                Ok(()) => println!("Клик выполнен!"),
                                Err(error) => println!("Ошибка клика: {error}"),
                            }
                        }
                        Ok(false) => println!("Клик отменён."),
                        Err(error) => eprintln!("Ошибка разрешения: {error}"),
                    }
                }
                _ => println!("Использование: click 1, click 2 или click 3"),
            }
            return;
        }

        if let Some(data) = command.strip_prefix("remember ") {
            if let Some((key, value)) = data.split_once(' ') {
                let key = key.trim();
                let value = value.trim();
                if key.is_empty() || value.is_empty() {
                    println!("Использование: remember ключ значение");
                } else {
                    self.remember(key, value);
                }
            } else {
                println!("Использование: remember ключ значение");
            }
            return;
        }

        if let Some(key) = command.strip_prefix("get ") {
            self.get_memory(key.trim());
            return;
        }

        if let Some(key) = command.strip_prefix("forget ") {
            self.forget(key.trim());
            return;
        }

        match command {
            "who" => self.who(),
            "memory" => self.show_memory(),
            "hello" => self.greet(),
            "status" => self.check_status(),
            "version" => self.show_version(),
            "online" => {
                self.set_status(Status::Online);
                println!("Юки теперь онлайн!");
            }
            "sleep" => {
                self.set_status(Status::Sleeping);
                println!("Юки отправилась отдыхать.");
            }
            "offline" => {
                self.set_status(Status::Offline);
                println!("Юки отключилась.");
            }
            "busy" => {
                self.set_status(Status::Busy);
                println!("Юки занята.");
            }
            "angry" => {
                self.set_status(Status::Angry);
                println!("Юки сердится!");
            }
            "hungry" => {
                self.set_status(Status::Hungry);
                println!("Юки хочет кушать!");
            }
            "can_work" => {
                if self.can_work() {
                    println!("Юки готова работать!");
                } else {
                    println!("Юки пока не может работать.");
                }
            }
            "" => {}
            _ => println!("Я пока не знаю такую команду."),
        }
    }
}

// Escape separators and line breaks so memory values can safely contain them.
fn encode(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('=', "\\e")
}

fn decode(input: &str) -> String {
    let mut output = String::new();
    let mut chars = input.chars();

    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => output.push('\n'),
                Some('r') => output.push('\r'),
                Some('e') => output.push('='),
                Some('\\') => output.push('\\'),
                Some(other) => {
                    output.push('\\');
                    output.push(other);
                }
                None => output.push('\\'),
            }
        } else {
            output.push(ch);
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use super::{decode, encode};

    #[test]
    fn memory_text_round_trips() {
        let original = "кот=мур\\мур\nвторая строка";
        assert_eq!(decode(&encode(original)), original);
    }
}
