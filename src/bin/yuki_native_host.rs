
use serde_json::{json, Value};
use std::io::{self, Read, Write};

fn main() {
    loop {
        let mut header = [0u8; 4];

        match io::stdin().read_exact(&mut header) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => break,
            Err(error) => {
                eprintln!("Ошибка чтения заголовка: {error}");
                break;
            }
        }

        let length = u32::from_ne_bytes(header) as usize;

        if length == 0 || length > 1024 * 1024 {
            eprintln!("Недопустимый размер сообщения: {length}");
            break;
        }

        let mut buffer = vec![0u8; length];

        if let Err(error) = io::stdin().read_exact(&mut buffer) {
            eprintln!("Ошибка чтения сообщения: {error}");
            break;
        }

        let response = match serde_json::from_slice::<Value>(&buffer) {
    Ok(message) if message["type"] == "ping" => {
        json!({
            "type": "pong",
            "message": "Юки на связи! ❤️"
        })
    }

    Ok(message) if message["type"] == "message" => {
        let text = message["text"]
            .as_str()
            .unwrap_or("");

        json!({
            "type": "reply",
            "message": format!("Юки получила: {}", text)
        })
    }

    Ok(_) => json!({
        "type": "error",
        "message": "Неизвестная команда"
    }),

    Err(error) => {
        eprintln!("Ошибка JSON: {error}");
        break;
    }
};
        let output = match serde_json::to_vec(&response) {
            Ok(output) => output,
            Err(error) => {
                eprintln!("Ошибка создания ответа: {error}");
                break;
            }
        };

        let length = (output.len() as u32).to_ne_bytes();

        let stdout = io::stdout();
        let mut stdout = stdout.lock();

        if stdout.write_all(&length).is_err()
            || stdout.write_all(&output).is_err()
            || stdout.flush().is_err()
        {
            break;
        }
    }
}

