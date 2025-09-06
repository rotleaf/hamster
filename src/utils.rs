use chrono::{DateTime, Duration, Local, Utc};
use cliclack::{Select as ClicSelect, input as cinput, log, outro};
use colored::Colorize;
use crossterm::{
    cursor, execute,
    style::Print,
    terminal::{Clear, ClearType},
};
use reqwest::{
    Client,
    header::{CONTENT_TYPE, HeaderMap, HeaderValue, USER_AGENT},
};
use std::{
    fmt::Display,
    fs,
    io::{ErrorKind, Write, stdout},
    process::exit,
    thread::sleep,
    time::{Duration as StdDuration, Instant},
};

pub type Ret<X> = Result<X, Box<dyn std::error::Error>>;
pub const FUNCTIONS_BASE: &str =
    "https://us-central1-amar-apps-central.cloudfunctions.net/expressApi/amar";

const XVTY: [u8; 39] = [
    0xea, 0xe2, 0xd1, 0xca, 0xf8, 0xd2, 0xef, 0xe7, 0xdc, 0xcf, 0xc4, 0xe2, 0xef, 0x9b, 0xc6, 0x9c,
    0x9b, 0xea, 0xf2, 0x9b, 0xf2, 0x99, 0xce, 0xc7, 0xf2, 0xe7, 0xc4, 0xed, 0xf4, 0xc3, 0x9f, 0x92,
    0xe7, 0xea, 0xe1, 0xdc, 0xf2, 0xce, 0x9f,
];

pub fn vty() -> String {
    let key: Vec<u8> = XVTY.iter().map(|&b| b ^ 0xAB).collect();
    String::from_utf8(key).unwrap()
}

pub fn clic_item<T: Display>(
    text: T,
    symbol: ClicItemSymbol,
    color: ClicItemSymbolColor,
) -> Ret<()> {
    use ClicItemSymbol as CIS;
    use ClicItemSymbolColor as CISC;

    let sym = match symbol {
        CIS::Command => "⌘",
        CIS::Reference => "※",
        CIS::Asterism => "⁂",
        CIS::PlayButton => "▶",
        CIS::FilledCircle => "●",
        CIS::Triangle => "▲",
        CIS::OutlineCircle => "○",
        CIS::Infinity => "∞",
        CIS::Star => "★",
        CIS::Flag => "⚑",
        CIS::Plus => "+",
        CIS::Warning => "⚠",
    };

    let citem = match color {
        CISC::Red => sym.red(),
        CISC::BrightRed => sym.bright_red(),
        CISC::BrightBlack => sym.bright_black(),
        CISC::Blue => sym.blue(),
        CISC::Yellow => sym.yellow(),
        CISC::Green => sym.green(),
    };

    let item = text.to_string();

    execute!(
        stdout(),
        cursor::MoveToColumn(0),
        Print(if item.contains("\n") {
            let ntext = item.replace("\n", &format!("\n{}  ", "│".bright_black()));
            format!("{citem}  {ntext}\n")
        } else {
            format!("{citem}  {text}\n")
        })
    )?;
    Ok(())
}

pub fn clic_menu(items: &[(&str, &str, &str)], title: &str) -> Ret<String> {
    let mut select = ClicSelect::new(title);

    for (label, hint, value) in items {
        select = select.item(value, label, hint);
    }

    let selected = select.interact()?;
    Ok(selected.to_string())
}

pub fn clic_inp(text: &str, pholder: &str) -> Ret<String> {
    Ok(cinput(text)
        .placeholder(pholder)
        .validate(|input: &String| {
            if input.is_empty() {
                Err("required field!")
            } else {
                Ok(())
            }
        })
        .interact()
        .unwrap_or_else(|_| {
            exit(1);
        }))
}

pub enum ClicItemSymbol {
    Command,
    Infinity,
    Asterism,
    Reference,
    FilledCircle,
    OutlineCircle,
    PlayButton,
    Triangle,
    Star,
    Flag,
    Plus,
    Warning,
}

pub enum ClicItemSymbolColor {
    Red,
    BrightRed,
    BrightBlack,
    Blue,
    Yellow,
    Green,
}

#[allow(unused)]
pub fn read_conf(name: &Option<String>) -> Ret<String> {
    let mut rtoken = String::new();
    if let Some(conf) = name {
        rtoken = match fs::read_to_string(conf) {
            Ok(content) => content.replace("\n", ""),
            Err(e) if e.kind() == ErrorKind::NotFound => {
                fail_out(format!("The file {} doesn't exist.", conf.white()));
            }
            Err(e) => {
                fail_out(format!("Error: {e}"));
            }
        };
        Ok(rtoken)
    } else {
        Ok("".into())
    }
}

pub fn fail_out<D: Display>(message: D) -> ! {
    //outro(format!("{}", message.red().bold()))?;
    let m = message.to_string();
    execute!(
        stdout(),
        cursor::MoveToColumn(0),
        Clear(ClearType::CurrentLine),
        Print(format!(
            "{}  {}\n{}\n",
            "▲".bright_red(),
            m.red().bold(),
            "│".bright_black(),
        ))
    )
    .unwrap();
    bye(1);
}

pub fn bye(status: i32) -> ! {
    log::step(
        format!("Program Ended at {}", Local::now().format("%H:%M:%S"))
            .bold()
            .yellow(),
    )
    .unwrap_or_else(|_| {
        exit(1);
    });
    outro("Bye").unwrap_or_else(|_| {
        exit(1);
    });
    exit(status);
}

pub fn cross_line() -> Ret<()> {
    execute!(
        stdout(),
        cursor::MoveToColumn(0),
        Print(&format!(
            "{}{}\n",
            "├".bright_black(),
            "─".repeat(45).bright_black()
        ))
    )?;
    Ok(())
}

pub fn rem_seconds(stamp: &str) -> i64 {
    let tdate: DateTime<Utc> = DateTime::parse_from_rfc3339(stamp)
        .expect("Failed to parse timestamp")
        .with_timezone(&Utc);

    let now: DateTime<Utc> = Utc::now();

    if now >= tdate {
        0
    } else {
        let dur: chrono::TimeDelta = tdate.signed_duration_since(now);
        dur.num_seconds()
    }
}

pub fn fmt_secs(seconds: i64) -> String {
    let hours: i64 = seconds / 3600;
    let remaining: i64 = seconds % 3600;
    let minutes: i64 = remaining / 60;
    let secs: i64 = remaining % 60;

    if hours > 0 {
        format!("{hours}h,{minutes}m,{secs}s")
    } else if minutes > 0 {
        format!("{minutes}m,{secs}s")
    } else {
        format!("{secs}s")
    }
}

pub fn cross_timer(secs: u64, message: &str) -> Ret<()> {
    let start = Instant::now();
    let mut stdout = stdout();
    let target_duration = StdDuration::from_secs(secs);

    loop {
        let elapsed = start.elapsed();
        if elapsed >= target_duration {
            break;
        }

        let remaining = target_duration - elapsed;
        let remaining_secs = remaining.as_secs();
        let remaining_millis = remaining.subsec_millis();

        let time_str = format!(
            "{}  {message} {}",
            "└".bright_black(),
            format!(
                "{:02}:{:02}:{:02}.{:02}",
                remaining_secs / 3600,
                (remaining_secs % 3600) / 60,
                remaining_secs % 60,
                remaining_millis / 10
            )
            .green()
        );

        execute!(
            stdout,
            cursor::MoveToColumn(0),
            Clear(ClearType::CurrentLine),
            Print(&time_str)
        )?;

        stdout.flush()?;
        sleep(StdDuration::from_millis(16)); // ~60fps
    }

    execute!(
        stdout,
        cursor::MoveToColumn(0),
        Clear(ClearType::CurrentLine)
    )?;
    Ok(())
}

pub async fn functions_post(url: &str, data: serde_json::Value) -> Ret<String> {
    let client = Client::new();
    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_str("Dart/3.6 (dart:io)")?);
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_str("application/json; charset=utf-8")?,
    );

    let request = client.post(url).json(&data).send().await?.text().await?;
    Ok(request)
}

pub fn stamp() -> String {
    let ctime: DateTime<Utc> = Utc::now();
    let fst: String = ctime.format("%Y-%m-%dT%H:%M:%S.%fZ").to_string();

    fst
}

pub fn st_future(time: i64) -> String {
    let ctime: DateTime<Utc> = Utc::now();
    let future: DateTime<Utc> = ctime + Duration::minutes(time);
    let fst: String = future.format("%Y-%m-%dT%H:%M:%S.%fZ").to_string();

    fst
}
