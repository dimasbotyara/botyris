use botyris::{decoder::decode_byr, encoder::{encode_png, read_header}, Error};
use clap::{Parser, Subcommand};
use owo_colors::OwoColorize;
use std::{process::ExitCode, path::PathBuf};

#[derive(Debug, Parser)]
#[command(name = "byr", version, about = "Кодировщик и декодировщик спектральных изображений botyris")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Конвертировать PNG в BYR.
    Encode {
        input: PathBuf,
        output: PathBuf,
        /// Пароль для AEAD-шифрования payload (учтите, что аргументы видны в списке процессов).
        #[arg(long)]
        password: Option<String>,
        /// Глубина каналов: 4 или 5 бит (по умолчанию 4).
        #[arg(long, value_parser = clap::value_parser!(u8).range(4..=5), default_value_t = 4)]
        depth: u8,
    },
    /// Конвертировать BYR в PNG.
    Decode {
        input: PathBuf,
        output: PathBuf,
        /// Пароль; при отсутствии будет проверена BYR_PASSWORD, затем пароль запрашивается интерактивно.
        #[arg(long)]
        password: Option<String>,
    },
    /// Показать метаданные BYR.
    Info { file: PathBuf },
}

fn run() -> botyris::Result<()> {
    match Cli::parse().command {
        Command::Encode { input, output, password, depth } => {
            let password = password.or_else(|| std::env::var("BYR_PASSWORD").ok());
            encode_png(input, output, depth, password.as_deref())?;
            println!("{}", "✓ Изображение успешно закодировано".green().bold());
        }
        Command::Decode { input, output, password } => {
            let header = read_header(&input)?;
            let password = password.or_else(|| std::env::var("BYR_PASSWORD").ok());
            let prompted_password;
            let password = if header.encrypted && password.is_none() {
                prompted_password = rpassword::prompt_password("Пароль: ")?;
                Some(prompted_password.as_str())
            } else {
                password.as_deref()
            };
            decode_byr(input, output, password)?;
            println!("{}", "✓ Изображение успешно декодировано".green().bold());
        }
        Command::Info { file } => {
            let header = read_header(file)?;
            println!("{}", "Информация о файле botyris".cyan().bold());
            println!("  Версия: {}", header.version);
            println!("  Размер: {} × {}", header.width, header.height);
            println!("  Глубина каналов: {} бит", header.depth);
            println!("  Payload: {}", if header.encrypted { "зашифрован".red().to_string() } else { "не зашифрован".green().to_string() });
            println!("  Ожидаемый размер payload: {} байт", header.payload_len()?);
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            if matches!(&error, Error::AuthenticationFailed) {
                eprintln!("{}", error.to_string().red().bold());
            } else {
                let message = match &error {
                    Error::PasswordRequired => "Для этого файла требуется пароль. Используйте --password, BYR_PASSWORD или интерактивный ввод.".to_owned(),
                    _ => error.to_string(),
                };
                eprintln!("{} {}", "Ошибка:".red().bold(), message);
            }
            ExitCode::FAILURE
        }
    }
}
