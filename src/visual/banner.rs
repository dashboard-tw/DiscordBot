use colored::Colorize;
use figlet_rs::FIGlet;
use terminal_size::{terminal_size, Width};

use crate::config::{GITHUB_URL, SERVER_URL};

fn calc_box_layout(raw_text: &str, padding_x: usize) -> (usize, usize) {
    let term_width = match terminal_size() {
        Some((Width(w), _)) => w as usize,
        None => 80,
    };

    let art_width = raw_text
        .lines()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);

    let fix_width = 30;

    let total_box_width = art_width + padding_x * 2 + fix_width;
    let left_margin = term_width.saturating_sub(total_box_width) / 2 + fix_width / 2;

    (art_width, left_margin)
}

fn description(left_margin: usize) {
    let text = format!("<bl>GitHub: {}/DiscordBot\n<bl>Discord: {}\n<bl>Support: support@dashboard.tw", GITHUB_URL, SERVER_URL);
    let blank = " ".repeat(left_margin);
    println!("{}\n\n", text.replace("<bl>", &blank).bright_blue());
}

pub fn title() {
    let font = FIGlet::standard().unwrap();
    let text = "DashBoardTw".to_string();
    if let Some(figure) = font.convert(&text) {
        println!("\n\n");
        let raw_text = figure.to_string();

        let padding_x = 3;
        let (art_width, left_margin) = calc_box_layout(&raw_text, padding_x);

        let margin_str = " ".repeat(left_margin);
        let pad_x_str = " ".repeat(padding_x);
        let inner_width = art_width + padding_x * 2;

        let top_border = format!("╔{}╗", "═".repeat(inner_width));
        let empty_row = format!("║{}║", " ".repeat(inner_width));
        println!("{}{}", margin_str, top_border.blue());
        println!("{}{}", margin_str, empty_row.blue());

        for line in raw_text.lines() {
            let padded_art = format!("{:<width$}", line, width = art_width);
            println!(
                "{}{}{}{}{}{}",
                margin_str,
                "║".blue(),
                pad_x_str,
                padded_art.cyan().bold(),
                pad_x_str,
                "║".blue()
            );
        }

        let bottom_border = format!("╚{}╝", "═".repeat(inner_width));
        println!("{}{}", margin_str, empty_row.blue());
        println!("{}{}", margin_str, bottom_border.blue());
        description(left_margin);
    }
}
