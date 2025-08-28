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

#[tokio::main]
async fn main() -> Ret<()> {
    use ClicItemSymbol as CIS;
    use ClicItemSymbolColor as CISC;

    let args = args::Args::parse();
    intro("Hamster Faucet Bot")?;
    let rt = read_conf(&Some(args.config))?; //"";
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
    let level = data.level.val;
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
        }
    }
    Ok(())
}
