mod app;
mod event;
mod time_util;
mod ui;

use app::App;
use clap::Parser;
use crossterm::{
    execute,
    terminal::{
        /*self,*/ disable_raw_mode, enable_raw_mode, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use event::{AppEvent, EventHandler};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{io, panic};

#[derive(Parser)]
#[command(name = "gitdash", about = "A git dashboard TUI")]
struct Cli {
    /// Path to the git repository (defaults to current dir)
    #[arg(short, long, default_value = ".")]
    repo: String,

    /// Start on a specific tab: commits | branches | status | diff
    // #[arg(short, long, value_enum, default_value = "commits")]
    // view: Tab,
    #[arg(short, long, default_value = "commits")]
    view: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    // Install panic hook BEFORE setting up the terminal
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        retore_terminal();
        original_hook(panic_info);
    }));

    let mut terminal = setup_terminal()?;

    let mut app: App = App::new(&cli.repo, &cli.view).await?;
    let mut events = EventHandler::new(250); // 250ms tick rate

    while app.running {
        terminal.draw(|frame| ui::draw(frame, &mut app))?;

        match events.next().await {
            AppEvent::Key(key) => app.handle_key(key).await,
            AppEvent::Tick => app.on_tick().await,
            AppEvent::Resize => {}
        }
    }

    // let () = terminal;
    retore_terminal();
    terminal.show_cursor()?;
    Ok(())
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>, Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    Ok(Terminal::new(backend)?)
}

fn retore_terminal() {
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen);
}

// fn run() -> Result<(), Box<dyn std::error::Error>> {
//     let mut terminal = setup_terminal()?;

//     // Main loop
//     loop {
//         terminal.draw(|frame| {
//             let area = frame.area();
//             let block = Block::default()
//                 .title("SF Git Dashboard")
//                 .borders(Borders::ALL);
//             let para = Paragraph::new("Hello, Ratatui!").block(block);
//             frame.render_widget(para, area);
//         })?;

//         // Handle input
//         if let Event::Key(key) = event::read()? {
//             if key.code == KeyCode::Char('q') {
//                 break;
//             }
//         }
//     }

//     return Ok(());
// }

// fn main() -> Result<(), Box<dyn std::error::Error>> {
// Install panic hook BEFORE setting up the terminal
//     let original_hook = panic::take_hook();
//     panic::set_hook(Box::new(move |panic_info| {
//         retore_terminal();
//         original_hook(panic_info);
//     }));

//     let result = run();
//     retore_terminal();
//     result
// }
