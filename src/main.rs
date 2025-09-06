pub mod args;
pub mod auth;
pub mod data;
pub mod firebase;
pub mod firebase_agent;
pub mod game_play;
pub mod utils;
pub mod withdraw;

use crate::{
    args::ArgCommands,
    auth::*,
    data::*,
    firebase::Firebase,
    firebase_agent::FireAgent,
    game_play::{normal_game, play_2_earn, play_spinner},
    utils::*,
    withdraw::{add_wallet, request_preview},
};
use clap::Parser;
use cliclack::{confirm, intro, log};
use colored::Colorize;
use rand::Rng;
use std::sync::OnceLock;
use std::{
    fs,
    io::{self, Write},
    process::Command,
};
use which::which;

static SLEEP: OnceLock<u32> = OnceLock::new();

#[derive(Debug, serde::Deserialize)]
struct SignupResponse {
    #[serde(rename = "refreshToken")]
    token: String,
    #[serde(rename = "localId")]
    user_id: String,
    #[serde(rename = "idToken")]
    id_token: String,
}

async fn run_firebase(email: &str, password: &str, token_file: &str, what: &str) -> Ret<()> {
    if !email.contains("@gmail.com") {
        log::warning("Email is invalid, must contain `@gmail.com`")?;
        bye(1);
    }

    if which("firebase").is_ok() {
        let output = Command::new("firebase")
            .args([
                "--api-key",
                &vty(),
                "auth",
                "email",
                what,
                "--email",
                email,
                "--password",
                password,
            ])
            .output()?;
        if output.status.success() {
            let stdout = String::from_utf8(output.stdout)?;
            let stdetr = String::from_utf8(output.stderr)?;

            if !stdetr.is_empty() {
                log::warning(stdetr)?;
            } else {
                let parse = serde_json::from_str::<SignupResponse>(&stdout).unwrap_or_else(|_| {
                    log::warning("Failed to parse login response").unwrap();
                    bye(1);
                });
                if fs::write(token_file, parse.token).is_ok() {
                    log::info(format!("Refresh Token saved to \n{}\n", token_file.green()))?;
                } else {
                    log::warning("Failed to save refresh token")?;
                }
            }
        } else {
            let stderr = String::from_utf8(output.stderr)?;
            eprintln!("{}", stderr);
        }

        if confirm("Create a firestore Document too?").interact()? {
            let auth = auth(&read_conf(&Some(token_file.into()))?).await?;
            let agent = FireAgent::new(&auth.access_token);
            let frb = Firebase::new(&auth.user_id, agent);

            let data = DocData {
                uid: auth.user_id,
                name: email.replace("@gmail.com", ""),
                email: email.into(),
            };

            frb.full_doc(data).await?;
        }
    } else {
        log::warning(format!(
            "`{}` Binary not in path\ninstall from `https://github.com/rotleaf/bbtools`",
            "firebase".red()
        ))?;
        bye(1);
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Ret<()> {
    use ClicItemSymbol as CIS;
    use ClicItemSymbolColor as CISC;

    let args = args::Args::parse();

    SLEEP
        .set(if args.sleep.is_some() {
            args.sleep.unwrap()
        } else {
            35
        })
        .unwrap();
    intro("Hamster Faucet Bot")?;

    if let Some(ArgCommands::Login {
        ref email,
        ref password,
        ref token_file,
    }) = args.commands
    {
        run_firebase(email, password, token_file, "--signin").await?;

        bye(0);
    }

    if let Some(ArgCommands::Signup {
        ref email,
        ref password,
        ref token_file,
    }) = args.commands
    {
        run_firebase(email, password, token_file, "--signup").await?;
        // create a firebase doc
        bye(0);
    }

    let config = match args.config {
        Some(a) => a,
        None => {
            log::warning("Config is needed")?;
            bye(1);
        }
    };

    let rt = read_conf(&Some(config))?;
    let aut = auth(&rt).await?;

    let agent = FireAgent::new(&aut.access_token);
    let firebase = Firebase::new(&aut.user_id, agent);

    // user info
    let data = firebase.user_data().await?;
    clic_item(
        format!("Username\n{}\n", data.name.val.bright_black()),
        CIS::Plus,
        CISC::Blue,
    )?;
    clic_item(
        format!("Email\n{}\n", data.email.val.bright_black()),
        CIS::Plus,
        CISC::Blue,
    )?;
    clic_item(
        format!("Points\n{}\n", data.points.val.bright_black()),
        CIS::PlayButton,
        CISC::Yellow,
    )?;

    let (is_banned, ban_message) = firebase.banned().await?;

    if let Some(ArgCommands::Withdraw) = args.commands {
        log::warning("Only BSC addresses, and ADA work here")?;

        if data.bsc.is_some() {
            // this user has a wallet set
            request_preview(&aut.user_id, &aut.access_token, "ADA").await?;
        } else {
            // lets set a wallet address,
            // bruteforce a list to check which address is not banned
            match clic_menu(
                &[
                    ("Single Wallet", "one you are sure isn't banned", "o"),
                    ("Multiple Addresses", "try one that works", "m"),
                ],
                "Wallet Input",
            )?
            .as_str()
            {
                "o" => {
                    add_wallet(
                        &aut.user_id,
                        &aut.access_token,
                        &clic_inp("Enter wallet address", "only BSC is supported (no checks)")?,
                    )
                    .await?;
                }
                "m" => {
                    let wallets = clic_inp("Enter multiple addresses", "separated by a comma")?;
                    let lis: Vec<&str> = wallets.split(",").collect();

                    for item in lis {
                        if add_wallet(&aut.user_id, &aut.access_token, item.trim()).await? == 1 {
                            log::info("Wallet added")?;
                        } else {
                            log::warning("Failed to add wallet address")?;
                            // unban
                            firebase.unban().await?;
                        };
                        cross_timer(10, "Please wait...")?;
                    }
                }
                _ => {}
            };
        }

        bye(0);
    }

    // handle cmds
    if let Some(ArgCommands::Edit) = args.commands {
        match clic_menu(
            &[
                ("Origin Country", "type in", "c"),
                ("Device ID", "randomly generated", "d"),
                ("More Misc Fields", "Choose in a list of many", "m"),
            ],
            "Account Edit Mode",
        )?
        .as_str()
        {
            "d" => {
                firebase.fix_device(None).await?;
            }
            "c" => {
                let desire_country = clic_inp("Enter New Country", "please put a valid country")?;
                firebase.update_country(&desire_country).await?;
            }
            "m" => {
                let result = clic_menu(
                    &[
                        ("Username", "type in", "name|string"),
                        ("Email Address", "type in", "email|string"),
                        ("Wallet Address", "type in", "BSC|string"),
                    ],
                    "Misc Fields Edit Mode",
                )?;

                let (field, _type) = result.as_str().split_once("|").unwrap_or(("", ""));
                let new_data = clic_inp(
                    &format!("Enter new {}", field.to_uppercase()),
                    &format!("Should be a {_type}"),
                )?;
                firebase.edit_field(field, new_data, _type).await?;
            }
            _ => {}
        }
        bye(0);
    }

    // handle ban
    if is_banned {
        log::error("Oops, you are banned!".bright_red())?;
        clic_item(
            format!("Ban Message\n{}\n", ban_message.bright_black()),
            CIS::Plus,
            CISC::Blue,
        )?;
        if confirm("Do you wish to unban?").interact()? {
            // start unban
            firebase.unban().await?;
        }
        bye(1);
    }

    // game start
    loop {
        log::info("Starting Games")?;
        cross_line()?;

        // start with, play to earn, 5 games
        for i in 1..=5 {
            let cnt = if i == 5 { i + 1 } else { i };
            let timer_name = &format!("timer{cnt}");
            let name = format!("Game {cnt}");
            // check timer before playing
            let timer = match i {
                1 => &data.timer1,
                2 => &data.timer2,
                3 => &data.timer3,
                4 => &data.timer4,
                5 => &data.timer6,
                _ => {
                    clic_item(
                        "This is an error! 🦆 it".bright_red(),
                        CIS::Warning,
                        CISC::Red,
                    )?;
                    bye(1);
                }
            };
            let rem = if timer.is_some() {
                rem_seconds(
                    &<std::option::Option<data::TV> as Clone>::clone(timer)
                        .unwrap()
                        .val,
                )
            } else {
                0
            };
            //let rem = (time);
            let mut _was_skipped = false;
            let can_play = rem == 0;
            if can_play {
                // game play,
                let event = PlayEvent {
                    name,
                    timer_name: timer_name.into(),
                    token: aut.access_token.clone(),
                };
                play_2_earn(event).await?;
                // increase ad count
                //add_ad(&aut.access_token).await?;
                // check balance
                clic_item(
                    format!(
                        "Points Updated\n{}",
                        format_args!(
                            "{} is your new balance",
                            firebase.user_data().await?.points.val
                        )
                    ),
                    CIS::Flag,
                    CISC::Green,
                )?;
                // update this timer
                firebase.update_timer(timer_name, &st_future(5)).await?;
                _was_skipped = false;
            } else {
                let fmtd = fmt_secs(rem);
                clic_item(
                    format!("{name} was skipped\nPlay in {fmtd}"),
                    CIS::Warning,
                    CISC::Red,
                )?;
                _was_skipped = true;
            }

            cross_line()?;
            if !_was_skipped {
                cross_timer(25, "Respawning, please wait")?;
            }
        }

        log::info("Levels Game")?;
        let level = data.level.val.clone();
        cross_line()?;
        let mut mutl = level.parse::<u64>()?;

        loop {
            let event = format!("Normal Game {mutl}");
            clic_item(
                format!(
                    "Current Level\n{}\n",
                    format!("Level {mutl} • Playing {event}").bright_black()
                ),
                CIS::PlayButton,
                CISC::Red,
            )?;

            let (play, message) = normal_game(&aut.access_token, &event).await?;
            if play == 1 {
                clic_item(message, CIS::Warning, CISC::Blue)?;
                break; // out of the loop
            }

            //add_ad(&aut.access_token).await?;
            // check balance
            clic_item(
                format!(
                    "Points Updated\n{}",
                    format_args!(
                        "{} is your new balance",
                        firebase.user_data().await?.points.val
                    )
                ),
                CIS::Flag,
                CISC::Green,
            )?;
            firebase.update_level(&level).await?;
            mutl += 1;
            cross_line()?;
            cross_timer(25, "Please wait...")?;
        }

        log::info("Spinner Game")?;
        for i in 7..10 {
            let timer = match i {
                7 => &data.timer7,
                8 => &data.timer8,
                9 => &data.timer9,
                10 => &data.timer10,
                _ => {
                    clic_item(
                        "This is an error! 🦆 it".bright_red(),
                        CIS::Warning,
                        CISC::Red,
                    )?;
                    bye(1);
                }
            };
            let rem = if timer.is_some() {
                rem_seconds(
                    &<std::option::Option<data::TV> as Clone>::clone(timer)
                        .unwrap()
                        .val,
                )
            } else {
                0
            };

            let points = [
                13031, 14517, 13692, 12265, 13036, 13931, 14106, 13528, 12700, 12792,
            ];
            let random_point = {
                let mut rng = rand::rng();
                points[rng.random_range(0..points.len())]
            };
            if rem == 0 {
                let name = format!("Spinner {i}");
                let event = PlayEvent {
                    name,
                    timer_name: format!("timer{i}"),
                    token: aut.access_token.clone(),
                };

                play_spinner(event, random_point as f64).await?;
                clic_item(
                    format!(
                        "Points Updated\n{}",
                        format_args!(
                            "{} is your new balance",
                            firebase.user_data().await?.points.val
                        )
                    ),
                    CIS::Flag,
                    CISC::Green,
                )?;
                cross_line()?;
                cross_timer(25, "Please wait...")?;
            } else {
                let fmtd = fmt_secs(rem);
                clic_item(
                    format!("{name} was skipped\nPlay in {fmtd}"),
                    CIS::Warning,
                    CISC::Red,
                )?;
            }
        }

        // game end
        cross_timer(100, "Restarting Games...")?;
    }
    Ok(())
}
