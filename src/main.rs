mod checker;
mod config;
mod icon;
mod settings;
mod tray;

use std::time::{Duration, Instant};

use ksni::TrayMethods;
use tokio::sync::mpsc;

use crate::checker::Update;
use crate::config::Config;
use crate::tray::{Command, Tray};

const ANIMATION_FRAME: Duration = Duration::from_millis(120);

enum Action {
    Check,
    Settings(u64),
    Config(Config),
    About,
    Quit,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = Config::load();
    let mut interval = Duration::from_secs(config.interval_secs);
    let mut once = false;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--once" => once = true,
            "--interval" => {
                i += 1;
                let secs: u64 = args
                    .get(i)
                    .ok_or("--interval precisa de um valor em segundos")?
                    .parse()?;
                if secs == 0 {
                    return Err("--interval deve ser maior que zero".into());
                }
                interval = Duration::from_secs(secs);
            }
            "--help" | "-h" => {
                println!(
                    "pacman-notifier [--once] [--interval SEGUNDOS]\n\n  \
                     --once              verifica uma vez, imprime o resultado e sai\n  \
                     --interval SEGUNDOS intervalo entre verificações (padrão: 3600 ou\n  \
                     \x20                   interval_secs do config.toml)"
                );
                return Ok(());
            }
            other => return Err(format!("argumento desconhecido: {other}").into()),
        }
        i += 1;
    }

    if once {
        let updates = checker::check_updates()?;
        for u in &updates {
            println!("{}", u.label());
        }
        println!("{} atualização(ões)", updates.len());
        return Ok(());
    }

    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel();

    let tray = Tray {
        updates: Vec::new(),
        last_check: None,
        checking: false,
        checking_phase: 0,
        config: config.clone(),
        cmd_tx: cmd_tx.clone(),
    };
    let handle = match tray.spawn().await {
        Ok(handle) => Some(handle),
        Err(ksni::Error::WontShow) => {
            eprintln!("sem bandeja StatusNotifierItem nesta sessão; usando apenas notificações");
            None
        }
        Err(e) => return Err(e.into()),
    };

    let mut ticker = tokio::time::interval(interval);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut last_signature: Option<Vec<String>> = None;

    loop {
        let action = tokio::select! {
            _ = ticker.tick() => Action::Check,
            cmd = cmd_rx.recv() => match cmd {
                Some(Command::CheckNow) => Action::Check,
                Some(Command::Settings) => Action::Settings(interval.as_secs()),
                Some(Command::Config(new)) => Action::Config(new),
                Some(Command::About) => Action::About,
                Some(Command::Quit) | None => Action::Quit,
            },
        };
        match action {
            Action::Quit => break,
            Action::Settings(current) => {
                let new = tokio::task::spawn_blocking(move || settings::ask_interval(current))
                    .await
                    .ok()
                    .flatten();
                if let Some(secs) = new {
                    config.interval_secs = secs;
                    if let Err(e) = config.save() {
                        eprintln!("não foi possível salvar a configuração: {e}");
                    }
                    interval = Duration::from_secs(secs);
                    ticker = tokio::time::interval(interval);
                    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                    if let Some(handle) = &handle {
                        handle.update(|tray| tray.config.interval_secs = secs).await;
                    }
                }
                continue;
            }
            Action::Config(new) => {
                config = new;
                if let Err(e) = config.save() {
                    eprintln!("não foi possível salvar a configuração: {e}");
                }
                continue;
            }
            Action::About => {
                let _ = tokio::task::spawn_blocking(settings::show_about).await;
                continue;
            }
            Action::Check => {}
        }

        set_checking(&handle, true).await;
        let animation = start_animation(&handle);
        let result = tokio::task::spawn_blocking(checker::check_updates).await;
        if let Some(animation) = animation {
            animation.abort();
        }
        let updates = match result {
            Ok(Ok(updates)) => updates,
            Ok(Err(e)) => {
                eprintln!("verificação falhou: {e}");
                set_checking(&handle, false).await;
                continue;
            }
            Err(e) => {
                eprintln!("verificação falhou: {e}");
                set_checking(&handle, false).await;
                continue;
            }
        };

        let signature: Vec<String> = updates.iter().map(Update::signature).collect();
        if config.notify && last_signature.as_ref() != Some(&signature) && !updates.is_empty() {
            notify(updates.clone()).await;
        }

        if let Some(handle) = &handle {
            let updates = updates.clone();
            handle
                .update(move |tray| {
                    tray.updates = updates;
                    tray.last_check = Some(Instant::now());
                    tray.checking = false;
                })
                .await;
        }

        last_signature = Some(signature);
    }

    if let Some(handle) = &handle {
        handle.shutdown().await;
    }
    Ok(())
}

async fn set_checking(handle: &Option<ksni::Handle<Tray>>, checking: bool) {
    if let Some(handle) = handle {
        handle.update(|tray| tray.checking = checking).await;
    }
}

/// Chomps the icon while a check runs; aborted when the check finishes.
fn start_animation(handle: &Option<ksni::Handle<Tray>>) -> Option<tokio::task::JoinHandle<()>> {
    let handle = handle.clone()?;
    Some(tokio::spawn(async move {
        let mut ticker = tokio::time::interval(ANIMATION_FRAME);
        let mut phase = 0u8;
        loop {
            ticker.tick().await;
            let current = phase;
            if handle.update(move |tray| tray.checking_phase = current).await.is_none() {
                break;
            }
            phase = phase.wrapping_add(1);
        }
    }))
}

async fn notify(updates: Vec<Update>) {
    let count = updates.len();
    let mut body = updates
        .iter()
        .take(5)
        .map(Update::label)
        .collect::<Vec<_>>()
        .join("\n");
    if count > 5 {
        body.push_str(&format!("\n… e mais {}", count - 5));
    }
    // Best effort: a session without a notification daemon must not kill us.
    let _ = tokio::task::spawn_blocking(move || {
        notify_rust::Notification::new()
            .appname("Pacman Notifier")
            .summary(&format!("{count} atualização(ões) do pacman"))
            .body(&body)
            .icon("pacman")
            .show()
    })
    .await;
}
